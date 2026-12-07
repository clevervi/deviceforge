# Fastboot

- Protocol ID: `fastboot`
- Support: Implemented
- Validation: SIMULATED
- Hardware: HARDWARE_PENDING

## Scope

Native fastboot implementation over USB. It does not call the Android SDK `fastboot` binary.

## Interface and framing

- USB interface class: `ff/42/03`.
- Two bulk endpoints (IN and OUT).
- Host sends an ASCII command in one packet, maximum 64 bytes.
- Device responds with `OKAY`, `FAIL`, `DATA`, or `INFO`.
- `INFO` packets may precede the terminal response.
- All protocol handling is synchronous and host-driven.

## Implemented commands

| Command | Notes |
|---|---|
| `getvar:<name>` | Returns `OKAY` payload or the last `INFO` value |
| `download:<hex-size>` | Expects `DATA`, then streams the image |
| `flash:<partition>` | Partition name is validated |
| `erase:<partition>` | Partition name is validated |
| `reboot`, `reboot-<target>` | `bootloader` maps to `reboot-bootloader` |
| `oem <args>` | Treated as destructive in the CLI |

## Flash pipeline

1. Inspect the image by header and compute SHA-256.
2. Validate the partition name (`[A-Za-z0-9_.-]`).
3. Require explicit confirmation.
4. Open the fastboot interface.
5. Query `max-download-size` if available; refuse known oversized images.
6. Send `download:<size>` and stream the file in chunks.
7. Require `OKAY`, then send `flash:<partition>`.
8. Report the outcome; never retry automatically.

## Tests

`crates/protocols/fastboot` covers:

- `OKAY`, `FAIL`, `DATA`, and `INFO` parsing;
- command length enforcement;
- streaming download and flash command order;
- invalid partition names;
- missing `max-download-size`;
- timeout and disconnect paths;
- reboot target mapping.

## Limitations

- Vendor-specific extensions and `getvar` variables are not normalized.
- Sparse image handling depends on the bootloader; the tool does not split large images.
- A locked bootloader will reject flashing; the tool reports the device's error.
- No physical-device validation has been performed.
- Windows requires WinUSB on the fastboot interface.

## Hardware validation checklist

1. Bootloader mode; `detect` and `fastboot devices`.
2. `getvar product`, `getvar max-download-size`.
3. Read-only `fastboot oem device-info` (requires confirmation).
4. Flash a **known-good** boot image only on an owned device with a backup.
5. Record output and confirm recovery after a failed flash is understood.

## References

- AOSP fastboot protocol documentation: <https://android.googlesource.com/platform/system/core/+/refs/heads/main/fastboot/>
- Android fastboot overview: <https://developer.android.com/studio/releases/platform-tools>
