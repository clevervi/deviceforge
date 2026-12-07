# DeviceForge Decision Records (DFDRs)

DeviceForge Decision Records capture architectural decisions that affect multiple crates, public
contracts, protocol scope, licensing, or security. They are the project's decision log; the term
DFDR is specific to DeviceForge.

| DFDR | Title | Status |
|---|---|---|
| [DFDR-0001](DFDR-0001-rust-workspace-and-boundaries.md) | Rust workspace and protocol crate boundaries | Accepted |
| [DFDR-0002](DFDR-0002-license-and-dependencies.md) | MIT OR Apache-2.0 and dependency policy | Accepted |
| [DFDR-0003](DFDR-0003-pure-rust-usb-with-nusb.md) | Pure-Rust USB with nusb | Accepted |
| [DFDR-0004](DFDR-0004-adb-local-server.md) | ADB through the official local server | Accepted |
| [DFDR-0005](DFDR-0005-protocol-scope-and-validation.md) | Protocol scope and validation claims | Accepted |
| [DFDR-0006](DFDR-0006-destructive-operation-policy.md) | Destructive operation policy | Accepted |
| [DFDR-0007](DFDR-0007-samsung-apple-detection-only.md) | Samsung and Apple detection only in 0.1 | Accepted |
| [DFDR-0008](DFDR-0008-desktop-application.md) | Desktop application with Tauri 2 and a shared application layer | Accepted |
| [DFDR-0009](DFDR-0009-mtp-mobile-candidates.md) | Conservative MTP/PTP mobile candidate detection | Accepted |

New DFDRs use the next number and a short imperative title. A superseding DFDR must link the one it
replaces. Use the [template](TEMPLATE.md) as a starting point.
