# Flagship Admin (example)

The acceptance-test application for Dampen's personal-tool phase:
a multi-view admin app wired **by hand** (no `#[dampen_app]` macro),
depending only on the `dampen` facade crate.

What it exercises, through the public API only:

- Three views (`dashboard`, `catalog`, `settings`) with manual view
  switching (`goto_*` command handlers → `Message::SwitchToView`).
  The catalog view is a `data_table` with field-mapped columns and a
  per-row Select template action.
- Shared state (`SharedState` in `src/shared.rs`) created once in
  `App::init` and cloned into both views; the settings view writes
  the username from a form, the dashboard reads `{shared.username}`.
- Forms: `text_input` + `on_input`/`on_submit`, validation with
  user-visible status messages, a filter input, and a `<for>` list
  with per-row toggle/delete handlers.
- Runtime theme switching via the built-in `set_theme:'dark'` /
  `set_theme:'light'` actions (themes in `src/ui/theme/theme.dampen`).
- Hot reload: editing any `.dampen` file under `src/ui/` reloads the
  UI in place; local model state and shared state are preserved
  (a file that fails to parse keeps the previous UI and logs why).
- Window-state persistence: size/position/maximized are restored on
  launch (`WindowSettingsBuilder`) and saved on close
  (`save_window_state`), wired by hand in `main.rs`.

Interpreted mode only, by design: multi-view apps and shared-state
handlers are not supported by codegen yet (see
`docs/FEATURE_MATRIX.md`).

## Run

```bash
cargo run -p flagship-admin
```

## Test

```bash
cargo test -p flagship-admin
dampen check --input examples/flagship-admin/src/ui
```

The unit tests drive `App::update` headlessly (navigation, add-entry
flow, validation, shared-state writes, theme switching, catalog
selection, window-event handling, reload state preservation) plus
pure-logic tests for the form/list/catalog helpers.

## Notes for maintainers

- Macro expansion and code generation emit `::dampen::` paths, so
  this crate needs no `extern crate` alias shim and no direct
  `dampen-*` dependencies.
- This example is the gate for new features: a widget or primitive
  is only added to Dampen when this app (or another example) needs
  it, in both backends or explicitly marked unsupported.
