# Technology evaluation

Date: 2026-12-07

This document records the Phase 0 investigation that led to the current architecture. It is a
decision record, not a claim that every alternative was exhaustively benchmarked.

## Requirements

- Detect USB devices and identify protocol interfaces across Windows, Linux, and macOS.
- Implement fastboot, MediaTek BROM, and Qualcomm Sahara framing directly.
- Integrate ADB without reimplementing its authentication.
- Keep destructive operations behind a testable security policy.
- Make protocol logic testable without hardware.
- Keep licensing compatible with a public open-source repository.
- Avoid paid cloud services.

## Language choice

| Option | Strengths | Weaknesses | Decision |
|---|---|---|---|
| Rust | Memory safety, strong typing, good USB/crates ecosystem, single binary, testable | Steeper contribution curve | **Selected** |
| Go | Simple concurrency, easy deployment | USB device access often needs cgo; protocol bit-level code less ergonomic | Rejected |
| Python | Fast prototyping, mtkclient/edl ecosystem | Packaging, runtime dependency, weaker type guarantees for a long-lived tool | Rejected |
| C/C++ | Maximum control, existing tools | Memory-safety risk in parsers, build complexity, harder safe abstractions | Rejected |

Rust is a good fit for binary protocol parsers and long-term maintenance. The workspace enforces
`unsafe_code = "forbid"` in first-party crates; `nusb` encapsulates platform unsafe code.

## USB backend

| Option | License | Build/runtime | Notes |
|---|---|---|---|
| `nusb` | MIT OR Apache-2.0 | Pure Rust, no libusb, blocking or async | **Selected** |
| `rusb` + libusb | MIT wrapper, LGPL-2.1 library | C dependency; static linking needs LGPL compliance | Rejected for 0.1 |
| Platform-specific WinUSB/usbfs/IOKit | Mixed | Large platform-specific surface | Rejected as premature |

`nusb` supports device listing, interface claiming, bulk transfers, timeouts, and hotplug. It
requires WinUSB on Windows just like libusb, so the driver prerequisite does not disappear. The
benefit is a smaller, permissive dependency graph and no C toolchain.

The transport layer does not leak `nusb` types into protocol crates. Protocols depend on the
`ByteTransport` trait from `deviceforge-core`.

## Protocol reuse evaluation

### ADB

The official ADB server already solves key storage, pairing, authorization, and transport
multiplexing. Reimplementing RSA authentication would add risk without improving the diagnostic
and maintenance scope. DeviceForge implements a typed host client over the local server and tests
it against a scripted fake server.

Source: AOSP ADB protocol documentation and server source (Apache-2.0).

### Fastboot

The AOSP fastboot protocol is small and publicly documented: two bulk endpoints, ASCII commands,
`OKAY`/`FAIL`/`DATA`/`INFO` responses, and a 64-byte command limit. A clean implementation is
practical and avoids depending on the platform-tools binary.

Source: AOSP `system/core/fastboot` protocol documentation (Apache-2.0).

### MediaTek BROM

`mtkclient` is a widely used GPL-3.0 implementation. It was consulted only for protocol concepts
and terminology. No code is copied or linked. DeviceForge implements only the initial handshake,
which is independently described by public tooling and logs.

Source: <https://github.com/bkerler/mtkclient> (GPL-3.0, reference only).

### Qualcomm EDL / Sahara

`edl` by bkerler and other public tools use GPL-3.0. The Sahara hello packet layout and command
IDs are documented in public research. DeviceForge implements only hello and request parsing.
Firehose is a separate future project requiring per-device XML and firmware validation.

Source: <https://github.com/bkerler/edl> (GPL-3.0, reference only).

### Samsung Odin

Heimdall is the best-known open implementation (GPL-3.0). Odin framing, PIT, and firmware formats
have meaningful device-specific variation. DeviceForge restricts 0.1 to USB ID detection and
documents Odin as pending.

Source: <https://github.com/Benjamin-Dobell/Heimdall> (GPL-3.0, reference only).

### Apple DFU / recovery

libimobiledevice and idevicerestore are LGPL-2.1. DeviceForge does not link them and does not
implement restore. Detection uses public USB IDs. Activation Lock bypass is explicitly out of
scope.

Source: <https://libimobiledevice.org/> (LGPL-2.1, reference only).

## License choice

First-party code is dual-licensed **MIT OR Apache-2.0**.

Reasons:

- permissive and familiar to Rust users and companies;
- no copyleft obligation for downstream integrations;
- all linked dependencies are permissive (verified with `cargo-deny`);
- no GPL/LGPL code is linked.

The evaluated GPL tools are references only. Their licenses do not propagate because no code,
headers, or binaries are incorporated.

## Dependency policy

- Prefer actively maintained crates with permissive licenses.
- Pin through `Cargo.lock` for the binary.
- Run `cargo audit` and `cargo deny check` in CI.
- Deny unknown registries and git sources by default.
- Review new dependencies in pull requests for license, maintenance, and unsafe surface.
- Avoid dependencies that require a paid service or a hosted account.

Current direct dependency groups:

| Group | Crates |
|---|---|
| Serialization | `serde`, `toml`, `serde_json` |
| CLI | `clap`, `anyhow`, `tracing-subscriber` |
| USB | `nusb` |
| Crypto/hash | `sha2`, `hex` |
| Errors/logging | `thiserror`, `tracing` |
| Tests | `tempfile` |

Configuration paths are resolved from `APPDATA`, `XDG_CONFIG_HOME`, or `HOME` with the standard
library; no path-helper crate is required.

## Risks

| Risk | Impact | Mitigation |
|---|---|---|
| No physical-device validation in 0.1 | Protocol code may not match every bootloader/vendor | Publish `HARDWARE_PENDING`; add a fixture-first hardware test plan |
| Windows WinUSB requirement | Fastboot/BROM/EDL may not open after driver changes | Detect and explain; never silently fall back |
| USB interface summaries vary by OS/driver | Detection may miss an interface on some Windows devices | Best-effort read-only configuration open; database VID/PID fallback; document |
| Vendor protocol extensions | `oem`, `getvar`, sparse behavior differ | Do not assume extensions; surface raw errors; compatibility matrix |
| ADB server availability | ADB commands fail without it | Clear error and documentation; no fake native fallback |
| Destructive mistakes | Data loss/brick | Pre-flight validation, SHA-256, exact token, dry-run, non-interactive refusal |
| License contamination | Legal risk | Clean-room protocol work, no GPL code, cargo-deny allowlist |
| Overclaiming | Loss of trust | Static metadata, validation matrix, tests required for every claim |
| Desktop dependency licenses | MPL-2.0 crates in the Tauri/webview tree | Allow MPL-2.0 for unmodified dependencies; no copied code; cargo-deny |

## Decision summary

- Rust workspace, one crate per protocol.
- `nusb` for USB; no libusb.
- ADB via the official local server.
- Fastboot, BROM handshake, and Sahara negotiation implemented natively.
- Samsung and Apple detection only.
- MIT OR Apache-2.0.
- Validation status is part of the public API and documentation.
