# Architecture decision records

Code in this repo carries no comments (ADR 0000). A decision that a reader
cannot see from the code, its names, or its tests lives here instead. The
binding product design stays in `docs/features/v1/SPEC.md`; these records
hold the implementation choices underneath it.

| ADR | Decision |
|---|---|
| [0000](0000-no-code-comments.md) | No code comments; ratcheted lint |
| [0001](0001-layer-boundaries.md) | Layer boundaries and external CLIs |
| [0002](0002-store-transactions-and-revisions.md) | Store transactions, revisions, and validation order |
| [0003](0003-github-sync.md) | GitHub fetch limits and sync identity |
| [0004](0004-basecamp-mirror.md) | Basecamp mirror boundary, leases, and redaction |
| [0005](0005-subprocess-lifecycle.md) | Subprocess deadlines, cancellation, and reaping |
| [0006](0006-mcp-transport.md) | MCP transport framing and bounds |
| [0007](0007-tui-terminal-and-threads.md) | TUI terminal ownership and thread rules |
| [0008](0008-test-isolation.md) | Test isolation |
| [0009](0009-release-archives.md) | Release archive handling |

New records: next number, `NNNN-short-title.md`, sections Status, Context,
Decision, Consequences. Add a row above.
