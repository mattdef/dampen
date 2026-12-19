# Releasing the `dampen` facade crate

**Current blocker (found by the Phase 4 outsider test, 2026-12-19):**
the `dampen` facade crate is not published on crates.io
(`GET /api/v1/crates/dampen` → 404), while `dampen-core` and
`dampen-cli` are published at 0.3.2. Projects scaffolded with
`dampen new` therefore failed at the first `cargo` resolution with
`no matching package named 'dampen' found`.

Until the facade is published, the `dampen new` template depends on
it via git (`branch = "master"`) — see
`crates/dampen-cli/templates/new/Cargo.toml.template`. That requires
the current changes to be pushed to `master` first.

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
