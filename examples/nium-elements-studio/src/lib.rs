#![forbid(unsafe_code)]
//! Native browser and interactive showcase for Nium Elements.

mod capture;
mod catalog_page;
mod chrome;
mod recipe_page;
mod showcase;

pub use capture::{capture_relative_path, capture_selection};

use nium::{AppSpec, Cx, El, TextEdit};
use nium_elements::{Family, PreviewValues, Recipe, search};
use nium_kit_core::{NiumTheme, kit, root};
use nium_kit_overlays::Dialog;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Showcase,
    Catalog,
    Recipe { index: usize },
}

pub struct State {
    pub page: Page,
    pub family: Option<Family>,
    pub query: TextEdit,
    pub offset: usize,
    pub dark: bool,
    pub active: bool,
    pub intensity: f32,
    pub preview_values: PreviewValues,
    pub runs: usize,
    pub workspace: TextEdit,
    pub dialog_open: bool,
    pub events: Vec<String>,
}

impl State {
    pub fn visible_recipes(&self) -> Vec<&'static Recipe> {
        search(&self.query.text)
            .into_iter()
            .filter(|recipe| self.family.is_none_or(|family| recipe.family() == family))
            .collect()
    }

    pub fn record(&mut self, event: impl Into<String>) {
        self.events.insert(0, event.into());
        self.events.truncate(6);
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            page: Page::Showcase,
            family: None,
            query: TextEdit::default(),
            offset: 0,
            dark: true,
            active: true,
            intensity: 0.64,
            preview_values: PreviewValues::default(),
            runs: 0,
            workspace: TextEdit::default(),
            dialog_open: false,
            events: Vec::new(),
        }
    }
}

pub fn app() -> AppSpec<State> {
    AppSpec::new(
        "Nium Elements Studio",
        (1200.0, 800.0),
        State::default,
        view,
    )
}

pub fn view(state: &State, _: &mut Cx<State>) -> El {
    let kit = kit(if state.dark {
        NiumTheme::dark()
    } else {
        NiumTheme::light()
    });
    let content = match state.page {
        Page::Showcase => showcase::view(state, &kit),
        Page::Catalog => catalog_page::view(state, &kit),
        Page::Recipe { index } => recipe_page::view(state, &kit, index),
    };
    let body = nium::row()
        .key("studio/root")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(kit.c.page)
        .child(chrome::sidebar(state, &kit))
        .child(
            nium::col()
                .key("studio/main")
                .grow(1.0)
                .min_w(0.0)
                .min_h(0.0)
                .child(chrome::toolbar(state, &kit))
                .child(
                    nium::col()
                        .key("studio/page")
                        .grow(1.0)
                        .min_w(0.0)
                        .min_h(0.0)
                        .child(content)
                        .scroll(nium::ScrollSpec::default()),
                )
                .child(chrome::status_bar(state, &kit)),
        );
    let mut layer = Vec::new();
    Dialog::new("studio-about", "About Nium Elements")
        .open(state.dialog_open)
        .description(
            "One thousand concrete native recipes, reusable Nium compositions and caller-owned interaction state. Sample content is local and does not claim an external connection.",
        )
        .on_close(|state: &mut State| state.dialog_open = false)
        .build(&kit, &mut layer);
    root(body, layer)
}
