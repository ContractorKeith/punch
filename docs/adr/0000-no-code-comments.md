# 0000. No code comments

Status: accepted, 2026-11-28

## Context
Comments written while building punch fell into four kinds: tautologies that
repeated the code, stale notes about earlier phases, excuses that let a hacky
implementation stand, and real decision records. Only the last kind earns its
place, and it is easier to find, review, and keep current in one folder than
scattered through source files.

## Decision
- Source files (`*.rs`, `*.py`, `*.sh`, `*.sql`, shell scripts without an
  extension) carry no comments. `scripts/comment_lint.py` enforces this in CI.
- Exempt: `// SAFETY:` blocks, which `clippy::undocumented_unsafe_blocks`
  requires, and shebang lines. Lint suppressions state their reason in the
  attribute: `#[allow(lint, reason = "...")]`. Clap help text uses
  `#[command(about = "...")]`, not doc comments.
- Decisions go in `docs/adr/`. Excuses become GitHub issues labelled
  `comment-debt`.
- Ratchet: `scripts/comment-baseline.txt` lists files still allowed comments
  and how many. A file may not exceed its count; when a count drops, the
  baseline must be lowered (`python3 scripts/comment_lint.py --update`, which
  never raises a count). New files start at zero.
- Applied migrations are immutable, so
  `0003_basecamp_create_claim.sql` keeps its one comment in the baseline; its
  decision is also recorded in ADR 0004.
- The `/delete-comment` skill (`.agents/skills/delete-comment`) repeats the
  sweep.

## Consequences
Names, types, and tests have to carry intent. Reviewers look for an ADR or
an issue when a change needs explaining.
