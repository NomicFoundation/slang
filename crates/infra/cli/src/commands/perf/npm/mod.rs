use anyhow::Result;
use clap::{Parser, ValueEnum};
use infra_utils::commands::Command;

use crate::commands::perf::binaries;
use crate::toolchains::bencher::{BencherProject, BencherThreshold, PrUpload, run_bench};
use crate::utils::DryRun;

#[derive(Clone, Debug, Parser)]
pub struct NpmController {
    #[arg(short, long, default_value_t = String::from(".*"))]
    /// A regex pattern to select which project(s) to run
    pattern: String,

    #[command(flatten)]
    dry_run: DryRun,
    /// Run as a PR benchmark, on request: the only mode is "extras", which uploads next to `main`'s
    /// results and never alerts.
    #[arg(long, value_name = "MODE", require_equals = true)]
    pr_benchmark: Option<PrBenchmarkMode>,

    #[arg(long, default_value_t = 2)]
    /// The number of cold runs
    cold: usize,

    #[arg(long, default_value_t = 5)]
    /// The number of hot runs
    hot: usize,

    /// Install deps and build the perf binary, but skip running benchmarks.
    #[arg(long, conflicts_with = "pr_benchmark")]
    smoke: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum PrBenchmarkMode {
    /// Measure the PR's commit, compared against `main` (best effort), without ever alerting.
    Extras,
}

impl NpmController {
    fn execute_npm_benchmarks(&self) {
        let test_runner = format!(
            "cargo run --package {package} -- --pattern=\"{pattern}\" --cold={cold} --hot={hot}",
            package = "solidity_testing_perf_npm",
            pattern = self.pattern,
            cold = self.cold,
            hot = self.hot,
        );

        run_bench(
            self.dry_run.get(),
            self.pr_benchmark
                .map(|PrBenchmarkMode::Extras| PrUpload::Extras),
            BencherProject::Npm,
            "json",
            // Bencher only shows a measure's difference when it has a threshold. Extras show the
            // difference against `main`, but never alert: a 100,000% boundary.
            &[BencherThreshold::new("duration", "1000")],
            &[],
            &test_runner,
        );
    }

    #[allow(clippy::unnecessary_wraps)]
    pub fn execute(&self) -> Result<()> {
        binaries::install_bencher_cli()?;

        if self.smoke {
            Command::new("cargo")
                .args(["build", "--package", "solidity_testing_perf_npm"])
                .run();
            return Ok(());
        }

        self.execute_npm_benchmarks();
        Ok(())
    }
}
