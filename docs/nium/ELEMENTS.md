# Nium Elements architecture

Nium Elements is a native component catalogue, not a collection of screenshot cards or copied
source files. Applications compose typed Rust builders; the catalogue assigns stable IDs to every
supported preset so the same configurations are discoverable and testable.

## Coverage model

The initial matrix is exactly **1,000 recipes across 15 families**:

| Family | Matrix | Recipes |
| --- | --- | ---: |
| Button | 10 variants × 5 sizes × 5 states | 250 |
| IconButton | 7 variants × 5 sizes × 5 states | 175 |
| Link | 4 variants × 3 underline modes × 5 sizes × rest/disabled | 120 |
| Slider | 5 sizes × 5 states × knob/knobless | 50 |
| ListRow | 5 sizes × 5 states × selected/unselected | 50 |
| Badge | 6 variants × compact/standard × normal/high-contrast × plain/icon | 48 |
| Callout | 5 variants × card/banner × plain/action | 20 |
| DescriptionList | 5 sizes × horizontal/stacked × plain/dividers | 20 |
| Panel | 4 surfaces × 5 densities × 3 corner scales | 60 |
| MetricCard | 4 tones × 3 trends × 4 layouts | 48 |
| EmptyState | 4 tones × 3 layouts × plain/action | 24 |
| PageHeader | 5 densities × 4 leading treatments × plain/action | 40 |
| FormGrid | 5 densities × 1–4 columns × stacked/inline labels | 40 |
| Toolbar | 5 densities × 5 action arrangements | 25 |
| DesktopShell | 5 navigation forms × 3 content layouts × 2 densities | 30 |
| **Total** | | **1,000** |

A recipe means one concrete, renderable configuration. It does **not** mean one thousand separate
Rust types. Orthogonal visual and behavioral dimensions stay in reusable builders. Every catalogue
entry must mount into a real native `Runtime`; metadata-only entries do not count.

## Layers

1. Existing Nium theme and kit packages provide semantic tokens and native controls.
2. `nium-elements` owns the recipe matrix, search and event-producing previews.
3. `Panel`, `MetricCard`, `EmptyState`, `PageHeader`, `FormGrid`, `ActionBar` and `DesktopShell`
   accept caller-owned content for use outside the catalogue.
4. The component studio browses recipes and demonstrates actual pointer/keyboard state changes.

Preview data is explicitly sample content. No recipe reports an external connection, application
backend, persistent account or production readiness. Rune attribution and third-party notices stay
unchanged.

## Application use

Use catalogue entries when a known preset is useful, or the public composition builders with your
own native elements. `preview_with_value` controls a primary slider, while `preview_with_values`
also supplies independently indexed form-field values and emits `FieldChanged { index, value }`:

```rust
use nium_elements::{Panel, PanelSurface, catalog};
use nium_kit_controls::Button;
use nium_kit_core::NiumKit;

fn example_panel(kit: &NiumKit) -> nium::El {
    Panel::new()
        .surface(PanelSurface::Raised)
        .child(
            Button::new("Create view")
                .on_press(|state: &mut usize| *state += 1)
                .build(kit),
        )
        .build(kit)
}

fn first_recipe(kit: &NiumKit) -> nium::El {
    catalog()[0].preview(kit, |state: &mut usize, _event| *state += 1)
}
```

Every preview callback includes the stable recipe ID and a typed `EventAction`. The sample labels
and content belong to previews only; application composition does not require those sample values.

## Shared visual direction

Nium's light and dark palettes use neutral surfaces, restrained violet accents, and explicit text /
focus contrast. The kit resolver centrally applies a 14-point control style, 12-point secondary
labels, 32-point regular buttons and text fields, and the `6 / 8 / 12 / 16` radius ladder. These
values live in `nium-theme` and `nium-kit-core`; individual recipes do not carry screenshot-only
color or size overrides. The studio keeps a dense, task-oriented desktop composition while giving
its page heading, actions, statistics and working panels distinct visual weight.

The [modern visual comparison](../../captures/nium-modern/INDEX.md) shows before/after native GPU
renders. These are design-system changes, not a React or web-runtime dependency.

## Visual catalogue

The [100-component capture index](../../captures/nium-elements-100/INDEX.md) links to 100 separate
native GPU PNGs across every family, plus ten contact sheets for quick review. Regeneration commands,
verification details and evidence boundaries are recorded in [ELEMENTS_EVIDENCE.md](ELEMENTS_EVIDENCE.md).

## Verification boundary

The focused gate checks matrix counts, unique IDs, discovery, composition trees, interactions,
layout diagnostics and native captures. It does not establish Windows/Linux support, OS screen
reader behavior, steady-state frame rate or production stability. The inherited upstream failures
remain a separate baseline and are not hidden by this package.
