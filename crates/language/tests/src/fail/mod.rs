/// These test cases are not actually part of this compilation, so they are not imported via 'mod' declarations here.
/// Instead, they are individually picked up during runtime, and each is compiled separately, checking any errors they produce.
/// For more info: <https://crates.io/crates/trybuild>
use infra_utils::{cargo::CargoWorkspace, github::GitHub, paths::FileWalker};

#[test]
fn run_trybuild() {
    // SAFETY: Under nextest (this repository's standard test runner), each test runs in its own
    // process, so nothing can access the environment concurrently. Under 'cargo test', other
    // tests in this binary may run on parallel threads, but none of them access the environment.
    if GitHub::is_running_in_ci() {
        // This instructs 'trybuild' to fail the tests if any snapshots are out of date.
        // Snapshots are written to a 'wip' directory (git-ignored).
        unsafe { std::env::set_var("TRYBUILD", "wip") };
    } else {
        // This instructs 'trybuild' to overwrite (or generate new) snapshots next to test files that generate them.
        // This is useful for local development, where we always want to see the updates as we edit the tests.
        unsafe { std::env::set_var("TRYBUILD", "overwrite") };
    }

    let crate_dir = &CargoWorkspace::locate_source_crate(env!("CARGO_PKG_NAME")).unwrap();

    let tests = FileWalker::from_directory(crate_dir)
        .find(["src/fail/**/test.rs"])
        .unwrap()
        .collect::<Vec<_>>();

    assert!(!tests.is_empty(), "No tests found.");

    // Register every case on a single runner, so that 'trybuild' can execute them
    // using a single 'cargo check' invocation, which runs in parallel under the hood:
    let test_cases = trybuild::TestCases::new();
    for test in &tests {
        test_cases.compile_fail(test.strip_prefix(crate_dir).unwrap());
    }
}
