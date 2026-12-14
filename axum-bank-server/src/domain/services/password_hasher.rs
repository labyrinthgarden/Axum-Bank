use crate::domain::errors::DomainError;

/// Port for slow, salted password hashing. Implementations are CPU-bound, so
/// callers must run them on a blocking thread.
pub trait PasswordHasher: Send + Sync {
  fn hash(&self, password: &str) -> Result<String, DomainError>;
  /// `Ok(false)` means "wrong password"; `Err` means the stored hash is unusable.
  fn verify(&self, password: &str, password_hash: &str) -> Result<bool, DomainError>;
}
