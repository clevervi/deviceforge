# DFDR-0007: Samsung and Apple detection only in 0.1

- Status: Accepted
- Date: 2026-12-07

## Context

Odin and Apple restore are large, vendor-specific protocols:

- Odin has framing, PIT, firmware containers, and model-specific behavior.
- Apple restore requires signed firmware, device-specific flows, and libimobiledevice-class
  functionality.
- Both domains are adjacent to anti-theft and activation mechanisms that DeviceForge excludes.

Implementing them without hardware validation would create unverifiable claims and safety risk.

## Decision

In 0.1:

- Samsung: detect Download mode (`04e8:685d`) and identify the protocol. Do not implement Odin
  flashing or PIT parsing.
- Apple: detect DFU (`05ac:1227`) and recovery (`05ac:1281`). Do not implement restore, firmware
  upload, or activation flows.
- Both crates expose `DetectionOnly` metadata and no session/write API.
- The CLI exposes detection through `detect` and `protocols`, not dedicated flash commands.

## Consequences

- The project is honest about incomplete vendor coverage.
- Adding Odin or restore requires a new DFDR, a hardware validation plan, and a security review.
- Users needing those operations must use vendor-approved tools.
- No Apple anti-theft or activation functionality is present or planned.
