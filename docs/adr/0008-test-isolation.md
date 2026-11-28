# 0008. Test isolation

Status: accepted (records v0.1.0 practice)

## Decision
- Tests that need environment variables (store, TUI) re-run themselves in a
  child process with their own `PUNCH_STATE_DIR`, so parallel Rust tests
  never mutate process-global environment. Tests that can, open the store at
  an explicit path instead.
- External tools are fakes on `PATH`. The fake `gh` logs its arguments and
  never touches the network; `packaging/check.sh` installs fail-closed `gh`
  and `basecamp` shims so any unexpected call exits 97.
- GitHub cards needed by store tests are inserted directly rather than
  through sync.
- Release tests use a fixed release fixture so they stay valid after version
  bumps, and their archives hold distinct test bytes that are never
  published.
