# Hardware validation program

DeviceForge distinguishes automated coverage, simulation, and physical-device validation. This
document defines how hardware evidence is collected, reviewed, and published. It never treats a
screenshot or a successful compile as hardware validation.

## Current status

| Area | Status |
|---|---|
| Automated workspace tests | Covered by CI |
| Desktop shell smoke test | Recorded in [desktop-smoke-test.md](desktop-smoke-test.md) |
| MTP/PTP mobile candidate | Validated for detection on Infinix X6870 ([report](reports/2026-12-07-infinix-note-50s-hardware.md)) |
| ADB devices/info/shell | Partial on Infinix X6870; push/pull/reboot pending |
| MediaTek preloader detection | Partial on Infinix X6870; handshake pending |
| Fastboot on a physical phone | `HARDWARE_PENDING` |
| MediaTek BROM handshake | `HARDWARE_PENDING` |
| Qualcomm EDL/Sahara hello | `HARDWARE_PENDING` |
| Samsung Download detection | `HARDWARE_PENDING` |
| Apple DFU/recovery detection | `HARDWARE_PENDING` |

One physical Infinix device was available for read-only validation on 2026-12-07. It was not used
for destructive operations, fastboot, or the BROM handshake.

## Test lanes

1. **Discovery and MTP** — phone appears in the intended mode, host hardware stays excluded.
2. **ADB** — `adb devices`, `adb info`, shell, push, pull, reboot.
3. **Fastboot** — `getvar product`, `getvar max-download-size`, reboot, and only then flash/erase on
   a disposable device with an explicit confirmation.
4. **MediaTek BROM** — detection and `0xa0 -> 0x5a` handshake; no Download Agent upload.
5. **Qualcomm EDL** — detection, Sahara hello, first request; no Firehose programming.
6. **Samsung Download** — detection only; no Odin flashing or PIT parsing.
7. **Apple DFU/recovery** — detection only; no restore or firmware upload.
8. **Desktop** — the Windows installer, discovery, operations, activity, reports, and settings.

## Procedure

1. Use a device you own or are expressly authorized to service.
2. Record the sanitized vendor/model, connection mode, host OS and version, DeviceForge version or
   commit, and exact commands.
3. For the desktop, install the NSIS package and confirm the window opens without a console.
4. Run the relevant read-only commands first. Do not start with a destructive operation.
5. Collect sanitized evidence:

   ```bash
   deviceforge evidence --output evidence.json
   ```

   The report omits USB/ADB serial numbers, IMEI, keys, and the local configuration path. Review it
   manually before attaching it.
6. Open a **Hardware validation report** issue using the repository template.
7. A maintainer reviews the evidence, updates [validation-matrix.md](validation-matrix.md) in a pull
   request, and records the date and result.

## Evidence rules

- Never publish serial numbers, IMEI, account data, activation state, tokens, keys, or personal
  paths.
- Include text output, not only screenshots.
- State the exact DeviceForge version, commit, and command.
- A failure is valuable: record the error and do not hide it with a workaround.
- Do not mark a different model or firmware variant as validated by association.
- Do not claim flash or erase success without a subsequent read-back or boot check when safe.

## Acceptance

| Level | Requirement |
|---|---|
| Detection | Device and mode identified, evidence attached |
| Read-only protocol | Command completes and sanitized output is attached |
| Write protocol | Explicit confirmation used, read-back/boot verification recorded, disposable device |
| Release 1.0 | At least one validated device for each major supported vendor/protocol lane |

Until those levels are met, the corresponding matrix rows remain `HARDWARE_PENDING` even when the
code path is complete.

## Requesting hardware help

Use the **Hardware validation report** issue template. Include only sanitized data. Maintainers may
ask for a repeat run with additional logging. Do not send a device or credentials unsolicited.

## Release gate

- A release candidate must have green CI and Security runs.
- Release notes list pending hardware validation and the unsigned-installer status.
- No release may describe a `HARDWARE_PENDING` path as validated on hardware.
