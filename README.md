# Nium

Nium is an independent, Rust-native declarative UI language and GPU framework for
beautiful, fast and stable desktop applications.

The repository preserves the complete source and history of its original MIT-licensed Rune
runtime base at `3640fa19f1bd571c90d026432878199720c6f1af`. Nium's language, semantic
compiler and generated applications use the public `nium` Rust API across retained native
runtime, GPU, text, input and accessibility layers. See `docs/nium/README.md` and the root
license/provenance files.

> **Current status:** the language vertical slice works locally on macOS. This is not yet a
> complete language, a complete Nium component suite, a cross-platform release or a green full
> upstream runtime gate. See `docs/nium/ROADMAP.md` and `docs/nium/BASELINE_2026-12-19.md`.

## A component written in Nium

`examples/nium-counter/counter.nium` contains:

```nium
component Counter {
    state count: Int = 0

    view {
        Column(gap: 16, padding: 32) {
            Text("Nium Counter — ตัวนับ")
            Text(count)
            Button(
                key: "counter/increment",
                label: "เพิ่ม",
                on_press: count += 1,
            )
        }
    }
}
```

The component build parses the source, validates element/state/action types and emits a safe
inline Rust module. It does not use a WebView, JavaScript or arbitrary Rust snippets.

## Verified development slices

```sh
cargo test -p nium-lang -p nium-compiler -p nium-counter
cargo run -p nium-counter

# Deterministic GPU frame and element/accessibility tree in debug builds.
cargo run -p nium-counter -- \
  --snap captures/nium-language/counter.png \
  --tree captures/nium-language/counter-tree.json \
  --size 960x560 --scale 2 --settle

# Explicit standalone compiler check / Rust emission.
cargo run -p nium-compiler --bin niumc -- path/to/input.nium
cargo run -p nium-compiler --bin niumc -- path/to/input.nium --emit path/to/generated.rs
```

The example's current interaction tests prove real rendering of static and count-dependent
text, pointer-driven state changes and keyboard activation with Enter. Generated components
use stable keys and accessible button roles. The Counter image is actual renderer output;
its appearance is an early default theme, not a finished visual-design system.

## Independent theme and UI packages

The Nium UI families are independent Rust packages, not a bundled application bridge:
`nium-theme`, `nium-kit-core`, `nium-kit-controls`, `nium-kit-forms`, `nium-kit-feedback`,
`nium-kit-data`, `nium-kit-shell` and `nium-kit-overlays`. They use a shared standalone theme
while allowing applications to depend on only the families they need.

Run the real component gallery with:

```sh
cargo run -p nium-kit-gallery
```

The gallery includes native buttons/switches, text editing, cards/callouts/badges/progress,
Markdown, DiffView, SplitView/Sidebar and a real dialog. It runs entirely from local examples,
with no host application, external model or backend integration.

### Nium Elements — 1,000 native recipes

`nium-elements` adds exactly 1,000 concrete recipes across 15 families. Recipes are orthogonal
configurations of reusable builders, not rename-only packages or 1,000 copied Rust types. The
native controls cover variants, sizes and interaction states; Nium-owned compositions add panels,
metric cards, empty states, page headers, form grids, action bars and desktop shells.

Run the interactive studio with:

```sh
cargo run -p nium-elements-studio
cargo test -p nium-elements -p nium-elements-studio
```

The studio provides a desktop showcase, native search, family filters, bounded pagination,
light/dark appearances and event-producing recipe previews. See `docs/nium/ELEMENTS.md` for the
coverage matrix and `docs/nium/ELEMENTS_EVIDENCE.md` for tests and real renderer captures. These
focused results are not a production-stability, cross-platform or steady-state performance claim.

## Current language boundary

Implemented in the first slice:

- One component with typed primitive state (`Bool`, `Int`, `Float`, `String`).
- `Column`, `Row`, `Text` and `Button` nesting.
- `gap`/`padding`, required Button keys/labels/actions and `+=` numeric state actions.
- Unicode string contents, explicit diagnostics, deterministic safe Rust modules and CLI IO.
- Semantic errors for invalid state values, unknown bindings/elements/attributes and
  incompatible event actions.

Later work includes imports, collections, additional element/style contracts, a formatter,
`nium` (not only `niumc`) project commands, the Nium Theme Kit, expanded Foundation and
Agent UI kits, Nium Studio and native cross-platform evidence.

## Source provenance and licensing

The full imported source, Git history, upstream MIT notice and third-party attribution are
preserved. New Nium-specific changes are recorded under `changelog/unreleased/` and in the
separate `docs/nium/` campaign files. No automatic framework/application update mechanism is
enabled by the public Nium facade or example.
