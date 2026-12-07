# Building and installation

## Prerequisites

- Rust 1.85 or newer, stable.
- Git.
- No libusb, C compiler, or SDK is required by DeviceForge itself.
- Optional: official `adb` for ADB commands.

Install Rust with <https://rustup.rs/>. Both MSVC and GNU toolchains on Windows can build the
project if their standard linker is installed.

## Build

```bash
git clone https://github.com/clevervi/deviceforge.git
cd deviceforge
cargo build --release
```

The binary is:

- Linux/macOS: `target/release/deviceforge`
- Windows: `target\release\deviceforge.exe`

```bash
./target/release/deviceforge --help
```

## Install

```bash
cargo install --path crates/cli
deviceforge --help
```

Cargo installs into `~/.cargo/bin` (`%USERPROFILE%\.cargo\bin` on Windows). Ensure that directory
is on `PATH`.

## Platform setup

### Windows

- ADB: install the Google USB/ADB driver and platform-tools.
- Fastboot, MediaTek BROM, Qualcomm EDL: the vendor-specific interface must be bound to **WinUSB**.
  [Zadig](https://zadig.akeo.ie/) is the common GUI; use the exact interface, not an unrelated
  device.
- Driver changes are persistent per device/interface. Document what you changed; a later Windows
  update may replace it.

Verify with:

```powershell
deviceforge doctor
deviceforge detect
```

### Linux

Create narrowly scoped udev rules. Example for MediaTek BootROM:

```udev
# /etc/udev/rules.d/60-deviceforge-mtk.rules
SUBSYSTEM=="usb", ATTR{idVendor}=="0e8d", ATTR{idProduct}=="0003", MODE="0660", GROUP="plugdev"
```

Reload:

```bash
sudo udevadm control --reload-rules
sudo udevadm trigger
```

Add a similar rule for the exact fastboot/EDL interface you use. Do not grant world access and do
not run the entire tool as root.

### macOS

No driver is normally required. Approve any system permission prompt and avoid USB hubs that drop
bulk transfers.

## Quality gate

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit
```

`cargo-deny` and `cargo-audit` are development tools, not runtime dependencies:

```bash
cargo install cargo-deny cargo-audit --locked
```

## Release build

```bash
cargo build --release
```

The release profile uses thin LTO, one codegen unit, and stripped symbols. Reproducibility depends
on the Rust toolchain and dependency versions in `Cargo.lock`.

## Troubleshooting

| Symptom | Check |
|---|---|
| No USB devices | Cable, mode, driver, permissions |
| Device visible but no interface | WinUSB binding on Windows; udev on Linux |
| ADB server unavailable | `adb start-server`; authorize USB debugging |
| `fastboot` interface not found | Bootloader mode; WinUSB on the exact interface |
| BROM not found | Device must be in BootROM, not preloader |
| EDL not found | Qualcomm HS-USB QDLoader 9008 driver, cable/port |
| Permission denied on Linux | udev rule and group membership |
| Build fails on Windows | Install the linker for your Rust toolchain (MSVC Build Tools or MinGW) |

DeviceForge never silently bypasses a driver or permission failure. Report the exact command and
sanitized output in an issue.
