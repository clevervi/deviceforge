# Validation matrix

This document distinguishes implementation, simulation, and physical validation. A feature is not
"working on hardware" unless a physical-device test has been executed and recorded.

## Status definitions

| Status | Meaning |
|---|---|
| `IMPLEMENTED` | Behavior exists and is covered by automated tests that do not require a phone. |
| `SIMULATED` | Protocol behavior is verified only against a mock transport, fixture, or fake server. |
| `HARDWARE_PENDING` | No physical-device validation has been recorded. |

## Current matrix

| Capability | Implementation | Validation | Hardware |
|---|---|---|---|
| Device model and USB helpers | Implemented | `IMPLEMENTED` (unit tests) | Not applicable |
| USB enumeration and bulk transport | Implemented | `SIMULATED` (host USB access; no phone test) | `HARDWARE_PENDING` |
| Device database and overlays | Implemented | `IMPLEMENTED` (unit + integration tests) | Not applicable |
| Protocol probing and generic fallback | Implemented | `IMPLEMENTED` (fixtures) | Not applicable |
| Firmware header detection and SHA-256 | Implemented | `IMPLEMENTED` (fixtures) | Not applicable |
| Security policy and confirmation | Implemented | `IMPLEMENTED` (unit tests) | Not applicable |
| Flash/erase planning and dry-run | Implemented | `IMPLEMENTED` (unit tests) | Not applicable |
| Sanitized evidence report | Implemented | `IMPLEMENTED` (redaction test + host smoke) | Not applicable |
| Desktop frontend and IPC | Implemented | `IMPLEMENTED` (typed IPC, real USB scan filtered to mobile devices, no sample devices) | `HARDWARE_PENDING` |
| Desktop installer | Implemented | `IMPLEMENTED` (Windows NSIS install/launch/uninstall smoke test) | `HARDWARE_PENDING` |
| MTP/PTP mobile candidate | Implemented | `IMPLEMENTED` (known-vendor descriptor test + real MTP device) | Validated 2026-12-07: Infinix X6870 (MTP detection; [report](reports/2026-12-07-infinix-note-50s-hardware.md)) |
| ADB local-server client | Implemented | `SIMULATED` (fake ADB server) | Partial 2026-12-07: Infinix X6870 (devices/info; [report](reports/2026-12-07-infinix-note-50s-hardware.md)) |
| ADB network connect/disconnect | Implemented | `SIMULATED` (fake ADB server) | `HARDWARE_PENDING` |
| ADB shell v2 stdout/stderr/exit code | Implemented | `SIMULATED` (fake server frames) | Validated 2026-12-07: Infinix X6870 (read-only `getprop`) |
| ADB push/pull | Implemented | `SIMULATED` (fake sync server) | `HARDWARE_PENDING` |
| Fastboot command framing | Implemented | `SIMULATED` (mock transport) | `HARDWARE_PENDING` |
| Fastboot streaming download/flash | Implemented | `SIMULATED` (mock transport) | `HARDWARE_PENDING` |
| Fastboot erase/reboot/OEM | Implemented | `SIMULATED` (mock transport) | `HARDWARE_PENDING` |
| MediaTek BROM detection | Implemented | `SIMULATED` (fixtures) | Partial 2026-12-07: Infinix X6870 preloader `0e8d:201c`; handshake pending |
| MediaTek BROM handshake | Implemented | `SIMULATED` (mock transport) | `HARDWARE_PENDING` |
| MediaTek Download Agent | **Not implemented** | — | — |
| Qualcomm EDL detection | Implemented | `SIMULATED` (fixtures) | `HARDWARE_PENDING` |
| Qualcomm Sahara hello/request | Implemented | `SIMULATED` (mock transport) | `HARDWARE_PENDING` |
| Qualcomm Firehose | **Not implemented** | — | — |
| Samsung Download detection | Implemented | `SIMULATED` (fixtures) | `HARDWARE_PENDING` |
| Samsung Odin flashing / PIT | **Not implemented** | — | — |
| Apple DFU/recovery detection | Implemented | `SIMULATED` (fixtures) | `HARDWARE_PENDING` |
| Apple restore / firmware upload | **Not implemented** | — | — |

## Test evidence

At 0.1.0 the suite includes unit and integration tests across the workspace:

- protocol framing, INFO/FAIL/DATA handling, download streaming, command limits;
- ADB version/devices/shell v2/sync push/sync pull and server failures;
- MTK handshake success, wrong response, timeout, disconnection;
- Qualcomm hello, request parsing, wrong command, truncation, timeout;
- discovery database matching, overlays, generic fallback, malformed overlays;
- security policy and dry-run behavior;
- firmware signatures and checksum size validation;
- desktop job lifecycle, cancellation flags, device locks, serial masking, and formatting helpers.

Run:

```bash
cargo test --workspace
```

CI runs formatting, Clippy with warnings denied, the full test suite, release build, `cargo audit`,
and `cargo deny`. CI passing is **not** hardware validation.

## Physical validation plan

Each row must be completed with a real device, a reproducible procedure, and sanitized evidence.

| Vendor / protocol | Device / model | Mode | Procedure | Result | Date | Evidence |
|---|---|---|---|---|---|---|
| Google / fastboot | — | Bootloader | `detect`, `getvar product`, `getvar max-download-size` | Pending | — | — |
| Google / ADB | — | Android | `adb devices`, `adb info`, shell, push/pull | Pending | — | — |
| Samsung / detection | — | Download | `detect` identifies `04e8:685d` | Pending | — | — |
| Xiaomi / fastboot | — | Bootloader | `detect`, `getvar product` | Pending | — | — |
| OnePlus / ADB + fastboot | — | Android/bootloader | `detect`, `adb info`, `getvar` | Pending | — | — |
| Motorola / fastboot | — | Bootloader | `detect`, `getvar` | Pending | — | — |
| Sony / fastboot | — | Bootloader | `detect`, `getvar` | Pending | — | — |
| MediaTek / BROM | — | BROM | `detect`, `mtk handshake` | Pending | — | — |
| Qualcomm / EDL | — | EDL 9008 | `detect`, `edl hello` | Pending | — | — |
| Apple / DFU | — | DFU | `detect` identifies `05ac:1227` | Pending | — | — |

### Evidence rules

- Do not publish serial numbers, IMEI, activation state, or personal data.
- Record OS, tool version, device model, mode, exact command, and sanitized output.
- A screenshot alone is not sufficient; include the text output and a hash of the tool binary if
  possible.
- A failed test is valuable: record the error, not a workaround that hides it.
- Never mark hardware validation for a different model with the same SoC.

## Known limitations

- USB interface summaries differ by OS and driver; detection may rely on VID/PID in some cases.
- Windows vendor interfaces require WinUSB.
- ADB requires the official local server.
- Fastboot vendor extensions are not normalized.
- MTK preloader and DA, Qualcomm Firehose, Odin, and Apple restore are absent by design.
