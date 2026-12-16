use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::errors::DomainError;

/// Upper bound for a single money movement (1,000,000.00 in cents). Keeps
/// typos and abuse from creating absurd balances or overflowing BIGINT.
pub const MAX_AMOUNT_CENTS: i64 = 100_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountType {
  Checking,
  Savings,
}

impl AccountType {
  pub fn as_str(&self) -> &'static str {
    match self {
      AccountType::Checking => "checking",
      AccountType::Savings => "savings",
    }
  }
}

#[derive(Debug, Clone)]
pub struct Account {
  pub id: Uuid,
  pub account_number: String,
  pub currency: String,
  pub balance: i64,
  pub account_type: String,
  pub status: String,
  pub created_at: DateTime<Utc>,
}

impl Account {
  pub fn is_active(&self) -> bool {
    self.status == "active"
  }
}

/// Deposit or withdrawal requested by an authenticated user.
#[derive(Debug, Clone)]
pub struct BalanceMovement {
  pub account_id: Uuid,
  pub user_id: Uuid,
  pub amount_cents: i64,
  pub idempotency_key: Uuid,
}

#[derive(Debug, Clone)]
pub struct TransferCommand {
  pub from_account_id: Uuid,
  pub user_id: Uuid,
  pub to_account_number: String,
  pub amount_cents: i64,
  pub description: Option<String>,
  pub idempotency_key: Uuid,
}

/// Account numbers look like `AB` + 12 digits + 1 Luhn check digit. The check
/// digit lets us reject typos before touching the database.
pub fn validate_account_number(number: &str) -> Result<(), DomainError> {
  let invalid = || DomainError::Validation("account number is not valid".into());
  let digits = number.strip_prefix("AB").ok_or_else(invalid)?;
  if digits.len() != 13 || !digits.bytes().all(|b| b.is_ascii_digit()) {
    return Err(invalid());
  }
  let sum: u32 = digits
    .bytes()
    .rev()
    .enumerate()
    .map(|(i, b)| {
      let d = u32::from(b - b'0');
      if i % 2 == 1 {
        let doubled = d * 2;
        if doubled > 9 { doubled - 9 } else { doubled }
      } else {
        d
      }
    })
    .sum();
  if !sum.is_multiple_of(10) {
    return Err(invalid());
  }
  Ok(())
}

pub fn validate_amount(amount_cents: i64) -> Result<(), DomainError> {
  if amount_cents <= 0 {
    return Err(DomainError::Validation("amount_cents must be greater than zero".into()));
  }
  if amount_cents > MAX_AMOUNT_CENTS {
    return Err(DomainError::Validation(format!(
      "amount_cents must not exceed {MAX_AMOUNT_CENTS}"
    )));
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn amount_bounds() {
    assert!(validate_amount(0).is_err());
    assert!(validate_amount(-5).is_err());
    assert!(validate_amount(1).is_ok());
    assert!(validate_amount(MAX_AMOUNT_CENTS).is_ok());
    assert!(validate_amount(MAX_AMOUNT_CENTS + 1).is_err());
  }

  #[test]
  fn account_number_format() {
    assert!(validate_account_number("AB0000000000000").is_ok());
    assert!(validate_account_number("AB0000000000001").is_err());
    assert!(validate_account_number("XX0000000000000").is_err());
    assert!(validate_account_number("AB000000000000").is_err());
    assert!(validate_account_number("AB00000000000a0").is_err());
  }
}
