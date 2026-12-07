# DFDR-0001: Rust workspace and protocol crate boundaries

- Status: Accepted
- Date: 2026-12-07

## Context

DeviceForge must support several protocols with different transports, failure modes, and
validation levels. A single crate would encourage accidental coupling and make it possible for an
unimplemented capability to leak into another protocol.

## Decision

Use a Cargo workspace with:

- `core` for contracts shared by all crates;
- one crate per protocol under `crates/protocols/`;
- `transports` for USB;
- `discovery`, `security`, `operations`, `diagnostics`, `testing`, and `cli` as separate crates.

Protocol crates depend on `core` and `transports`, never on each other. `discovery` is the only
crate that composes all protocol drivers.

## Consequences

- Each protocol can be tested and versioned independently.
- Build parallelism is better and dependency direction is visible.
- There are more manifests and crates to maintain.
- Public API changes in `core` affect every crate and require a DFDR or changelog entry.
- The CLI cannot accidentally call a private protocol detail; it must use the public session API.
