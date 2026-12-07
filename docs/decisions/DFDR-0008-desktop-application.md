# DFDR-0008: Desktop application with Tauri 2 and a shared application layer

- Status: Accepted
- Date: 2026-12-07

## Context

DeviceForge currently exposes a CLI. The product requirement is a professional desktop
application that a non-technical operator can install and use without a terminal. The GUI must use
the real discovery, diagnostics, security, and protocol implementations; it must not shell out to
`deviceforge.exe` or display sample devices.

## Decision

- Use **Tauri 2** for the native shell and IPC.
- Use **React 19 + TypeScript + Vite** for the renderer.
- Add `deviceforge-application` as a reusable use-case layer. The Tauri backend calls it directly;
  the CLI continues to use the same lower-level services.
- Keep USB, protocol, security, and operation logic in Rust. The frontend never implements a
  protocol or performs device I/O.
- Expose typed Tauri commands for queries and job starts, and Tauri events for progress, logs,
  completion, and USB change notifications.
- Run long operations on background threads. The UI never blocks on USB.
- Use one-use confirmation tokens for flash and erase. The token is stored in Rust after the
  visual confirmation dialog and consumed by the execution command.
- Use a per-device operation lock to prevent concurrent incompatible writes.
- Implement cooperative cancellation for file transfers and fastboot downloads; do not pretend
  that operations without safe cancellation can be cancelled.
- Build the primary distribution as a per-user Windows NSIS installer. Keep macOS/Linux packaging
  in the same Tauri project for future releases.

## Consequences

- The desktop app is a real client of the Rust engine, not a mock or a CLI wrapper.
- The frontend can evolve without reimplementing security or protocol code.
- The application layer and IPC surface become public contracts and need documentation and tests.
- Tauri adds webview/platform dependencies and a larger build matrix.
- Desktop dependencies include some MPL-2.0 crates (for example HTML/CSS parsing used by the
  webview ecosystem). They are unmodified and source-distributed; see the license policy update.
- Windows installers must be validated on clean Windows 10/11 machines before release.

## Validation

- `npm run check`, `npm run build`, `cargo check` for the Tauri crate, and `tauri build`.
- IPC commands are exercised by the running application; no synthetic device data is used.
- Hardware validation remains `HARDWARE_PENDING` and is tracked separately.
