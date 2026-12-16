use std::hint::black_box;

use slang_solidity_v2::compilation::CompilationUnit;

pub type Input = CompilationUnit;

#[allow(unused)]
pub struct Output {
    pub(crate) unit: CompilationUnit,

    pub(crate) references_count: usize,
    pub(crate) file_dependencies_count: usize,
}

pub fn setup(project: &str) -> Input {
    super::full_compilation::test(super::full_compilation::setup(project))
}

// Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes returns into
// the wrapper for fresh entries, and toggles collection off mid-run.
#[inline(never)]
pub fn run(unit: Input) -> Output {
    test(unit)
}

/// Navigates the code, the way a language server would: finds the references of every
/// definition, and the files each file depends on (including itself).
pub fn test(unit: Input) -> Output {
    let references_count = unit
        .all_definitions()
        .map(|definition| black_box(definition.references()).len())
        .sum();

    let file_dependencies_count = unit
        .files()
        .map(|file| {
            black_box(
                unit.compute_file_dependencies(file.id())
                    .expect("the file is part of the unit"),
            )
            .len()
        })
        .sum();

    Output {
        unit,
        references_count,
        file_dependencies_count,
    }
}

pub fn count_references(output: &Output) -> usize {
    output.references_count
}

pub fn count_file_dependencies(output: &Output) -> usize {
    output.file_dependencies_count
}
