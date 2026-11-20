//! The three shapes the interface can take, and the pieces they are drawn from.

use crate::app::App;
use crate::row::{Row, Status};
use crate::theme::Palette;
use egui::{Align, Color32, CornerRadius, FontId, Layout, RichText, Stroke};
use std::collections::BTreeMap;

mod dashboard;
mod helpers;
mod library;
mod shapes;
mod table;

/// A shape the interface can take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shape {
    /// An overview first, like the terminal interface has.
    #[default]
    Dashboard,
    /// A list on the left, the games in the middle, and the game on the right.
    Library,
    /// A dense table, like a file manager.
    Table,
}

impl Shape {
    /// The name used to pick one.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Library => "Library",
            Self::Table => "Table",
        }
    }

    /// Every shape.
    pub const ALL: [Self; 3] = [Self::Dashboard, Self::Library, Self::Table];
}
