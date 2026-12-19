use nium_elements::{Family, Recipe, catalog};

const OUTPUT_ROOT: &str = "captures/nium-elements-100/elements";

/// A deterministic, evenly distributed sample covering every recipe family.
pub fn capture_selection() -> Vec<&'static Recipe> {
    const FAMILIES: &[(Family, usize)] = &[
        (Family::Button, 12),
        (Family::IconButton, 8),
        (Family::Link, 8),
        (Family::Slider, 6),
        (Family::ListRow, 6),
        (Family::Badge, 6),
        (Family::Callout, 5),
        (Family::DescriptionList, 5),
        (Family::Panel, 8),
        (Family::MetricCard, 6),
        (Family::EmptyState, 5),
        (Family::PageHeader, 5),
        (Family::FormGrid, 5),
        (Family::Toolbar, 5),
        (Family::DesktopShell, 10),
    ];
    let mut selection = Vec::with_capacity(100);
    for (family, count) in FAMILIES {
        let recipes = catalog()
            .iter()
            .filter(|recipe| recipe.family() == *family)
            .collect::<Vec<_>>();
        for slot in 0..*count {
            let index = slot * recipes.len() / *count;
            selection.push(recipes[index]);
        }
    }
    selection
}

/// Repository-relative output path for the zero-based selection index.
pub fn capture_relative_path(index: usize) -> String {
    let recipe = capture_selection()[index];
    format!("{OUTPUT_ROOT}/{:03}-{}.png", index + 1, recipe.id())
}
