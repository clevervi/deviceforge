# Qualcomm EDL / Sahara

- Protocol ID: `qualcomm-edl`
- Support: Experimental
- Validation: SIMULATED
- Hardware: HARDWARE_PENDING

## Scope

Detection and Sahara hello negotiation. No Firehose.

Implemented:

- detection of `05c6:9008`;
- opening the bulk interface;
- reading the 48-byte `SAHARA_HELLO`;
- validating command and length;
- sending the host `SAHARA_HELLO_RESPONSE`;
- parsing the first request (`READ_DATA`, `EXECUTE`, `DONE`, `CMD_READY`, `END_IMAGE_TX`, other).

**Not implemented:** uploading a Firehose programmer, XML programming, partition read/write,
memory debug, reset, or any persistent modification.

## Packet layout

Hello (48 bytes, little-endian):

| Offset | Field |
|---|---|
| 0 | command (`0x01`) |
| 4 | length |
| 8 | version |
| 12 | version minimum |
| 16 | max command length |
| 20 | mode |
| 24 | reserved (6 × u32) |

Host response: command `0x02`, length 48, version 2, minimum 1, max command length `0x4000`,
mode 0.

Request header: command and length; `READ_DATA` body contains image ID, offset, and length.

## Commands

```bash
deviceforge edl hello
```

The command reports the requested image (normally a `prog_firehose_*.elf`) and exits without
sending it.

## Tests

- hello + `READ_DATA` parsing;
- mode decoding;
- request timeout after a valid hello;
- wrong hello command;
- truncated request;
- `DONE` / `CMD_READY` / other commands.

## Limitations

- Firehose needs per-device XML and a signed/appropriate programmer; it is not implemented.
- No firmware is uploaded.
- No partition operation is exposed.
- Windows requires the Qualcomm HS-USB QDLoader 9008 driver.
- No physical-device validation has been performed.

## Hardware validation checklist

1. Owned Qualcomm device in EDL 9008 mode.
2. `detect` identifies `05c6:9008`.
3. `edl hello` reports version, mode, and request without sending data.
4. Record chipset, model, OS, driver, and sanitized output.
5. Do not upload Firehose without a separate DFDR and recovery plan.

## References

- `edl` (GPL-3.0, reference only): <https://github.com/bkerler/edl>
- Qualcomm Sahara/Firehose terminology is public across service documentation and community research.
