use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::account::{Account, BalanceMovement, TransferCommand};
use crate::domain::errors::DomainError;

/// Every query is scoped to `user_id`: an account that exists but belongs to
/// someone else is reported as `NotFound`, never as `Forbidden`, so the API
/// does not reveal which account ids exist.
#[async_trait]
pub trait AccountRepository: Send + Sync {
  async fn create_for_user(&self, account: &Account, user_id: Uuid) -> Result<Account, DomainError>;
  async fn list_for_user(&self, user_id: Uuid) -> Result<Vec<Account>, DomainError>;
  async fn find_for_user(&self, account_id: Uuid, user_id: Uuid) -> Result<Option<Account>, DomainError>;
  async fn deposit(&self, movement: &BalanceMovement) -> Result<Account, DomainError>;
  async fn withdraw(&self, movement: &BalanceMovement) -> Result<Account, DomainError>;
  async fn transfer(&self, command: &TransferCommand) -> Result<Account, DomainError>;
}
