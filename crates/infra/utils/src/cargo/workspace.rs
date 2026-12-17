use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use semver::Version;

use crate::cargo::manifest::{Dependency, WorkspaceManifest};
use crate::commands::Command;
use crate::github::GitHub;
use crate::paths::PathExtensions;

pub struct CargoWorkspace;

impl CargoWorkspace {
    pub fn install_binary(crate_name: impl AsRef<str>) -> Result<()> {
        Self::install_binary_impl(crate_name.as_ref(), None)
    }

    /// Like [`Self::install_binary`], but restricts the install to a single binary via `--bin`.
    ///
    /// Useful to skip rebuilding unnecessarily due to a [cargo bug](https://github.com/rust-lang/cargo/issues/8703).
    pub fn install_binary_bin(crate_name: impl AsRef<str>, bin: impl AsRef<str>) -> Result<()> {
        Self::install_binary_impl(crate_name.as_ref(), Some(bin.as_ref()))
    }

    fn install_binary_impl(crate_name: &str, bin: Option<&str>) -> Result<()> {
        let manifest = WorkspaceManifest::load()?;

        let mut command = Command::new("cargo")
            .args(["install", crate_name])
            .flag("--locked");

        if let Some(bin) = bin {
            command = command.property("--bin", bin);
        }

        let dependency = manifest.dependency(crate_name)?;

        command = match dependency {
            Dependency::Local { path, version } => command
                .property("--path", path.unwrap_str())
                .property("--version", version.to_string()),

            Dependency::CratesIO { version } => command.property("--version", version.to_string()),

            Dependency::GitBranch { git, branch } => command
                .property("--git", git.as_str())
                .property("--branch", branch),

            Dependency::GitRevision { git, rev } => command
                .property("--git", git.as_str())
                .property("--rev", rev),
        };

        command.run();

        Ok(())
    }

    pub fn locate_source_crate(crate_name: impl AsRef<str>) -> Result<PathBuf> {
        let manifest = WorkspaceManifest::load()?;
        let dependency = manifest.dependency(crate_name)?;

        match dependency {
            Dependency::Local { path, version: _ } => Ok(Path::repo_path(path)),

            Dependency::CratesIO { .. }
            | Dependency::GitBranch { .. }
            | Dependency::GitRevision { .. } => {
                bail!("Cannot locate source crate for non-local dependencies.")
            }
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
