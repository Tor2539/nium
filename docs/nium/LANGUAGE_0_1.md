# Nium language 0.1 — target specification

**Status:** design contract for initial implementation; this document is not evidence that
these features already work.

Nium is a statically typed, declarative UI language. A `.nium` module describes component
state and an element tree. Its compiler generates ordinary Rust code over Nium's retained
native runtime. It does not produce HTML, JavaScript, a DOM or an interpreted runtime.

## Design invariants

- Compilation and diagnostics are deterministic and carry source filename, line and column.
- View construction is pure; state changes occur in named actions or validated event bindings.
- Generated Rust uses the native GPU/runtime stack and normal Rust ownership checks.
- Nium has no file, process, network, credential or model authority.
- Third-party application capabilities cross an explicit typed Rust boundary.
- Invalid source produces diagnostics, not a partially generated application.

## Source shape

```nium
component Counter {
    state count: Int = 0

    view {
        Column(gap: 12, padding: 24) {
            Text(count)
            Button(
                key: "counter/increment",
                label: "Add",
                on_press: count += 1,
            )
        }
    }
}
```

A component has one optional props block, zero or more typed state declarations, and one
view block. Names are Unicode-aware identifiers where supported, while implementation may
start with ASCII identifiers and reject others explicitly rather than mis-parsing them.

Initial primitive types are `Bool`, `Int`, `Float` and `String`. `Int` maps to `i64` and
`Float` to `f64`; values used by runtime APIs are converted only through checked typed
lowering rules. Collections, option types, custom structs, imports and generic components
are later language phases, not implicit syntax.

## Elements and attributes

The first element set is deliberately small and maps to real native operations:

- `Column`, `Row`: flex containers with validated layout/style attributes.
- `Text`: native shaped text and accessible text semantics.
- `Button`: keyboard-focusable native control with stable identity and a typed action.
- `TextInput`: retained text editing with controlled state and change/submit actions.

Attributes use `name: expression`. Structural children use a trailing block. Duplicate
names, unknown attributes, missing required attributes and incompatible value types are
compile errors. Stable keys are required on interactive/stateful elements so focus and
runtime identity survive recommits.

Conditional elements and keyed repetition use `if`/`else` and `for item in items`; these
features are accepted by the public specification only with their own parser, type-checker,
codegen and runtime behavior tests. They are not part of the first parser milestone unless
all of those gates pass.

## Expressions and actions

The initial expression set contains literals, state/property bindings, boolean and numeric
operations, grouped expressions, and approved constructors. Assignment and compound
assignment are accepted only in action position, never during view evaluation.

The first vertical slice requires `count += 1` to generate a typed retained-state mutation.
No arbitrary shell, filesystem, network or dynamic Rust source expression is embedded in
`.nium` source.

## Compilation stages

```text
Source → lossless tokens with spans → AST → validated component HIR
      → typed element/event IR → generated Rust → native Nium runtime
```

Each stage has independent negative and positive tests. Codegen tests inspect real generated
Rust and also compile it in a native example. The example is driven with the actual retained
runtime for pointer/keyboard behavior, text state, accessibility and frame evidence.

## Diagnostics

Diagnostics use stable machine-readable codes plus concise human-readable text. They never
contain process environment, credentials or unrelated source contents. Unknown future
attributes are errors at compile time; unknown runtime data is an application concern and
must not be silently discarded.

## Acceptance milestone

The language milestone is complete only when a checked-in Counter example can be built from
`.nium`, its increment action changes visible text through the runtime, Thai text renders,
keyboard activation works, and the same application produces a real headless image and
accessibility tree.
