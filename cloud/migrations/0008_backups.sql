-- Encrypted account backups (proposal 37): one opaque ciphertext per upload. The key never
-- reaches the cloud, so a dump of D1 or R2 cannot read a backup.
CREATE TABLE IF NOT EXISTS backups (
  id TEXT PRIMARY KEY,
  computer_id TEXT NOT NULL,
  owner_user_id TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  size INTEGER NOT NULL,
  created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS backups_computer ON backups(computer_id, owner_user_id, created_at DESC);
