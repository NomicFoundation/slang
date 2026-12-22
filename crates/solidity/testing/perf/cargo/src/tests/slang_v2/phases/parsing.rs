//! The parsing phase: parses every source and builds its IR, through
//! [`phases::build_ir_sources`], exactly the first phase of `CompilationUnit::create()`.

use slang_solidity_v2::compilation::phases::{self, IrSources};
use slang_solidity_v2_common::diagnostics::DiagnosticSeverity;
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_ir::ir::visitor::{Visitor, accept_source_unit};
use slang_solidity_v2_ir::ir::{Identifier, SourceUnitMember};

use crate::dataset::SolidityProject;
use crate::tests::slang_v2::common::{parse_version, sources};

#[derive(Clone, Copy)]
pub struct Input {
    pub project: &'static SolidityProject,
    language_version: LanguageVersion,
}

pub type Output = IrSources;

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

    phases::build_ir_sources(language_version, sources(project))
}

pub fn test(input: Input) -> Output {
    let output = run(input);

    // Only errors mean the pipeline went wrong: these are real-world sources,
    // and some of them earn a warning.
    assert_ne!(
        output.highest_severity(),
        Some(DiagnosticSeverity::Error),
        "building the IR produced errors"
    );

    output
}

/// Counts the contracts, interfaces, and libraries in the IR of every source.
pub fn count_contracts(output: &Output) -> usize {
    output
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
    for source_unit in output.ir_roots() {
        accept_source_unit(source_unit, &mut count);
    }
    count.0
}
