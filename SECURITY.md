# Security policy

## Supported versions

Security fixes are provided for the latest 0.1.x release. Pre-release/snapshot builds are not
supported.

## Reporting a vulnerability

Use **GitHub private vulnerability reporting** in the repository Security tab:

1. Do not open a public issue.
2. Include the affected version/commit, platform, reproduction steps, and impact.
3. Provide sanitized logs. Do not include serial numbers, IMEI, tokens, private keys, or personal
   data.
4. Allow time for triage and a coordinated fix.

If private reporting is unavailable, contact the maintainer through the GitHub profile
`clevervi` before disclosing publicly.

## In scope

- Memory-safety issues in first-party parsers (the workspace forbids `unsafe` in first-party code).
- Command injection, path traversal, or unsafe interpolation of device data.
- Bypass of destructive-operation confirmation or dry-run.
- Improper handling of USB/ADB errors that could cause an unintended write.
- Dependency vulnerabilities reachable through DeviceForge.
- Leakage of secrets or personal data by the tool.
- Unsafe defaults in release artifacts or CI.

## Out of scope

- Requests to bypass FRP, Activation Lock, anti-theft, IMEI protections, or licenses.
- Attacks requiring physical possession of an unlocked, authorized device.
- Third-party firmware, drivers, or tools.
- Social engineering or denial-of-service against third-party services.
- Reports that a specific model is not supported without hardware validation.

## Security design

- First-party crates forbid `unsafe_code`.
- Destructive operations require an exact confirmation token or explicit `--yes`.
- Non-interactive destructive operations are refused without `--yes`.
- `--dry-run` validates but never opens a device for mutation.
- Image size, partition names, and protocol packet lengths are validated before use.
- ADB authentication is delegated to the official local server; DeviceForge does not read or copy
  ADB private keys.
- GPL/LGPL reference implementations are not linked or copied.
- `cargo audit` and `cargo deny` run in CI.
- The desktop backend exposes typed Tauri commands; it never shells out to `deviceforge.exe` for
  device operations. Flash and erase require a one-use token after the visual confirmation dialog.
- Long operations run on background threads with per-device locks; the UI cannot open two
  incompatible writes on the same device.
- The desktop app does not install or replace USB drivers silently.

## Disclosure

Please do not publish details before a fix or coordinated disclosure date. Credit will be given
unless you request otherwise.
