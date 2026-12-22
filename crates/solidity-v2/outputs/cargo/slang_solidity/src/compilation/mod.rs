mod compile;
mod configuration;
mod file;
mod unit;
mod validation;

pub use configuration::{Configuration, ImportResolver};
pub use file::{File, FileStruct};
pub use slang_solidity_v2_common::files::FileId;
pub use unit::CompilationUnit;

/// The two phases [`CompilationUnit::create`] runs, exposed for benchmarks.
#[cfg(feature = "__private_testing_utils")]
#[doc(hidden)]
pub mod phases {
    pub use super::compile::{IrSources, analyze, build_ir_sources};
}
