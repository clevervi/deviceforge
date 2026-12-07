# Hardware validation — Infinix NOTE 50S 5G (MTP and ADB)

- Date: 2026-12-07
- Host: Windows x86_64
- DeviceForge: 0.1.0, commit `d95a6ef`
- Device: Infinix NOTE 50S 5G (X6870)
- SoC: MediaTek MT6878
- Android: 16 / API 36 / arm64-v8a
- ADB server: protocol 41

This report records **read-only** validation. No flash, erase, reboot, or bootloader operation was
executed.

## Results

| Check | Result | Evidence |
|---|---|---|
| MTP/PTP mobile candidate detection | **Pass** | [MTP evidence](evidence/2026-12-07-infinix-mtp.json) |
| Desktop MTP details and guidance | **Pass** | Manual UI inspection |
| ADB server/device detection | **Pass** | [ADB evidence](evidence/2026-12-07-infinix-adb.json) |
| ADB `info` (build and SoC properties) | **Pass** | Same evidence |
| ADB shell v2 read-only `getprop` | **Pass** | Manual run |
| MediaTek preloader detection | **Pass** | ADB evidence shows `0e8d:201c`, mode `preloader` |
| MediaTek BROM handshake | Not tested | Avoided changing device state |
| Fastboot | Not tested | Device did not expose fastboot |
| ADB push/pull/reboot | Not tested | Read-only scope |

## Procedure and observations

### MTP mode

`deviceforge detect` observed:

- USB ID `0e8d:2008`
- Product `Infinix NOTE 50S 5G`
- Mode `mtp`
- Profile `generic-mtp`
- No protocol matches
- ADB server available, zero authorized ADB devices at that moment

The desktop showed the phone as a detection-only MTP candidate, with the profile “Móvil genérico
(MTP)”, mode MTP, masked serial, and guidance to enable USB debugging or enter fastboot. Host
webcam/card-reader hardware remained excluded.

### ADB and preloader interface

After USB debugging was authorized, `deviceforge adb devices` reported one device in `device`
state. `deviceforge adb info` returned:

- Manufacturer `INFINIX`
- Model `Infinix X6870`
- Product `X6870-OP`
- SoC manufacturer `Mediatek`
- SoC model `MT6878`
- Android SDK 36
- ABI `arm64-v8a`

Read-only shell checks returned:

```text
getprop ro.product.model           Infinix X6870
getprop ro.build.version.release   16
getprop ro.build.version.sdk       36
```

At the same time, USB discovery observed `0e8d:201c` with modes `adb,preloader`, profile
`mediatek-brom`, and protocol matches `mtk-brom,adb`. The MediaTek handshake was not executed.

## Privacy review

- USB serial numbers are absent from the JSON reports.
- The ADB serial is replaced with `<redacted-1>`.
- IMEI, accounts, keys, tokens, and local configuration paths are absent.
- Device model, USB IDs, modes, and profiles are included intentionally for validation.

## Limitations

- MTP and ADB observations were captured at different moments/modes of the same phone.
- Push/pull, reboot, fastboot, BROM handshake, flash, and erase remain unvalidated.
- No claim is made about other Infinix models or firmware variants.

## Matrix updates

- MTP/PTP mobile candidate: hardware detection validated.
- ADB device/info/shell: partially validated; transfer and reboot remain pending.
- MediaTek preloader detection: partially validated; handshake remains pending.
