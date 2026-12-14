#[derive(Debug,thiserror::Error)]
pub enum DomainError {
  #[error("validation error: {0}")]
  Validation(String),

  #[error("{0} not found")]
  NotFound(String),

  #[error("infrastructure error: {0}")]
  Infrastructure(String),

  #[error("insufficient funds")]
  InsufficientFunds,

  /// Missing/expired session or wrong credentials. Deliberately carries no
  /// detail so callers cannot tell *why* authentication failed.
  #[error("unauthorized")]
  Unauthorized,

  /// Wrong email *or* password; which one is intentionally not disclosed.
  #[error("invalid credentials")]
  InvalidCredentials,

  #[error("conflict: {0}")]
  Conflict(String),

  #[error("too many failed attempts")]
  TooManyAttempts,

  #[error("account is not active")]
  AccountNotActive
}
