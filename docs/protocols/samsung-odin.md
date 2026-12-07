# Samsung Download / Odin

- Protocol ID: `samsung-odin`
- Support: Detection-only
- Validation: SIMULATED
- Hardware: HARDWARE_PENDING

## Scope

Detection and identification of Samsung Download mode.

Implemented:

- detection of `04e8:685d` as Download mode;
- metadata and CLI listing through `protocols` and `detect`.

**Not implemented:** Odin session setup, PIT parsing, firmware container parsing, flashing,
partition erase, or any Samsung-specific write command.

## Why detection only

Odin has device-specific framing, firmware containers, and PIT behavior. It also sits next to
security-sensitive service flows. Implementing it without hardware validation and a security
review would create unverifiable claims.

## Commands

There is no `deviceforge samsung flash` command. Use:

```bash
deviceforge detect
deviceforge protocols
```

## Tests

- Download mode ID detection;
- normal Samsung USB mode is not claimed as Odin;
- metadata is `DetectionOnly`.

## Limitations

- No Odin protocol.
- No PIT or firmware parsing.
- No partition operation.
- No physical-device validation.
- Vendor-approved tools may be required for actual service.

## Future work

An Odin implementation requires a new DFDR covering protocol research, firmware formats, safety
interlocks, hardware validation, and legal/security review.

## References

- Heimdall (GPL-3.0, reference only): <https://github.com/Benjamin-Dobell/Heimdall>
- Samsung service documentation and public USB ID databases.
