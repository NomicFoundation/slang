use clap::Parser;

#[derive(Clone, Debug, Default, Parser)]
pub struct PublishController {}

impl PublishController {
    pub fn execute() {
        eprintln!(
            "'infra publish' has been migrated to 'task publish:*'. Run 'task --list' for the full list of migrated tasks."
        );

        // Exit directly, to skip printing an irrelevant backtrace for an expected failure:
        #[allow(clippy::exit)]
        std::process::exit(1);
    }
}
