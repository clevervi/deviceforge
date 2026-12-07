# DFDR-0002: MIT OR Apache-2.0 and dependency policy

- Status: Accepted
- Date: 2026-12-07

## Context

The project will be public and may be embedded in commercial workflows. The protocol research
landscape contains GPL tools (mtkclient, edl, Heimdall) and LGPL libraries (libimobiledevice,
libusb). Linking or copying those implementations would constrain the project's license.

## Decision

- License first-party code under **MIT OR Apache-2.0**.
- Use `nusb` (MIT/Apache) instead of libusb.
- Do not copy code from GPL/LGPL reference projects. Use public protocol documentation and
  independently written implementations.
- Enforce an allowlist with `cargo-deny`.
- Keep `Cargo.lock` in the repository for the binary.

Allowed licenses include MIT, Apache-2.0 (with the LLVM exception where required), BSD-2/3,
ISC, Zlib, Unicode-3.0, and MPL-2.0. MPL-2.0 is allowed for unmodified desktop/webview
dependencies (for example HTML/CSS parsing crates pulled by Tauri); their source remains available
and no MPL code is copied into first-party files. GPL, AGPL, SSPL, and unknown licenses remain
denied unless a new DFDR explicitly approves an exception.

## Consequences

- Downstream users can integrate DeviceForge without copyleft obligations.
- Some existing implementations cannot be ported directly, increasing research effort.
- `cargo-deny` must be updated deliberately when a dependency adds a new license.
- Reference projects must remain references; no code or binaries are vendored.
