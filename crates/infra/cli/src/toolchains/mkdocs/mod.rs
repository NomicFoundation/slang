use std::path::Path;

use infra_utils::commands::Command;
use infra_utils::paths::PathExtensions;

use crate::toolchains::pipenv::PipEnv;

pub struct Mkdocs;

impl Mkdocs {
    pub fn watch() {
        // _MKDOCS_WATCH_PORT_ | keep in sync with the port number defined in "$REPO_ROOT/.devcontainer/devcontainer.json"
        const PORT: usize = 5353;

        mkdocs()
            .arg("serve")
            .flag("--clean")
            .flag("--watch-theme")
            .property("--dev-addr", format!("localhost:{PORT}"))
            .run();
    }
}

fn mkdocs() -> Command {
    PipEnv::run("mkdocs").current_dir(Path::repo_path("documentation"))
}
