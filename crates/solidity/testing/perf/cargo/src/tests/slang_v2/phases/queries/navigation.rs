use std::hint::black_box;

use slang_solidity_v2::compilation::CompilationUnit;

pub struct Output {
    pub(crate) unit: CompilationUnit,

    pub(crate) references_count: usize,
    pub(crate) file_dependencies_count: usize,
}

/// Navigates the code, the way a language server would: finds the references of every
/// definition, and the files each file depends on (including itself).
// Kept out of line, so that Callgrind profiles of `queries` show it as an entry of its own.
#[inline(never)]
pub fn run(unit: CompilationUnit) -> Output {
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
