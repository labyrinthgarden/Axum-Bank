use chrono::{DateTime,Utc};
use uuid::Uuid;

#[derive(Debug,Clone)]
pub struct LedgerEntry {
  pub id:Uuid,
  pub kind:String,
  pub amount_cents:i64,
  pub running_balance:i64,
  pub currency:String,
  pub counterparty_amount_number:Option<String>,
  pub description:Option<String>,
  pub created_at:Datetime<Utc>
}
