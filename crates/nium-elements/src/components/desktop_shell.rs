use nium::{El, GridTrack, ScrollSpec, col, row};
use nium_kit_core::NiumKit;

use crate::{ShellContent, ShellDensity, ShellNavigation};

/// A desktop window composition with navigation and content supplied by the application.
pub struct DesktopShell {
    navigation: ShellNavigation,
    content_layout: ShellContent,
    density: ShellDensity,
    navigation_items: Vec<El>,
    content: Vec<El>,
}

impl DesktopShell {
    pub fn new() -> Self {
        Self {
            navigation: ShellNavigation::WideSidebar,
            content_layout: ShellContent::Single,
            density: ShellDensity::Comfortable,
            navigation_items: Vec::new(),
            content: Vec::new(),
        }
    }

    pub fn navigation(mut self, navigation: ShellNavigation) -> Self {
        self.navigation = navigation;
        self
    }

    pub fn content_layout(mut self, layout: ShellContent) -> Self {
        self.content_layout = layout;
        self
    }

    pub fn density(mut self, density: ShellDensity) -> Self {
        self.density = density;
        self
    }

    pub fn navigation_items(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.navigation_items.extend(items);
        self
    }

    pub fn content(mut self, content: impl IntoIterator<Item = El>) -> Self {
        self.content.extend(content);
        self
    }

    fn build_navigation(&mut self, k: &NiumKit, vertical: bool) -> El {
        let gap = if self.density == ShellDensity::Compact {
            4.0
        } else {
            8.0
        };
        let items = std::mem::take(&mut self.navigation_items)
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                if vertical {
                    col()
                        .key(format!("navigation-{index}"))
                        .min_w(0.0)
                        .child(item)
                } else {
                    row()
                        .key(format!("navigation-{index}"))
                        .min_w(0.0)
                        .child(item)
                }
            });
        let width = match self.navigation {
            ShellNavigation::Rail => 56.0,
            ShellNavigation::CompactSidebar => 156.0,
            ShellNavigation::WideSidebar => 232.0,
            ShellNavigation::TopTabs | ShellNavigation::None => 0.0,
        };
        let navigation = if vertical {
            col().w(width).h_full().min_h(0.0)
        } else {
            row().w_full().min_w(0.0)
        };
        navigation
            .key("navigation")
            .role("navigation")
            .label("Primary navigation")
            .padding(if self.density == ShellDensity::Compact {
                8.0
            } else {
                14.0
            })
            .gap(gap)
            .fill(k.c.bg_deep)
            .children(items)
    }

    fn build_content(&mut self, k: &NiumKit) -> El {
        let tracks = match self.content_layout {
            ShellContent::Single => vec![GridTrack::new(0.0, 1.0)],
            ShellContent::Split => vec![GridTrack::new(0.0, 2.0), GridTrack::new(0.0, 1.0)],
            ShellContent::Cards => vec![GridTrack::new(0.0, 1.0); 3],
        };
        let content = std::mem::take(&mut self.content)
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                col()
                    .key(format!("content-{index}"))
                    .min_w(0.0)
                    .max_w_full()
                    .child(item)
            });
        col()
            .key("content")
            .role("main")
            .label("Desktop content")
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .padding(if self.density == ShellDensity::Compact {
                10.0
            } else {
                18.0
            })
            .gap(if self.density == ShellDensity::Compact {
                8.0
            } else {
                14.0
            })
            .grid_columns(&tracks)
            .children(content)
            .fill(k.c.page)
            .scroll(ScrollSpec::default())
    }

    pub fn build(mut self, k: &NiumKit) -> El {
        let vertical = matches!(
            self.navigation,
            ShellNavigation::Rail | ShellNavigation::CompactSidebar | ShellNavigation::WideSidebar
        );
        let content = self.build_content(k);
        let root = if vertical {
            row()
                .key("desktop-horizontal")
                .w_full()
                .h_full()
                .min_w(0.0)
                .min_h(360.0)
                .child(self.build_navigation(k, true))
                .child(content)
        } else {
            let navigation =
                (self.navigation != ShellNavigation::None).then(|| self.build_navigation(k, false));
            col()
                .key("desktop-vertical")
                .w_full()
                .h_full()
                .min_w(0.0)
                .min_h(360.0)
                .children(navigation)
                .child(content)
        };
        root.role("group").label("Desktop shell").fill(k.c.page)
    }
}

impl Default for DesktopShell {
    fn default() -> Self {
        Self::new()
    }
}
