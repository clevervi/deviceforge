# Compatibility matrix

DeviceForge separates **detection**, **negotiation**, and **operations**. A checked operation
exists in code and is tested in simulation unless explicitly marked otherwise.

## Protocol capabilities

| Protocol | Detect | Identify | Read info | Shell | File transfer | Flash | Erase | Reboot | Negotiate | Hardware |
|---|---|---|---|---|---|---|---|---|---|---|
| ADB | Yes | Yes | Yes | Yes | Yes | No | No | Yes | — | Pending |
| Fastboot | Yes | Yes | `getvar` | No | No | Yes* | Yes* | Yes | — | Pending |
| MediaTek BROM | Yes | Yes | Handshake | No | No | No | No | No | Handshake | Pending |
| Qualcomm EDL | Yes | Yes | Sahara hello | No | No | No | No | No | Sahara | Pending |
| Samsung Download | Yes | Yes | USB ID | No | No | No | No | No | — | Pending |
| Apple DFU/recovery | Yes | Yes | USB ID/mode | No | No | No | No | No | — | Pending |

`*` Implemented and simulated; no physical-device validation yet.

## Explicitly not implemented

| Feature | Status | Reason |
|---|---|---|
| MediaTek Download Agent upload | Not implemented | Requires per-chip DA, authentication, and hardware validation |
| MediaTek preloader protocol | Not implemented | Separate protocol; no verified implementation |
| Qualcomm Firehose programming | Not implemented | Requires per-device XML, firmware, and hardware validation |
| Samsung Odin flash / PIT | Not implemented | Large vendor protocol; detection only in 0.1 |
| Apple restore / firmware upload | Not implemented | Requires signed firmware and a dedicated implementation |
| FRP / Activation Lock bypass | Prohibited | Out of scope and contrary to project policy |
| IMEI modification | Prohibited | Out of scope and legally restricted |
| License/authentication circumvention | Prohibited | Out of scope |

## Detection coverage

The embedded database includes 28 vendors and 74 USB rules. It covers:

- Google, Samsung, Xiaomi/Redmi/POCO, OnePlus, OPPO, Huawei/Honor, Motorola, Sony, LG, ASUS,
  vivo, ZTE, HTC, Lenovo, Acer, Sharp, Fujitsu, Kyocera, Razer, TCL/Alcatel, BlackBerry, Meizu,
  Fairphone, HMD/Nokia.
- MediaTek BROM/preloader, Qualcomm EDL/diagnostic, Apple DFU/recovery.
- Generic Android ADB/fastboot fallback by USB interface class.

This is **not** a list of every model. New models and USB IDs are added through TOML overlays; see
[device-database.md](device-database.md).

## Platform support

| Platform | Build | USB access | Notes |
|---|---|---|---|
| Windows | Supported | WinUSB required for vendor interfaces | ADB uses the Google driver/server |
| Linux | Supported | udev permissions required | Do not run the entire tool as root |
| macOS | Supported | IOKit, no driver normally | Approve system permission prompts |

## Firmware formats

| Format | Detection | Hash | Flash |
|---|---|---|---|
| Android boot | Yes | Yes | Via fastboot if the bootloader accepts it |
| Android sparse | Yes | Yes | Via fastboot; size/format depends on bootloader |
| OTA payload | Yes | Yes | Not assembled or applied |
| ext4 | Yes | Yes | Not mounted |
| GPT | Yes | Yes | Not partitioned |
| ELF | Yes | Yes | Not uploaded |
| gzip/tar/zip | Yes | Yes | Not unpacked |

The presence of a format does not imply that DeviceForge can program it.
