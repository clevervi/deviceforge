# MediaTek BROM

- Protocol ID: `mtk-brom`
- Support: Experimental
- Validation: SIMULATED
- Hardware: HARDWARE_PENDING

## Scope

Detection and the initial BootROM handshake only.

Implemented:

- detection of BootROM `0e8d:0003`;
- detection of preloader IDs `0e8d:2000` and `0e8d:201c` (no protocol);
- opening the bulk interface;
- sending `0xa0`;
- requiring the documented `0x5a` response.

**Not implemented:** Download Agent upload, preloader protocol, BROM read/write commands, partition
access, memory dumps, or any persistent modification.

## USB

- VID: `0x0e8d`
- BROM PID: `0x0003`
- Preloader is detected but not opened by the handshake command.

## Commands

```bash
deviceforge mtk handshake
```

The command is read-only in this release: it negotiates the handshake and exits. The transport is
kept accessible in the session type for a future DA layer, but no such layer exists.

## Tests

- successful handshake and exact `0xa0` write;
- wrong response;
- timeout;
- closed transport;
- BootROM/preloader detection.

## Limitations

- Preloader uses a different protocol and is not supported.
- A Download Agent is chipset- and sometimes vendor-specific; no DA is bundled.
- The tool cannot read or write partitions in BROM mode.
- No physical-device validation has been performed.

## Hardware validation checklist

1. Owned MediaTek device in BootROM mode (not preloader).
2. `detect` identifies `0e8d:0003`.
3. `mtk handshake` returns `0x5a`.
4. Record chipset, cable/port, OS, and sanitized output.
5. Stop before any DA or write experiment unless a separate DFDR and recovery plan exist.

## References

- `mtkclient` (GPL-3.0, reference only): <https://github.com/bkerler/mtkclient>
- MediaTek BootROM terminology is public across service documentation and community research.
