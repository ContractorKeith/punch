# 0002. Store transactions, revisions, and validation order

Status: accepted (records v0.1.0 practice)

## Decision
### Opening the store
- Check the schema version before changing the journal mode, so an
  unsupported (newer) store is refused untouched.
- Re-read the version inside the migration transaction: another opener may
  have migrated while this connection waited.
- Journal-mode changes can return `SQLITE_BUSY` without calling SQLite's busy
  handler, so the switch retries itself against a 5 s deadline.

### Transactions
- Reads use `read_transaction`: a consistent WAL snapshot that does not
  reserve the write lock.
- Mutations use `transaction`, which takes the write lock before reading
  current state, so every mutating op serializes at the same boundary.
- `data_version` is a connection-local counter that changes after another
  connection commits. The TUI reads it before loading, so a commit that lands
  during the load causes another poll rather than being missed.
- The shared dependency scan selects only ids and derived columns. Notes and
  other detail load after filtering, ordering, and `LIMIT`; a single-task read
  never decodes unrelated tasks' detail.

### Revisions and snapshots
- `bump_revision` refuses an exhausted revision before any task or dependency
  row is written.
- `update_task` compares the snapshot's revision inside the same transaction
  as the one existing op it wraps. Only id and revision come from the
  snapshot; every other field is read fresh.
- A GitHub refresh that changes only `fetched_at` is not a change: the cache
  timestamp updates without a revision bump, because the TUI's stale checks
  and the Basecamp mirror both key off revision.

### Validation
- `add` validates everything, including the next SQLite rowid, before
  writing, so a failed plan item leaves nothing behind. A new task may depend
  on the id it is about to receive.
- `add_plan` runs all valid items in one transaction; validation failures
  never write.
- Timestamps (SPEC section 4: UTC RFC 3339) are written by one `ops::now`
  with exactly nine fractional digits, e.g. `2026-11-01T00:00:00.000000000Z`.
  Every timestamp has the same width, so lexical order matches time order and
  output sizes are predictable. Rows written by v0.1.0 may carry shorter
  fractions; readers parse, never slice.
- Due dates must be exactly `YYYY-MM-DD` so lexical ordering in SQL matches
  date ordering.
- In `Edit`, `due: None` leaves the due date unchanged and `Some(None)`
  clears it.
- `note` appends timestamped notes and is not idempotent; `add` is idempotent.

### Claims
- `claim_task` writes the GitHub assignment first and commits local state
  only after it succeeds. The board snapshot is checked before the remote
  write and again before the local commit. No SQLite write lock is held while
  waiting on GitHub, and local fields are re-read after the remote call so
  concurrent local edits survive.
