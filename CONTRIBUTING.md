# Contributing to DeviceForge

Thanks for helping build a transparent, testable mobile device platform.

## Scope

DeviceForge accepts contributions for legitimate discovery, diagnostics, and maintenance of
devices owned by the operator or serviced with explicit authorization.

Out of scope and not accepted:

- FRP/Activation Lock bypass, anti-theft evasion, IMEI modification, or license circumvention.
- Exploits that depend on stolen credentials or another person's keys.
- Claims of hardware support without reproducible evidence.
- Commands that perform undocumented destructive actions.
- Copying GPL/LGPL implementation code into this project.

## Development setup

```bash
rustup default stable
git clone https://github.com/clevervi/deviceforge.git
cd deviceforge
cargo test --workspace
```

Read [docs/building.md](docs/building.md) for platform drivers and [docs/testing.md](docs/testing.md)
for the test strategy.

## Before opening a pull request

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Install optional policy tools:

```bash
cargo install cargo-deny cargo-audit --locked
cargo deny check
cargo audit
```

## Workflow

`main` is protected. Changes land through an issue and a pull request; direct pushes are disabled.

1. Open or reference an issue for behavior changes.
2. Branch from `main`: `feat/<scope>`, `fix/<scope>`, `docs/<scope>`, or `chore/<scope>`.
3. Keep the branch focused and use Conventional Commits.
4. Open a pull request using the repository template.
5. Required CI and Security checks must pass; a maintainer reviews and squash-merges.

See [GOVERNANCE.md](GOVERNANCE.md) for decision records, validation policy, and release gates.

## Conventional Commits

Format:

```
<type>(<scope>): <short description>
```

Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `security`.

Examples:

- `feat(adb): implement local server integration`
- `feat(fastboot): stream download payloads`
- `test(mtk): add brom timeout simulation`
- `docs(architecture): document protocol boundaries`
- `fix(discovery): handle device disconnection`

Keep commits focused. Do not mix formatting-only changes with behavior changes.

## Adding a protocol

A new protocol requires a **DeviceForge Decision Record (DFDR)** before implementation. The DFDR
must state:

- USB IDs/interfaces and mode detection;
- exact operations implemented and explicitly absent;
- framing, packet limits, and known vendor deviations;
- security considerations and destructive-operation classification;
- simulated tests and a physical validation plan;
- license/originality statement (no copied GPL code).

Then add a crate under `crates/protocols/`, a `ProtocolDriver`, tests, registry entry, CLI
surface, and matrix updates. Do not expose an operation before it is implemented and tested.

## Adding a device

1. Run `deviceforge detect` and capture VID/PID, interfaces, and mode.
2. Add an overlay under `%APPDATA%\deviceforge\devices.d` or `~/.config/deviceforge/devices.d`.
3. Validate with `deviceforge db validate`.
4. Submit a PR with the TOML and a short note describing how the IDs were observed.
5. Never invent IDs or copy them from an unrelated model.

Schema: [docs/device-database.md](docs/device-database.md).

## Testing and validation

Every protocol change needs:

- a happy path;
- a malformed response;
- a timeout;
- a disconnect or truncation;
- an assertion on outgoing framing where it matters.

Hardware validation is separate. Do not change a status to `IMPLEMENTED` or "validated" without
the evidence rules in [docs/validation-matrix.md](docs/validation-matrix.md), and submit physical
runs through the Hardware validation report issue form. The program is described in
[docs/hardware-validation.md](docs/hardware-validation.md).

## Security and privacy

- Never commit tokens, private keys, ADB keys, serial numbers, IMEI, or personal data.
- Use GitHub private security advisories for vulnerabilities; see [SECURITY.md](SECURITY.md).
- Sanitize logs before posting them.
- Do not add telemetry or cloud calls.

## Pull request checklist

- [ ] The change has a focused commit history.
- [ ] `cargo fmt`, Clippy, and tests pass.
- [ ] Desktop checks pass when the change touches `apps/desktop`.
- [ ] New behavior has tests.
- [ ] Docs or DFDRs are updated.
- [ ] No unimplemented capability is advertised.
- [ ] No prohibited functionality is included.
- [ ] No secrets or personal data are included.
- [ ] Hardware claims include reproducible sanitized evidence, if any.
- [ ] Major dependency updates are discussed in a dedicated issue before merge.

## License

By contributing, you agree that your contribution is dual-licensed under MIT OR Apache-2.0, the
same terms as the project. No separate CLA is required.
