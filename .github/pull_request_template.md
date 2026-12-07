## Summary

<!-- What changed and why? -->

## Scope

<!-- Which crate/protocol/device database area? What is explicitly out of scope? -->

## Validation

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] Desktop: `npm run check`, `npm run test`, `npm run build`
- [ ] Desktop: `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings`
- [ ] New behavior has tests
- [ ] Docs/DFDRs updated
- [ ] No unimplemented capability is advertised
- [ ] No hardware validation is claimed without sanitized evidence
- [ ] Hardware-dependent change links a Hardware validation report issue

## Security and privacy

- [ ] No secrets, serial numbers, IMEI, or personal data
- [ ] Destructive behavior is classified and confirmed
- [ ] No FRP/Activation Lock/IMEI/license circumvention
- [ ] Protocol code remains free of `unsafe` in first-party crates

## Notes for reviewers

<!-- Risks, follow-up work, hardware required. -->
