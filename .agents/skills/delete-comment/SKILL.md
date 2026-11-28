---
name: delete-comment
description: "Sweep punch's remaining code comments: classify each as tautology, excuse, stale, or decision record; delete it, file an issue for excuses, move decisions into docs/adr; then ratchet the comment-lint baseline down. Use for /delete-comment, 'delete the comments', 'comment sweep', or when the comment lint fails."
---

# delete-comment — punch

Rule and exemptions: `docs/adr/0000-no-code-comments.md`. Linter:
`scripts/comment_lint.py`; baseline: `scripts/comment-baseline.txt`.

## 1. Inventory

```bash
python3 scripts/comment_lint.py --list 2>/dev/null
```

Each line is `path:line: comment`. Scope is the paths given with the
command, or everything listed. Read every comment with enough surrounding
code to judge it; adjacent comment lines are one comment.

## 2. Classify each comment

| Kind | Test | Action |
|---|---|---|
| Tautology | The code, names, or test name already say it | Delete |
| Stale | Names a phase, a pre-fix run, missing code, or behaviour that no longer holds | Delete |
| Excuse | Justifies a shortcut: sleeps, magic slack, positional tuples, string-matching special cases, tests that read source, a macro saving one line, coverage left to "another test" | Delete and file an issue |
| Decision record | A non-obvious constraint or choice a careful reader could not recover from the code and would break by "simplifying" | Move to an ADR, then delete |

When unsure between tautology and decision record, ask: would a competent
reader who deletes or rewrites this code without the comment introduce a
bug? Yes means decision record.

Not comments, do not touch: `// SAFETY:` blocks (clippy requires them),
shebangs, string contents, Python docstrings. Conversions instead of
deletion: lint suppressions become `#[allow(lint, reason = "...")]`; clap
doc comments become `#[command(about = "...")]` with the trailing period
dropped, and `cargo run -- --help` must match before and after. Applied
migrations under `store/migrations/` are immutable: record the decision in an
ADR and leave the comment in the baseline.

## 3. Act

- Decision records: add to the matching ADR in `docs/adr/` (see the index in
  `docs/adr/README.md`), or add a new numbered ADR and index row. State the
  decision, not the history.
- Excuses: one issue per hack, `gh issue create --label comment-debt` with
  file:line, the deleted comment quoted, why it is a hack, and the fix. Check
  `gh issue list --label comment-debt` first so you do not file duplicates.
- Delete the comment lines. If a comment trails code, remove only the
  comment. Run `cargo fmt --all`.

## 4. Ratchet and verify

```bash
python3 scripts/comment_lint.py --update   # lowers counts, never raises
python3 scripts/test_comment_lint.py
python3 scripts/comment_lint.py
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

All must pass. Commit as `refactor: delete code comments (<scope>)` and list
every comment's classification in the PR body under "Comment ledger", with
the issue numbers and ADRs touched.

## 5. Report

Comments found, deleted per kind, issues filed, ADRs touched, lines shed
(`git diff --shortstat`), and what remains in the baseline and why.
