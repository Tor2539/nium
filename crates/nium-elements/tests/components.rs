#![forbid(unsafe_code)]

use nium::{Cx, El, Env, Runtime, el, text};
use nium_elements::{
    ActionBar, Corner, Density, DesktopShell, EmptyLayout, EmptyState, FormColumns, FormGrid,
    HeaderLeading, MetricCard, MetricLayout, PageHeader, Panel, PanelSurface, ShellContent,
    ShellDensity, ShellNavigation, Tone, ToolbarLayout, Trend,
};
use nium_kit_core::{NiumTheme, kit};

struct State;

fn view(_: &State, _: &mut Cx<State>) -> El {
    let kit = kit(NiumTheme::dark());
    let panel = Panel::new()
        .surface(PanelSurface::Raised)
        .density(Density::Comfortable)
        .corner(Corner::Large)
        .child(text("Reusable panel body"))
        .build(&kit)
        .key("test/panel");
    let metric = MetricCard::new("Active projects", "128")
        .detail("Across four workspaces")
        .tone(Tone::Accent)
        .trend(Trend::Up)
        .layout(MetricLayout::WithGauge)
        .build(&kit)
        .key("test/metric");
    let empty = EmptyState::new("No saved views", "Create a view to keep this exact layout")
        .layout(EmptyLayout::Centered)
        .action(el().key("test/empty-action"))
        .build(&kit)
        .key("test/empty");
    let header = PageHeader::new("Component library")
        .description("Native pieces for desktop applications")
        .leading(HeaderLeading::Breadcrumb)
        .action(el().key("test/header-action"))
        .build(&kit)
        .key("test/header");
    let form = FormGrid::new()
        .columns(FormColumns::Two)
        .inline_labels(true)
        .field("Workspace", text("Nium"))
        .field("Appearance", text("Graphite"))
        .build(&kit)
        .key("test/form");
    let toolbar = ActionBar::new()
        .layout(ToolbarLayout::Split)
        .density(Density::Compact)
        .action(el().key("test/action-a"))
        .action(el().key("test/action-b"))
        .build(&kit)
        .key("test/toolbar");
    let shell = DesktopShell::new()
        .navigation(ShellNavigation::WideSidebar)
        .content_layout(ShellContent::Split)
        .density(ShellDensity::Comfortable)
        .navigation_items([text("Overview"), text("Elements")])
        .content([panel, metric, empty, header, form, toolbar])
        .build(&kit)
        .key("test/shell");
    shell.w_full().h_full()
}

#[test]
fn nium_compositions_mount_real_content_in_one_desktop_tree() {
    let mut runtime = Runtime::new(State, view, (1100.0, 760.0), Env::new(true, 2.0));
    runtime.frame(0.0);
    runtime.enable_key_warnings();
    for key in [
        "test/panel",
        "test/metric",
        "test/empty",
        "test/header",
        "test/form",
        "test/toolbar",
        "test/shell",
        "test/empty-action",
        "test/header-action",
        "test/action-a",
        "test/action-b",
    ] {
        assert!(
            runtime.find(key).is_some(),
            "missing mounted composition: {key}"
        );
    }
    assert!(runtime.elements().into_iter().any(|element| {
        element
            .text
            .as_deref()
            .is_some_and(|text| text.contains("Create a view"))
    }));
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
