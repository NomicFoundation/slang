use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use semver::Version;

use crate::cargo::manifest::WorkspaceManifest;
use crate::commands::Command;
use crate::github::GitHub;
use crate::paths::PathExtensions;

pub struct CargoWorkspace;

impl CargoWorkspace {
    pub fn locate_source_crate(crate_name: impl AsRef<str>) -> Result<PathBuf> {
        let crate_name = crate_name.as_ref();

        let manifest = WorkspaceManifest::load()?;
        let dependency = manifest.dependency(crate_name)?;

        match &dependency.path {
            Some(path) => Ok(Path::repo_path(path)),
            None => bail!("Cannot locate source crate for '{crate_name}'."),
        }
    }

    pub fn local_version() -> Result<Version> {
        Ok(WorkspaceManifest::load()?.version().to_owned())
    }
}

pub trait CargoWorkspaceCommands {
    #[must_use]
    fn add_build_rustflags(self) -> Self;
}

impl CargoWorkspaceCommands for Command {
    fn add_build_rustflags(self) -> Self {
        if !GitHub::is_running_in_ci() {
            // Nothing to add locally:
            return self;
        }

        // Using `$RUSTFLAGS' or '--' overrides any rustflags from `.cargo/config.toml'.
        // Using this syntax instead, as it is concatenated with the existing flags:
        // __RUST_CI_FLAGS_OVERRIDES__ (keep in sync)
        self.flag("--release")
            .property(
                "--config",
                format!(
                    "build.rustflags = {rustflags}",
                    rustflags = serde_json::to_string(&[
                        // Deny any warnings in CI:
                        "-Dwarnings",
                        // Lint against leftover `dbg/todo!` macros in CI:
                        "-Wclippy::dbg_macro",
                        "-Wclippy::todo"
                    ])
                    .unwrap(),
                ),
            )
            // Rustdoc requires specifying RUSTDOCFLAGS, instead:
            // See <https://github.com/rust-lang/cargo/issues/8424#issuecomment-1070988443>.
            .property(
                "--config",
                format!(
                    "build.rustdocflags = {rustdocflags}",
                    rustdocflags = serde_json::to_string(&[
                        // Deny any warnings in CI:
                        "-Dwarnings"
                    ])
                    .unwrap(),
                ),
            )
    }
}
