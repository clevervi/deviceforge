# Windows code signing

## Status

The current NSIS installer is **unsigned**. The repository does not contain a signing certificate,
and no signing secrets are configured. This document defines the release requirement; it does not
claim that signing has been performed.

## Why sign

- Authenticode lets Windows verify the publisher and detect tampering after download.
- SmartScreen reputation is tied to the signing identity and builds over time.
- Enterprise deployment often requires a trusted publisher.
- A signed installer is a release gate for broad distribution.

Use only certificates you are authorized to use. Never commit a `.pfx`, private key, password, or
token.

## Certificate options

- **OV code-signing certificate** — suitable for public distribution; SmartScreen reputation builds
  with downloads.
- **EV code-signing certificate** — usually hardware-token or cloud-HSM bound; may provide faster
  SmartScreen trust. Tauri's `certificateThumbprint` flow assumes a certificate in the Windows
  certificate store; token/HSM flows may need `signCommand`.
- Timestamping is required so signatures remain verifiable after the certificate expires.

## Local signing flow

Import the certificate into the current-user store:

```powershell
$password = ConvertTo-SecureString $env:WINDOWS_CERTIFICATE_PASSWORD -AsPlainText -Force
$cert = Import-PfxCertificate `
  -FilePath .\certificate.pfx `
  -CertStoreLocation Cert:\CurrentUser\My `
  -Password $password
$cert.Thumbprint
```

Create a temporary Tauri config override (do **not** commit it):

```json
{
  "bundle": {
    "windows": {
      "certificateThumbprint": "PASTE_THUMBPRINT",
      "digestAlgorithm": "sha256",
      "timestampUrl": "http://timestamp.digicert.com"
    }
  }
}
```

Build with the override:

```powershell
cd apps/desktop
npm run build
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --config signing.json
```

Without Visual Studio, `--runner cargo-xwin` is required on this machine. On a Windows runner with
MSVC, omit it.

## Verification

```powershell
Get-AuthenticodeSignature .\DeviceForge_0.2.0_x64-setup.exe | Format-List
signtool verify /pa /v .\DeviceForge_0.2.0_x64-setup.exe
```

Verify both the application executable and the installer. A signature without a timestamp is not
acceptable for release.

## CI integration (planned)

Store the base64 PFX and password as protected GitHub secrets:

- `WINDOWS_CERTIFICATE_PFX`
- `WINDOWS_CERTIFICATE_PASSWORD`

The Windows release job should:

1. Require both secrets for a stable release.
2. Write and import the PFX into `Cert:\CurrentUser\My`.
3. Resolve the thumbprint.
4. Build with a temporary Tauri config override.
5. Verify with `signtool verify /pa`.
6. Upload the signed installer only.

The workflow change must be tested with a real certificate before it is treated as complete. Until
then, no stable release may be described as signed.

## Preview releases

An unsigned build may be published only as an explicit preview/prerelease with a clear warning. It
must not be presented as a stable, signed release.

## Release checklist

- [ ] Certificate is authorized for DeviceForge.
- [ ] PFX/password are stored as protected secrets, not in git.
- [ ] Timestamp URL is reachable.
- [ ] Installer and application executable are signed.
- [ ] `signtool verify /pa` passes.
- [ ] Signature timestamp is present.
- [ ] Installer is smoke-tested after signing.
- [ ] Release notes state the signing identity and any SmartScreen caveat.
