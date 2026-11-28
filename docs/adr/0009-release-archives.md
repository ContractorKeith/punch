# 0009. Release archive handling

Status: accepted (records v0.1.0 practice; see docs/releasing.md)

## Decision
- Archive checks read to the end of the gzip stream, because tar readers may
  stop at the end-of-archive blocks before the gzip trailer is verified.
- Only the `punch` binary is read out of a release archive. Arbitrary archive
  paths and links are never extracted.
