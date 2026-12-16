use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::domain::account::{Account, BalanceMovement, TransferCommand};
use crate::domain::errors::DomainError;
use crate::domain::repositories::account_repository::AccountRepository;
use crate::infrastructure::persistence::{AccountRow, db_err, insert_owned_account, is_unique_violation};

pub struct PgAccountRepository {
  pool: PgPool,
}

impl PgAccountRepository {
  pub fn new(pool: PgPool) -> Self {
    Self { pool }
  }
}

struct LedgerInsert<'a> {
  correlation_id: Uuid,
  account_id: Uuid,
  kind: &'a str,
  amount: i64,
  currency: &'a str,
  running_balance: i64,
  counterparty_account_id: Option<Uuid>,
  description: Option<&'a str>,
  idempotency_key: Option<Uuid>,
}

/// What a previously-recorded request with the same idempotency key must have
/// looked like for us to treat the new request as a harmless retry.
struct ExpectedRequest<'a> {
  kind: &'a str,
  amount: i64,
  counterparty_account_id: Option<Uuid>,
}

#[derive(PartialEq)]
enum Idempotency {
  FirstAttempt,
  AlreadyProcessed,
}

/// Locks the account row (`FOR UPDATE`) only if the user holds it, so balance
/// reads and writes in this transaction cannot race with other requests.
async fn lock_owned_account(conn: &mut PgConnection, account_id: Uuid, user_id: Uuid) -> Result<Option<Account>, DomainError> {
  let row = sqlx::query_as!(
    AccountRow,
    r#"
    SELECT a.id, a.account_number, a.currency, a.balance, a.type AS account_type, a.status, a.created_at
    FROM accounts a
    WHERE a.id = $1
      AND EXISTS (
        SELECT 1 FROM account_holders h
        WHERE h.account_id = a.id AND h.user_id = $2 AND h.role IN ('owner', 'co_owner')
      )
    FOR UPDATE
    "#,
    account_id,
    user_id,
  )
  .fetch_optional(&mut *conn)
  .await
  .map_err(db_err)?;
  Ok(row.map(Account::from))
}

/// Must be called after the account row is locked, which serializes
/// concurrent retries carrying the same key.
async fn check_idempotency(conn: &mut PgConnection, account_id: Uuid, key: Uuid, expected: ExpectedRequest<'_>) -> Result<Idempotency, DomainError> {
  let previous = sqlx::query!(
    r#"
    SELECT kind, amount, counterparty_account_id
    FROM ledger_entries
    WHERE account_id = $1 AND idempotency_key = $2
    "#,
    account_id,
    key,
  )
  .fetch_optional(&mut *conn)
  .await
  .map_err(db_err)?;

  match previous {
    None => Ok(Idempotency::FirstAttempt),
    Some(p) if p.kind == expected.kind && p.amount == expected.amount && p.counterparty_account_id == expected.counterparty_account_id => {
      Ok(Idempotency::AlreadyProcessed)
    }
    Some(_) => Err(DomainError::Conflict(
      "Idempotency-Key was already used for a different request".into(),
    )),
  }
}

async fn set_balance(conn: &mut PgConnection, account_id: Uuid, balance: i64) -> Result<Account, DomainError> {
  let row = sqlx::query_as!(
    AccountRow,
    r#"
    UPDATE accounts
    SET balance = $2, updated_at = NOW()
    WHERE id = $1
    RETURNING id, account_number, currency, balance, type AS account_type, status, created_at
    "#,
    account_id,
    balance,
  )
  .fetch_one(&mut *conn)
  .await
  .map_err(db_err)?;
  Ok(row.into())
}

async fn insert_ledger(conn: &mut PgConnection, entry: LedgerInsert<'_>) -> Result<(), DomainError> {
  // clock_timestamp() (not NOW(), which is the transaction *start* time) is
  // taken while the account row is locked, so per-account entry order always
  // matches the order in which balances actually changed.
  sqlx::query!(
    r#"
    INSERT INTO ledger_entries
      (id, correlation_id, account_id, kind, amount, currency, running_balance, counterparty_account_id, description, idempotency_key, created_at)
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, clock_timestamp())
    "#,
    Uuid::new_v4(),
    entry.correlation_id,
    entry.account_id,
    entry.kind,
    entry.amount,
    entry.currency,
    entry.running_balance,
    entry.counterparty_account_id,
    entry.description,
    entry.idempotency_key,
  )
  .execute(&mut *conn)
  .await
  .map_err(|e| {
    if is_unique_violation(&e) {
      DomainError::Conflict("duplicate request".into())
    } else {
      db_err(e)
    }
  })?;
  Ok(())
}

fn ensure_active(account: &Account) -> Result<(), DomainError> {
  if account.is_active() { Ok(()) } else { Err(DomainError::AccountNotActive) }
}

fn not_found() -> DomainError {
  DomainError::NotFound("account".into())
}

#[async_trait]
impl AccountRepository for PgAccountRepository {
  async fn create_for_user(&self, account: &Account, user_id: Uuid) -> Result<Account, DomainError> {
    let mut tx = self.pool.begin().await.map_err(db_err)?;
    let created = insert_owned_account(&mut tx, account, user_id).await?;
    tx.commit().await.map_err(db_err)?;
    Ok(created)
  }

  async fn list_for_user(&self, user_id: Uuid) -> Result<Vec<Account>, DomainError> {
    let rows = sqlx::query_as!(
      AccountRow,
      r#"
      SELECT a.id, a.account_number, a.currency, a.balance, a.type AS account_type, a.status, a.created_at
      FROM accounts a
      JOIN account_holders h ON h.account_id = a.id
      WHERE h.user_id = $1 AND h.role IN ('owner', 'co_owner')
      ORDER BY a.created_at, a.id
      "#,
      user_id,
    )
    .fetch_all(&self.pool)
    .await
    .map_err(db_err)?;
    Ok(rows.into_iter().map(Account::from).collect())
  }

  async fn find_for_user(&self, account_id: Uuid, user_id: Uuid) -> Result<Option<Account>, DomainError> {
    let row = sqlx::query_as!(
      AccountRow,
      r#"
      SELECT a.id, a.account_number, a.currency, a.balance, a.type AS account_type, a.status, a.created_at
      FROM accounts a
      JOIN account_holders h ON h.account_id = a.id
      WHERE a.id = $1 AND h.user_id = $2 AND h.role IN ('owner', 'co_owner')
      "#,
      account_id,
      user_id,
    )
    .fetch_optional(&self.pool)
    .await
    .map_err(db_err)?;
    Ok(row.map(Account::from))
  }

  async fn deposit(&self, m: &BalanceMovement) -> Result<Account, DomainError> {
    let mut tx = self.pool.begin().await.map_err(db_err)?;
    let account = lock_owned_account(&mut tx, m.account_id, m.user_id).await?.ok_or_else(not_found)?;

    let expected = ExpectedRequest { kind: "deposit", amount: m.amount_cents, counterparty_account_id: None };
    if check_idempotency(&mut tx, account.id, m.idempotency_key, expected).await? == Idempotency::AlreadyProcessed {
      return Ok(account);
    }
    ensure_active(&account)?;

    let new_balance = account.balance
      .checked_add(m.amount_cents)
      .ok_or_else(|| DomainError::Validation("resulting balance is too large".into()))?;
    let updated = set_balance(&mut tx, account.id, new_balance).await?;
    insert_ledger(&mut tx, LedgerInsert {
      correlation_id: Uuid::new_v4(),
      account_id: account.id,
      kind: "deposit",
      amount: m.amount_cents,
      currency: &account.currency,
      running_balance: new_balance,
      counterparty_account_id: None,
      description: None,
      idempotency_key: Some(m.idempotency_key),
    }).await?;

    tx.commit().await.map_err(db_err)?;
    Ok(updated)
  }

  async fn withdraw(&self, m: &BalanceMovement) -> Result<Account, DomainError> {
    let mut tx = self.pool.begin().await.map_err(db_err)?;
    let account = lock_owned_account(&mut tx, m.account_id, m.user_id).await?.ok_or_else(not_found)?;

    let expected = ExpectedRequest { kind: "withdrawal", amount: m.amount_cents, counterparty_account_id: None };
    if check_idempotency(&mut tx, account.id, m.idempotency_key, expected).await? == Idempotency::AlreadyProcessed {
      return Ok(account);
    }
    ensure_active(&account)?;

    if account.balance < m.amount_cents {
      return Err(DomainError::InsufficientFunds);
    }
    let new_balance = account.balance - m.amount_cents;
    let updated = set_balance(&mut tx, account.id, new_balance).await?;
    insert_ledger(&mut tx, LedgerInsert {
      correlation_id: Uuid::new_v4(),
      account_id: account.id,
      kind: "withdrawal",
      amount: m.amount_cents,
      currency: &account.currency,
      running_balance: new_balance,
      counterparty_account_id: None,
      description: None,
      idempotency_key: Some(m.idempotency_key),
    }).await?;

    tx.commit().await.map_err(db_err)?;
    Ok(updated)
  }

  async fn transfer(&self, cmd: &TransferCommand) -> Result<Account, DomainError> {
    let mut tx = self.pool.begin().await.map_err(db_err)?;

    let owns_source = sqlx::query_scalar!(
      r#"
      SELECT EXISTS (
        SELECT 1 FROM account_holders
        WHERE account_id = $1 AND user_id = $2 AND role IN ('owner', 'co_owner')
      ) AS "owns!"
      "#,
      cmd.from_account_id,
      cmd.user_id,
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(db_err)?;
    if !owns_source {
      return Err(not_found());
    }

    let to_account_id = sqlx::query_scalar!(
      "SELECT id FROM accounts WHERE account_number = $1",
      cmd.to_account_number,
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(db_err)?
    .ok_or_else(|| DomainError::NotFound("destination account".into()))?;

    if to_account_id == cmd.from_account_id {
      return Err(DomainError::Validation("cannot transfer to the same account".into()));
    }

    // Lock both rows in a deterministic order (by id). Two opposite transfers
    // (A->B and B->A) would otherwise be able to deadlock each other.
    let ids = [cmd.from_account_id, to_account_id];
    let locked: Vec<Account> = sqlx::query_as!(
      AccountRow,
      r#"
      SELECT id, account_number, currency, balance, type AS account_type, status, created_at
      FROM accounts
      WHERE id = ANY($1)
      ORDER BY id
      FOR UPDATE
      "#,
      &ids[..],
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(db_err)?
    .into_iter()
    .map(Account::from)
    .collect();

    let from = locked.iter().find(|a| a.id == cmd.from_account_id).cloned().ok_or_else(not_found)?;
    let to = locked.iter().find(|a| a.id == to_account_id).cloned()
      .ok_or_else(|| DomainError::NotFound("destination account".into()))?;

    let expected = ExpectedRequest { kind: "transfer_out", amount: cmd.amount_cents, counterparty_account_id: Some(to.id) };
    if check_idempotency(&mut tx, from.id, cmd.idempotency_key, expected).await? == Idempotency::AlreadyProcessed {
      return Ok(from);
    }

    ensure_active(&from)?;
    ensure_active(&to)?;
    if from.currency != to.currency {
      return Err(DomainError::Validation("accounts use different currencies".into()));
    }
    if from.balance < cmd.amount_cents {
      return Err(DomainError::InsufficientFunds);
    }

    let from_balance = from.balance - cmd.amount_cents;
    let to_balance = to.balance
      .checked_add(cmd.amount_cents)
      .ok_or_else(|| DomainError::Validation("resulting balance is too large".into()))?;

    let updated_from = set_balance(&mut tx, from.id, from_balance).await?;
    set_balance(&mut tx, to.id, to_balance).await?;

    // Both legs share a correlation id so the transfer can be audited as one unit.
    let correlation_id = Uuid::new_v4();
    let description = cmd.description.as_deref();
    insert_ledger(&mut tx, LedgerInsert {
      correlation_id,
      account_id: from.id,
      kind: "transfer_out",
      amount: cmd.amount_cents,
      currency: &from.currency,
      running_balance: from_balance,
      counterparty_account_id: Some(to.id),
      description,
      idempotency_key: Some(cmd.idempotency_key),
    }).await?;
    insert_ledger(&mut tx, LedgerInsert {
      correlation_id,
      account_id: to.id,
      kind: "transfer_in",
      amount: cmd.amount_cents,
      currency: &to.currency,
      running_balance: to_balance,
      counterparty_account_id: Some(from.id),
      description,
      idempotency_key: None,
    }).await?;

    tx.commit().await.map_err(db_err)?;
    Ok(updated_from)
  }
}
