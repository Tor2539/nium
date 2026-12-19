#![forbid(unsafe_code)]

use nium::{Env, Key, KeyEvent, Runtime};
use nium_elements::{Family, ShellContent, ShellDensity, ShellNavigation};
use nium_elements_studio::{Page, State, view};

fn runtime(size: (f32, f32)) -> Runtime<State> {
    Runtime::new(State::default(), view, size, Env::new(true, 2.0))
}

fn has_text(runtime: &Runtime<State>, needle: &str) -> bool {
    runtime.elements().into_iter().any(|element| {
        !element.exiting
            && element
                .text
                .as_deref()
                .is_some_and(|text| text.contains(needle))
    })
}

#[test]
fn showcase_mounts_thai_content_real_controls_and_no_layout_warnings() {
    for size in [(1200.0, 800.0), (800.0, 700.0)] {
        let mut runtime = runtime(size);
        runtime.frame(0.0);
        for expected in ["Nium Elements", "1,000 recipes", "ประกอบ Desktop"] {
            assert!(
                has_text(&runtime, expected),
                "missing {expected} at {size:?}"
            );
        }
        assert!(runtime.find_by_role("button", "Run native action").is_ok());
        assert!(runtime.find_by_role("textbox", "Workspace name").is_ok());
        assert!(runtime.find("studio/theme").is_some());
        assert!(
            runtime.overflow_warnings().is_empty(),
            "{:?}",
            runtime.overflow_warnings()
        );
        assert!(
            runtime.duplicate_keys().is_empty(),
            "{:?}",
            runtime.duplicate_keys()
        );
    }
}

#[test]
fn theme_native_editing_slider_switch_and_dialog_mutate_real_state() {
    let mut runtime = runtime((1200.0, 800.0));
    runtime.frame(0.0);
    assert!(runtime.state.dark);
    runtime.click("studio/theme");
    assert!(!runtime.state.dark);

    runtime.focus_by_role("textbox", "Workspace name");
    for character in "Nium".chars() {
        runtime.key(KeyEvent::from(Key::Text(character.to_string())));
        runtime.frame(1.0 / 60.0);
    }
    assert_eq!(runtime.state.workspace.text, "Nium");

    runtime.click("studio/active");
    assert!(!runtime.state.active);
    runtime.focus_by_role("slider", "Accent intensity");
    let before = runtime.state.intensity;
    runtime.key(KeyEvent::from(Key::Right));
    runtime.frame(1.0 / 60.0);
    assert!(runtime.state.intensity > before);

    runtime.click("studio/dialog");
    assert!(runtime.state.dialog_open);
    assert!(
        runtime
            .find_by_role("dialog", "About Nium Elements")
            .is_ok()
    );
    runtime.key(KeyEvent::from(Key::Escape));
    runtime.frame(1.0 / 60.0);
    assert!(!runtime.state.dialog_open);
}

#[test]
fn catalog_filters_by_native_search_and_opens_the_selected_recipe() {
    let mut runtime = runtime((1200.0, 800.0));
    runtime.frame(0.0);
    runtime.click("studio/browse");
    assert_eq!(runtime.state.page, Page::Catalog);
    assert_eq!(runtime.state.visible_recipes().len(), 1_000);

    runtime.focus_by_role("textbox", "Search 1,000 recipes");
    for character in "desktop split compact".chars() {
        runtime.key(KeyEvent::from(Key::Text(character.to_string())));
        runtime.frame(1.0 / 60.0);
    }
    assert_eq!(runtime.state.query.text, "desktop split compact");
    let matches = runtime.state.visible_recipes();
    assert_eq!(matches.len(), 6);
    assert!(matches.iter().all(|recipe| {
        recipe.family() == Family::DesktopShell
            && matches!(
                recipe.spec(),
                nium_elements::RecipeSpec::DesktopShell {
                    content: ShellContent::Split,
                    density: ShellDensity::Compact,
                    ..
                } | nium_elements::RecipeSpec::DesktopShell {
                    content: ShellContent::Split,
                    navigation: ShellNavigation::CompactSidebar,
                    ..
                }
            )
    }));
    let selected_id = matches[0].id().to_owned();
    runtime.click("studio/result-0");
    let Page::Recipe { index } = runtime.state.page else {
        panic!("selected recipe did not open");
    };
    assert_eq!(nium_elements::catalog()[index].id(), selected_id);
    assert!(runtime.find("studio/recipe-preview").is_some());
    assert!(
        runtime.overflow_warnings().is_empty(),
        "{:?}",
        runtime.overflow_warnings()
    );
}

#[test]
fn catalog_paginates_without_mounting_all_one_thousand_rows() {
    let mut runtime = runtime((1200.0, 800.0));
    runtime.frame(0.0);
    runtime.click("studio/browse");
    let mounted = runtime
        .elements()
        .into_iter()
        .filter(|element| {
            element
                .key
                .as_deref()
                .is_some_and(|key| key.starts_with("studio/result-"))
        })
        .count();
    assert!(mounted <= 12, "mounted {mounted} rows");
    runtime.click("studio/next-page");
    assert_eq!(runtime.state.offset, 12);
    assert!(runtime.find("studio/result-0").is_some());
    runtime.click("studio/previous-page");
    assert_eq!(runtime.state.offset, 0);
}

#[test]
fn a_new_search_resets_pagination_to_the_first_result_page() {
    let mut runtime = runtime((1200.0, 800.0));
    runtime.frame(0.0);
    runtime.click("studio/browse");
    runtime.click("studio/next-page");
    assert_eq!(runtime.state.offset, 12);
    runtime.focus_by_role("textbox", "Search 1,000 recipes");
    runtime.key(KeyEvent::from(Key::Text("b".to_owned())));
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.query.text, "b");
    assert_eq!(runtime.state.offset, 0);
}
