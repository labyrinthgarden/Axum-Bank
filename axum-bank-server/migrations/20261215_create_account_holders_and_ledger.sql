CREATE TABLE account_holders (
  account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  user_id UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  role TEXT NOT NULL DEFAULT 'owner',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  PRIMARY KEY (account_id, user_id),
  CONSTRAINT account_holders_role_valid CHECK (role IN ('owner', 'co_owner', 'beneficiary', 'tutor'))
);

CREATE INDEX idx_account_holders_user_id ON account_holders (user_id);

-- Every balance change is recorded here inside the same DB transaction that
-- updates accounts.balance. Amounts are integer cents, like accounts.balance.
CREATE TABLE ledger_entries (
  id UUID PRIMARY KEY,
  correlation_id UUID NOT NULL,
  account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
  kind TEXT NOT NULL,
  amount BIGINT NOT NULL,
  currency CHAR(3) NOT NULL,
  running_balance BIGINT NOT NULL,
  counterparty_account_id UUID REFERENCES accounts(id) ON DELETE RESTRICT,
  description TEXT,
  -- Client-supplied key used to make money movements safe to retry.
  idempotency_key UUID,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CONSTRAINT ledger_entries_kind_valid CHECK (kind IN ('initial_deposit', 'deposit', 'withdrawal', 'transfer_in', 'transfer_out')),
  CONSTRAINT ledger_entries_amount_positive CHECK (amount > 0),
  CONSTRAINT ledger_entries_running_balance_non_negative CHECK (running_balance >= 0),
  CONSTRAINT ledger_entries_currency_iso CHECK (currency ~ '^[A-Z]{3}$'),
  CONSTRAINT ledger_entries_description_length CHECK (description IS NULL OR length(description) <= 140)
);

CREATE INDEX idx_ledger_entries_account_created ON ledger_entries (account_id, created_at DESC, id DESC);
CREATE INDEX idx_ledger_entries_correlation ON ledger_entries (correlation_id);
CREATE UNIQUE INDEX ux_ledger_entries_idempotency
  ON ledger_entries (account_id, idempotency_key)
  WHERE idempotency_key IS NOT NULL;

-- The ledger is append-only: corrections must be new compensating entries.
CREATE FUNCTION ledger_entries_reject_mutation() RETURNS trigger AS $$
BEGIN
  RAISE EXCEPTION 'ledger_entries is append-only';
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER ledger_entries_append_only
  BEFORE UPDATE OR DELETE ON ledger_entries
  FOR EACH ROW EXECUTE FUNCTION ledger_entries_reject_mutation();
