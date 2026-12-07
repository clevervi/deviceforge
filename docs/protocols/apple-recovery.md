# Apple DFU / Recovery

- Protocol ID: `apple-recovery`
- Support: Detection-only
- Validation: SIMULATED
- Hardware: HARDWARE_PENDING

## Scope

Detection and mode identification.

Implemented:

- DFU `05ac:1227`;
- recovery `05ac:1281`;
- metadata and CLI listing through `protocols` and `detect`.

**Not implemented:** restore, firmware upload, device activation, pairing, backup, or any
iTunes/libimobiledevice-class operation.

## Security boundary

Activation Lock bypass, anti-theft evasion, and unauthorized restore are expressly out of scope.
No exploit, checkm8-style payload, or activation state manipulation is present.

## Commands

There is no `deviceforge apple restore` command. Use:

```bash
deviceforge detect
deviceforge protocols
```

## Tests

- DFU and recovery IDs map to the correct mode;
- normal iDevice USB mode is not claimed as DFU/recovery;
- metadata is `DetectionOnly`.

## Limitations

- No restore; use Apple-approved tools for authorized service.
- No signed firmware handling.
- No libimobiledevice linkage.
- No physical-device validation.

## Future work

A restore integration would require signed firmware, Apple tooling compatibility, explicit
authorization rules, a security review, and a hardware validation plan. It is not part of 0.1.

## References

- libimobiledevice (LGPL-2.1, reference only): <https://libimobiledevice.org/>
- Public Apple USB device IDs and DFU/recovery mode documentation.
