//! Security policy for maintenance operations.
//!
//! DeviceForge cannot verify ownership; it can force the operator to make an
//! explicit decision and prevent destructive actions from running by accident.
//! The policy is intentionally pure (no stdin, no environment) so it can be
//! tested and reused by the CLI, a TUI, or an automation wrapper.

use std::fmt;

use deviceforge_core::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    ReadOnly,
    Mutating,
    Destructive,
}

impl Risk {
    #[must_use]
    pub const fn requires_confirmation(self) -> bool {
        matches!(self, Self::Destructive)
    }
}

impl fmt::Display for Risk {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ReadOnly => "read-only",
            Self::Mutating => "mutating",
            Self::Destructive => "destructive",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmation {
    Missing,
    Explicit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Execution {
    Execute,
    DryRun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Policy {
    pub dry_run: bool,
}

impl Policy {
    #[must_use]
    pub const fn new(dry_run: bool) -> Self {
        Self { dry_run }
    }

    /// Decides whether an operation may run.
    ///
    /// Read-only and mutating operations (for example a file transfer that the
    /// user explicitly requested) do not need a second confirmation. Flash and
    /// erase are destructive and require [`Confirmation::Explicit`] unless the
    /// caller requested a dry run.
    pub fn authorize(&self, risk: Risk, confirmation: Confirmation) -> Result<Execution> {
        if self.dry_run {
            return Ok(Execution::DryRun);
        }

        match (risk, confirmation) {
            (Risk::Destructive, Confirmation::Missing) => Err(Error::ConfirmationRequired(
                "destructive operation requires explicit confirmation".into(),
            )),
            _ => Ok(Execution::Execute),
        }
    }
}

/// Confirmation token shown to the operator before a destructive action.
#[must_use]
pub fn confirmation_token(action: &str, target: &str) -> String {
    format!("{action} {target}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destructive_requires_confirmation() {
        let error = Policy::default()
            .authorize(Risk::Destructive, Confirmation::Missing)
            .unwrap_err();
        assert!(matches!(error, Error::ConfirmationRequired(_)));
    }

    #[test]
    fn destructive_allowed_with_explicit_confirmation() {
        assert_eq!(
            Policy::default()
                .authorize(Risk::Destructive, Confirmation::Explicit)
                .unwrap(),
            Execution::Execute
        );
    }

    #[test]
    fn dry_run_never_executes() {
        assert_eq!(
            Policy::new(true)
                .authorize(Risk::Destructive, Confirmation::Missing)
                .unwrap(),
            Execution::DryRun
        );
    }

    #[test]
    fn read_only_needs_no_confirmation() {
        assert_eq!(
            Policy::default()
                .authorize(Risk::ReadOnly, Confirmation::Missing)
                .unwrap(),
            Execution::Execute
        );
    }

    #[test]
    fn token_is_predictable() {
        assert_eq!(confirmation_token("FLASH", "boot"), "FLASH boot");
    }
}
