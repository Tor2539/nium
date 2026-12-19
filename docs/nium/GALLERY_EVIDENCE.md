# UI kit gallery evidence

`examples/nium-kit-gallery` demonstrates Nium's independently separated theme and component
families in a single native application. It has no external host or model integration.

## Implemented components

- Buttons, native switch, editable workspace field and dialog state.
- Card, Badge, Callout and Progress with the shared Nium palette.
- Native Markdown and a real `DiffView` plus `DiffState`.
- `SplitView`, `Sidebar`, `SidebarRow`, `PaneState` and `Toolbar`.
- `Dialog` mounted through the overlay layer; inactive dialog content stays out of the a11y tree.

Four integration tests cover all families and Thai content, pointer/Enter actions, native text
editing, and dialog visibility/isolation. The other focused suites cover the palette, native
kit mapping and pointer/switch behavior.

## Layout and visual verification

The renderer exposed two real layout defects during development: an oversized two-column
composition overflowing on the right, and action buttons exceeding a narrow pane. These are
fixed with sized responsive columns, fluid input width and self-starting vertical actions; no
warning is suppressed.

The final headless GPU checks use:

- `1100×760` points at 2× scale, producing `gallery.png` and `gallery-tree.json`.
- `800×600` points at 2× scale, producing `gallery-narrow.png` and `gallery-narrow-tree.json`.

Both final trees report **no overflow warnings**. The small-screen inspection shows all
controls, Badge/Callout/Progress, Thai Markdown and the bounded Diff area. Vertical document
overflow remains an intentional scroll viewport, not clipped application content.

These are headless native-renderer results, not a Windows/Linux check, OS screen-reader
result or steady-state performance measurement. First-frame times include complex native
widget preparation and are not used to assert 60 fps.
