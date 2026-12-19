# Nium foundation

Nium is an independent, Rust-native UI language and GPU framework project. Its first
runtime base is the full Rune source tree at immutable upstream revision
`3640fa19f1bd571c90d026432878199720c6f1af`.

## Provenance and redistribution

- Upstream source: `https://github.com/anomalyco/rune`
- Import revision: `3640fa19f1bd571c90d026432878199720c6f1af`
- The upstream Git history is retained in this repository.
- The root `LICENSE` keeps the upstream MIT notice.
- `THIRD_PARTY_NOTICES.md` and notices beside bundled assets remain part of the source.
- Attribution required by a license belongs in legal source/package material, not in
  application user interfaces.

## Foundation invariants

1. The initial import must be built and tested before runtime renaming begins.
2. GPU, accessibility, input, text, layout and retained-runtime behavior must not be
   sacrificed to simplify the fork.
3. Nium's `.nium` language compiles declarative UI into typed Rust. Application and host
   logic remains Rust-owned.
4. Every behavior change starts with a failing test, followed by a focused passing test
   and then the owning full gate.
5. No automatic update check, download, installation, activation or rollback is part of
   the Nium runtime or default application.
6. Evidence is captured with the real headless renderer, element/accessibility trees and
   scripted input; a screenshot alone is not a behavior proof.
7. External host and model integrations are outside Nium's standalone framework scope and
   are not included in this repository.

## Current stage

Source import and baseline validation are in progress. Nium package renaming, language
implementation, themed component kits and cross-platform release verification have not
been completed by this document.
