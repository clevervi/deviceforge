# Desktop smoke test — 2026-12-07

This record covers the desktop application shell. It is **not** a phone validation record.
No Android device was connected; every phone-dependent flow remains `HARDWARE_PENDING`.

## Environment

| Item | Value |
|---|---|
| OS | Windows (x86_64) |
| WebView2 runtime | 158.0.4370.33 |
| Installer | `DeviceForge_0.1.0_x64-setup.exe` (NSIS, per-user) |
| Install location | `%LOCALAPPDATA%\DeviceForge` |
| Elevation | None required |
| ADB | Not installed; tool detection reported it as unavailable |
| Phone | None connected |

## Results

| Check | Result | Notes |
|---|---|---|
| Installer runs without administrator | Pass | Exit code 0; Start Menu shortcut created |
| Installed executable launches | Pass | Window titled `DeviceForge`; no console window |
| Dashboard uses real USB discovery | Pass | Host webcam, card reader, and generic USB device excluded; zero compatible mobile devices shown |
| Host PC hardware excluded | Pass | Webcam, card reader, and generic USB device were not rendered as devices |
| Empty device states | Pass | ADB list explicit when the server is stopped |
| Devices page | Pass | Real VID/PID, masked serials, interface counts |
| Device details | Pass | Real interface descriptors, protocols empty state, masked serial |
| Operations page | Pass | Detection-only state for unsupported USB interfaces; no fake actions |
| Firmware inspection | Pass | 16-byte Android boot header detected; size and SHA-256 shown |
| Reports | Pass | Real database/USB/ADB data; sanitized evidence export opens native save dialog |
| Settings | Pass | ADB detected as unavailable; controls reflect it |
| USB diagnostics toggle | Pass | Off by default; enabling showed the host webcam as Not compatible while main views stayed empty |
| Phone troubleshooting checklist | Pass | Visible on Devices/Operations empty states with USB mode, debugging, tools, driver, and cable steps |
| Dark/light theme | Pass | Persisted between launches |
| Spanish/English | Pass | Navigation, page chrome, warnings, and empty states translated; canonical protocol metadata remains English |
| Uninstall | Pass | Exit code 0; executable and Start Menu shortcut removed |
| No console window | Pass | Release binary uses the Windows subsystem |
| No simulated devices or progress | Pass | Empty states and real host USB data only |

## Firmware artifact

A local 16-byte file beginning with `ANDROID!` was used. The application reported:

- Detected format: Android boot image
- Size: 16 B
- SHA-256: `d80058ccfc6f7d421b922898f3125f7ed85ea91bce8cbb3d891c715ffa35a1bb`

The artifact contains no user or device data and is not distributed.

## Pending

- Phone detection (ADB, fastboot, BROM, EDL) on physical hardware.
- Flash and erase confirmation against a real device.
- ADB start when Platform Tools are installed.
- Driver/WinUSB installation guidance on clean Windows systems.
- Code signing.
