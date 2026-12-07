# Roadmap

The roadmap is organized by phase. Each phase has explicit acceptance criteria; a phase is not
complete because code exists, but because the criteria are met.

## Phase 0 — Research and architecture

Status: **Complete**

- Language, USB backend, and license evaluation.
- Protocol research and boundary decisions.
- DFDR-0001 through DFDR-0007.
- Validation model and roadmap.

Acceptance criteria: decision record exists for every foundational choice; no protocol is claimed
without a scope statement.

## Phase 1 — Core and discovery

Status: **Complete**

- Core device model, protocol contracts, transport trait, errors, progress.
- Pure-Rust USB transport with `nusb`.
- Device database with overlays and validation.
- Protocol registry and discovery pipeline.
- CLI `detect`, `protocols`, `db`, `doctor`.

Acceptance criteria: discovery works on fixtures; generic Android fallback works; database
validation is tested; no device I/O in `probe`.

## Phase 2 — ADB and Fastboot

Status: **Complete in simulation**

- ADB local-server client: devices, info, shell v2, push/pull, reboot.
- Native fastboot framing: getvar, download, flash, erase, reboot, OEM.
- Security policy, confirmation tokens, dry-run.
- Fake ADB server and mock transport tests.

Acceptance criteria: all wire paths covered by tests, including failures and disconnects; no
physical validation claim.

Next: validate on at least three Android vendors and record results.

## Phase 3 — MediaTek and Qualcomm

Status: **Negotiation complete in simulation**

- MediaTek BROM detection and handshake.
- Qualcomm EDL detection, Sahara hello, first request parsing.
- Explicit absence of DA and Firehose.

Acceptance criteria: handshake and hello tests cover success, wrong bytes, truncation, timeout;
no write operation is exposed.

Next: hardware validation with a BROM device and an EDL device; then design a DA/Firehose layer
behind a new DFDR.

## Phase 4 — Samsung and Apple

Status: **Detection complete in simulation**

- Samsung Download USB detection.
- Apple DFU/recovery detection.
- Documented limitations; no flash/restore commands.

Acceptance criteria: detection fixtures, protocol metadata, and compatibility docs exist.

Next: research spike only if a hardware validation plan and security review are approved.

## Phase 5 — Quality and hardware

Status: **Automated quality complete; first read-only hardware lane validated**

- Unit, integration, protocol simulation, discovery, error/disconnection, compatibility, security,
  and regression tests.
- CI: fmt, Clippy, tests, release build, audit, license policy.
- Sanitized evidence report generator (`deviceforge evidence`).
- First read-only hardware validation on Infinix X6870: MTP detection, ADB devices/info/shell, and
  MediaTek preloader detection.
- Fastboot, BROM handshake, transfer, flash, and erase remain pending.

Acceptance criteria: at least one device per major vendor/protocol validated with sanitized
evidence; failures documented; no status changes without evidence.

## Desktop application

Status: **Implemented; NSIS installer built and smoke-tested on Windows**

- Tauri 2 + React 19 + TypeScript + Vite.
- Shared `deviceforge-application` use-case layer.
- Real dashboard, devices, device details, operations, firmware, activity, reports, settings, about.
- Background jobs, progress events, device locks, one-use flash/erase tokens, cooperative cancel.
- Spanish/English and dark/light themes.
- Windows NSIS installer target.

Acceptance criteria: app launches standalone, detects real devices, uses no sample data, executes
only implemented operations, and builds an installer. Hardware validation remains separate.

## Phase 6 — Release

Status: **0.1.0 prepared**

- SemVer, changelog, licenses, contribution/security docs.
- GitHub Actions and release workflow.
- Public repository publication.

Acceptance criteria: CI green, tagged release, artifacts reproducible from source, known
limitations in release notes.

## Next priorities

1. Physical validation of ADB and fastboot on Google, Samsung, Xiaomi, OnePlus, and Motorola.
2. Physical validation of BROM handshake and EDL hello.
3. Improve USB detection on Windows across composite devices.
4. Add partition backup/restore only after storage and authorization design.
5. Research Odin, DA, and Firehose behind separate DFDRs and security reviews.

## Non-goals

FRP/Activation Lock bypass, IMEI modification, anti-theft evasion, license circumvention, and
operations on devices without authorization are permanently out of scope.
