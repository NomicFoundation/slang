//! `CompilationUnit::create()` and what a user does around it, split in five
//! phases, in the order a tool runs them:
//!
//! - [`version_inference`]: inferring the language versions of the sources, to
//!   pick the one to build the unit with.
//! - [`parsing`]: parsing every source and building its IR, in parallel
//!   over the files.
//! - [`semantic`]: resolving the imports and running the semantic analysis,
//!   serially.
//! - [`queries`]: everything a tool asks of the built compilation unit.
//! - [`teardown`]: dropping the unit, with everything it holds.
//!
//! `parsing` and `semantic` are the compiler's own phases, called through
//! `slang_solidity_v2::compilation::phases`, so they measure exactly what
//! `create()` runs.

pub mod parsing;
pub mod queries;
pub mod semantic;
pub mod teardown;
pub mod version_inference;

use rayon::ThreadPoolBuilder;

/// Makes the calling thread the only worker of `rayon`'s global pool, so that
/// every `rayon` call made on this thread runs inline on it, without spawning
/// any other: under Valgrind, any other thread makes the measurements depend on
/// scheduling.
///
/// # Panics
///
/// If the global pool was already configured, or already used.
pub fn use_current_thread_as_global_pool() {
    ThreadPoolBuilder::new()
        .num_threads(1)
        .use_current_thread()
        .build_global()
        .expect("nothing used rayon's global pool in this process yet");
}
