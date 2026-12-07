# Tools

| Script | Purpose |
|---|---|
| `check.ps1` | Windows quality gate: fmt, Clippy, tests, optional deny/audit |
| `check.sh` | Linux/macOS quality gate: fmt, Clippy, tests, optional deny/audit |

Install the optional policy tools with:

```bash
cargo install cargo-deny cargo-audit --locked
```

These scripts do not modify devices and do not require hardware.
