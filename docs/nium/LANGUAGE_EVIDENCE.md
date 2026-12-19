# Nium language evidence — vertical slice

## Test coverage

The owning language gate runs:

```sh
cargo test -p nium-lang -p nium-compiler -p nium-counter
cargo clippy -p nium-lang -p nium-compiler -p nium-counter \
  --all-targets --no-deps -- -D warnings
```

Focused results:

- Four lexer tests cover component tokens, Unicode text, numeric/compound-assign tokens,
  unterminated-string location and unsupported non-ASCII identifiers.
- Two parser tests cover typed state, nested elements, action parsing and trailing components.
- Semantic/codegen tests cover deterministic typed output, literal default handling and
  rejection of invalid state, binding, element, attribute and action forms.
- Two CLI tests cover real emitted Rust and invalid-source diagnostics without output.
- Three Counter runtime tests cover visible Thai/static/numeric text, pointer input changing
  state and visible text, and keyboard activation using Enter.

The full imported upstream `cargo test-fast` gate is still red with the 52 inherited failures
recorded in `BASELINE_2026-12-19.md`. No part of this language result reclassifies those
failures or claims whole-framework stability.

## Native `.nium` rendering

`examples/nium-counter/build.rs` compiles `counter.nium` during the Cargo build. The generated
module is included through a safe inline Rust module, and `src/main.rs` starts it through the
public `nium` API.

The real headless GPU run produced:

- Capture: `captures/nium-language/counter.png` (ignored local artifact)
- Tree: `captures/nium-language/counter-tree.json` (ignored local artifact)
- 960 × 560 points at 2× scale: a 1920 × 1120 PNG
- 25 instances, 5 layout nodes and 24 glyphs
- One settled frame; zero animating and zero at-rest redraws
- Visual inspection: dark page containing the Nium Counter heading, Thai text, numeric count
  and a blue Thai-labelled button

PNG SHA-256:
`705e6f928360f6634acd821dbeba7e5af597c0df69860fa5de490160261ad593`

Tree SHA-256:
`705b7524ecce68cfad4dc5aae10819f86ff04b1c0cb6fee4a4931401a524cbeb`

This is a working default-theme demonstration, not a finished product visual design or a
steady-state performance benchmark. Native visible-window, OS screen-reader, Windows and
Linux verification remain separate work.

## Deliberate implementation boundaries

The current compiler supports the actual Counter element subset only. Collections, imports,
generic components, formatter commands, `nium` project-level CLI, rich styling, `TextInput`
and additional kits remain roadmap work. This standalone framework has no external engine,
model API, credentials or host application integration.
