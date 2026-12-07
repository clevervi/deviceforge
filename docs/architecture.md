# Architecture

## Goals

DeviceForge is designed to make protocol claims auditable:

1. Each protocol is a separate crate with an explicit, bounded scope.
2. Wire logic is independent of USB and can be tested with an in-memory transport.
3. Discovery never writes to a device.
4. Destructive operations pass through one security policy and one guarded workflow.
5. Validation status is published, not inferred from the amount of code.

## Workspace

```
crates/
  core/          Contracts, device model, errors, progress, firmware inspection
  transports/    USB enumeration and bulk transport (nusb)
  discovery/     Device database, protocol registry, discovery pipeline
  security/      Risk classes, confirmation and dry-run policy
  operations/    Guarded flash/erase workflows
  diagnostics/   Environment report and ADB property collection
  testing/       Mock transport, fixtures, scripted TCP server (publish = false)
  protocols/
    adb/         Local ADB server client
    fastboot/    Native fastboot protocol and USB session
    mtk/         MediaTek BROM handshake
    qualcomm/    Qualcomm EDL / Sahara negotiation
    samsung/     Samsung Download detection
    apple/       Apple DFU/recovery detection
  cli/           `deviceforge` binary
```

Dependency direction:

```
cli ──> operations ──> fastboot ──> transports ──> core
 │          │              │
 │          └──> security  └──> core
 ├──> diagnostics ──> discovery ──> protocols ──> core
 ├──> discovery
 └──> protocols
```

No protocol crate depends on another protocol crate. `discovery` is the composition point.

## Core contracts

### ByteTransport

```rust
pub trait ByteTransport {
    fn write_all(&mut self, data: &[u8]) -> Result<()>;
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize>;
    fn read_exact(&mut self, buffer: &mut [u8]) -> Result<()>; // default helper
}
```

The fastboot, MTK, and Sahara wire state machines are generic over this trait. `testing` provides
`MockTransport`, including scripted timeouts and disconnections.

### ProtocolDriver

```rust
pub trait ProtocolDriver: Send + Sync {
    fn metadata(&self) -> &'static ProtocolMetadata;
    fn probe(&self, device: &DeviceDescriptor) -> Option<ProbeMatch>;
}
```

`probe` is pure descriptor inspection. It must not open, claim, or write to a device. Concrete
sessions are exposed by each protocol crate (`FastbootDevice`, `AdbClient`, `BromDevice`,
`SaharaDevice`).

### ProtocolMetadata

Metadata is a `'static` declaration of:

- stable protocol ID;
- human name and description;
- support level (`Implemented`, `Experimental`, `DetectionOnly`);
- validation level (`IMPLEMENTED`, `SIMULATED`, `HARDWARE_PENDING`);
- capabilities that actually exist;
- explicit limitations.

The CLI prints this metadata verbatim. Documentation tables are generated from the same claims.

### DeviceDescriptor

A read-only snapshot built by the USB transport:

- bus/location, address, port chain;
- VID/PID and USB class fields;
- manufacturer/product/serial strings when the OS exposes them;
- active configuration interfaces and endpoints when available.

On some Windows composite devices, cached interface summaries may be unavailable; the transport
makes a best-effort read-only open to read the active configuration. It never claims an interface
during discovery.

## USB transport

`nusb` is used instead of libusb/rusb:

- pure Rust, MIT/Apache-2.0;
- Windows, Linux, and macOS support;
- blocking API (`MaybeFuture::wait`) without an async runtime;
- no C toolchain or LGPL static-linking obligation.

`UsbBulkTransport` rounds IN requests to the endpoint packet size and keeps any extra bytes in a
pending queue. This is required because USB bulk IN completion can return a short packet and
because some protocols read small headers (1/8/48 bytes) over 512-byte endpoints.

Windows requires WinUSB for vendor-specific interfaces. Linux requires udev permissions. These
are documented operational prerequisites, not hidden fallbacks.

## Discovery pipeline

```
nusb list_devices
  └── DeviceDescriptor
        ├── DeviceDatabase::match_device  (exact PID > range > VID/interface)
        ├── DeviceDatabase::generic_match (ADB/fastboot interface fallback)
        └── ProtocolRegistry::probe_all   (protocol-specific detection)
              └── DiscoveredDevice { usb, profile, protocols, modes }
```

The database is additive: unknown Android devices still get a generic profile if they expose the
standard ADB or fastboot interface. The database improves naming and mode metadata; it is not a
gatekeeper for discovery.

Product views (desktop, CLI `detect`, evidence) filter `DiscoveredDevice` to entries with a
database profile or at least one compiled protocol match. This keeps host hardware such as
webcams, card readers, hubs, and Bluetooth adapters out of the mobile-device UI. The raw USB scan is
still used by diagnostics to report transport failures.

A device exposing the standard Still Image/PTP interface (`06/01/01`) and a vendor ID already
present in the mobile database receives the synthetic `generic-mtp` profile. It is shown as an
MTP-only mobile candidate, with no operations, so a phone in file-transfer mode is not silently
hidden. See [DFDR-0009](decisions/DFDR-0009-mtp-mobile-candidates.md).

## ADB boundary

ADB authentication is intentionally delegated to the official local server. DeviceForge connects
to `127.0.0.1:5037` (configurable), speaks the host protocol, and implements:

- `host:version`, `host:devices-l`;
- `host:transport:<serial>`;
- `shell,v2,raw:` with stdout/stderr/exit-code framing and plain `shell:` fallback;
- `sync:` SEND/RECV for push/pull;
- `reboot:<target>`.

This avoids duplicating RSA key management and preserves compatibility with the user's existing
authorized devices. It is a deliberate trade-off documented in DFDR-0004.

## Fastboot boundary

The fastboot implementation is native and does not call the Android SDK binary:

- USB interface `ff/42/03`;
- ASCII command ≤ 64 bytes;
- terminal responses `OKAY`, `FAIL`, `DATA`, `INFO`;
- streaming `download:<hex-size>` and `flash:<partition>`;
- `max-download-size` query, but no assumption that every bootloader implements it;
- partition-name validation before command interpolation.

Vendor extensions (`oem`, `getvar` variables, sparse support) are treated as optional. The tool
does not assume that a Pixel bootloader behaves like a Samsung or MediaTek bootloader.

## MediaTek and Qualcomm boundaries

Both crates expose only the part of the protocol that is implemented and tested:

- **MTK:** detection plus `0xa0 -> 0x5a` handshake. Download Agent upload, preloader protocol,
  partition read/write are absent.
- **Qualcomm:** detection plus Sahara hello and first request parsing. Firehose XML programming,
  image upload, and partition access are absent.

The session types keep the transport accessible for a future layer, but no unimplemented operation
is exposed through the CLI or library API.

## Samsung and Apple boundaries

Both crates are detection-only. They implement `ProtocolDriver::probe` and metadata. There is no
Odin session, PIT parser, Apple restore, or firmware upload. Their limitations are part of the
public metadata and are shown by `deviceforge protocols`.

## Security model

`Risk` has three levels: read-only, mutating, destructive. The policy is pure:

```rust
policy.authorize(Risk::Destructive, Confirmation::Missing) // error
policy.authorize(Risk::Destructive, Confirmation::Explicit) // execute
policy.authorize(Risk::Destructive, Confirmation::Missing) // dry-run -> DryRun
```

The CLI:

- displays the image path, size, and SHA-256 before a flash;
- requires the exact token `FLASH <partition>` or `ERASE <partition>`;
- treats every `fastboot oem` command as destructive;
- refuses destructive operations in non-interactive sessions unless `--yes` is supplied;
- skips device mutation under `--dry-run`.

The policy cannot verify ownership. `--yes` is an explicit operator assertion and prints a warning.

## Error model

`deviceforge_core::Error` separates:

- I/O and transport failures;
- timeouts;
- protocol violations;
- unsupported scope;
- device not found;
- invalid input;
- database errors;
- permission/confirmation/cancellation;
- file errors with path context.

The CLI uses `anyhow` for presentation only; library crates return typed errors.

## Desktop application

The primary user interface is `apps/desktop`, a Tauri 2 application with a React 19 renderer. It is
not a CLI wrapper: the Tauri backend calls `deviceforge-application` directly, and the application
crate composes the same discovery, diagnostics, security, operations, and protocol crates used by
the CLI.

```
React (TypeScript)
  | typed invoke() / event listeners
Tauri commands
  | application jobs, one-use flash/erase tokens, per-device locks
deviceforge-application
  | discovery / diagnostics / operations / protocols
Rust engine (nusb, ADB local server, fastboot, BROM, Sahara)
```

Long operations run on background threads. `JobManager` stores real status, phase, progress, logs,
result, and error. Fastboot and ADB transfers check a cooperative cancellation flag between
chunks. Flash and erase require a one-use token issued only after a visual confirmation dialog.
Concurrent operations on the same device are rejected by `DeviceLocks`.

The frontend receives only typed DTOs. It never opens USB devices, implements a protocol, or
fabricates sample devices. See [desktop.md](desktop.md) and
[DFDR-0008](decisions/DFDR-0008-desktop-application.md).

## Concurrency and runtime

The Rust engine is synchronous. USB transfers and ADB sockets are blocking. This keeps the protocol
state machines simple and avoids a runtime inside protocol code. The Tauri layer provides the
concurrency boundary: jobs run on dedicated threads and communicate through events, so the webview
thread never blocks on USB. The transport trait allows a future async or multi-device layer without
changing wire logic.

## Extending the system

To add a protocol:

1. Write a DeviceForge Decision Record (DFDR) describing scope, interface IDs, known deviations,
   and validation plan.
2. Create `crates/protocols/<name>` with a generic wire layer over `ByteTransport`.
3. Add a `ProtocolDriver` with metadata and descriptor-only `probe`.
4. Add mock-transport tests, including timeout and disconnect cases.
5. Register the driver in `discovery::registry`.
6. Add database rules only for observed USB IDs and interfaces.
7. Add CLI commands only for operations that are actually implemented.
8. Update the validation and compatibility matrices.
9. Do not mark hardware validation until a physical test is recorded.

See [DFDR-0005](decisions/DFDR-0005-protocol-scope-and-validation.md) for the non-negotiable rules.
