# DeviceForge Desktop

Tauri 2 + React 19 + TypeScript + Vite frontend for DeviceForge.

## Development

```bash
npm install
npm run check
npm run test
npm run build
npm run tauri dev
```

The Rust backend is in `src-tauri/` and is excluded from the root Cargo workspace because it has
platform webview dependencies. It calls `crates/application` directly; it does not invoke the CLI.

## Production

```bash
npm run build
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc
```

The Windows NSIS installer is under
`src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`.

See [../../docs/desktop.md](../../docs/desktop.md) for architecture, IPC, jobs, security, and
limitations.
