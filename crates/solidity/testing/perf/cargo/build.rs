use std::path::Path;

fn main() {
    // The 'gungraun' harness reads 'GUNGRAUN_RUNNER' at compile time, to find its runner.
    // That runner only supports Linux, so it is pinned in a Hermit environment of its own,
    // instead of adding it to the repo-level Hermit environment.
    let hermit_bin_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("bin");
    println!("cargo::rerun-if-changed={}", hermit_bin_dir.display());

    let runner = hermit_bin_dir.join("gungraun-runner");
    assert!(
        runner.is_file(),
        "Cannot find the gungraun runner at {runner:?}"
    );
    println!("cargo::rustc-env=GUNGRAUN_RUNNER={}", runner.display());
}
