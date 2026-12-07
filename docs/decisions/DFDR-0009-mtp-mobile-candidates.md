# DFDR-0009: Conservative MTP/PTP mobile candidate detection

- Status: Accepted
- Date: 2026-12-07

## Context

DeviceForge filters host PC hardware out of the product views. A device is shown only when it
matches the mobile device database or exposes a compiled protocol. This removed webcams, card
readers, hubs, and Bluetooth adapters, but it also hid phones that are connected in MTP/PTP mode
and do not yet expose ADB or fastboot.

Hiding those phones makes the product look broken even when the phone is visible to Windows. The
fix must not reopen the host-hardware noise or imply that MTP is an operable maintenance mode.

## Decision

- Recognize the standard USB Still Image / PTP interface (`06/01/01`) as an MTP candidate.
- Only create a candidate when the vendor ID is already present in the mobile device database.
  This excludes arbitrary PTP cameras and PC hardware from unknown vendors.
- Represent the device with the synthetic profile `generic-mtp`, service mode `mtp`, confidence 30,
  and platform Android.
- Keep the candidate **detection-only**. It exposes no shell, flash, erase, reboot, or protocol
  operation.
- Show a specific MTP hint in Devices, Device Details, and Operations that explains how to enable
  USB debugging or boot into fastboot.
- Continue to require a database profile or a compiled protocol match for all other devices. Raw
  USB diagnostics remain an explicit, off-by-default Settings view.

## Consequences

- A phone in MTP mode is visible and explainable instead of silently disappearing.
- A PTP camera from a vendor that also makes phones could appear as an MTP candidate. It is clearly
  labelled as MTP-only and cannot be operated on, so the failure mode is a harmless guidance card.
- Apple PTP devices are excluded from this candidate because Apple support is limited to
  DFU/recovery detection; presenting an iPhone as Android MTP would be misleading.
- Vendor-specific MTP descriptors that do not use `06/01/01` are not inferred. They remain visible
  only through the advanced raw USB diagnostics until a descriptor is observed and documented.
- No hardware validation is claimed. The dispatch is covered by a synthetic descriptor test; the
  real-device path stays `HARDWARE_PENDING`.

## Validation

- Core test for `is_mtp()` and `ServiceMode::Mtp`.
- Discovery tests for the known-vendor candidate, unknown-vendor rejection, non-PTP rejection, and
  relevance filtering.
- `cargo test --workspace`, Clippy, fmt, desktop TypeScript/Vitest, and CI.

## Follow-up

- Capture a real Android MTP descriptor and record sanitized evidence.
- Add firmware or protocol support only after a separate decision record and hardware evidence.
