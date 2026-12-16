use slang_solidity_v2::compilation::CompilationUnit;

pub struct Output {
    pub(crate) unit: CompilationUnit,
    pub(crate) abi_json: Vec<String>,
}

/// Computes the ABI of every contract, interface, and library, and renders it as JSON.
// Kept out of line, so that Callgrind profiles of `queries` show it as an entry of its own.
#[inline(never)]
pub fn run(unit: CompilationUnit) -> Output {
    let abi_json = unit
        .compute_abi()
        .iter()
        .map(|abi| serde_json::to_string(abi).expect("the ABI serializes"))
        .collect();

    Output { unit, abi_json }
}
