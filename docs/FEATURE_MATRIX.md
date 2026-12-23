# Dampen Feature Matrix

Single source of truth for what actually works, per widget and per
mode. If a feature is not ✅ here, do not rely on it.

**Policy (personal-tool phase):**

- Ambition is a personal tool first. Public adoption work (docs site,
  editor extensions, onboarding) is frozen until the flagship example
  (`examples/flagship-admin`) ships and an outsider has built a
  multi-view app with it unaided.
- No new widget until the flagship needs it.
- Dual-mode is maintained, but bridged by tests: a widget/feature
  lands in **both** backends, or is marked ❌ in this matrix with a
  clear `dampen check` error. Silent divergence is a bug.
- Enforcement: `crates/dampen-core/tests/feature_matrix_tests.rs`
  (every `ALL_WIDGET_KINDS` entry has a schema; the whole
  widget-showcase corpus parses and code-generates) and
  `handler_unknown_dispatch_tests.rs`.
- Dual-mode checkpoint (measured 2026-12-17): widget-specific code
  is split 4 983 LOC (`codegen/view/`) vs 4 219 LOC
  (`dampen-iced/src/builder/widgets/`) — roughly 54% of the widget
  layer exists twice (LOC is a structural proxy, not effort time).
  Decision: keep dual-mode through flagship dogfooding. Pre-committed
  trigger to re-decide: when the next widget/attribute is added, if
  implementing it in both backends takes more than ~2× the
  single-backend estimate, cut codegen instead of paying parity
  forever.

Legend: ✅ works · ⚠️ works with caveats · ❌ not supported ·
🧊 frozen (existing behavior only, no new features)

## Widgets

Interpreted = `DampenWidgetBuilder` (`dampen-iced`).
Codegen = `generate_view` (`dampen-core::codegen`), exercised over
the widget-showcase corpus by the guard test above (41 of 43 kinds).

| Kind | XML tag | Interpreted | Codegen | Notes |
|---|---|---|---|---|
| Column | `column` | ✅ | ✅ | |
| Row | `row` | ✅ | ✅ | |
| Container | `container` | ✅ | ✅ | |
| Scrollable | `scrollable` | ✅ | ✅ | |
| Stack | `stack` | ✅ | ✅ | |
| Text | `text` | ✅ | ✅ | |
| Image | `image` | ✅ | ✅ | |
| Svg | `svg` | ✅ | ✅ | |
| Button | `button` | ✅ | ✅ | |
| TextInput | `text_input` | ✅ | ✅ | Two-way binding is via `on_input` handlers, not automatic. |
| Checkbox | `checkbox` | ✅ | ✅ | |
| Slider | `slider` | ✅ | ✅ | |
| PickList | `pick_list` | ✅ | ✅ | |
| Toggler | `toggler` | ✅ | ✅ | |
| Space | `space` | ✅ | ✅ | |
| Rule | `rule` | ✅ | ✅ | |
| Radio | `radio` | ✅ | ✅ | Single-selection enforced via shared `selected` binding. |
| ComboBox | `combobox` | ⚠️ | ✅ | State-aware styling TODO in the interpreted builder. |
| ProgressBar | `progress_bar` | ✅ | ✅ | |
| Tooltip | `tooltip` | ✅ | ✅ | |
| Grid | `grid` | ✅ | ✅ | |
| Canvas | `canvas` | ⚠️ | ⚠️ | Matrix transforms not implemented (`canvas/program.rs` TODO). |
| CanvasRect | `rect` | ✅ | ✅ | Canvas children, used inside `canvas`. |
| CanvasCircle | `circle` | ✅ | ✅ | Canvas children. |
| CanvasLine | `line` | ✅ | ⚠️ | Codegen path exists but is not exercised by the showcase corpus. |
| CanvasText | `canvas_text` | ✅ | ✅ | Canvas children. |
| CanvasGroup | `group` | ✅ | ✅ | Canvas children. |
| DatePicker | `date_picker` | ✅ | ✅ | Via `iced_aw`. |
| TimePicker | `time_picker` | ✅ | ✅ | Via `iced_aw`. |
| ColorPicker | `color_picker` | ✅ | ✅ | Via `iced_aw`. |
| Menu | `menu` | ⚠️ | ✅ | `height`/`color` attributes TODO in the interpreted builder. |
| MenuItem | `menu_item` | ✅ | ✅ | |
| MenuSeparator | `menu_separator` | ✅ | ✅ | |
| ContextMenu | `context_menu` | ✅ | ✅ | |
| Float | `float` | ✅ | ⚠️ | Codegen path exists but is not exercised by the showcase corpus. |
| DataTable | `data_table` | ⚠️ | ⚠️ | Row-click events TODO in both backends. |
| DataColumn | `data_column` | ✅ | ✅ | |
| TreeView | `tree_view` | ✅ | ✅ | |
| TreeNode | `tree_node` | ✅ | ✅ | |
| TabBar | `tab_bar` | ✅ | ✅ | |
| Tab | `tab` | ✅ | ✅ | |
| For | `for` | ✅ | ✅ | |
| If | `if` | ✅ | ✅ | |
| Custom | (any) | ⚠️ | ⚠️ | Permissive by design; rendering depends on the custom widget impl. |

## Application-level features

| Feature | Interpreted | Codegen | Notes |
|---|---|---|---|
| Single-view apps | ✅ | ✅ | All 5 supported examples are CI-checked in codegen mode. |
| Multi-view apps (`#[dampen_app]` in interpreted, multi-view generator in codegen) | ✅ | ✅ | `dampen new` scaffolds a 2-view shared app ready in both modes; `macro-shared-state` is CI-checked in codegen. |
| Built-in navigation (`goto_<view>` / `switch_to_<view>`) | ✅ | ✅ | Interpreted: intercepted in generated `update()`. Codegen: per-view navigation variants intercepted at the root `App`. Unknown targets are a compile error in interpreted mode / a codegen error in `dampen codegen`. |
| Handler auto-registration (`#[ui_handler]` + `inventory_handlers!`) | ✅ | ✅ | `inventory_handlers!` generates `create_handler_registry()`. Canonical signatures: simple, value (`String`/`&str`), shared, value+shared, + `iced::Task` command variants; others get a compile error listing supported forms. In multi-view codegen, `inventory_handlers!` feeds `dampen codegen` via `MultiViewHandler`. |
| Shared state `{shared.*}` bindings | ✅ | ✅ | `{shared.version}` exposes the write counter (`SharedContext::version()`), bumped automatically when a `write()` guard drops. Codegen view functions take `&SharedContext<S>` and do `let shared = shared.read();`. |
| Shared-state handlers (`WithShared`…) | ✅ | ✅ | Codegen multi-view dispatches `handler(model, &shared)` / `handler(model, value, &shared)`; clean handler names must match `#[ui_handler]` signatures. |
| Hot reload | ✅ | n/a | Codegen requires a rebuild by design. |
| Hot-reload state preservation | ⚠️ | n/a | Shared state survives; local model state resets on reload. |
| Responsive breakpoints (`mobile-*`, …) | ❌ | ❌ | Parsed into `breakpoint_attributes` but applied by neither backend. `dampen check` rejects them with an explicit error. |
| Handler name validation | ✅ | ✅ | `dampen check --handlers <registry.json>`; unknown handler at runtime is reported on stderr by `HandlerRegistry` dispatch (never a silent no-op). |
| Visual regression tests | ❌ | ❌ | Removed: the crate only ever returned `NotImplemented`. Reintroduce only with real offscreen rendering. |
| LSP server | 🧊 | 🧊 | Frozen: builds and runs, no new features. |
| `#[dampen_app]` macro | ✅ | — | Unfrozen 2026-12-19 as the recommended multi-view/shared-state route: built-in navigation, convention validation (clear compile errors), auto-registered handlers. |
| Editor extensions (Zed/VS Code) | 🧊 | 🧊 | Frozen, maintained out of this repo's critical path. |
| Legacy `IcedBackend`/`render()` | ❌ | ❌ | Removed in the P1 cleanup. Use `DampenWidgetBuilder`. |

## Known structural debt

- `crates/dampen-core/src/codegen/view.rs` (5 471 lines) was split
  by widget family into `codegen/view/` (`mod.rs` dispatch,
  `style.rs`, `widgets_basic.rs`, `widgets_input.rs`,
  `widgets_advanced.rs`, `widgets_menus.rs`, `widgets_data.rs`,
  `canvas.rs`, `with_locals.rs`; largest file 893 lines). The
  feature-matrix guard tests stayed green throughout.
- `crates/dampen-core/src/parser/mod.rs` (1 789 lines) was split by
  responsibility into `parser/document.rs` (top-level `parse`,
  `<dampen>` orchestration), `parser/node.rs` (recursive node and
  attribute parsing), `parser/validation.rs` (widget validation),
  and `parser/version.rs` (schema-version handling). `mod.rs`
  keeps the public re-exports and inline tests; largest remaining
  file is `node.rs` (~720 lines).
