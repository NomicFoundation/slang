//! `CompilationUnit::create()` and what a user does around it, split in three
//! phases by how they run:
//!
//! - [`lowering`]: parsing every source and lowering it to the IR, in parallel
//!   over the files.
//! - [`semantic`]: resolving the imports and running the semantic analysis,
//!   serially.
//! - [`queries`]: everything a tool built on top of Slang does around the
//!   compilation unit: inferring the language versions of its sources, then
//!   querying the unit once it is built.
//!
//! The first two are the compiler's own phases, called through
//! `slang_solidity_v2::compilation::phases`, so they measure exactly what
//! `create()` runs.

pub mod lowering;
pub mod queries;
pub mod semantic;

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
