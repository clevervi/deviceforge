# Device database

The device database enriches USB discovery with vendor names, profile names, platforms, chipsets,
modes, and confidence. It is stored in [`data/devices.toml`](../data/devices.toml) and embedded in
the binary. User overlays are supported.

## Paths

1. Embedded `data/devices.toml`.
2. `%APPDATA%\deviceforge\devices.d\*.toml` on Windows.
3. `~/.config/deviceforge/devices.d/*.toml` on Linux/macOS.
4. Files passed with `--db FILE` (repeatable).

Overlays are processed alphabetically. Vendors with the same `id` are merged. Duplicate profile
IDs are reported by `db validate`.

## Schema

### Root

```toml
schema_version = 1
```

### Vendor

```toml
[[vendors]]
id = "google"
name = "Google"
aliases = ["Pixel", "Nexus"]
```

### Profile

```toml
[[vendors.devices]]
id = "google-pixel"
name = "Google Pixel / Nexus (Android)"
platform = "android"       # android | apple | other
chipset = "tensor"         # optional
notes = "SoC varies by model."
```

Supported chipsets: `mediatek`, `qualcomm`, `exynos`, `tensor`, `kirin`, `apple`, `unisoc`,
`rockchip`, `other`. Omit the field when it is not known for certain.

### USB rule

```toml
usb = [
  { vendor = "0x18d1", product = "0x4ee0", modes = ["fastboot"], confidence = 98 },
]
```

| Field | Required | Meaning |
|---|---|---|
| `vendor` | Yes | VID as `"0x18d1"` or an integer |
| `product` | No | Exact PID |
| `product_from` | No | Inclusive PID range start |
| `product_to` | No | Inclusive PID range end |
| `interface` | No | Match class/subclass/protocol |
| `modes` | Yes | Modes implied by this rule |
| `confidence` | No | 0–100, default 50 |
| `note` | No | Shown with the match |

`product` and ranges are mutually exclusive; a range requires at least one bound.

### Interface

```toml
interface = { class = "0xff", subclass = "0x42", protocol = "0x03" }
```

Standard Android interfaces:

| Mode | Class | Subclass | Protocol |
|---|---|---|---|
| ADB | `0xff` | `0x42` | `0x01` |
| Fastboot | `0xff` | `0x42` | `0x03` |

### Modes

`adb`, `fastboot`, `download`, `edl`, `brom`, `preloader`, `dfu`, `recovery`, `diagnostic`,
`unknown`.

## Matching

For each rule:

1. VID must match.
2. If `product` exists, PID must match exactly.
3. If a range exists, PID must be inside it.
4. If `interface` exists, at least one device interface must match.

Score: VID = 10, exact PID = +65, range = +45, interface = +20. Highest score wins; ties use the
first rule encountered.

If no rule matches, `generic_match` returns a low-confidence Android profile when the standard ADB
or fastboot interface is present. This is why new models are still detected.

## Examples

### Exact PID

```toml
[[vendors]]
id = "google"
name = "Google"

[[vendors.devices]]
id = "google-pixel"
name = "Google Pixel / Nexus (Android)"
platform = "android"
usb = [
  { vendor = "0x18d1", product = "0x4ee0", modes = ["fastboot"], confidence = 98 },
  { vendor = "0x18d1", product = "0x4ee7", modes = ["adb"], confidence = 90 },
]
```

### Family by interface

```toml
[[vendors]]
id = "motorola"
name = "Motorola"

[[vendors.devices]]
id = "motorola-android"
name = "Motorola (Android)"
platform = "android"
usb = [
  { vendor = "0x22b8", interface = { class = "0xff", subclass = "0x42", protocol = "0x03" },
    modes = ["fastboot"], confidence = 75 },
  { vendor = "0x22b8", interface = { class = "0xff", subclass = "0x42", protocol = "0x01" },
    modes = ["adb"], confidence = 70 },
]
```

### Service mode

```toml
[[vendors]]
id = "mediatek"
name = "MediaTek (generic)"

[[vendors.devices]]
id = "mediatek-brom"
name = "MediaTek BootROM / Preloader"
platform = "android"
chipset = "mediatek"
usb = [
  { vendor = "0x0e8d", product = "0x0003", modes = ["brom"], confidence = 99 },
  { vendor = "0x0e8d", product = "0x2000", modes = ["preloader"], confidence = 95 },
]
```

## Validation

```bash
deviceforge db validate
deviceforge --json db validate
```

Checks schema version, duplicate vendor/profile IDs, rules without modes, profiles without rules,
inverted ranges, mutually exclusive fields, and duplicate exact VID/PID pairs (warning).

## Contributing a model

1. Run `deviceforge detect` and record VID/PID, interfaces, and observed modes.
2. Find the commercial name. Do not guess the chipset.
3. Prefer exact PIDs for modes you directly observed.
4. Use interface rules only for families where several PIDs are known.
5. Add the model to an overlay, validate it, then propose it in a pull request.
6. Include how the IDs were obtained and which device mode was used.

Do not invent USB IDs. A missing profile is better than a false one. Do not add FRP, IMEI, or
anti-theft functionality; database entries are descriptive only.
