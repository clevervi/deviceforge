$ErrorActionPreference = "Stop"

Write-Host "==> cargo fmt"
cargo fmt --all -- --check

Write-Host "==> cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

Write-Host "==> cargo test"
cargo test --workspace

if (Get-Command cargo-deny -ErrorAction SilentlyContinue) {
    Write-Host "==> cargo deny"
    cargo deny check
} else {
    Write-Host "cargo-deny not installed; skipping license/advisory policy"
}

if (Get-Command cargo-audit -ErrorAction SilentlyContinue) {
    Write-Host "==> cargo audit"
    cargo audit
} else {
    Write-Host "cargo-audit not installed; skipping RustSec audit"
}

Write-Host "All available checks passed."
