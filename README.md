# DeviceForge

[![CI](https://github.com/clevervi/deviceforge/actions/workflows/ci.yml/badge.svg)](https://github.com/clevervi/deviceforge/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

DeviceForge is an open-source Rust platform for discovering mobile devices, identifying USB
interfaces, negotiating supported protocols, collecting diagnostics, and performing bounded
maintenance operations.

> **Status: 0.1.0 + desktop.** Detection, firmware inspection, ADB, fastboot, and the BROM/Sahara
> negotiation paths are implemented. Protocol behavior is covered by automated tests with
> simulated transports and a fake ADB server. A first **read-only** hardware validation was
> performed on an Infinix X6870: MTP candidate detection, ADB devices/info, ADB shell `getprop`,
> and MediaTek preloader detection passed. Fastboot, BROM handshake, file transfer, flash, and erase
> remain `HARDWARE_PENDING` in the [validation matrix](docs/validation-matrix.md).
>
> **DeviceForge Desktop** (Tauri 2 + React) is in `apps/desktop/`. It calls the Rust application
> layer directly, never shells out to the CLI, and uses no sample devices or fake progress.

DeviceForge is not a universal unlocking tool and does not claim universal device support. It
exposes only operations that exist in the source and are delimited in the
[compatibility matrix](docs/compatibility-matrix.md).

---

## Scope and safety

DeviceForge is intended **only for devices you own or are expressly authorized to service**.

The project does **not** implement and will not accept contributions for:

- Factory Reset Protection (FRP) or Activation Lock bypass.
- Anti-theft protection evasion.
- IMEI modification or substitution.
- License, authentication, or authorization circumvention.
- Access using credentials or keys that do not belong to the operator.
- Destructive operations without explicit confirmation.

Destructive fastboot operations (`flash`, `erase`, and every `oem` command) require an exact
confirmation token, unless `--yes` is supplied by an operator who has verified ownership and
authorization. `--dry-run` validates and reports the plan without opening a device.

Read [SECURITY.md](SECURITY.md) before reporting a vulnerability.

---

## What works

| Area | Status | Notes |
|---|---|---|
| USB discovery and device database | `IMPLEMENTED` | Mobile device model, 28 vendors / 74 rules, overlays, generic interface fallback; host PC hardware excluded |
| MTP/PTP mobile candidate | `IMPLEMENTED` | Known-vendor MTP detection, detection-only; hardware-validated on Infinix X6870 |
| Protocol probing | `IMPLEMENTED` | Fastboot, ADB, MediaTek BROM/preloader, Qualcomm EDL, Samsung Download, Apple DFU/recovery |
| Firmware inspection | `IMPLEMENTED` | Header detection plus streaming SHA-256; no hardware required |
| Operation security policy | `IMPLEMENTED` | Risk classes, confirmation tokens, dry-run, non-interactive refusal |
| Sanitized evidence reports | `IMPLEMENTED` | USB/ADB state, protocol claims, redacted identifiers |
| Desktop GUI | `IMPLEMENTED` | Tauri 2 + React; typed IPC, no sample devices, no fake progress |
| ADB | `SIMULATED` | Local server integration, shell v2, push/pull; fake-server tests; devices/info/shell partially validated on Infinix X6870 |
| Fastboot | `SIMULATED` | Native framing, streaming download, flash/erase/reboot/OEM; mock-transport tests |
| MediaTek BROM | `SIMULATED` | Detection and `0xa0 -> 0x5a` handshake only; **no Download Agent upload**; preloader detection validated on Infinix X6870 |
| Qualcomm EDL | `SIMULATED` | Detection, Sahara hello, first request report; **no Firehose programming** |
| Samsung Download/Odin | `SIMULATED` | Detection only; **no Odin flashing or PIT parsing** |
| Apple DFU/recovery | `SIMULATED` | Detection only; **no restore or firmware upload** |

`IMPLEMENTED` means the behavior is exercised by automated tests that do not require hardware.
`SIMULATED` means the protocol was validated only against a simulated transport or fake server.
`HARDWARE_PENDING` means no physical device validation has been recorded. See
[docs/validation-matrix.md](docs/validation-matrix.md).

---

## Architecture

DeviceForge is a Cargo workspace. Protocol crates own their wire logic and do not depend on the
CLI or on each other.

```
crates/
  core/                  Device model, protocol contracts, transport trait, errors, firmware
  transports/            Pure-Rust USB through nusb (no libusb, no C toolchain)
  discovery/             USB scan, TOML device database, protocol registry, discovery pipeline
  protocols/
    adb/                 Official local ADB server integration
    fastboot/            Native fastboot framing and USB session
    mtk/                 MediaTek BROM detection and handshake
    qualcomm/            Qualcomm EDL / Sahara negotiation
    samsung/             Samsung Download detection only
    apple/               Apple DFU / recovery detection only
  security/              Risk, confirmation, dry-run policy
  diagnostics/           Environment report and ADB property collection
  operations/            Guarded flash/erase workflows
  application/           Use-case layer for the desktop backend (same engine as the CLI)
  testing/               Mock transport, fixtures, fake TCP server (not published)
  cli/                   `deviceforge` command-line interface
apps/desktop/            Tauri 2 + React 19 desktop application
data/devices.toml        Embedded device database
docs/                    Architecture, DeviceForge Decision Records (DFDRs), protocols, matrices
```

Protocol wire logic is written against the `ByteTransport` trait, so it can be tested with an
in-memory transport. USB access uses [`nusb`](https://github.com/kevinmehall/nusb), not libusb;
this keeps the dependency graph permissive and removes a C toolchain.

More detail: [docs/architecture.md](docs/architecture.md).

---

## DeviceForge Desktop

DeviceForge Desktop is the primary interface for end users. It is a native Tauri window with:

- Dashboard with real USB, ADB, database, device, and protocol state. Only devices that match the
  mobile device database or a compiled protocol are shown; PC webcams, hubs, card readers, and
  Bluetooth adapters are filtered out. Known mobile vendors in MTP/PTP mode appear as
  detection-only candidates with USB-debugging guidance.
- Devices and device details with real USB interfaces and masked serials.
- Operations wizard with file pickers and one-use confirmation tokens for flash/erase.
- Firmware inspection by drag-and-drop or file picker, with SHA-256 verification.
- Live Activity jobs with real progress, phases, logs, results, and safe cancellation.
- A close guard warns before closing during an active operation.
- Reports with sanitized evidence export.
- Dark/light themes and Spanish/English UI.
- An advanced USB diagnostics view (off by default) and a “Phone not showing up?” checklist.
- Serial numbers masked in every rendered path, including job labels.

The GUI **does not execute `deviceforge.exe` as a subprocess** and does not implement protocols in
JavaScript. It invokes typed Tauri commands backed by `crates/application` and the existing Rust
engine. See [docs/desktop.md](docs/desktop.md) and
[DFDR-0008](docs/decisions/DFDR-0008-desktop-application.md).

Development:

```bash
cd apps/desktop
npm install
npm run tauri dev
```

Windows installer build:

```bash
cd apps/desktop
npm run build
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc
```

The installer is emitted as an NSIS `.exe` under
`apps/desktop/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`. The installer is
per-user and unsigned; signing is a release prerequisite. A first read-only MTP/ADB lane is
validated on Infinix X6870; fastboot, BROM handshake, transfer, flash, and erase remain
`HARDWARE_PENDING`.

## Requirements

- For the desktop app: the installer bundles the runtime. Node.js and Rust are needed only to build
  from source.
- Rust 1.85 or newer (stable).
- **Windows:** the vendor-specific interface (fastboot, BROM, EDL) must be bound to **WinUSB**
  (for example with [Zadig](https://zadig.akeo.ie/)). ADB uses the Google ADB driver/server.
- **Linux:** udev rules granting your user access to the relevant USB devices. Do not run the
  whole tool as root.
- **macOS:** no driver installation is normally required.
- Optional: the official `adb` server for ADB commands (`adb start-server`).

DeviceForge itself has no libusb or C dependency.

---

## Build and install (CLI)

```bash
cargo build --release
./target/release/deviceforge --help
```

Install the binary into Cargo's bin directory:

```bash
cargo install --path crates/cli
```

Run the quality gate locally:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Windows PowerShell equivalents and more details: [docs/building.md](docs/building.md).

---

## Quick start

```bash
deviceforge detect
deviceforge protocols
deviceforge doctor
deviceforge evidence --output evidence.json
deviceforge --json detect
```

Typical output:

```
BUS:ADDR    USB ID     MODES       PROFILE                           PRODUCT          PROTOCOLS
1.4:004     18d1:4ee0  fastboot    Google Pixel / Nexus (Android)    Pixel 7          fastboot
```

If an Android device exposes the standard ADB or fastboot interface but its commercial model is
not in the database, DeviceForge uses a generic profile. Add the model to the database without
recompiling — see [docs/device-database.md](docs/device-database.md).

`detect` is mobile-focused. Host hardware such as webcams, card readers, hubs, and Bluetooth
adapters is filtered out; only devices with a device-database profile or a compiled protocol match
are listed.

---

## ADB

ADB commands require the official local server and an authorized device.

```bash
deviceforge adb devices
deviceforge adb connect 192.168.1.20:5555
deviceforge adb disconnect 192.168.1.20:5555
deviceforge adb info
deviceforge adb shell getprop ro.product.model
deviceforge adb push ./file.bin /sdcard/
deviceforge adb pull /sdcard/file.bin ./downloads/
deviceforge adb reboot bootloader
```

- Multiple devices: pass `--serial <SERIAL>`.
- The client honors `ANDROID_ADB_SERVER_ADDRESS` and `ANDROID_ADB_SERVER_PORT`.
- DeviceForge deliberately does **not** reimplement ADB RSA authentication. The local server owns
  keys and pairing state. See [DFDR-0004](docs/decisions/DFDR-0004-adb-local-server.md).

---

## Fastboot

```bash
deviceforge fastboot devices
deviceforge fastboot getvar product
deviceforge fastboot getvar max-download-size
deviceforge fastboot flash boot ./boot.img
deviceforge fastboot erase cache
deviceforge fastboot reboot bootloader
deviceforge fastboot oem device-info
```

Flash safety path:

1. Validate the partition name and inspect the image by header.
2. Compute SHA-256 and show it.
3. Require the exact confirmation token `FLASH <partition>` (or `--yes` after verifying authorization).
4. Open the device, query `max-download-size`, and refuse oversized images.
5. Stream the image without loading it into memory.

Preview without touching hardware:

```bash
deviceforge fastboot flash boot ./boot.img --dry-run
deviceforge fastboot erase cache --dry-run
```

`--yes` is an explicit authorization assertion, not a convenience shortcut. Use it only after
verifying device ownership and the exact operation.

---

## Firmware inspection

```bash
deviceforge firmware info ./super.img
deviceforge firmware verify ./boot.img <64-hex-sha256>
```

Detection is based on file headers, not extensions. Supported signatures include Android sparse,
Android boot, OTA payload, ext4, GPT, ELF, gzip, tar, and zip.

---

## Experimental protocol boundaries

### MediaTek BROM

```bash
deviceforge mtk handshake
```

Detects `0e8d:0003`, opens the interface, sends `0xa0`, and requires `0x5a`. It does **not**
upload a Download Agent, read partitions, or write anything. Preloader is detected but its
protocol is not implemented.

### Qualcomm EDL / Sahara

```bash
deviceforge edl hello
```

Opens `05c6:9008`, performs the Sahara hello exchange, and reports the first request (usually
`READ_DATA` for a Firehose image). It does **not** upload an image or run Firehose.

### Samsung and Apple

Detection is exposed through `detect` and `protocols`. Odin flashing, PIT parsing, Apple restore,
and firmware upload are not implemented. See the protocol notes under [docs/protocols](docs/protocols).

---

## Device database

The embedded database covers the most common Android vendors and special service modes. It is a
starting point, not a claim of universal support. Overlays can be placed in:

- Windows: `%APPDATA%\deviceforge\devices.d\*.toml`
- Linux/macOS: `~/.config/deviceforge/devices.d/*.toml`

Or passed with `--db path/to/file.toml`.

```bash
deviceforge db validate
deviceforge db list
deviceforge db path
```

Schema and contribution guidance: [docs/device-database.md](docs/device-database.md).

---

## Testing and validation

The project distinguishes three levels:

- **IMPLEMENTED:** behavior is implemented and covered by automated tests that do not need hardware.
- **SIMULATED:** protocol behavior is verified only against a mock transport or fake server.
- **HARDWARE_PENDING:** no physical device validation has been recorded.

Test layers include unit, integration, simulated protocol, discovery, error/disconnection,
compatibility, security, and regression tests. See [docs/testing.md](docs/testing.md) and the
[validation matrix](docs/validation-matrix.md).

A first read-only validation was recorded on an Infinix X6870 (MTP detection, ADB devices/info,
ADB shell `getprop`, MediaTek preloader detection). The remaining lanes are tracked in
[docs/hardware-validation.md](docs/hardware-validation.md). Contributions of hardware validation
results are welcome when accompanied by a reproducible procedure and sanitized evidence.

---

## Roadmap

- **0.1:** Rust workspace, discovery, ADB, fastboot, BROM/Sahara negotiation, security, CLI, CI.
- **Desktop:** Tauri 2 + React application, shared application use-case layer, Windows installer.
- **0.2:** Hardware validation (first read-only lane recorded), signed installer, Samsung Odin
  research spike, MTK Download Agent research spike.
- **0.3:** Qualcomm Firehose research spike, partition backup, richer compatibility data.
- **1.0:** Stable public API, plugin boundary, signed releases, broad hardware matrix.

Detailed acceptance criteria: [docs/roadmap.md](docs/roadmap.md).

---

## Documentation

- [Architecture](docs/architecture.md)
- [Technology evaluation](docs/research/technology-evaluation.md)
- [DeviceForge Decision Records (DFDRs)](docs/decisions/)
- [Protocol notes](docs/protocols/)
- [Validation matrix](docs/validation-matrix.md)
- [Compatibility matrix](docs/compatibility-matrix.md)
- [Desktop application](docs/desktop.md)
- [Desktop smoke test](docs/desktop-smoke-test.md)
- [Hardware validation program](docs/hardware-validation.md)
- [Infinix X6870 validation report](docs/reports/2026-12-07-infinix-note-50s-hardware.md)
- [Windows code signing](docs/signing.md)
- [Governance](GOVERNANCE.md)
- [Testing strategy](docs/testing.md)
- [Hardware evidence reports](docs/evidence.md)
- [Building and installation](docs/building.md)
- [GitHub publishing](docs/github-publishing.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Changelog](CHANGELOG.md)
- [Progress report 0.1.0 (Spanish)](docs/reports/2026-12-07-v0.1.0.md)

---

## License

DeviceForge is dual-licensed under **MIT OR Apache-2.0**. You may choose either license.

Third-party dependencies are audited through `cargo-deny`. The desktop stack includes unmodified
MPL-2.0 crates from the Tauri/webview ecosystem; no GPL or AGPL code is linked. Reference projects
used for protocol research (mtkclient, edl, Heimdall, libimobiledevice) are **not** linked or
copied; see [THIRD_PARTY.md](THIRD_PARTY.md) and
[DFDR-0002](docs/decisions/DFDR-0002-license-and-dependencies.md).

---

## Disclaimer

Flashing firmware is inherently risky. DeviceForge validates inputs and requires explicit
confirmation, but it cannot guarantee that a firmware image matches a device or that a device is
recoverable. You are responsible for ownership, authorization, backups, and the consequences of
the operations you run.
