# Nium standalone framework boundary

Nium is a self-contained Rust UI language and native GPU component framework. It does not
depend on, connect to or embed another product's application host, model engine, gateway,
UI layer or credentials.

## Package boundaries

The public packages are deliberately separated by responsibility:

- `nium-theme`: standalone color schemes and contrast calculations.
- `nium-kit-core`: native kit integration for Nium tokens.
- `nium-kit-controls`: buttons, switches, links and segmented controls.
- `nium-kit-forms`: text and form controls.
- `nium-kit-feedback`: badges, cards, callouts and progress.
- `nium-kit-data`: trees, tables, Markdown and diff views.
- `nium-kit-shell`: panes, sidebars and toolbars.
- `nium-kit-overlays`: dialogs, menus, popovers and transient feedback.

These are Rust package responsibilities, not adapters for any external product. Existing
upstream runtime provenance and required legal attribution remain separate from Nium's own
package and application interfaces.

## Verification

`python3 scripts/nium/check_independence.py` walks `crates/nium*` and `examples/nium*` and
fails on external-product coupling in owned Rust/TOML/Nium source files. A negative test
fixture in `scripts/nium/test_independence.py` proves that this is not a vacuous glob check.

The check does not inspect secrets or infer behavior from names; it supplements actual
compiler/package tests and does not claim that independence proves framework correctness.
