# Nium Elements verification evidence

This record is intentionally narrower than a production release claim. It describes the focused
Nium Elements tests and real native renderer captures on the current macOS development host.

## Behavioral and native-tree checks

`cargo test -p nium-elements -p nium-elements-studio` runs 17 integration tests:

- The generated catalogue has exactly 1,000 unique, stable IDs across the documented 15-family
  matrix; direct lookup and multi-word, case-insensitive search are covered.
- **Every one of the 1,000 recipes mounts in a real native `Runtime`**. The all-entry test checks
  non-empty trees, duplicate sibling keys and horizontal/text overflow warnings.
- Composition checks mount Panel, MetricCard, EmptyState, PageHeader, FormGrid, ActionBar and
  DesktopShell content in one desktop tree.
- Native Button previews mutate event state from both pointer input and Enter. A controlled Slider
  preview changes with the Right arrow and keeps the updated knob position after re-rendering.
  Every FormGrid field is also changed independently in sequence, checking both retained values
  and rendered knobs. TopTabs geometry is asserted horizontal rather than a vertical sidebar.
- Studio checks cover normal/narrow layout, Thai content, dark/light switching, native text edits,
  Switch and Slider mutations, Dialog lifecycle, search-to-recipe navigation and pagination. The
  catalogue mounts at most 12 result rows per page rather than all 1,000 rows, and a new query
  resets pagination through the native `on_change` event.

The development loop found and fixed two genuine layout issues: intrinsic-width children escaping
small DesktopShell panels and unwrapped titles in narrow grid tracks. Assertions remained enabled;
no warning class was suppressed.

## Real native GPU captures

The PNGs below are deterministic output from `nium-elements-studio`, not mockups. Element and
accessibility trees were generated beside them during verification. Every listed final tree
reports **0 warnings**. The generated tree dumps stay untracked; PNGs and the small interaction
scripts are the durable visual evidence.

| Scene | Logical viewport | Output | Tree warnings |
| --- | --- | ---: | ---: |
| `studio-dark-1200.png` | 1200×800 | 2400×1600 | 0 |
| `studio-dark-800.png` | 800×700 | 1600×1400 | 0 |
| `studio-light-1200.png` | 1200×800 | 2400×1600 | 0 |
| `studio-catalog-dark.png` | 1200×800 | 2400×1600 | 0 |
| `studio-desktop-recipe-dark.png` | 1200×800 | 2400×1600 | 0 |
| `studio-top-tabs-recipe-dark.png` | 1200×800 | 2400×1600 | 0 |

### Showcase — dark

![Nium Elements desktop showcase in dark appearance](../../captures/nium-elements/studio-dark-1200.png)

### Component catalogue

![Native search and paginated catalogue](../../captures/nium-elements/studio-catalog-dark.png)

### Interactive light appearance

![Nium Elements after a real light-appearance action](../../captures/nium-elements/studio-light-1200.png)

### DesktopShell recipe

![DesktopShell recipe selected through native search](../../captures/nium-elements/studio-desktop-recipe-dark.png)

### TopTabs recipe

![Horizontal TopTabs navigation selected through native search](../../captures/nium-elements/studio-top-tabs-recipe-dark.png)

The capture scripts (`light.json`, `catalog.json`, `desktop-recipe.json`, and
`top-tabs-recipe.json`) drive actual keyed
pointer/focus/text actions. The narrow capture is `studio-dark-800.png`; vertical continuation is
an intentional scroll viewport, not hidden horizontal overflow.

Regenerate the principal image and its local tree with:

```sh
cargo run -p nium-elements-studio -- \
  --snap captures/nium-elements/studio-dark-1200.png \
  --tree captures/nium-elements/studio-dark-1200-tree.json \
  --size 1200x800 --scale 2 --settle
```

Add `--script captures/nium-elements/light.json` (or another included script) before `--snap` for
an interaction-driven scene. The narrow scene uses `--size 800x700` and the
`studio-dark-800[-tree].{png,json}` output names.

## Shared visual-direction verification

The shared theme now uses neutral surfaces and explicit violet accents. Regular buttons, square icon
buttons and text fields use a 32-point default height; the ordinary control style is 14 points and
secondary labels are 12 points. `crates/nium-theme/tests/palette.rs` checks the authored colors,
body/muted-text contrast, primary-button foreground contrast and focus contrast.
`crates/nium-kit-core/tests/theme.rs` covers the shared type/metric values and accent-text contrast.

The first new dark accent failed the existing 4.5:1 foreground test at 4.234:1. It was replaced by a
darker button-fill violet; lighter violets are reserved for dark-theme accent text/focus. No contrast
threshold was relaxed. The [before/after capture index](../../captures/nium-modern/INDEX.md) records
the resulting studio in both appearances. Updated wide, narrow, catalog and DesktopShell captures
were opened for visual inspection; the light and dark scripts also exercise real theme actions.

## 100 individual native component captures

[`captures/nium-elements-100/INDEX.md`](../../captures/nium-elements-100/INDEX.md) links to **100
separate full-size PNGs**, one selected recipe per file. The exact family allocation is Button 12,
IconButton 8, Link 8, Slider 6, ListRow 6, Badge 6, Callout 5, DescriptionList 5, Panel 8,
MetricCard 6, EmptyState 5, PageHeader 5, FormGrid 5, Toolbar 5, and DesktopShell 10. This gives the
review set all 15 families and multiple named variants rather than 100 repetitions of one default.

`cargo run -p nium-elements-studio --bin element-capture` renders the sequence through one
`HeadlessStepper` / GPU device at 760×720 with scale 1, strict element keys, and GPU timestamps off.
It checks layout overflow, duplicate keys and RGBA buffer length for each recipe. PNG encoding and
writes run on a bounded worker channel (capacity two) rather than doing file I/O in the frame loop.
The output includes a manifest and all 100 individual files. `python3 scripts/nium/contact_sheets.py`
uses FFmpeg to make ten 2-column × 5-row viewing sheets and the index; the sheets are viewing aids,
not substitutes for the individual captured images. It also checks the exact file set, unique IDs,
and PNG dimensions.

The current run completed all 100 captures with no capture-time overflow or duplicate-key finding.
Automated post-capture inspection confirmed 100 unique IDs, the allocation above, all 100 PNGs at
760×720, and all 10 sheets at 1,080×2,560. These are static native-renderer evidence only; they do
not add screen-reader or cross-platform verification. Visual review caught the eight-field Spacious
FormGrid overlapping the header and ID at the initial shorter viewport; the final 760×720 canvas
keeps every field and the metadata separate, and all 100 images were regenerated at that size.

## Final Nium-owned gate

The final visual tree passed:

```sh
cargo test -p nium -p nium-lang -p nium-compiler -p nium-theme \
  -p nium-kit-core -p nium-kit-controls -p nium-kit-forms -p nium-kit-feedback \
  -p nium-kit-data -p nium-kit-shell -p nium-kit-overlays -p nium-elements \
  -p nium-elements-studio -p nium-kit-gallery
```

This produced **47 passed, 0 failed across 47 test binaries**, including the 17 focused element /
studio integration tests. `cargo clippy` with the same package list, `--all-targets --no-deps` and
`-D warnings` also passed. `python3 scripts/nium/check_independence.py` passed on 76 owned source
files; its two-test negative suite and `python3 scripts/nium/check_foundation.py` passed as well.
Raw test and clippy logs remain outside Git.

## Remaining boundaries

- These are focused macOS native-renderer results, not Windows/Linux evidence, native OS screen
  reader verification, packaging approval or production-stability certification.
- Capture commands report first-frame and scripted-frame costs. They are not paired steady-state
  benchmarks, and some scripted frames exceeded a 60 fps budget. No frame-rate claim is made.
- The inherited upstream full-runtime failures and atlas-cap work remain outside this component
  lane; this focused green result does not convert the canonical imported test suite green.
- Preview numbers and event history are local sample/application state. They do not indicate an
  external account, live model, backend or network connection.
