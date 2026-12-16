use std::sync::Arc;
use chrono::Utc;
use uuid::Uuid;

use crate::domain::account::{Account, AccountType};
use crate::domain::errors::DomainError;
use crate::domain::repositories::account_repository::AccountRepository;

pub struct CreateAccountUseCase {
  repo: Arc<dyn AccountRepository>,
}

impl CreateAccountUseCase {
  pub fn new(repo: Arc<dyn AccountRepository>) -> Self {
    Self { repo }
  }

  pub async fn execute(&self, user_id: Uuid, account_type: AccountType) -> Result<Account, DomainError> {
    self.repo.create_for_user(&new_account(account_type), user_id).await
  }
}

pub fn new_account(account_type: AccountType) -> Account {
  Account {
    id: Uuid::new_v4(),
    account_number: generate_account_number(),
    currency: "USD".to_string(),
    balance: 0,
    account_type: account_type.as_str().to_string(),
    status: "active".to_string(),
    created_at: Utc::now(),
  }
}

fn luhn_check_digit(body: &str) -> u8 {
  let mut sum = 0u32;
  let mut double = true; // because we're computing check digit for the right side
  for ch in body.chars().rev() {
    let mut d = ch.to_digit(10).unwrap();
    if double {
      d *= 2;
      if d > 9 { d -= 9; }
    }
    sum += d;
    double = !double;
  }
  ((10 - (sum % 10)) % 10) as u8
}

fn generate_account_number() -> String {
  let n = Uuid::new_v4().as_u128() % 1_000_000_000_000u128; // 12 digits
  let body = format!("AB{:012}", n);
  let check = luhn_check_digit(&body[2..]); // run on numeric part
  format!("{body}{check}")
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::domain::account::validate_account_number;

  #[test]
  fn generated_account_numbers_pass_validation() {
    for _ in 0..1000 {
      let number = generate_account_number();
      assert!(validate_account_number(&number).is_ok(), "{number} should be valid");
    }
  }
}
