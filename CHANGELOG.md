# Changelog

All notable changes to DeviceForge are documented here. The format follows Keep a Changelog and
the project uses Semantic Versioning.

## [Unreleased]

### Added

- `deviceforge evidence` for sanitized hardware-validation reports (USB/ADB state, protocol
  claims, redacted serial numbers).
- DeviceForge Decision Records (DFDRs) replace the generic ADR nomenclature; the decision log
  now lives in `docs/decisions/`.
- DeviceForge Desktop: Tauri 2 + React 19 + TypeScript + Vite application with dashboard, devices,
  device details, operations, firmware, activity, reports, settings, and about pages.
- Reusable `deviceforge-application` use-case layer shared by the desktop backend and available to
  the CLI.
- Background job manager with real progress, logs, results, errors, device locks, one-use flash and
  erase confirmation tokens, and cooperative cancellation.
- Windows NSIS installer target, application icon, dark/light theme, and Spanish/English i18n.
- Serial masking in cards, tables, job labels, and confirmation dialogs; USB and ADB live-change
  watcher; Vitest and Rust job-lock tests.
- Mobile-focused USB discovery: host PC hardware (webcams, card readers, hubs, Bluetooth adapters)
  is filtered from the desktop dashboard, device list, operations, reports, CLI detect, and evidence.
- Conservative MTP/PTP mobile candidates for known mobile vendors, shown as detection-only with
  guidance to enable USB debugging instead of silently disappearing.
- First read-only hardware validation on an Infinix X6870: MTP candidate detection, ADB
  devices/info, and ADB shell `getprop`. MediaTek preloader detection was observed; handshake,
  fastboot, transfer, and destructive operations remain pending.
- Advanced USB diagnostics toggle (off by default) that lists raw host USB hardware with a
  compatible/incompatible status for troubleshooting, plus a phone-troubleshooting checklist in
  Devices and Operations.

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
