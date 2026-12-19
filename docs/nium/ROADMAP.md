# Nium framework campaign

## Product goal

Build an independent Rust-native UI language and framework for beautiful, fast and stable
desktop applications. Nium owns its language, compiler, retained native runtime, component
kits and component studio.

This campaign starts as a full-source, provenance-preserving fork of the immutable Rune
revision recorded in `nium.toml`. It is not a WebView bridge or a rename-only wrapper. The
upstream runtime is reused incrementally and every Nium-specific feature must pass its own
behavior and native evidence gates.

## Work packages and ordering

### P0 — Source import and provenance

- [x] Import the complete pinned source with history.
- [x] Add machine-readable source version and no-automatic-update policy.
- [x] Add offline license/provenance contract tests.
- [x] Record the unmodified upstream Rust gate and native renderer result (52 inherited
  failures remain open in `BASELINE_2026-12-19.md`).

### P1 — Public Nium runtime foundation

- [x] Introduce the public `nium` Rust facade without changing upstream GPU behavior.
- [ ] Add a Nium-branded native workbench and deterministic frame/input tests.
- [ ] Capture headless image, element tree and accessibility evidence.
- [ ] Map internal crate identity migration into reversible, separately verified batches.

### P2 — Nium language vertical slice

- [x] Token/span definitions and lexer diagnostics for the initial element subset.
- [x] Component/state/view parser.
- [x] Typed component validation and useful diagnostics.
- [x] Safe inline Rust code generation over the public `nium` facade.
- [x] Counter from `.nium`, including state mutation, Thai text and keyboard activation.
- [x] `niumc` source checking/Rust emission (`nium` project CLI and formatter remain pending).

See `LANGUAGE_EVIDENCE.md` for the enforced test matrix and actual Counter frame. Full
collections/imports/style contracts and the complete project CLI are later language phases,
not completed by this slice.

### P3 — Foundation Kit and Nium theme

- [x] Initial semantic color and measured-contrast tokens with dark/light schemes.
- [ ] Complete typography, spacing, radius, elevation and motion token coverage.
- [x] Separate native theme/core, controls, forms, feedback, data, shell and overlay packages.
- [x] Initial interactive controls, text input, Markdown, DiffView, SplitView and Dialog evidence.
- [x] Initial 1,000-recipe matrix across 15 families with all-entry native mount coverage.
- [ ] Complete keyboard/focus/accessible-state/variant story matrices.
- [x] Thai text and overflow-free 1100×760 / 800×600 headless captures.

### P4 — Workflow Kit and Studio

- [ ] Thread/timeline/composer/tool/approval/model/diff/agent-status components.
- [ ] Local deterministic streaming and unknown-data fixtures.
- [x] Initial desktop showcase and 1,000-recipe component explorer with native search/filtering.
- [x] No live model usage or fabricated live-connection state.

### P5 — Hardening and release candidates

- [ ] macOS production-quality native gate first.
- [ ] Windows/Linux build and runtime evidence separately recorded.
- [ ] Native assistive-technology checks, GPU recovery, resize/memory/performance runs.
- [ ] Manual operator-selected packaging/update policy only.

## Parallel-lane boundaries

Before P1 baseline lands, only source/provenance/specification work is allowed. After that
checkpoint, compiler, component/theme, runtime-identity and studio work may use separate
branches/worktrees with non-overlapping files. A focused green lane does not establish that
the canonical Nium tree is green.

## Completion states

Use separate statuses for focused tests, canonical full gate, native window evidence,
cross-platform evidence and manually approved release. Never call an imported upstream
feature a Nium-verified feature until its corresponding Nium gate has run.
