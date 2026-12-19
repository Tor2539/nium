#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use nium_elements::{Category, Family, catalog, find, search};

#[test]
fn catalog_has_exactly_one_thousand_real_recipe_configurations() {
    let expected = [
        (Family::Button, 250),
        (Family::IconButton, 175),
        (Family::Link, 120),
        (Family::Slider, 50),
        (Family::ListRow, 50),
        (Family::Badge, 48),
        (Family::Callout, 20),
        (Family::DescriptionList, 20),
        (Family::Panel, 60),
        (Family::MetricCard, 48),
        (Family::EmptyState, 24),
        (Family::PageHeader, 40),
        (Family::FormGrid, 40),
        (Family::Toolbar, 25),
        (Family::DesktopShell, 30),
    ];
    let mut counts = BTreeMap::new();
    for recipe in catalog() {
        *counts.entry(recipe.family()).or_insert(0usize) += 1;
        assert!(!recipe.id().is_empty());
        assert!(!recipe.name().is_empty());
        assert!(!recipe.summary().is_empty());
    }
    assert_eq!(catalog().len(), 1_000);
    assert_eq!(counts.len(), expected.len());
    for (family, count) in expected {
        assert_eq!(
            counts.get(&family),
            Some(&count),
            "wrong count for {family:?}"
        );
    }
}

#[test]
fn ids_are_unique_stable_and_directly_findable() {
    let ids = catalog()
        .iter()
        .map(|recipe| recipe.id())
        .collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), 1_000);
    for (index, recipe) in catalog().iter().enumerate() {
        assert_eq!(find(recipe.id()).map(|found| found.id()), Some(recipe.id()));
        assert_eq!(recipe.number(), index + 1);
    }
    assert_eq!(
        catalog().first().map(|recipe| recipe.id()),
        catalog().first().map(|recipe| recipe.id())
    );
    assert!(find("not-a-recipe").is_none());
}

#[test]
fn categories_and_multiword_search_support_catalog_discovery() {
    assert!(
        catalog()
            .iter()
            .any(|recipe| recipe.category() == Category::Actions)
    );
    assert!(
        catalog()
            .iter()
            .any(|recipe| recipe.category() == Category::Layout)
    );
    assert!(
        catalog()
            .iter()
            .any(|recipe| recipe.category() == Category::Feedback)
    );

    let button_matches = search("BUTTON contrast regular");
    assert!(!button_matches.is_empty());
    assert!(
        button_matches
            .iter()
            .any(|recipe| recipe.family() == Family::Button)
    );
    assert!(
        button_matches
            .iter()
            .all(|recipe| { matches!(recipe.family(), Family::Button | Family::IconButton) })
    );

    let shell_matches = search("desktop split compact");
    assert!(!shell_matches.is_empty());
    assert!(
        shell_matches
            .iter()
            .all(|recipe| recipe.family() == Family::DesktopShell)
    );
    assert!(search("no-such-element-xyzzy").is_empty());
}
