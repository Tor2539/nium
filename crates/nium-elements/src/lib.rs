#![forbid(unsafe_code)]
//! One thousand deterministic native component recipes and reusable desktop compositions.
//!
//! Recipes are concrete configurations of shared builders, not copied component types. Preview
//! content is sample data; applications use the same builders with their own content and state.

mod catalog;
mod components;
mod model;
mod preview;

pub use catalog::{catalog, find, search};
pub use components::{
    ActionBar, DesktopShell, EmptyState, FormGrid, MetricCard, PageHeader, Panel,
};
pub use model::{
    Category, Corner, Density, EmptyLayout, EventAction, Family, FormColumns, HeaderLeading,
    MetricLayout, PanelSurface, PreviewValues, Recipe, RecipeEvent, RecipeSpec, ShellContent,
    ShellDensity, ShellNavigation, SliderMode, Tone, ToolbarLayout, Trend,
};
pub use nium_kit_controls::{
    ButtonVariant, ControlSize, IconButtonVariant, LinkUnderline, LinkVariant, State,
};
pub use nium_kit_data::DescriptionListLayout;
pub use nium_kit_feedback::{BadgeVariant, CalloutAppearance, CalloutVariant};
