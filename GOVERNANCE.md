# Governance

DeviceForge is maintained as a small, evidence-driven engineering project. The rules below keep the
main branch releasable and prevent capability claims from outrunning validation.

## Roles

| Role | Responsibility |
|---|---|
| Maintainer | Reviews and merges changes, manages releases, enforces policy |
| Contributor | Proposes and implements changes through issues and pull requests |
| Hardware validator | Runs documented procedures on a physical device and submits sanitized evidence |

The current maintainer is [@clevervi](https://github.com/clevervi).

## Decision records

Architecture, protocol scope, security policy, licensing, and release-affecting decisions require a
DeviceForge Decision Record (DFDR) in [docs/decisions](docs/decisions). A DFDR states context,
decision, consequences, validation, and follow-up work.

## Change flow

1. **Issue first** for behavior changes, new protocols, destructive operations, or hardware claims.
2. **Branch** from `main` using `type/scope`, for example `feat/mtp-mobile-candidates` or
   `fix/desktop-close-guard`.
3. **Commit** using Conventional Commits: `feat(scope): ...`, `fix(scope): ...`.
4. **Pull request** into `main`. The PR template must be completed.
5. **Required checks** must pass: CI (formatting, Clippy, tests, release builds, desktop, frontend)
   and Security (RustSec audit and license policy).
6. **Squash merge** after review. Delete the branch.

Direct pushes to `main` are disabled by branch protection. Administrators are subject to the same
pull-request rule. Hotfixes follow the same flow with a `fix/` branch.

## Review expectations

- Behavior changes include tests or a documented reason why a test is not possible.
- No unimplemented capability is advertised in the CLI, GUI, README, or matrices.
- Destructive operations retain risk classification, explicit confirmation, and auditability.
- Serial numbers, IMEI, tokens, keys, and personal data are never committed or attached to issues.
- Protocol implementations do not copy GPL/LGPL code.
- First-party crates remain free of `unsafe`.

## Validation policy

A feature is `IMPLEMENTED` only when automated tests exercise it without hardware. It is
`SIMULATED` when the protocol was exercised against a mock, fixture, or fake server. It is
`HARDWARE_PENDING` until a real device run is recorded with sanitized evidence.

Hardware validation follows [docs/hardware-validation.md](docs/hardware-validation.md). The public
matrix is [docs/validation-matrix.md](docs/validation-matrix.md). A merged code change never
silently upgrades a hardware status.

## Releases

- Semantic Versioning.
- `CHANGELOG.md` is updated in the release PR.
- Release tags use `vMAJOR.MINOR.PATCH`; the release workflow builds CLI assets and the Windows NSIS
  installer.
- Release notes state known limitations, unsigned-installer status, and pending hardware validation.
- The desktop installer is unsigned until code signing is configured; broad distribution is gated on
  signing.
- A release candidate passes the full CI and Security workflows on the tagged commit.

## Security

Report vulnerabilities through GitHub private vulnerability reporting, not public issues. See
[SECURITY.md](SECURITY.md). Security fixes may use a private branch and coordinated disclosure; the
merged fix still passes the required checks.

## Labels

| Label | Meaning |
|---|---|
| `bug` | Reproducible defect |
| `enhancement` | New behavior or capability |
| `hardware-validation` | Requires a physical device and sanitized evidence |
| `research` | Research spike requiring a DFDR before implementation |
| `blocked` | Blocked by hardware, design, or security review |

## Amendments

Governance changes use a pull request and, for material process changes, a DFDR.
