#![forbid(unsafe_code)]
//! Tables, trees, Markdown and diff presentation.

pub use nium_kit_core::{NiumTheme, kit};
pub use rune_kit_core::{
    FileTree, Table,
    diff::{DiffState, DiffView, FileDiff},
    markdown::Markdown,
};
