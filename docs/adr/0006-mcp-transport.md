# 0006. MCP transport framing and bounds

Status: accepted (records v0.1.0 practice; see SPEC section 11)

## Decision
- Synchronous, newline-delimited JSON-RPC. Stdout carries protocol responses
  only. Notifications, including `initialized`, never get a response.
- A request line may be at most the payload cap plus CRLF. Oversize lines,
  including a final line with no newline, are drained without buffering and
  refused. A plan request never waits for stdin EOF or reads the next request.
- Incoming JSON is parsed as raw tokens so serde_json's private
  arbitrary-precision number tag cannot turn a wire object into a number;
  real numbers keep exact precision.
- The result size cap counts the whole response, envelope and JSON escaping
  included, not just the domain data.
- Write results return a small receipt that identifies what was committed
  without echoing large task fields or diagnostics. Sync outcomes are
  identified by project slug, not database id.
- Plan files: symlinks are resolved, then anything that is not a regular file
  (devices, FIFOs) is refused, since it could block or consume the transport.
  The 1 MiB cap is checked on metadata and again on the bytes read, which
  covers a file that grows in between. Stdin (`-`) is reserved for the
  transport.
- When converting tool arguments to CLI arguments, named options come first
  and positionals follow `--`, so titles or references starting with `-` are
  not read as flags.
