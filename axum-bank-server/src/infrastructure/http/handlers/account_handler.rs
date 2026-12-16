use axum::{extract::State, http::StatusCode, Json};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::application::use_cases::transfer::TransferInput;
use crate::errors::app_error::AppError;
use crate::infrastructure::http::dto::account_dto::{AccountResponse, AmountRequest, CreateAccountRequest, TransactionResponse, TransactionsQuery, TransferRequest};
use crate::infrastructure::http::extractors::{ApiJson, ApiPath, ApiQuery, AuthUser, IdempotencyKey};

pub async fn create_account(
  State(state): State<AppState>,
  auth: AuthUser,
  ApiJson(payload): ApiJson<CreateAccountRequest>,
) -> Result<(StatusCode, Json<AccountResponse>), AppError> {
  let account = state.create_account.execute(auth.user_id, payload.account_type.into()).await?;
  Ok((StatusCode::CREATED, Json(AccountResponse::from(account))))
}

pub async fn list_accounts(
  State(state): State<AppState>,
  auth: AuthUser,
) -> Result<Json<Vec<AccountResponse>>, AppError> {
  let accounts = state.list_accounts.execute(auth.user_id).await?;
  Ok(Json(accounts.into_iter().map(AccountResponse::from).collect()))
}

pub async fn get_account(
  State(state): State<AppState>,
  auth: AuthUser,
  ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<AccountResponse>,AppError>{
  let account = state.get_account.execute(auth.user_id, id).await?;
  Ok(Json(AccountResponse::from(account)))
}

pub async fn list_transactions(
  State(state): State<AppState>,
  auth: AuthUser,
  ApiPath(id): ApiPath<Uuid>,
  ApiQuery(query): ApiQuery<TransactionsQuery>,
) -> Result<Json<Vec<TransactionResponse>>, AppError> {
  let entries = state.list_transactions.execute(auth.user_id, id, query.limit).await?;
  Ok(Json(entries.into_iter().map(TransactionResponse::from).collect()))
}

pub async fn deposit(
  State(state): State<AppState>,
  auth: AuthUser,
  IdempotencyKey(key): IdempotencyKey,
  ApiPath(id): ApiPath<Uuid>,
  ApiJson(payload): ApiJson<AmountRequest>
) -> Result<Json<AccountResponse>,AppError> {
  let account = state.deposit.execute(auth.user_id, id, payload.amount_cents, key).await?;
  Ok(Json(AccountResponse::from(account)))
}

pub async fn transfer(
  State(state): State<AppState>,
  auth: AuthUser,
  IdempotencyKey(key): IdempotencyKey,
  ApiPath(id): ApiPath<Uuid>,
  ApiJson(payload): ApiJson<TransferRequest>
) -> Result<Json<AccountResponse>, AppError> {
  let account = state.transfer.execute(auth.user_id, TransferInput {
    from_account_id: id,
    to_account_number: payload.to_account_number,
    amount_cents: payload.amount_cents,
    description: payload.description,
    idempotency_key: key,
  }).await?;
  Ok(Json(AccountResponse::from(account)))
}

pub async fn withdraw(
  State(state): State<AppState>,
  auth: AuthUser,
  IdempotencyKey(key): IdempotencyKey,
  ApiPath(id): ApiPath<Uuid>,
  ApiJson(payload): ApiJson<AmountRequest>
) -> Result<Json<AccountResponse>,AppError> {
  let account = state.withdraw.execute(auth.user_id, id, payload.amount_cents, key).await?;
  Ok(Json(AccountResponse::from(account)))
}
