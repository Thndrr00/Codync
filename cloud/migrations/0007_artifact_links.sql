-- Public artifact links ("Anyone with the link"): one row per shared snapshot. The HTML lives in the
-- ARTIFACTS R2 bucket as `<computer_id>/<id>`; nothing here is a token, so a database dump alone
-- cannot open a link. `revoked_at` and `expires_at` stop a link before R2 is read; the 15-minute sweep
-- removes both the row and its object.
CREATE TABLE artifact_links (
  id          TEXT PRIMARY KEY,
  computer_id TEXT NOT NULL REFERENCES computers(id),
  artifact_id TEXT NOT NULL,
  sha256      TEXT NOT NULL,
  size        INTEGER NOT NULL,
  created_at  INTEGER NOT NULL,
  expires_at  INTEGER NOT NULL,
  revoked_at  INTEGER
);
CREATE INDEX artifact_links_computer ON artifact_links(computer_id, artifact_id);
CREATE INDEX artifact_links_expiry ON artifact_links(expires_at);
