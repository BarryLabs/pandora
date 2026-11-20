//! The `pandora-tui` binary: start Pandora's terminal interface right away.
//!
//! It is a separate binary so it can be installed on its own, without the
//! command line interface.

fn main() -> anyhow::Result<()> {
    pandora_tui::run_tui()
}
