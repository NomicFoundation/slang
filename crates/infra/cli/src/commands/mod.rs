mod check;
mod ci;
mod completions;
mod lint;
mod perf;
mod publish;
mod run;
mod setup;
mod test;
mod watch;

use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::commands::check::CheckController;
use crate::commands::ci::CiController;
use crate::commands::completions::CompletionController;
use crate::commands::lint::LintController;
use crate::commands::perf::PerfController;
use crate::commands::publish::PublishController;
use crate::commands::run::RunController;
use crate::commands::setup::SetupController;
use crate::commands::test::TestController;
use crate::commands::watch::WatchController;

#[derive(Debug, Parser)]
#[command(bin_name = "infra")]
pub struct Cli {
    #[command(subcommand)]
    command: AppCommand,
}

#[derive(Debug, Subcommand)]
pub enum AppCommand {
    /// Report the 'task' command that sets up toolchains and dependencies instead.
    Setup(SetupController),
    /// Report the 'task' command that runs checks instead.
    Check(CheckController),
    /// Report the 'task' command that runs unit tests instead.
    Test(TestController),
    /// Report the 'task' command that runs linters instead.
    Lint(LintController),
    /// Perform a full CI run locally, by running 'setup', 'check', 'test', and 'lint' (in that order).
    Ci(CiController),
    /// Run specific local binaries within this repository, forwarding any additional arguments along.
    Run(RunController),
    /// Watch for repository file changes, and run the specified workflows as needed.
    Watch(WatchController),
    /// Report the 'task' command that runs performance benchmarks instead.
    Perf(PerfController),
    /// Report the 'task' commands that publish artifacts instead.
    Publish(PublishController),
    /// Generate shell completions for this CLI.
    Completions(CompletionController),
}

impl Cli {
    pub fn execute(&self) -> Result<()> {
        self.command.execute()
    }
}

impl AppCommand {
    pub fn execute(&self) -> Result<()> {
        match self {
            AppCommand::Setup(_) => SetupController::execute(),
            AppCommand::Check(_) => CheckController::execute(),
            AppCommand::Test(_) => TestController::execute(),
            AppCommand::Lint(_) => LintController::execute()?,
            AppCommand::Ci(controller) => controller.execute(),
            AppCommand::Run(controller) => controller.execute(),
            AppCommand::Watch(controller) => controller.execute()?,
            AppCommand::Perf(_) => PerfController::execute(),
            AppCommand::Publish(_) => PublishController::execute(),
            AppCommand::Completions(controller) => controller.execute(),
        }

        Ok(())
    }
}
