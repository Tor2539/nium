use nium::{El, ScrollSpec, TextStyle, col, row, text};
use nium_elements::{ControlSize, Family};
use nium_kit_controls::{Button, ButtonVariant};
use nium_kit_core::NiumKit;
use nium_kit_feedback::Badge;
use nium_kit_shell::{SidebarRow, Toolbar};

use crate::{Page, State};

fn nav_row(
    kit: &NiumKit,
    key: String,
    label: String,
    selected: bool,
    family: Option<Family>,
    showcase: bool,
) -> El {
    SidebarRow::new(label)
        .selected(selected)
        .on_select(move |state: &mut State, _| {
            state.family = family;
            state.offset = 0;
            state.page = if showcase {
                Page::Showcase
            } else {
                Page::Catalog
            };
        })
        .build(kit)
        .key(key)
}

pub fn sidebar(state: &State, kit: &NiumKit) -> El {
    let mut navigation = col()
        .key("studio/navigation")
        .w_full()
        .gap(3.0)
        .child(nav_row(
            kit,
            "studio/showcase".to_owned(),
            "Showcase".to_owned(),
            state.page == Page::Showcase,
            None,
            true,
        ))
        .child(nav_row(
            kit,
            "studio/all-elements".to_owned(),
            "All elements".to_owned(),
            state.page == Page::Catalog && state.family.is_none(),
            None,
            false,
        ))
        .child(
            text("FAMILIES")
                .font(kit.caption())
                .color(kit.c.text_faint)
                .pt(14.0)
                .pb(4.0),
        );
    for family in Family::ALL {
        navigation = navigation.child(nav_row(
            kit,
            format!("studio/family-{}", family.slug()),
            family.as_str().to_owned(),
            state.family == Some(*family),
            Some(*family),
            false,
        ));
    }
    col()
        .key("studio/sidebar")
        .w(216.0)
        .h_full()
        .min_h(0.0)
        .padding(14.0)
        .gap(12.0)
        .fill(kit.c.bg_deep)
        .child(
            row()
                .key("studio/brand")
                .gap(10.0)
                .center_y()
                .child(
                    col()
                        .size(36.0, 36.0)
                        .center()
                        .radius(11.0)
                        .fill(kit.c.bg_accent)
                        .child(
                            text("N")
                                .font(TextStyle {
                                    size: 19.0,
                                    ..kit.ty.ui_medium
                                })
                                .color(kit.c.submit_fg),
                        ),
                )
                .child(
                    col()
                        .gap(1.0)
                        .child(text("Nium").font(kit.ty.ui_medium).color(kit.c.text_base))
                        .child(text("ELEMENTS").font(kit.caption()).color(kit.c.text_muted)),
                ),
        )
        .child(
            navigation
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default()),
        )
        .child(
            row()
                .gap(6.0)
                .child(Badge::new("1,000").build(kit))
                .child(text("recipes").font(kit.caption()).color(kit.c.text_muted)),
        )
}

pub fn toolbar(state: &State, kit: &NiumKit) -> El {
    let appearance = if state.dark {
        "Light appearance"
    } else {
        "Dark appearance"
    };
    Toolbar::new()
        .title("Nium Elements")
        .leading(
            Badge::new("1,000 recipes")
                .variant(nium_kit_feedback::BadgeVariant::Accent)
                .build(kit),
        )
        .trailing(
            Button::new(appearance)
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .on_press(|state: &mut State| {
                    state.dark = !state.dark;
                    state.record(if state.dark {
                        "Dark appearance"
                    } else {
                        "Light appearance"
                    });
                })
                .build(kit)
                .key("studio/theme"),
        )
        .window_drag(false)
        .build(kit)
}

pub fn status_bar(state: &State, kit: &NiumKit) -> El {
    let page = match state.page {
        Page::Showcase => "Showcase".to_owned(),
        Page::Catalog => format!("{} matches", state.visible_recipes().len()),
        Page::Recipe { index } => nium_elements::catalog()[index].id().to_owned(),
    };
    row()
        .key("studio/status")
        .role("status")
        .w_full()
        .min_w(0.0)
        .h(30.0)
        .px(14.0)
        .gap(10.0)
        .center_y()
        .fill(kit.c.bg_base)
        .border(1.0, kit.c.border_base)
        .child(
            text(page)
                .font(kit.caption())
                .color(kit.c.text_muted)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .child(
            text(format!("{} interactions", state.runs))
                .font(kit.caption())
                .color(kit.c.text_muted),
        )
}
