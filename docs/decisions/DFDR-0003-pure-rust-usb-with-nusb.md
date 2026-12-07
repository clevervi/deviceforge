# DFDR-0003: Pure-Rust USB with nusb

- Status: Accepted
- Date: 2026-12-07

## Context

The prototype used `rusb`/libusb. That works, but adds a C toolchain, static libusb linking, and
LGPL-2.1 compliance questions for binary distributions. We need enumeration, interface claiming,
bulk transfers, timeouts, and cross-platform support.

## Decision

Use `nusb` 0.2.x:

- pure Rust, MIT OR Apache-2.0;
- blocking API via `MaybeFuture::wait`;
- Windows WinUSB, Linux usbfs, macOS IOKit;
- explicit interface claiming and endpoint transfer APIs.

The transport wraps `nusb` and exposes only `ByteTransport` plus a small session info type to
protocol crates. Protocol crates never import `nusb`.

## Consequences

- No C compiler is needed to build DeviceForge.
- License compliance is simpler.
- Windows still needs WinUSB; this is an OS/driver requirement, not a libusb consequence.
- `nusb` is younger than libusb; API changes are possible. The version is pinned in the workspace.
- The IN transport must handle short packets, packet-size rounding, and pending bytes itself.
