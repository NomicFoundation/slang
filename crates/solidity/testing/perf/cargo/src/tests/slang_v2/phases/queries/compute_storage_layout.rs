use slang_solidity_v2::compilation::CompilationUnit;

pub struct Output {
    pub(crate) unit: CompilationUnit,
    pub(crate) storage_layout_json: Vec<String>,
    pub(crate) transient_storage_layout_json: Vec<String>,
}

/// Computes the storage layout of every contract, and renders it as JSON.
// Kept out of line, so that Callgrind profiles of `queries` show it as an entry of its own.
#[inline(never)]
pub fn run(unit: CompilationUnit) -> Output {
    let storage_layout_json = unit
        .all_contracts()
        .filter_map(|contract| contract.compute_storage_layout())
        .map(|layout| serde_json::to_string(&layout).expect("the storage layout serializes"))
        .collect();

    let transient_storage_layout_json = unit
        .all_contracts()
        .filter_map(|contract| contract.compute_transient_storage_layout())
        .map(|layout| serde_json::to_string(&layout).expect("the storage layout serializes"))
        .collect();

    Output {
        unit,
        storage_layout_json,
        transient_storage_layout_json,
    }
}
