use std::sync::Arc;
use uuid::Uuid;

use crate::domain::account::Account;
use crate::domain::errors::DomainError;
use crate::domain::repositories::account_repository::AccountRepository;

pub struct WithdrawUseCase{
  repo: Arc<dyn AccountRepository>
}

impl WithdrawUseCase{
  pub fn new(repo: Arc<dyn AccountRepository>) -> Self {
    Self {repo}
  }

  pub async fn execute(&self,id:Uuid,amount_cents:i64) -> Result<Account,DomainError> {
    if amount_cents < 5 {
      return Err(DomainError::Validation(
        "withdraw amount must be greater than 5".into()
      ));
    }

    self.repo.withdraw(id,amount_cents).await
  }
}
