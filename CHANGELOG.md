# Changelog

All notable changes to DeviceForge are documented here. The format follows Keep a Changelog and
the project uses Semantic Versioning.

## [Unreleased]

### Added

- `deviceforge evidence` for sanitized hardware-validation reports (USB/ADB state, protocol
  claims, redacted serial numbers).
- DeviceForge Decision Records (DFDRs) replace the generic ADR nomenclature; the decision log
  now lives in `docs/decisions/`.

## [0.1.0] - 2026-12-07

### Added

- Rust workspace with separate core, transport, discovery, protocol, security, diagnostics,
  operations, testing, and CLI crates.
- Pure-Rust USB transport using nusb, with no libusb or C toolchain dependency.
- Device database with 28 vendors and 74 USB rules, TOML overlays, validation, and generic
  Android interface fallback.
- Protocol registry and discovery pipeline.
- ADB local-server client: devices, network connect/disconnect, info, shell v2, push, pull, reboot.
- Native fastboot implementation: getvar, streaming download, flash, erase, reboot, OEM.
- Firmware header detection and streaming SHA-256.
- MediaTek BROM detection and `0xa0 -> 0x5a` handshake.
- Qualcomm EDL detection and Sahara hello / first-request negotiation.
- Samsung Download detection and Apple DFU/recovery detection.
- Risk-based security policy, exact confirmation tokens, `--yes`, and `--dry-run`.
- CLI commands: detect, protocols, doctor, db, adb, fastboot, firmware, mtk, edl.
- Mock transport, fixtures, scripted TCP server, and integration tests.
- Documentation: architecture, DeviceForge Decision Records (DFDRs), protocol notes, validation and
  compatibility matrices,
  roadmap, build and testing guides, publishing guide.
- GitHub Actions for formatting, Clippy, tests, release builds, RustSec audit, and license policy.

### Security

- Destructive operations require explicit confirmation.
- Non-interactive destructive operations are refused without `--yes`.
- ADB credentials are never read or copied by DeviceForge.
- GPL/LGPL reference implementations are not linked or copied.

### Validation

- Protocol behavior is SIMULATED only.
- Physical-device validation is HARDWARE_PENDING for all device protocols.
- No MediaTek Download Agent, Qualcomm Firehose, Samsung Odin, or Apple restore functionality is
  present.

[0.1.0]: https://github.com/clevervi/deviceforge/releases/tag/v0.1.0
