# 0007. TUI terminal ownership and thread rules

Status: accepted (records v0.1.0 practice; see SPEC section 12)

## Decision
- The terminal session guard is built before the first terminal mutation, so
  partial setup failures still restore. Restore runs on normal exit, errors,
  editor suspension, and panic; a raw-mode failure still restores cursor and
  screen. The panic hook takes an injectable restore function so tests need
  no real terminal.
- External operations (GitHub, Basecamp) run on a separate store connection
  on a worker thread, never on the terminal thread. On exit, network children
  are killed synchronously with a short bounded reap; the terminal thread
  never waits on a network timeout or a SQLite busy wait.
- While an action is pending, navigation and quit still work but new writes
  are refused, so writes never overlap.
- After an action, the board reloads even on failure: a remote write or part
  of a sync may have succeeded.
- Shift is allowed through as part of uppercase commands and text input;
  other modifier chords are not treated as plain input. Full key events are
  kept at the event-loop boundary.
- `$EDITOR` is a user-owned shell command: it runs through `sh` with the
  private temporary notes file passed as a positional argument.
- Layout keeps columns at least about 20 cells wide (one to six visible); on
  narrow screens the focused column keeps its neighbours where possible.
  List scrolling uses the bordered list's real inner height.
