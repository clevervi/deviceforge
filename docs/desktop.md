# DeviceForge Desktop

DeviceForge Desktop is the graphical application. It is a real client of the Rust engine, not a
mock and not a CLI wrapper.

## Stack

- **Rust** for discovery, diagnostics, security, operations, USB, and protocols.
- **Tauri 2** for the native window, IPC, events, and installer.
- **React 19 + TypeScript + Vite** for the renderer.
- **Zustand** for small UI stores, **React Router** for navigation, **Lucide** for icons, and
  **Inter Variable** bundled locally for typography.

## Repository layout

```
apps/desktop/
  src/                 React app (pages, components, hooks, services, stores, i18n, styles)
  src-tauri/           Tauri backend and commands
  package.json
crates/application/    Reusable use-case layer used by the desktop backend
```

## Backend responsibilities

`deviceforge-application` composes the existing engine:

- `list devices` and `device details` from real USB discovery, filtered to mobile-relevant devices;
- dashboard system/ADB/database/protocol state with a mobile-relevant USB count;
- firmware inspection and SHA-256 verification;
- sanitized evidence export;
- ADB operations through the official local server;
- fastboot getvar/flash/erase/reboot;
- MediaTek handshake and Qualcomm Sahara hello;
- tool detection and ADB server start.

The Tauri layer adds:

- background jobs with real progress, logs, results, and errors;
- one-use confirmation tokens for flash and erase;
- per-device operation locks;
- cooperative cancellation for file transfers and fastboot downloads;
- a close guard that warns before interrupting active jobs;
- USB and ADB change notifications from a real polling watcher;
- serial masking in every rendered job label, table, card, and confirmation dialog;
- typed commands and events consumed by React.

ADB is never reimplemented in JavaScript. No frontend code opens a USB device.

## IPC surface

Queries:

| Command | Purpose |
|---|---|
| `get_app_version` | Application version |
| `get_dashboard` | System, USB, ADB, protocols, devices |
| `scan_devices` | Compatible mobile devices |
| `scan_all_usb` | Full raw USB inventory for advanced diagnostics |
| `get_device_details` | Interfaces and protocols for one device |
| `list_protocols` | Compiled protocol metadata |
| `get_doctor` | Environment diagnostics |
| `inspect_firmware` | Header detection and SHA-256 |
| `verify_firmware` | Compare a digest |
| `export_evidence` | Write sanitized JSON |
| `get_tools` | ADB/tool detection |
| `start_adb_server` | Start official ADB server |
| `list_adb_devices` | ADB devices |
| `list_jobs` / `cancel_job` | Job state |

Destructive operations:

| Command | Purpose |
|---|---|
| `prepare_flash` | Validate image/partition and issue a one-use token |
| `execute_flash` | Consume the token and start a real flash job |
| `prepare_erase` | Validate partition and issue a one-use token |
| `execute_erase` | Consume the token and start a real erase job |

Operations:

`start_fastboot_getvar`, `start_fastboot_reboot`, `start_adb_info`, `start_adb_shell`,
`start_adb_push`, `start_adb_pull`, `start_adb_reboot`, `start_mtk_handshake`, `start_edl_hello`.

Events:

- `job://update` — progress, phase, logs, status.
- `job://finished` — final status, result, error.
- `devices://changed` — USB topology or ADB device list changed.

The watcher polls real USB discovery and the official ADB server every two seconds. It emits only
when the signature changes and never fabricates entries.

## Jobs and concurrency

The Rust job manager creates a job, acquires an optional device lock, runs the operation on a
background thread, and emits events. Progress is derived from real `Reporter` updates. When a
protocol does not provide a reliable percentage, the UI shows the phase without inventing one.

Cancellation is cooperative: fastboot image upload and ADB push/pull check an atomic flag between
chunks. Operations that cannot stop safely do not expose a cancel button.

## UI pages

- **Dashboard:** real system/USB/ADB state, devices, protocols, recent jobs, quick actions.
- **Devices:** USB and ADB lists, live refresh, masked serials, details.
- **Device details:** identity, interfaces/endpoints, protocols, capabilities, limitations.
- **Operations:** device/protocol/operation wizard, file pickers, flash/erase confirmation dialog,
  ADB shell/push/pull, MediaTek handshake, Qualcomm hello.
- **Firmware:** drag/drop or file picker, header inspection, SHA-256 verification, use in operations.
- **Activity:** live jobs, progress, phases, logs, results, cancellation.
- **Reports:** environment diagnostics and sanitized evidence export.
- **Settings:** dark/light theme, Spanish/English, ADB server start, tool detection, privacy, and an
  advanced USB diagnostics toggle (off by default) that lists host hardware for troubleshooting
  without making it operable.
- **About:** version, license, scope, and architectural references.

Both **Devices** and **Operations** include a “Phone not showing up?” checklist with USB mode,
debugging authorization, Platform Tools, WinUSB, and cable guidance.

## Real-data rule

The application never creates sample devices, fake percentages, fake results, or buttons for
unimplemented operations. Empty states are explicit. Unimplemented protocols show a
detection-only message. Serial numbers are masked in cards, tables, job labels, and confirmation
dialogs; raw values stay inside the Rust boundary and the values required for an explicit action.

USB discovery is real, but product views are intentionally scoped: a device is shown only when it
matches the mobile device database or a compiled protocol probe (ADB, fastboot, MediaTek BROM,
Qualcomm EDL, Samsung Download, or Apple DFU/recovery). Webcams, card readers, hubs, Bluetooth
adapters, and other host PC hardware are not presented as devices.

A phone in standard MTP/PTP mode from a known mobile vendor is shown as an MTP-only candidate with
instructions to enable USB debugging. It is detection-only and cannot execute operations in that
mode.

## Build and installer

Development:

```bash
cd apps/desktop
npm install
npm run tauri dev
```

Production Windows build:

```bash
cd apps/desktop
npm run build
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc
```

The NSIS installer is emitted under `apps/desktop/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`.
On a machine with Visual Studio C++ Build Tools, omit `--runner cargo-xwin`. Without Visual Studio,
`cargo-xwin` also needs a COFF linker named `lld-link` (LLVM, or a copy of the MSVC toolchain's
`rust-lld.exe`); see [building.md](building.md).

## Validation

```bash
cd apps/desktop
npm run check
npm run test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --lib
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc
```

The frontend has Vitest coverage for formatting, byte units, and serial masking. The Tauri crate
has unit tests for job lifecycle, cancellation flags, per-device locks, and serial masking.

A Windows shell smoke test (installer, navigation, themes, language, firmware inspection, export
dialog, uninstall) is recorded in [desktop-smoke-test.md](desktop-smoke-test.md). It did not involve
a phone.

## Limitations

- No physical-device validation has been performed yet.
- Fastboot flash/erase are real operations but are `SIMULATED` in the current validation matrix.
- MediaTek DA, Qualcomm Firehose, Odin, and Apple restore are not implemented and are not shown as
  available operations.
- The application does not install WinUSB automatically; it explains the requirement and does not
  silently replace drivers.
- The installer is currently unsigned; signing is a release prerequisite for broad distribution.
  See [signing.md](signing.md).
- Canonical protocol capability and limitation metadata is shown in English; navigation, warnings,
  errors, and empty states are localized.
- A Windows smoke test covered launch, real USB discovery, navigation, light/dark themes, English/
  Spanish, native save dialog, firmware header inspection and SHA-256, per-user installation, and
  clean uninstallation. No phone was connected; phone-specific flows remain `HARDWARE_PENDING`.
