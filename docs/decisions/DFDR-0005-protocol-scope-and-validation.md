# DFDR-0005: Protocol scope and validation claims

- Status: Accepted
- Date: 2026-12-07

## Context

Low-level device tools frequently overstate support: "supports all MediaTek" may mean only that a
USB ID is recognized, and "Qualcomm EDL" may mean only that a port opens. This destroys trust.

## Decision

Every protocol crate declares static `ProtocolMetadata` with:

- support level: `Implemented`, `Experimental`, or `DetectionOnly`;
- validation level: `IMPLEMENTED`, `SIMULATED`, or `HARDWARE_PENDING`;
- explicit capabilities;
- explicit limitations.

Rules:

- A capability may be listed only if a public function exists and is tested.
- `SIMULATED` means no physical device has validated the behavior.
- `HARDWARE_PENDING` must remain until a reproducible physical validation is recorded.
- Detection must not open or claim an interface.
- Unimplemented layers (MTK Download Agent, Qualcomm Firehose, Odin flashing, Apple restore) must
  not appear as capabilities or CLI commands.
- A new protocol requires a DFDR, tests, registry entry, documentation, and matrix updates.

## Consequences

- `deviceforge protocols` is the source of truth for scope.
- Documentation and tests must be updated together.
- Some useful work is deliberately hidden until it is real.
- Hardware validation requires a separate evidence process before status changes.
