//! `CompilationUnit::create()` and what a user then asks of the unit, split in
//! three phases by how they run:
//!
//! - [`lowering`]: inferring the language versions, then parsing every source and
//!   lowering it to the IR, in parallel over the files.
//! - [`semantic`]: resolving the imports and running the semantic analysis,
//!   serially.
//! - [`queries`]: everything a tool built on top of Slang asks of the
//!   compilation unit afterwards.
//!
//! The first two are the compiler's own phases, called through
//! `slang_solidity_v2::compilation::phases`, so they measure exactly what
//! `create()` runs.

pub mod lowering;
pub mod queries;
pub mod semantic;

use rayon::{ThreadPool, ThreadPoolBuilder};

/// A value, together with the single-threaded `rayon` pool it was made on: a
/// pool that runs its work on the current thread, without spawning any other.
pub struct OnCurrentThread<T> {
    pool: ThreadPool,
    value: T,
}

impl OnCurrentThread<()> {
    /// Makes the current thread the only one of a new pool.
    ///
    /// # Panics
    ///
    /// If the current thread is already part of one: `rayon` never lets it go,
    /// so this can only run once per thread (once per `gungraun` benchmark
    /// process).
    #[allow(clippy::new_without_default)] // `Default` is not expected to panic.
    pub fn new() -> Self {
        let pool = ThreadPoolBuilder::new()
            .num_threads(1)
            .use_current_thread()
            .build()
            .expect("the current thread is not part of a pool yet");
        Self { pool, value: () }
    }
}

impl<T: Send> OnCurrentThread<T> {
    /// Maps the value with `f`, run on the pool.
    // Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes
    // returns into the wrapper for fresh entries, and toggles collection off mid-run.
    #[inline(never)]
    pub fn map<U: Send>(self, f: impl FnOnce(T) -> U + Send) -> OnCurrentThread<U> {
        let Self { pool, value } = self;
        let value = pool.install(|| f(value));
        OnCurrentThread { pool, value }
    }

    /// Takes the value out, for the unit tests.
    #[cfg(test)]
    pub(crate) fn into_value(self) -> T {
        self.value
    }
}
