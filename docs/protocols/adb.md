# ADB

- Protocol ID: `adb`
- Support: Implemented
- Validation: SIMULATED
- Hardware: HARDWARE_PENDING

## Scope

DeviceForge is a client of the **official local ADB server**. It does not implement the USB ADB
transport or RSA authentication. The server owns keys, pairing, encryption, and authorization.

## Interface

- ADB USB interface class: `ff/42/01` (detection only).
- Host endpoint: `127.0.0.1:5037` by default.
- `ANDROID_ADB_SERVER_ADDRESS` and `ANDROID_ADB_SERVER_PORT` are honored.

## Implemented services

| Operation | ADB service |
|---|---|
| Server version | `host:version` |
| Device list | `host:devices-l` |
| Connect network device | `host:connect:<host>:<port>` |
| Disconnect network device | `host:disconnect:<host>:<port>` |
| Select device | `host:transport:<serial>` |
| Shell | `shell,v2,raw:<command>` with `shell:<command>` fallback |
| Push | `sync:` + `SEND` + `DATA`/`DONE` |
| Pull | `sync:` + `RECV` + `DATA`/`DONE` |
| Reboot | `reboot:<target>` |

Shell v2 frames provide stdout (1), stderr (2), and exit code (3). The plain fallback cannot
separate stderr or report an exit code.

## Commands

```bash
deviceforge adb devices
deviceforge adb version
deviceforge adb connect 192.168.1.20:5555
deviceforge adb disconnect 192.168.1.20:5555
deviceforge adb info
deviceforge adb shell getprop ro.product.model
deviceforge adb push ./file /sdcard/
deviceforge adb pull /sdcard/file ./downloads/
deviceforge adb reboot bootloader
```

## Tests

`crates/protocols/adb/tests/wire.rs` uses a scripted localhost server to verify:

- exact length-prefixed requests;
- version, device-list, network connect, and disconnect services;
- invalid network endpoint rejection;
- shell v2 stream separation and exit code;
- `FAIL` handling and closed connections;
- sync push/pull framing and content.

## Limitations

- Requires the local ADB server.
- A device must be authorized by the user.
- Shell is powerful and not classified per command; `--dry-run` skips local execution.
- No fastboot/ODIN/restore operations are implemented through ADB.
- No physical-device validation has been performed.

## Hardware validation checklist

1. `adb devices`, `adb info` on an owned device.
2. Shell command with stdout, stderr, and non-zero exit code.
3. Push and pull a small file; verify checksum.
4. Reboot to bootloader and confirm detection.
5. Record OS, version, model, and sanitized output.

## References

- AOSP ADB protocol documentation: <https://android.googlesource.com/platform/packages/modules/adb/+/refs/heads/main/docs/>
- Android Debug Bridge overview: <https://developer.android.com/tools/adb>
