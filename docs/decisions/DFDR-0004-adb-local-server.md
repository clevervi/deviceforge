# DFDR-0004: ADB through the official local server

- Status: Accepted
- Date: 2026-12-07

## Context

ADB requires RSA key generation, a public-key exchange, user authorization on the device, and a
multiplexed transport. Reimplementing this would duplicate security-sensitive code and would not
improve the diagnostics/maintenance scope.

## Decision

Implement a typed client for the official local ADB server:

- default endpoint `127.0.0.1:5037`;
- `host:version`, `host:devices-l`, `host:transport:<serial>`;
- `shell,v2,raw:` with stdout/stderr/exit code and a plain `shell:` fallback;
- `sync:` SEND/RECV for push/pull;
- `reboot:<target>`.

The server owns keys, pairing, and authorization. DeviceForge never reads or copies ADB private
keys.

## Consequences

- Existing authorized devices work without re-pairing.
- ADB commands require a running server; the error explains how to start it.
- DeviceForge cannot perform ADB operations on a machine without the server.
- The server protocol is tested against a scripted fake server, not physical hardware yet.
- A future native ADB transport would be a separate DFDR and must not weaken the security model.
