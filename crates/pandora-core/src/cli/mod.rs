//! The launchers, and the spans of time such as `7d` or `12h`.
//!
//! The words and flags that name these on the command line live with the
//! command line, in the `pandora-cli` crate, so the engine is free of any one
//! interface's tools.

mod launcher;
mod span;

pub use launcher::*;
pub use span::*;
