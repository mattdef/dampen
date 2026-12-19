# Local equivalent of the CI gates (see .github/workflows/ci.yml).
# Run from the repository root:  pwsh -File scripts/check-all.ps1
$ErrorActionPreference = 'Stop'

cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo clippy --workspace --all-targets --locked -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo test --workspace --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Codegen-mode examples (interpreted-only apps excluded, see docs/FEATURE_MATRIX.md)
foreach ($example in @('hello-world', 'counter', 'styling', 'theming', 'todo-app')) {
    cargo check -p $example --no-default-features --features codegen --locked
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

cargo run -p dampen-cli --locked --quiet -- check --input examples/flagship-admin/src/ui
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Output "All gates passed."
