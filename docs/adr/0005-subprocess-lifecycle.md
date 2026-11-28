# 0005. Subprocess deadlines, cancellation, and reaping

Status: accepted (records v0.1.0 practice)

## Decision
- All external CLI calls go through `process::run_command`, which enforces a
  deadline and drains stdout and stderr while polling, so large responses
  never block on pipe capacity. Only the reader and the final diagnostic
  snapshot touch the capture buffer.
- A `Cancellation` belongs to one board action and covers every CLI call that
  action makes. `Cancellation::run` scopes it to the current worker thread
  and restores the previous state on unwind too.
- `cancel` holds the same lock as spawn and registration, so no child can
  start after shutdown begins and escape it.
- Children run in their own process group. Exit is observed with `waitid`
  and `WNOWAIT`, which keeps even an exited leader's PID reserved; the group
  is killed and deregistered under the cancellation lock before the single
  reaping wait. The deadline still holds when a helper in a different process
  group keeps the output pipes open after the leader exits.
