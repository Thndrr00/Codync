-- Encrypted account backups (proposal 37), third pass: the owner a 0009 row was missing at the time.
--
-- 0009 gave every backup its computer's owner, and kept the ones whose computer had no account then
-- with an empty owner so the sweep could still remove them with their ciphertext. A computer that
-- joined an account afterwards has an owner now, and its old backups should belong to it again:
-- backfill those rows so listing and the sweep see them as the account's (or, when the computer
-- left, so the sweep drops them as another account's).
UPDATE backups
SET owner_user_id = (SELECT c.owner_user_id FROM computers c WHERE c.id = backups.computer_id)
WHERE owner_user_id = ''
  AND EXISTS (
    SELECT 1 FROM computers c WHERE c.id = backups.computer_id AND c.owner_user_id IS NOT NULL
  );

-- The 15-minute sweep looks for rows past 90 days regardless of computer, and an account's complete
-- list (when a computer is removed) scans by owner. `backups_computer` already serves one computer's
-- newest-first list.
CREATE INDEX IF NOT EXISTS backups_age ON backups(created_at);
CREATE INDEX IF NOT EXISTS backups_owner ON backups(owner_user_id, created_at DESC);
