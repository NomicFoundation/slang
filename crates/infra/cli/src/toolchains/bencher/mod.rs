use std::fmt::Display;

use clap::ValueEnum;
use infra_utils::commands::Command;
use infra_utils::github::GitHub;

// Three modes:
// 1. dry-run: runs benchmarks locally, without authenticating or uploading anything to bencher.
// 2. PR benchmark (see `PrUpload`): uploads to a bencher branch of the PR, and compares against a baseline
//    with inline thresholds (percentage), as each mode describes.
// 3. normal (neither): uploads results to the main branch on the bencher dashboard.

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum BencherProject {
    // https://bencher.dev/console/projects/slang-dashboard-cargo-cmp/
    #[value(name = "slang-dashboard-cargo-cmp")]
    CargoCmp,
    // https://bencher.dev/console/projects/slang-dashboard-cargo-slang-v2/
    #[value(name = "slang-dashboard-cargo-slang-v2")]
    CargoSlangV2,
    // https://bencher.dev/console/projects/slang-dashboard-cargo-slang/
    #[value(name = "slang-dashboard-cargo-slang")]
    CargoSlang,
    // https://bencher.dev/console/projects/slang-dashboard-npm/
    #[value(name = "slang-dashboard-npm")]
    Npm,
}

impl Display for BencherProject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.to_possible_value().unwrap().get_name().fmt(f)
    }
}

/// Represents a performance threshold for a Bencher benchmark comparison, used in PR benchmarking mode.
#[derive(Clone)]
pub(crate) struct BencherThreshold {
    pub measure: String,
    pub upper_boundary: String,
    pub max_sample_size: Option<String>,
}

impl BencherThreshold {
    pub fn new(measure: &str, upper_boundary: &str) -> Self {
        Self {
            measure: measure.to_string(),
            upper_boundary: upper_boundary.to_string(),
            max_sample_size: None,
        }
    }
    pub fn with_max_sample_size(mut self, max_sample_size: &str) -> Self {
        self.max_sample_size = Some(max_sample_size.to_string());
        self
    }
}

/// How a PR benchmark run is uploaded to bencher, and what it is compared against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrUpload {
    /// Opt-in extra benchmarks, run on the PR's (merge) commit. Their thresholds should never alert, and only
    /// make bencher show the differences.
    Extras,
    /// The first arm of a base-vs-head comparison, run on the PR's base commit (in the same job as `Head`).
    Base,
    /// The second arm, run on the PR's (merge) commit right after `Base`. It is compared against the
    /// previous report on the PR's bencher branch, which is `Base`'s, and posted to the PR under its own
    /// GitHub check, `Bencher Report (<ci_id>)`.
    Head { ci_id: &'static str },
}

pub(crate) fn run_bench(
    dry_run: bool,
    pr_upload: Option<PrUpload>,
    project: BencherProject,
    adapter: &str,
    thresholds: &[BencherThreshold],
    // Extra environment variables to set on the benchmark command. These
    // propagate through `bencher run` to the spawned `cargo bench` process.
    bench_env: &[(&str, &str)],
    test_runner: &str,
) {
    assert!(
        !(dry_run && pr_upload.is_some()),
        "--dry-run and --pr-benchmark are mutually exclusive. \
         PR benchmarks must upload to bencher for comparison."
    );

    let testbed = if GitHub::is_running_in_ci() {
        "ci"
    } else {
        "dev"
    };

    let mut command = Command::new("bencher")
        .arg("run")
        .property("--project", project.to_string())
        .property("--adapter", adapter)
        .property("--testbed", testbed);

    for (key, value) in bench_env {
        command = command.env(*key, *value);
    }

    if dry_run {
        // A dry run neither authenticates nor saves any data, so no API key is needed.
        command = command.flag("--dry-run");
    } else {
        let api_key = std::env::var("BENCHER_API_KEY").unwrap_or_else(|_| {
            panic!("BENCHER_API_KEY is not set. Either perform a '--dry-run', or set it to the project's Bencher API key: https://bencher.dev/console/projects/{project}/keys");
        });

        command = command.secret("BENCHER_API_KEY", api_key);
    }

    if let Some(pr_upload) = pr_upload {
        let head_ref = std::env::var("GITHUB_HEAD_REF")
            .expect("GITHUB_HEAD_REF must be set for --pr-benchmark (are you running in a PR?)");

        command = command.property("--hash", current_commit());

        command = match pr_upload {
            PrUpload::Extras => command
                .property("--branch", extras_branch(&head_ref))
                .property("--start-point", "main")
                .flag("--start-point-reset"),
            PrUpload::Base => {
                // Without a start point, the reset empties the branch, so this report is its only one.
                command
                    .property("--branch", &head_ref)
                    .flag("--start-point-reset")
            }
            PrUpload::Head { .. } => command.property("--branch", &head_ref),
        };

        for BencherThreshold {
            measure,
            upper_boundary,
            max_sample_size,
        } in thresholds
        {
            // Every threshold takes all four options, so an unset one is passed as "_",
            // which bencher ignores.
            fn optional_threshold(arg: Option<&str>) -> &str {
                arg.unwrap_or("_")
            }

            command = command
                .property("--threshold-measure", measure)
                .property("--threshold-test", "percentage")
                .property("--threshold-upper-boundary", upper_boundary)
                .property(
                    "--threshold-max-sample-size",
                    optional_threshold(max_sample_size.as_deref()),
                );
        }

        // The base arm's report only serves as the head arm's baseline: nothing is posted for it.
        if !matches!(pr_upload, PrUpload::Base) {
            let github_token =
                std::env::var("GITHUB_TOKEN").expect("GITHUB_TOKEN must be set for --pr-benchmark");
            command = command.property("--github-actions", &github_token);

            // Requires `--github-actions`.
            if let PrUpload::Head { ci_id } = pr_upload {
                command = command.property("--ci-id", ci_id);
            }
        }
    }

    // Has to be the last argument:
    command.arg(test_runner).run();

    println!(
        "

Bencher Run is complete...
Test Results: [https://bencher.dev/console/projects/{project}/reports]
"
    );
}

/// The bencher branch that a PR's opt-in extra benchmarks are uploaded to (see [`PrUpload::Extras`]).
///
/// NOTE: Bencher looks a `--branch` up by slug when it parses as one, and this name's slug is `<head_ref>-extras`.
/// So a PR from a git branch literally named `<head_ref>-extras` would share this bencher branch with the
/// extras of the PR from `<head_ref>`. It is unlikely, and the same already holds for e.g. `feature/x` and
/// `feature-x`, so it is accepted.
fn extras_branch(head_ref: &str) -> String {
    format!("{head_ref}@extras")
}

/// The commit checked out in the repository, which is the one being measured.
fn current_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .evaluate()
        .expect("Failed to read the hash of HEAD")
        .trim()
        .to_owned()
}

/// Archives the bencher branches of a PR: the PR's own branch, and its extra benchmarks' one. Either
/// may not exist, depending on the project and on what the PR ran.
pub(crate) fn archive_branch(project: BencherProject, branch: &str) {
    bencher_archive_command("archive", project, branch);
    bencher_archive_command("archive", project, &extras_branch(branch));
}

pub(crate) fn unarchive_branch(project: BencherProject, branch: &str) {
    bencher_archive_command("unarchive", project, branch);
    bencher_archive_command("unarchive", project, &extras_branch(branch));
}

fn bencher_archive_command(action: &str, project: BencherProject, branch: &str) {
    let api_key = std::env::var("BENCHER_API_KEY").unwrap_or_else(|_| {
        panic!("BENCHER_API_KEY is not set. Set it to the project's Bencher API key: https://bencher.dev/console/projects/{project}/keys");
    });

    let result = Command::new("bencher")
        .arg(action)
        .property("--project", project.to_string())
        .property("--branch", branch)
        .secret("BENCHER_API_KEY", api_key)
        .evaluate();

    match result {
        Ok(output) => println!("{output}"),
        // Most likely, the PR never created this branch, but it could be anything (e.g. an expired key).
        Err(error) => {
            GitHub::warning(format!(
                "Could not {action} '{branch}' in '{project}': {error:?}"
            ));
        }
    }
}
