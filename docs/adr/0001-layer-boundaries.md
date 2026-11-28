# 0001. Layer boundaries and external CLIs

Status: accepted (records v0.1.0 practice; see SPEC sections 3 and 13)

## Decision
- `punch_core::ops` is the only write path. The CLI, TUI, and MCP adapters
  call ops and never touch the store directly. CLI commands and presenters
  live in `crates/punch/src/cli`.
- `store` owns the SQLite connection, migrations, and every SQL statement.
  Query methods run inside a single transaction handed to them by ops.
- `model` holds domain values and operation payloads with no adapter
  dependencies. `derive` computes the GitHub column (first matching rule wins)
  independently of storage and adapters. `error` holds the stable refusal
  codes shared by all adapters (`docs/refusal-codes.md`).
- GitHub and Basecamp are trait boundaries. Authentication and transport
  belong to the installed `gh` and `basecamp` (0.21) CLIs; punch never stores
  credentials. The Basecamp adapter always passes explicit project and table
  scope for card create, move, and update.
- `Store::with_basecamp` replaces the Basecamp boundary so callers and tests
  can inject fixtures.
- Ops modules are flattened into one `punch_core::ops` API.
- The MCP server reuses the CLI dispatcher (`execute_with_plan`): MCP hands
  it a plan that is already validated and size-bounded. MCP tool schemas and
  argument conversion are generated from clap's command definitions, so the
  two surfaces cannot drift. `add --file` (plan import) is its own MCP tool.
  SPEC section 11 excludes `board`, `mcp`, and `setup` from the catalog.
- Agent rules (no `done`, no archive; archive and unarchive are person-only)
  are enforced in ops.
