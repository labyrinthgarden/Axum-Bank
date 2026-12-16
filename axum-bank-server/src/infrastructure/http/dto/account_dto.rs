use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::account::{Account, AccountType};
use crate::domain::ledger::LedgerEntry;

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum AccountTypeDto {
  #[default]
  Checking,
  Savings,
}

impl From<AccountTypeDto> for AccountType {
  fn from(t: AccountTypeDto) -> Self {
    match t {
      AccountTypeDto::Checking => AccountType::Checking,
      AccountTypeDto::Savings => AccountType::Savings,
    }
  }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateAccountRequest {
  #[serde(default)]
  pub account_type: AccountTypeDto,
}

#[derive(Serialize)]
pub struct AccountResponse {
  pub id: Uuid,
  pub account_number: String,
  pub account_type: String,
  pub status: String,
  pub currency: String,
  pub balance_cents: i64,
  pub created_at: DateTime<Utc>,
}

impl From<Account> for AccountResponse {
  fn from(a: Account) -> Self {
    Self {
      id: a.id,
      account_number: a.account_number,
      account_type: a.account_type,
      status: a.status,
      currency: a.currency,
      balance_cents: a.balance,
      created_at: a.created_at,
    }
  }
}

/// Body for deposit and withdraw. Money travels as integer cents: floats
/// cannot represent most decimal amounts exactly.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmountRequest {
  pub amount_cents: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferRequest {
  pub to_account_number: String,
  pub amount_cents: i64,
  #[serde(default)]
  pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionsQuery {
  pub limit: Option<u32>,
}

#[derive(Serialize)]
pub struct TransactionResponse {
  pub id: Uuid,
  pub kind: String,
  pub amount_cents: i64,
  pub running_balance_cents: i64,
  pub currency: String,
  pub counterparty_account_number: Option<String>,
  pub description: Option<String>,
  pub created_at: DateTime<Utc>,
}

impl From<LedgerEntry> for TransactionResponse {
  fn from(e: LedgerEntry) -> Self {
    Self {
      id: e.id,
      kind: e.kind,
      amount_cents: e.amount_cents,
      running_balance_cents: e.running_balance_cents,
      currency: e.currency,
      counterparty_account_number: e.counterparty_account_number,
      description: e.description,
      created_at: e.created_at,
    }
  }
}
