<div align="center">

# Dampen Roadmap

**Declarative UI framework for Rust with Iced backend, hot-reloading and advanced styling**

[![Version](https://img.shields.io/badge/version-0.3.5-blue)](CHANGELOG.md)
[![Status](https://img.shields.io/badge/status-Active%20Development-yellow)](README.md)
[![Rust](https://img.shields.io/badge/rust-1.90+-orange)](https://rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-green)](LICENSE-MIT)

</div>

---

## Table of Contents

1. [Vision](#vision)
2. [Development Phases](#development-phases)
3. [Remediation Plan (P0, P1, P2)](#remediation-plan-p0-p1-p2)
4. [Planned Features](#planned-features)
5. [Technical Improvements](#technical-improvements)
6. [Ecosystem and Tools](#ecosystem-and-tools)
7. [Quality Goals](#quality-goals)
8. [Estimated Timeline](#estimated-timeline)
9. [Contributing](#contributing)

---

## Vision

Dampen aims to become the reference declarative UI framework for Rust, offering an exceptional developer experience combining:

- **Simplicity**: User interface definition via declarative XML
- **Performance**: Dual-mode architecture (interpreted for development, codegen for production)
- **Flexibility**: Backend-agnostic with complete Iced implementation
- **Productivity**: Instant hot-reloading and complete CLI tooling

The long-term goal is to enable Rust developers to create modern desktop applications with minimal learning curve and maximum productivity.

---

## Development Phases

### v0.1.0 - Foundations (Completed ✓)

**Objective**: Establish framework basics with essential features

| Milestone                        | Status | Description                          |
| -------------------------------- | ------ | ------------------------------------ |
| XML Parser                       | ✅     | Parsing of `.dampen` files           |
| IR (Intermediate Representation) | ✅     | Internal data structure for UI       |
| Iced Backend                     | ✅     | Complete widget mapping              |
| Proc Macros                      | ✅     | `#[derive(UiModel)]`, `#[dampen_ui]` |
| Basic CLI                        | ✅     | Commands `new`, `check`, `build`     |
| Examples                         | ✅     | hello-world, counter, todo-app       |

### v0.2.0 - Validation and Dual-Mode Architecture (Completed ✓)

**Objective**: Improve robustness and prepare for production

| Milestone          | Status | Description                     |
| ------------------ | ------ | ------------------------------- |
| Version Validation | ✅     | XML schema validation           |
| Interpreted Mode   | ✅     | Runtime parsing with hot-reload |
| Codegen Mode       | ⚠️     | Single-view + multi-view + shared state supported since 0.3.5 (see FEATURE_MATRIX) |
| Parity Tests       | ⚠️     | Parsing parity only; rendering/behavior parity is tracked as P1.3 |
| Benchmarks         | ✅     | Performance metrics             |

### v0.2.1 - Add versioning to the XML schema (Completed ✓)

**Objective**: Improve robustness and prepare for production

| Milestone              | Status | Description                      |
| ---------------------- | ------ | -------------------------------- |
| Versioning             | ✅     | Add versioning to the XML schema |
| Backward Compatibility | ✅     | Ensure backward compatibility    |
| Forward Compatibility  | ✅     | Ensure forward compatibility     |
| Version Migration      | ✅     | Provide migration tools          |
| Version Documentation  | ✅     | Document version changes         |

### v0.2.2 - Enhanced multi-view application (Completed ✓)

**Objective**: Improve user experience and functionality

| Milestone        | Status | Description                           |
| ---------------- | ------ | ------------------------------------- |
| Code refactoring | ✅     | Auto-Discovery Multi-View Application |

### v0.2.3 - Enhanced multi-view application (Completed ✓)

**Objective**: Improve user experience and functionality

| Milestone              | Status | Description                                                          |
| ---------------------- | ------ | -------------------------------------------------------------------- |
| CLI - Create window UI | ✅     | Create a new window with the command `dampen add --ui <window_name>` |

### v0.2.4 - Enhanced multi-view application (Completed ✓)

**Objective**: Improve user experience and functionality

| Milestone            | Status | Description            |
| -------------------- | ------ | ---------------------- |
| Window Communication | ✅     | Inter-window messaging |

### v0.2.5 - Enhanced multi-view application (Completed ✓)

**Objective**: Improve user experience and functionality

| Milestone      | Status | Description                    |
| -------------- | ------ | ------------------------------ |
| Window Theming | ✅     | Customizable window appearance |

### v0.2.6 - Enhanced multi-view application (Completed ✓)

**Objective**: Improve user experience and functionality

| Milestone      | Status | Description                    |
| -------------- | ------ | ------------------------------ |
| Window Layouts | ✅     | Predefined window arrangements |

### v0.2.7 - Add Widgets schema system (Completed ✓)

**Objective**: Introduce a new schema module et expose it as API

| Milestone      | Status | Description                                                     |
| -------------- | ------ | --------------------------------------------------------------- |
| Widgets Schema | ✅     | Expose get_widget_schema(kind) and a WidgetKind.schema() helper |

### v0.2.8 - Enhanced multi-view application (Completed ✓)

**Objective**: Improve user experience and functionality

| Milestone          | Status | Description                    |
| ------------------ | ------ | ------------------------------ |
| Window Persistence | ✅     | Save and restore window states |

### v0.3.0 - Advanced Widgets (Completed ✓)

**Objective**: Enrich available widget library

| Milestone   | Status | Priority | Description                 |
| ----------- | ------ | -------- | --------------------------- |
| Canvas      | ✅     | Medium   | Vector drawing widget       |
| DatePicker  | ✅     | High     | Date selector               |
| TimePicker  | ✅     | High     | Time selector               |
| Menus       | ✅     | High     | Menu bars and context menus |
| DataTable   | ✅     | Medium   | Table with sort/filter      |
| ColorPicker | ✅     | Low      | Color selector              |
| TreeView    | ✅     | Low      | Hierarchical display        |

**Objective**: Improve tooling

| Milestone       | Status | Description                     |
| --------------- | ------ | ------------------------------- |
| Language Server | ✅     | LSP support for `.dampen` files |

### v0.3.1 - Advanced Widgets (Completed ✓)

**Objective**: Enrich available widget library

| Milestone | Status | Description         |
| --------- | ------ | ------------------- |
| Tabs      | ✅     | Tabs/TabBar widgets |

### v0.3.2 - Advanced Widgets (Released)

**Objective**: Enhance widget DataTable

| Milestone              | Status | Description                              |
| ---------------------- | ------ | ---------------------------------------- |
| DataTable click events | 🔲     | Deferred to a future release             |

### Developer Experience (planned)

**Objective**: Improve tooling and DX

| Milestone            | Status | Priority | Description                       |
| -------------------- | ------ | -------- | --------------------------------- |
| Zed Extension        | ✅     | High     | Official Zed extension            |
| VS Code Extension    | ✅     | High     | Official VS Code extension        |
| Interactive CLI      | 🔲     | Low      | Interactive mode for `dampen new` |
| Visual Hot Reload    | 🔲     | Medium   | Improved error overlay            |
| Debugger Integration | 🔲     | Low      | IDE debugging support             |

---

## Remediation Plan (P0, P1, P2)

> Priority order following the 2026-11-10 audit. **No new feature should be started before P0 is green.** P1 makes the dual-mode promise credible; P2 builds adoption.
>
> **Status update (2026-12, personal-tool freeze):** P0 verified green locally (fmt, clippy, workspace tests, codegen examples). P1.9 done (`IcedBackend` removed), P1.11 done (`clippy --all-targets` enforced in CI; all `assert!(true)` placeholder tests removed). P1.4 reversed: the stub `dampen-visual-tests` crate was deleted instead of implemented. Dampen is now **personal-tool first**: no new widgets until the flagship example ships; LSP/`dampen_app`/editor extensions are frozen. See [docs/FEATURE_MATRIX.md](docs/FEATURE_MATRIX.md) for the authoritative feature status. Since then: `codegen/view.rs` split by widget family (guard tests green), flagship gained a `data_table` catalog view and manual window-state persistence, and the dual-mode checkpoint was measured (see FEATURE_MATRIX).

**Outsider gate follow-up (2026-12-19):** the tester built a multi-view app but could not wire shared state between views. Response: `#[dampen_app]` was unfrozen as the recommended multi-view route, `#[ui_handler]` + `inventory_handlers!` now auto-register handlers (`create_handler_registry()` generated), `goto_<view>` / `switch_to_<view>` navigation is built in, macro convention errors are actionable, and `SharedContext::version()` / `{shared.version}` exposes automatic refresh (no `_refresh_trigger`). `examples/macro-shared-state` and `docs/USAGE.md` were rewritten as the reference; the tester needs to re-run the shared-state step.

### P0 — Blockers (days)

**Goal:** a fresh clone builds, tests pass on Linux/macOS/Windows, CI is green, and documentation matches reality.

| ID   | Task                                                             | Acceptance criteria                                                                                                                       |
| ---- | ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| P0.1 | Enable `uuid/serde` for `todo-app`                               | `cargo check --workspace` passes                                                                                                          |
| P0.2 | Commit `Cargo.lock`, add `rust-toolchain.toml`, pin CI toolchain  | Fresh clone builds reproducibly; CI uses `--locked`                                                                                       |
| P0.3 | Fix MSRV: bump to Rust 1.90+ or pin compatible dependencies       | MSRV job passes with `--locked`                                                                                                           |
| P0.4 | Fix current clippy failures in `dampen-core`                     | `cargo clippy --workspace --locked -- -D warnings` passes on production targets (test-target cleanup is P1.11)                              |
| P0.5 | Add CI matrix: Ubuntu, Windows, macOS                            | All three required checks are green                                                                                                       |
| P0.6 | Fix Windows path handling (`dampen add`, `dampen-dev` theme path) | The 17 failing Windows tests pass                                                                                                         |
| P0.7 | Build every example in codegen mode in CI                        | `hello-world`, `counter`, `styling`, `theming`, `todo-app` compile                                                                        |
| P0.8 | Make documentation truthful (README, ROADMAP, CHANGELOG)         | Remove or mark experimental: responsive, "type-safe handlers", "full Iced support", "multi-window"; add missing 0.2.5–0.3.2 changelog entries |
| P0.9 | Resolve responsive breakpoints                                   | Implemented in `dampen-iced` + codegen, or removed from README/ROADMAP                                                                     |

**P0 is done when:** `cargo test --workspace` is green on Linux, Windows and macOS; all supported examples build in both modes; and no public claim exceeds what the code does.

---

### P1 — Product credibility (2–4 weeks)

**Goal:** make the dual-mode architecture and real application development credible, on a deliberately reduced scope.

| ID    | Task                                                                                    | Acceptance criteria                                                                       |
| ----- | --------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| P1.1  | Decide the rendering strategy: unify interpreted/codegen, or explicitly limit codegen   | ADR + documented feature matrix; no ambiguous promises                                    |
| P1.2  | Repair codegen for `styling`, `theming` and shared state — or mark them unsupported     | Each official example compiles in both modes, or fails with a clear, documented error     |
| P1.3  | Add real end-to-end parity tests (rendering + behavior), not parsing-only                | Same UI produces the same output and behavior in both modes                               |
| P1.4  | Implement real visual regression (offscreen rendering + baselines + diff)                | `render_to_png` works; CI compares images                                                 |
| P1.5  | Add application primitives: `<include>`, slots/components, router, two-way binding, computed properties | A multi-view app can be built without manual wiring                        |
| P1.6  | Make hot reload robust: preserve local and shared state, error overlay                   | Reload does not reset state; errors are displayed instead of silently ignored             |
| P1.7  | Build one flagship application (dashboard/admin with forms, tables, themes, navigation)  | Public demo + tutorial; used as the acceptance test                                       |
| P1.8  | Strengthen handler safety: compile-time checking where possible, explicit runtime errors | No silent handler failures; `dampen check` covers handler references                      |
| P1.9  | Remove deprecated `IcedBackend` or update its removal plan                              | No stale "removed in 0.3.0" claims                                                         |
| P1.10 | Publish benchmarks: parse, startup, hot reload, codegen vs handwritten                   | Numbers documented against the Quality Goals                                              |
| P1.11 | Make test targets clippy-clean (`--all-targets`)                                        | `cargo clippy --workspace --all-targets -- -D warnings` passes                            |

**P1 is done when:** one real application can be built and shipped in both modes (or the single-mode limitation is explicit and accepted), with real parity and visual tests.

---

### P2 — Ecosystem and adoption (after P1)

**Goal:** make Dampen usable by someone other than its maintainer.

| ID   | Task                                                              | Acceptance criteria                                                       |
| ---- | ----------------------------------------------------------------- | ------------------------------------------------------------------------- |
| P2.1 | LSP: go-to-definition, rename, formatting, code actions           | Works in VS Code and Zed                                                  |
| P2.2 | Official editor extensions (VS Code, Zed)                         | Published and installable                                                 |
| P2.3 | Documentation site + migration guides                             | Public site; no dead links                                                |
| P2.4 | Accessibility: labels, roles, keyboard navigation                 | Audit completed; representative tests                                     |
| P2.5 | Packaging: installers, templates, `dampen new` onboarding         | A new user runs an app in under 5 minutes                                 |
| P2.6 | Community: issue templates, discussions, TWIR/awesome-rust presence | First external users and contributors                                    |
| P2.7 | Optional: visual designer or AI-assisted XML generation           | Prototype validated with real users                                       |
| P2.8 | Web/WASM and multi-window support                                 | Spikes only, after P1 is complete                                         |

**P2 is done when:** an external developer can discover, install, learn and ship a small app without direct help from the maintainer.

---

### Sequencing rule

1. **P0 before any new widget or feature.**
2. **P1 before any 0.4/0.5/1.0 claim.**
3. **P2 only once P1 is demonstrably usable.**

---

## Planned Features

### UI Widgets

#### High Priority

```
⏳ Menu / MenuBar
   ├── Attributes : items, enabled, class
   ├── Events : on_select(action)
   └── Structure :
       <menubar>
           <menu label="File">
               <item label="Open" on_click="open_file" />
               <item label="Save" on_click="save_file" />
           </menu>
       </menubar>
```

```
⏳ ContextMenu
   ├── Attributes : items, position
   ├── Events : on_select(action)
   └── Example :
       <container on_right_click="show_menu">
           <context_menu id="main_menu" items="{menu_items}" />
       </container>
```

```
⏳ DatePicker / TimePicker
   ├── Attributes : value, min, max, format
   └── Example :
       <date_picker value="{date}" on_change="set_date" />
```

```
⏳ Tooltip (enhancement)
   ├── Attributes : delay, position (auto), max_width
   └── Example :
       <button label="Help" tooltip="Click for help" tooltip_delay="500" />
```

#### Medium Priority

```
⏳ DataTable
   ├── Attributes : columns, data, sortable, pagination
   ├── Events : on_sort(column), on_page_change
   └── Example :
       <data_table columns="{cols}" data="{rows}" sortable="true" />
```

```
⏳ ProgressRing
   ├── Attributes : min, max, value, stroke_width
   └── Example :
       <progress_ring value="{progress}" stroke_width="10" />
```

```
⏳ Tabs
   ├── Attributes : tabs, active_tab, on_change
   └── Example :
       <tabs tabs="{tab_titles}" active_tab="{active}" on_change="switch_tab" />
```

```
⏳ Canvas
   ├── Attributes : width, height
   ├── Commands : draw_line, draw_rect, draw_circle, draw_text
   └── Example :
       <canvas width="800" height="600" on_draw="render_canvas" />
```

#### Low Priority

```
⏳ TreeView
   ├── Attributes : nodes, expanded, on_toggle
   └── Example :
       <tree_view nodes="{tree_data}" on_toggle="expand_node" />
```

```
⏳ ColorPicker
   ├── Attributes : value, alpha, palettes
   └── Example :
       <color_picker value="{color}" on_change="set_color" />
```

### Advanced Binding System

```
⏳ Conditional Binding
   ├── Syntax : visible="{condition}", enabled="{condition}"
   └── Example :
       <button label="Delete" visible="{has_selection}" />
```

```
⏳ Dynamic Style Binding
   ├── Syntax : style_class="{condition ? 'class1' : 'class2'}"
   └── Example :
       <text value="{status}" style_class="{is_error ? 'error' : 'success'}" />
```

```
⏳ Computed Properties
   ├── Syntax : computed { full_name = first_name + ' ' + last_name }
   └── Example in XML :
       <text value="{computed.full_name}" />
```

```
⏳ Two-way Binding (TextInput)
   └── Example :
       <text_input value="{model.name}" />
       <!-- Modifications automatically update model.name -->
```

### Navigation and Views

```
⏳ Navigation Router
   ├── Attributes : routes, default_route, on_navigate
   └── Example :
       <router routes="/home,/settings,/profile" on_navigate="handle_route" />
```

```
⏳ Include
   ├── Attributes : src, binding
   └── Example :
       <include src="components/header.dampen" />
       <include src="components/footer.dampen" model="{footer_model}" />
```

```
⏳ Slots / Children
   ├── Attributes : slot, children
   └── Example :
       <card>
           <header>My Card Title</header>
           <body>Card content here</body>
       </card>
```

---

## Technical Improvements

### Performance

| Improvement         | Priority | Target                     |
| ------------------- | -------- | -------------------------- |
| Persistent IR Cache | High     | < 50ms for re-parse        |
| Parallel Parsing    | Medium   | Use all CPU cores          |
| Widget Pooling      | Medium   | Reduce dynamic allocations |
| Incremental Updates | Low      | Partial DOM update         |

### Code Quality

| Improvement          | Priority | Description                 |
| -------------------- | -------- | --------------------------- |
| 100% Test Coverage   | High     | Current > 90% → 100%        |
| API Documentation    | High     | All public items documented |
| Fuzzing Tests        | Medium   | Parser fuzzing tests        |
| Property-based Tests | Medium   | proptest tests              |

### Backend Agnostic

```
⏳ Backend Abstraction Layer (enhancement)
   ├── Common interface for all backends
   ├── Iced backend support (complete)
   └── Alternative backend planning :
       ├── iced-x86_64-unknown-linux-gnu (current)
       ├── iced (wasm32-unknown-unknown) → Phase 5
       └── winit + raw_window_handle (future)
```

---

## Ecosystem and Tools

### CLI Enhancements

```
⏳ dampen init
   └── Initialize Dampen in existing Rust project

⏳ dampen add widget <name>
   └── Add new widget to project

⏳ dampen generate component <name>
   └── Generate component boilerplate

⏳ dampen validate
   └── Validate complete project (XML + Rust)

⏳ dampen doc
   └── Generate project documentation
```

### Supported Editors

| Editor    | Status | Support           |
| --------- | ------ | ----------------- |
| VS Code   | 🔲     | Extension planned |
| RustRover | 🔲     | IDEA plugin       |
| Zed       | 🔲     | LSP configuration |
| Emacs     | 🔲     | dampen mode       |

### Templates

```
⏳ Template Application
   └── Complete application with navigation

⏳ Template Dashboard
   └── Application with sidebar dashboard

⏳ Template Settings
   └── System preferences application

⏳ Template TodoApp
   └── Complete todo list application
```

---

## Quality Goals

### Performance

| Metric                  | Target  | Current |
| ----------------------- | ------- | ------- |
| Boot time (codegen)     | < 100ms | ⏳      |
| Boot time (interpreted) | < 50ms  | ⏳      |
| Hot-reload latency      | < 300ms | ~80ms @ 1000 widgets (measured 2026-12-17, see docs/PERFORMANCE.md) |
| Memory footprint        | < 50MB  | ⏳      |
| Binary size (release)   | < 10MB  | ⏳      |

### Stability

| Criterion                  | Target         | Current |
| -------------------------- | -------------- | ------- |
| Unit tests                 | > 95% coverage | > 90%   |
| Integration tests          | 100% passing   | 100%    |
| Breaking changes / version | 0              | ⏳      |
| Critical bugs              | 0              | 0       |

### Compatibility

| Criterion         | Target                |
| ----------------- | --------------------- |
| MSRV Rust         | 1.90+                 |
| Desktop platforms | Linux, macOS, Windows |

---

## Estimated Timeline

```
Version 0.3.x (current, 2026)

Version 0.4.0 (after P0 and P1 are complete; date TBD)

Version 1.0.0 (not scheduled)
```

> **Note**: This timeline is indicative and subject to adjustments based on community feedback and emerging priorities.

---

## Contributing

Would you like to contribute to Dampen? Here's how to get started:

### Before You Start

1. Read the [contribution guide](docs/CONTRIBUTING.md)
2. Check [open issues](https://github.com/mattdef/dampen/issues)
3. Join our [GitHub discussions](https://github.com/mattdef/dampen/discussions)

### Getting Started

```bash
# Clone the repository
git clone https://github.com/mattdef/dampen.git
cd dampen

# Fetch dependencies
cargo fetch

# Build the project
cargo build --workspace

# Run tests
cargo test --workspace

# Run examples
cargo run -p hello-world
```

### Suggestions

Features not listed can be proposed via:

- [GitHub Discussions](https://github.com/mattdef/dampen/discussions) for ideas
- [GitHub Issues](https://github.com/mattdef/dampen/issues) for bugs
- [Pull Requests](https://github.com/mattdef/dampen/pulls) for code

---

<div align="center">

**Thank you for contributing to Dampen!** 🙏

_Together, let's build the future of UI development in Rust._

</div>
