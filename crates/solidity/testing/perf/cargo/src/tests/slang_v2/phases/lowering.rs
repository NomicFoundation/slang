//! The lowering phase: infers the language versions every source admits, then
//! parses every source and lowers it to the IR, through
//! [`phases::lower`], the first phase of `CompilationUnit::create()`.

use semver::Version;
use slang_solidity_v2::compilation::phases::{self, LoweredSources};
use slang_solidity_v2::utils::{VersionConstraint, infer_language_versions};
use slang_solidity_v2_common::diagnostics::DiagnosticSeverity;
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_ir::ir::visitor::{Visitor, accept_source_unit};
use slang_solidity_v2_ir::ir::{Identifier, SourceUnitMember};

use crate::dataset::SolidityProject;
use crate::tests::slang_v2::common::{parse_version, sources};

#[derive(Clone, Copy)]
pub struct Input {
    pub(crate) project: &'static SolidityProject,
    language_version: LanguageVersion,
}

pub struct Output {
    pub(crate) version_constraints: Vec<VersionConstraint>,
    pub(crate) lowered: LoweredSources,
}

pub fn setup(project: &str) -> Input {
    let project = crate::tests::setup::setup(project);
    Input {
        project,
        language_version: parse_version(project),
    }
}

// Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes returns into
// the wrapper for fresh entries, and toggles collection off mid-run.
#[inline(never)]
pub fn run(input: Input) -> Output {
    let Input {
        project,
        language_version,
    } = input;

    // A tool first finds out which language version to compile with.
    let version_constraints = infer_versions(project);

    let lowered = phases::lower(language_version, sources(project));

    Output {
        version_constraints,
        lowered,
    }
}

fn infer_versions(project: &'static SolidityProject) -> Vec<VersionConstraint> {
    project
        .sources
        .values()
        .map(String::as_str)
        .map(infer_language_versions)
        .collect()
}

pub fn test(input: Input) -> Output {
    let output = run(input);

    // Every source was compiled with the project's compiler version, so each of
    // them has to admit it.
    let compiler_version = Version::parse(&input.project.compiler_version).unwrap();
    for constraint in &output.version_constraints {
        assert!(
            constraint.matches(compiler_version.clone()),
            "{compiler_version} is not admitted by {constraint:?}"
        );
    }

    // Only errors mean the pipeline went wrong: these are real-world sources,
    // and some of them earn a warning.
    assert_ne!(
        output.lowered.highest_severity(),
        Some(DiagnosticSeverity::Error),
        "lowering produced errors"
    );

    output
}

/// Sums, over every source, the language versions supported by Slang that its
/// pragmas admit.
pub fn count_supported_versions(output: &Output) -> usize {
    output
        .version_constraints
        .iter()
        .map(|constraint| constraint.supported_versions().count())
        .sum()
}

/// Counts the contracts, interfaces, and libraries in the IR of every source.
pub fn count_contracts(output: &Output) -> usize {
    output
        .lowered
        .ir_roots()
        .flat_map(|source_unit| source_unit.members.iter())
        .filter(|member| {
            matches!(
                member,
                SourceUnitMember::ContractDefinition(_)
                    | SourceUnitMember::InterfaceDefinition(_)
                    | SourceUnitMember::LibraryDefinition(_)
            )
        })
        .count()
}

/// Counts the identifiers in the IR of every source.
pub fn count_identifiers(output: &Output) -> usize {
    #[derive(Default)]
    struct IdentifierCount(usize);

    impl Visitor for IdentifierCount {
        fn visit_identifier(&mut self, _node: &Identifier) {
            self.0 += 1;
        }
    }

    let mut count = IdentifierCount::default();
    for source_unit in output.lowered.ir_roots() {
        accept_source_unit(source_unit, &mut count);
    }
    count.0
}
