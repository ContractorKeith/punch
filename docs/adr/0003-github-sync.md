# 0003. GitHub fetch limits and sync identity

Status: accepted (records v0.1.0 practice; see SPEC section 9)

## Decision
- Timeline and closing-reference connections are paginated in the adapter.
  Walks stop at 100 pages (10,000 nodes) even if GitHub keeps returning fresh
  cursors.
- List calls pass an explicit limit; `gh` paginates internally but defaults
  to 30 results.
- PR author filtering happens locally: `gh --author` goes through search,
  which caps results at 1,000.
- Non-PR inline fragments in a timeline carry no PR fields and are skipped.
- Sync pulls each repository atomically and reports per-project failures
  without losing projects that succeeded.
- Cards already stored are refreshed by number even when they fall outside
  the current open/scope query.
- A PR that closes an imported issue is not imported as a new card, but a PR
  imported before its issue keeps its identity and local metadata.
- The refresh loop replaces existing cards by keyed lookup, never by scanning
  the item list, to stay linear.
