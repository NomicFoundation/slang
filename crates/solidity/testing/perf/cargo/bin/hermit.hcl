// The 'gungraun' runner only supports Linux, so it is pinned in this environment instead of '$REPO_ROOT/bin'.
// Hermit warns about any package in an environment that it cannot resolve for the current platform, after
// re-syncing its package sources in case they are stale. It does so on activation, and on every run of a tool
// from a shell where that environment is not activated, which would slow down every tool on macOS.
//
// This environment is not meant to be activated: the crate's 'build.rs' points the harness at the runner instead.
sources = ["https://github.com/cashapp/hermit-packages.git"]
