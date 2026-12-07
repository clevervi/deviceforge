# Building and installation

## Prerequisites

- Rust 1.85 or newer, stable.
- Git.
- No libusb, C compiler, or SDK is required by the CLI itself.
- For the desktop app: Node.js 20+ (24 LTS recommended), npm, and the Tauri 2 system prerequisites.
  Windows needs WebView2 (preinstalled on Windows 10 1803+/11) and an MSVC linker, or `cargo-xwin`.
- Optional: official `adb` for ADB commands.

End users do not need Rust, Node.js, or Cargo; they use the installer.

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

## Desktop development

```bash
cd apps/desktop
npm install
npm run check
npm run build
npm run tauri dev
```

The Tauri crate is intentionally excluded from the root Cargo workspace because it has platform
webview dependencies. Build it through the Tauri CLI or
`cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml`.

## Windows installer

If Visual Studio C++ Build Tools are installed:

```bash
cd apps/desktop
npx tauri build
```

Without Visual Studio, Tauri supports `cargo-xwin`:

```bash
cargo install --locked cargo-xwin
rustup target add x86_64-pc-windows-msvc
cd apps/desktop
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc
```

`cargo-xwin` downloads the MSVC CRT and Windows SDK but still needs a COFF linker named
`lld-link`. Install LLVM and put its `bin` directory on `PATH`, or create a user-level
`lld-link.exe` from the `rust-lld.exe` shipped with the MSVC Rust toolchain (LLD selects the COFF
flavor from the executable name). The build does not require administrator privileges.

The NSIS installer is written under
`apps/desktop/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`. The installer is
per-user (`currentUser`) and unsigned by default. Signing is a release prerequisite for broad
distribution; see [signing.md](signing.md).

## Release build (CLI)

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
