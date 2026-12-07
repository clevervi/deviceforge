# DFDR-0006: Destructive operation policy

- Status: Accepted
- Date: 2026-12-07

## Context

Flashing and erasing can permanently destroy data or brick a device. A CLI flag that silently
bypasses prompts is dangerous, especially when scripts run in CI. The tool cannot verify ownership
or authorization.

## Decision

- Classify operations as read-only, mutating, or destructive.
- Treat fastboot `flash`, `erase`, and every `oem` command as destructive.
- Require the exact token `FLASH <partition>` or `ERASE <partition>` in an interactive terminal.
- Refuse destructive operations in a non-interactive session unless `--yes` is supplied.
- `--yes` prints an explicit warning and is documented as an authorization assertion.
- `--dry-run` performs validation, prints the plan, and never opens the device for mutation.
- Validate the partition name and inspect the image before prompting.
- Stop on the first error; never continue a multi-step flash automatically.

The policy lives in `deviceforge-security` and is pure so it can be tested without stdin.

## Consequences

- Scripts must opt in explicitly with `--yes`.
- Operators cannot accidentally flash by pressing Enter; the token must be typed.
- `oem device-info` also requires confirmation because OEM namespaces are not standardized.
- The policy does not prove ownership; legal and ethical responsibility remains with the operator.
