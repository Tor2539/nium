use nium::{El, col};
use nium_kit_core::NiumKit;

use crate::{Corner, Density, PanelSurface};

/// A tokenised content frame with caller-owned children.
pub struct Panel {
    surface: PanelSurface,
    density: Density,
    corner: Corner,
    children: Vec<El>,
}

impl Panel {
    pub fn new() -> Self {
        Self {
            surface: PanelSurface::Base,
            density: Density::Regular,
            corner: Corner::Medium,
            children: Vec::new(),
        }
    }

    pub fn surface(mut self, surface: PanelSurface) -> Self {
        self.surface = surface;
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn corner(mut self, corner: Corner) -> Self {
        self.corner = corner;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, k: &NiumKit) -> El {
        let (fill, border) = match self.surface {
            PanelSurface::Base => (k.c.bg_base, k.c.border_base),
            PanelSurface::Raised => (k.c.layer_01, k.c.border_muted),
            PanelSurface::Recessed => (k.c.bg_deep, k.c.border_base),
            PanelSurface::Accent => (k.c.info.bg, k.c.info.border),
        };
        let radius = match self.corner {
            Corner::Small => k.radius.sm,
            Corner::Medium => k.radius.lg,
            Corner::Large => k.radius.xl,
        };
        let panel = col()
            .role("group")
            .w_full()
            .max_w_full()
            .min_w(0.0)
            .items_stretch()
            .padding(self.density.padding())
            .gap(self.density.gap())
            .fill(fill)
            .border(1.0, border)
            .radius(radius)
            .children(self.children);
        if self.surface == PanelSurface::Raised {
            k.elevate(panel, &k.elevation.raised)
        } else {
            panel
        }
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}
