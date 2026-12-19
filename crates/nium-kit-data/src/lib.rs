#![forbid(unsafe_code)]
//! Tables, trees, Markdown and diff presentation.

pub use nium_kit_core::{NiumTheme, kit};
pub use rune_kit_core::{
    DescriptionList, DescriptionListLayout, FileTree, List, ListItem, ListRow, Table, Tree,
    TreeItem, TreeModel,
    diff::{DiffState, DiffView, FileDiff},
    markdown::Markdown,
};
