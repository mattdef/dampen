# Releasing the `dampen` facade crate

**Resolved 2026-12-19 via 0.3.3:** the Phase 4 outsider test found
that the `dampen` facade crate was not published on crates.io
(`GET /api/v1/crates/dampen` → 404), so projects scaffolded with
`dampen new` failed at the first `cargo` resolution with
`no matching package named 'dampen' found`. The facade was then
published at 0.3.2 — but that proved mismatched: the underlying
0.3.2 crates on crates.io predate the `::dampen::` path sweep, so a
fresh scaffold failed to compile (old macros emit `dampen_core::`
paths the facade-only template does not provide). Since crates.io
versions are immutable, the whole set is re-released as **0.3.3**
(workspace version bump). The `dampen new` template already expects
the crates.io version dependency (`{{DAMPEN_VERSION}}` → 0.3.3).

**0.3.5 (published and verified 2026-12-19):** multi-view codegen
(`generate_multi_view_application`), `dampen new` scaffolding a complete
2-view + shared-state app, shared-ready `dampen add` views, multi-view
`build.rs`. All six crates published at 0.3.5 in the same order;
verified by a fresh `dampen new` scaffold compiling in interpreted and
codegen modes plus `dampen add --ui reports` without touching `main.rs`.

**0.3.4 (published and verified 2026-12-19):** contains the
multi-view / shared-state simplification (`#[ui_handler]`
auto-registration, generated `create_handler_registry()`, built-in
`goto_*`/`switch_to_*` navigation, macro convention validation,
`SharedContext::version()`). All six crates published at 0.3.4 in order
(`dampen-core`, `dampen-macros`, `dampen-iced`, `dampen-dev`, `dampen`,
`dampen-cli`). Verified: a fresh `dampen new` scaffold resolves
`dampen = "0.3.4"` from crates.io and compiles in interpreted and
codegen modes; `dampen add --ui settings` activates multi-view and the
project still compiles warning-free.

**Verified 2026-12-19:** all six crates published at 0.3.3
(`dampen-core`, `dampen-macros`, `dampen-iced`, `dampen-dev`,
`dampen`, `dampen-cli`). A fresh `dampen new` scaffold resolves
`dampen v0.3.3` from crates.io (no path/git substitution) and
compiles in both interpreted and codegen modes — the original
outsider failure (`no matching package named 'dampen' found`) is
closed. Remaining outsider-gate work is human: the tester re-runs
`scaffold + dampen run` and builds a small multi-view app unaided.

## Publish checklist (maintainer, needs a crates.io token)

```bash
cargo login   # or set CARGO_REGISTRY_TOKEN

# 1. Verify every crate in dependency order (dry-run first)
cargo publish -p dampen-core   --dry-run
cargo publish -p dampen-macros --dry-run
cargo publish -p dampen-iced   --dry-run
cargo publish -p dampen-dev    --dry-run
cargo publish -p dampen        --dry-run

# 2. Publish in order, waiting for each crate to be indexed
#    (the facade depends on the four crates above at the same version)
cargo publish -p dampen-core
cargo publish -p dampen-macros
cargo publish -p dampen-iced
cargo publish -p dampen-dev
cargo publish -p dampen

# 3. Re-publish the CLI if its version moved
cargo publish -p dampen-cli
```

Notes:

- All workspace crates share one version (currently 0.3.2). If
  0.3.2 of any underlying crate is already published, publishing the
  facade at 0.3.2 is a pure addition — no version bump needed.
- `cargo publish` refuses to publish if a same-version crate
  dependency is missing from the registry, which is why order
  matters. Use `--dry-run` to catch metadata problems (missing
  readme/license files, etc.) before burning a version.

## After publishing the facade

1. In `crates/dampen-cli/templates/new/Cargo.toml.template`, replace
   the git dependency (runtime and build-dependencies) with
   `dampen = "{{DAMPEN_VERSION}}"`.
2. Update `test_new_substitutes_project_name_in_cargo_toml` in
   `crates/dampen-cli/tests/new_tests.rs` to assert the version
   dependency again.
3. Re-run the outsider gate: fresh `dampen new` + `dampen run`
   outside a dampen checkout must work with no git access to the
   repo beyond crates.io.
