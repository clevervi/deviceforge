# Third-party dependencies and references

DeviceForge first-party code is licensed under MIT OR Apache-2.0.

## Linked dependencies

The authoritative list is `Cargo.lock`; the direct dependency groups are:

| Crate | Purpose | License family |
|---|---|---|
| `nusb` | USB enumeration and bulk transport | MIT OR Apache-2.0 |
| `serde`, `serde_json`, `toml` | Serialization and device database | MIT OR Apache-2.0 |
| `clap` | CLI parsing | MIT OR Apache-2.0 |
| `anyhow` | CLI error presentation | MIT OR Apache-2.0 |
| `thiserror` | Typed errors | MIT OR Apache-2.0 |
| `tracing`, `tracing-subscriber` | Diagnostics | MIT |
| `sha2` | SHA-256 | MIT OR Apache-2.0 |
| `hex` | Hex encoding | MIT OR Apache-2.0 |
| `tempfile` | Test fixtures only | MIT OR Apache-2.0 |

Configuration directories are resolved with the Rust standard library and platform environment
variables, so no path-helper dependency is linked.

`cargo-deny` enforces the allowlist. CI runs `cargo audit` for advisories.

The desktop application adds Tauri 2, its webview ecosystem, and React/Vite tooling. Some Tauri
transitive crates (HTML/CSS parsing) use MPL-2.0. They are unmodified, source-distributed
dependencies; no MPL code is copied into first-party DeviceForge files. See
`apps/desktop/src-tauri/Cargo.lock` and `apps/desktop/package-lock.json`.

## Reference projects (not linked, not copied)

These projects informed protocol terminology and public behavior. No source code, headers, or
binaries from them are incorporated:

| Project | License | Use |
|---|---|---|
| mtkclient | GPL-3.0 | MediaTek BROM research reference |
| edl (bkerler) | GPL-3.0 | Qualcomm Sahara research reference |
| Heimdall | GPL-3.0 | Samsung Odin research reference |
| libimobiledevice / idevicerestore | LGPL-2.1 | Apple protocol research reference |
| AOSP adb / fastboot | Apache-2.0 | Public protocol specification |

If a future change links or copies any of these, it requires a license review and a DFDR before
merge.

## Tooling

Development and CI tools (`cargo-audit`, `cargo-deny`, GitHub Actions) are not shipped with the
binary. Their licenses do not affect distributed artifacts.
