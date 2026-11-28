# 0004. Basecamp mirror boundary, leases, and redaction

Status: accepted (records v0.1.0 practice; see SPEC section 10)

## Decision
- Every task mutation, including `add_plan`'s single transaction, passes
  through `ops::bc::mutate`. Retry intent (the dirty flag) is saved in the
  same transaction as the local change.
- The mirror never attaches a stale destination or overwrites a card
  association created by another process.
- Card creation takes a short lease (`basecamp_cards.create_claim`,
  migration 0003, five-minute TTL) so concurrent mirrors cannot create the
  same card twice. A fresh lease left by a crashed process is skipped until
  it expires.
- Diagnostics are sanitized at both the adapter and ops boundaries, including
  errors from injected adapters:
  - Credential values are found with a JSON string deserializer, so escapes
    and Unicode cannot hide the real closing quote.
  - A malformed or unterminated credential is redacted to the end of input.
  - The replacement is a JSON string (`"[REDACTED]"`) so sanitizing twice is
    stable.
  - Redaction happens before truncation, so a credential crossing the cutoff
    is removed entirely.
