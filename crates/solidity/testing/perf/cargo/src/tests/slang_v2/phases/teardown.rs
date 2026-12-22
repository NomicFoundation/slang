//! The teardown phase: the tool is done with the
//! [`CompilationUnit`], and drops it with
//! everything it holds.

use slang_solidity_v2::compilation::CompilationUnit;

pub struct Input {
    unit: CompilationUnit,
}

pub type Output = ();

pub fn setup(project: &str) -> Input {
    Input {
        unit: super::semantic::test(super::semantic::setup(project)),
    }
}

// Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes returns into
// the wrapper for fresh entries, and toggles collection off mid-run.
#[inline(never)]
pub fn run(input: Input) -> Output {
    let Input { unit } = input;

    drop(unit);
}

pub fn test(input: Input) -> Output {
    run(input);
}
