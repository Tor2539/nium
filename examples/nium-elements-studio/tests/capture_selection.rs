#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use nium_elements::Family;
use nium_elements_studio::{capture_relative_path, capture_selection};

#[test]
fn one_hundred_unique_native_elements_cover_every_family() {
    let expected = [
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
    let selection = capture_selection();
    assert_eq!(selection.len(), 100);
    let ids = selection
        .iter()
        .map(|recipe| recipe.id())
        .collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), selection.len());
    assert!(capture_relative_path(0).starts_with("captures/nium-elements-100/elements/001-"));
    let mut counts = BTreeMap::new();
    for recipe in selection {
        *counts.entry(recipe.family()).or_insert(0usize) += 1;
    }
    for (family, expected_count) in expected {
        assert_eq!(
            counts.get(&family),
            Some(&expected_count),
            "wrong count for {family:?}"
        );
    }
}

#[test]
fn paths_are_stable_sanitized_and_sequential() {
    let selection = capture_selection();
    for (index, recipe) in selection.iter().enumerate() {
        let path = capture_relative_path(index);
        assert!(path.starts_with(&format!(
            "captures/nium-elements-100/elements/{:03}-",
            index + 1
        )));
        assert!(path.ends_with(".png"));
        assert!(path.contains(recipe.id()));
        assert!(!path.contains(['\\', ':', ' ', '?', '#']));
    }
    assert!(capture_relative_path(99).contains(&selection[99].family().slug()));
}

#[test]
fn selection_variants_are_not_only_the_first_default_style() {
    let variants = capture_selection()
        .into_iter()
        .map(|recipe| recipe.name().to_owned())
        .collect::<BTreeSet<_>>();
    assert!(variants.iter().any(|name| name.contains("Contrast")));
    assert!(variants.iter().any(|name| name.contains("Ghost")));
    assert!(variants.iter().any(|name| name.contains("Disabled")));
    assert!(variants.iter().any(|name| name.contains("top-tabs")));
    assert!(variants.iter().any(|name| name.contains("danger")));
    assert!(variants.iter().any(|name| name.contains("ExtraLarge")));
}
