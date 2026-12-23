//! The version inference phase: what a tool built on top of Slang does before building a
//! [`CompilationUnit`](slang_solidity_v2::compilation::CompilationUnit): inferring the language
//! versions that the pragmas of each source admit, to pick the one to build the unit with.

use slang_solidity_v2::utils::infer_language_versions;

use crate::dataset::SolidityProject;

#[derive(Clone, Copy)]
pub struct Input {
    project: &'static SolidityProject,
}

/// The number of language versions admitted by each source, summed over the sources: derived
/// from every inferred constraint, so that none of them can be optimized away.
pub type Output = usize;

pub fn setup(project: &str) -> Input {
    Input {
        project: crate::tests::setup::setup(project),
    }
}

// Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes returns into
// the wrapper for fresh entries, and toggles collection off mid-run.
#[inline(never)]
pub fn run(input: Input) -> Output {
    let Input { project } = input;

    // The constraints are dropped here, inside the measurement: the tool is done with them once
    // it has picked a version.
    project
        .sources
        .values()
        .map(|source| infer_language_versions(source).supported_versions().count())
        .sum()
}

pub fn test(input: Input) -> Output {
    run(input)
}

pub fn count_supported_versions(output: &Output) -> usize {
    *output
}
