#![forbid(unsafe_code)]
//! Nium-native component-gallery implementation.

use nium::{AppSpec, Cx, El, TextEdit};
use nium_kit_controls::{Button, ButtonVariant, Switch};
use nium_kit_core::{NiumTheme, kit, root};
use nium_kit_data::{DiffState, DiffView, FileDiff, Markdown};
use nium_kit_feedback::{Badge, Callout, Card, Progress};
use nium_kit_forms::TextInput;
use nium_kit_overlays::Dialog;
use nium_kit_shell::{PaneState, Sidebar, SidebarRow, SplitView, Toolbar};

pub struct State {
    pub runs: i64,
    pub active: bool,
    pub dialog_open: bool,
    pub draft: TextEdit,
    pub sidebar: PaneState,
    pub diff: DiffState,
}

impl Default for State {
    fn default() -> Self {
        let old = "component Counter {\n    state count: Int = 0\n}";
        let new = "component Counter {\n    state count: Int = 1\n}";
        Self {
            runs: 0,
            active: true,
            dialog_open: false,
            draft: TextEdit::default(),
            sidebar: PaneState::new(206.0),
            diff: DiffState::new(vec![FileDiff::from_texts("component.nium", old, new)]),
        }
    }
}

pub fn app() -> AppSpec<State> {
    AppSpec::new("Nium UI Lab", (1100.0, 760.0), State::default, view)
}

pub fn view(state: &State, _: &mut Cx<State>) -> El {
    let kit = kit(NiumTheme::dark());
    let run = Button::new("Run native action")
        .variant(ButtonVariant::Contrast)
        .press_on_return(true)
        .on_press(|state: &mut State| state.runs += 1)
        .build(&kit)
        .key("gallery/run");
    let switch = Switch::new(state.active)
        .standard()
        .label("Preview mode")
        .on_toggle(|state: &mut State| state.active = !state.active)
        .build(&kit)
        .key("gallery/active");
    let input = TextInput::new(&state.draft)
        .label("Workspace name")
        .placeholder("Workspace name")
        .width(None)
        .on_edit(|state: &mut State| &mut state.draft)
        .build(&kit)
        .key("gallery/workspace");
    let about = Button::new("Open dialog")
        .on_press(|state: &mut State| state.dialog_open = true)
        .build(&kit)
        .key("gallery/about");

    let controls = Card::new()
        .title("Interactive controls", None)
        .description("Real native widgets over the same theme and retained application state.")
        .child(
            nium::col()
                .gap(12.0)
                .child(
                    nium::col()
                        .gap(12.0)
                        .self_start()
                        .max_w_full()
                        .child(run)
                        .child(about),
                )
                .child(switch)
                .child(input),
        )
        .build(&kit)
        .key("gallery/controls");
    let updates = nium::col()
        .gap(12.0)
        .child(Badge::new("8 families").build(&kit))
        .child(
            Callout::success()
                .title("Nium UI Kit")
                .description("Native controls, forms, feedback, data, shell and overlays.")
                .build(&kit),
        )
        .child(
            Progress::new(Some(0.65))
                .label("Demo progress")
                .show_value()
                .build(&kit),
        );
    let contents = nium::col()
        .gap(16.0)
        .child(nium::text("Nium UI Lab").color(kit.c.text_base))
        .child(nium::text("Eight independent component families, one deterministic native theme.").color(kit.c.text_muted))
        .child(
            nium::row()
                .w_full()
                .gap(20.0)
                .child(controls.grow(1.0).min_w(0.0))
                .child(updates.grow(1.0).min_w(0.0)),
        )
        .child(
            Markdown::new(
                "Native Markdown สำหรับข้อความและรหัส\n\n**Rust + GPU** — each component is an actual native element, not a rendered test card.",
            )
            .build(&kit),
        )
        .child(
            DiffView::new(|state: &State| &state.diff, |state: &mut State| &mut state.diff)
                .build(state, &kit)
                .h(190.0),
        );

    let sidebar = Sidebar::new()
        .label("Kit families")
        .body(
            nium::col()
                .gap(6.0)
                .child(SidebarRow::new("Controls").build(&kit))
                .child(SidebarRow::new("Forms").build(&kit))
                .child(SidebarRow::new("Feedback").build(&kit))
                .child(SidebarRow::new("Data").build(&kit))
                .child(SidebarRow::new("Shell").build(&kit))
                .child(SidebarRow::new("Overlays").build(&kit)),
        )
        .build(&kit);
    let body = SplitView::new(
        contents
            .padding(22.0)
            .fill(kit.c.page)
            .grow(1.0)
            .min_h(0.0)
            .scroll(nium::ScrollSpec::default()),
    )
    .toolbar(Toolbar::new().title("Nium UI Lab"))
    .sidebar(
        &state.sidebar,
        |state: &mut State| &mut state.sidebar,
        sidebar,
    )
    .build(&kit);

    let mut layer = Vec::new();
    Dialog::new("gallery-about", "About Nium")
        .open(state.dialog_open)
        .description("Nium is a self-contained Rust UI language and native component framework.")
        .on_close(|state: &mut State| state.dialog_open = false)
        .build(&kit, &mut layer);
    root(body, layer)
}
