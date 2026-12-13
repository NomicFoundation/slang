use clap::Parser;

#[derive(Clone, Debug, Default, Parser)]
pub struct PerfController {}

impl PerfController {
    pub fn execute() {
        eprintln!(
            "'infra perf' has been migrated to 'task perf'. Run 'task --list' for the full list of migrated tasks."
        );

        // Exit directly, to skip printing an irrelevant backtrace for an expected failure:
        #[allow(clippy::exit)]
        std::process::exit(1);
    }
}
