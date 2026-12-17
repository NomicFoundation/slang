use std::env::var;

pub struct GitHub;

impl GitHub {
    pub fn is_running_in_ci() -> bool {
        var("CI").is_ok()
    }

    pub fn is_running_in_devcontainer() -> bool {
        var("IS_INSIDE_SLANG_DEVCONTAINER").is_ok()
    }

    /// Collapses the output of the given operation in the GitHub log viewer.
    /// They can be expanded individually when needed.
    /// This has no effect when running locally.
    pub fn collapse_group<T>(title: impl AsRef<str>, operation: impl FnOnce() -> T) -> T {
        let title = title.as_ref();

        if Self::is_running_in_ci() {
            eprintln!("::group::{title}");
        } else {
            eprintln!();
            eprintln!("{title}");
            eprintln!();
        }

        let result = operation();

        if Self::is_running_in_ci() {
            eprintln!("::endgroup::");
        } else {
            eprintln!();
        }

        result
    }
}
