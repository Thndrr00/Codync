-- Encrypted account backups (proposal 37) are scoped to the account that owns the computer that
-- made them. 0008 may already have run before a backup knew its owner, so an existing `backups`
-- table can lack `owner_user_id`; D1 never re-runs an applied migration, so the change has to
-- reach those databases from here.
--
-- SQLite cannot add a column only when it is missing, so this rebuilds the table either way. The
-- copy never reads the old column: it takes the owner from the computer that made the backup, the
-- same rule the sweep applies (a backup whose owner differs from its computer's is dropped).
ALTER TABLE backups RENAME TO backups_before_owner;

CREATE TABLE backups (
  id TEXT PRIMARY KEY,
  computer_id TEXT NOT NULL,
  owner_user_id TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  size INTEGER NOT NULL,
  created_at INTEGER NOT NULL
);

-- A backup of a computer with no owner is not kept, the same as the sweep does.
INSERT INTO backups (id, computer_id, owner_user_id, sha256, size, created_at)
SELECT b.id, b.computer_id, c.owner_user_id, b.sha256, b.size, b.created_at
FROM backups_before_owner AS b
JOIN computers AS c ON c.id = b.computer_id
WHERE c.owner_user_id IS NOT NULL;

DROP TABLE backups_before_owner;

CREATE INDEX IF NOT EXISTS backups_computer ON backups(computer_id, owner_user_id, created_at DESC);
