use std::hint::black_box;

use slang_solidity_v2::compilation::CompilationUnit;

pub type Input = CompilationUnit;

#[allow(unused)]
pub struct Output {
    pub(crate) unit: CompilationUnit,

    pub(crate) answers_count: usize,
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

/// Queries the model of every contract, the way a compiler frontend or an auditing tool would, and
/// counts the answers: its linearised bases, its linearised functions that `resolve_virtual`
/// resolves, its linearised state variables that have a getter, its used errors and events, its
/// creation and deployed bytecode dependencies, and 1 if it is payable.
pub fn test(unit: Input) -> Output {
    let mut answers_count = 0;

    for contract in unit.all_contracts() {
        answers_count += black_box(contract.linearised_bases()).len();
        for function in contract.linearised_functions() {
            if black_box(contract.resolve_virtual(&function)).is_some() {
                answers_count += 1;
            }
        }
        for state_variable in contract.linearised_state_variables() {
            if black_box(state_variable.getter_type()).is_some() {
                answers_count += 1;
            }
        }
        answers_count += black_box(contract.used_errors()).len();
        answers_count += black_box(contract.used_events()).len();
        answers_count += black_box(contract.creation_bytecode_dependencies()).len();
        answers_count += black_box(contract.deployed_bytecode_dependencies()).len();
        answers_count += usize::from(contract.is_payable());
    }

    Output {
        unit,
        answers_count,
    }
}

pub fn count_answers(output: &Output) -> usize {
    output.answers_count
}
