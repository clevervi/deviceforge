# Testing strategy

## Principle

A test proves the behavior it actually exercises. Passing a unit test does not prove a physical
device works, and a simulated protocol is not hardware validation.

The project uses three public validation labels:

- **IMPLEMENTED:** implemented and tested without requiring hardware.
- **SIMULATED:** protocol behavior verified only with a mock transport or fake server.
- **HARDWARE_PENDING:** no physical-device evidence recorded.

## Layers

| Layer | Location | Purpose |
|---|---|---|
| Unit | `#[cfg(test)]` in each crate | Pure parsing, policy, formatting, validation |
| Protocol simulation | `deviceforge-testing::MockTransport` | Framing, state machines, timeouts, disconnects |
| ADB integration | `crates/protocols/adb/tests/wire.rs` | Length-prefixed host protocol, shell v2, sync |
| Discovery integration | `crates/discovery/tests/detection.rs` | Database, overlays, registry, generic fallback |
| Security | `crates/security` and `crates/operations` | Destructive confirmation, dry-run ordering |
| Evidence | `deviceforge-diagnostics` | Identifier redaction and JSON report structure |
| Desktop frontend | `apps/desktop` | TypeScript check, Vitest format/masking tests, Vite production build |
| Desktop backend | `apps/desktop/src-tauri` | Tauri commands, job lifecycle, locks, token commands, watcher |
| Desktop IPC | Manual smoke | Real commands invoked from the running app; no sample devices |
| Compatibility | Database fixtures and matrix tests | Known IDs and interface classes |
| Regression | Protocol tests for command length, framing, partition validation | Prevent silent protocol changes |

## Running

```bash
cargo test --workspace
cargo test -p deviceforge-fastboot
cargo test -p deviceforge-adb --test wire
cargo test -p deviceforge-discovery --test detection

cd apps/desktop
npm run check
npm run test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --lib
cargo check --manifest-path src-tauri/Cargo.toml
npx tauri build --no-bundle
```

Full quality gate:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit
```

## Mock transport

`deviceforge-testing::MockTransport` records writes and replays scripted reads:

```rust
let mut fb = Fastboot::new(MockTransport::from_responses(&[b"OKAY0.4"]));
assert_eq!(fb.getvar("version", &NullReporter)?, "0.4");
```

`ReadStep::Timeout` and `ReadStep::Closed` exercise error paths without sleeping or touching USB.

## Fake ADB server

`ScriptedServer::spawn_once` binds an ephemeral localhost port. ADB tests assert the exact
length-prefixed requests, then write `OKAY`, `FAIL`, payloads, shell v2 frames, or sync blocks.
This validates the client's wire behavior; it is still SIMULATED.

## What is not tested

- Physical USB enumeration on a specific phone.
- Vendor bootloader quirks and extensions.
- Windows WinUSB driver binding on a target machine.
- MTK Download Agent, Qualcomm Firehose, Odin, and Apple restore (not implemented).
- Real device disconnects in the middle of a flash.

## Adding tests

1. Put pure protocol logic behind `ByteTransport`.
2. Add a happy path, a malformed response, a timeout, and a disconnect.
3. Assert exact outgoing bytes where framing matters.
4. Keep tests deterministic; never require a sleep longer than a short timeout.
5. Update the validation matrix and protocol notes if the scope changes.

## Physical validation protocol

1. Use an owned or explicitly authorized device.
2. Record OS, DeviceForge version/commit, model, mode, command, and sanitized output.
3. Do not include serial numbers, IMEI, activation state, or personal data.
4. Prefer read-only commands first (`detect`, `getvar`, `adb info`).
5. Destructive tests require backup, a known-good firmware, and explicit authorization.
6. Mark only the tested model/protocol combination as hardware-validated.
7. A failure is evidence too; record it.

## CI

`.github/workflows/ci.yml` runs formatting, Clippy, tests, and a release build on Linux, Windows,
and macOS. `.github/workflows/security.yml` runs `cargo audit` and `cargo deny`. CI cannot validate
hardware and does not change hardware status.
