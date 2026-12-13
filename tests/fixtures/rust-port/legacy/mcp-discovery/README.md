# MCP stdio discovery fixture

This directory contains a fixed three-message discovery transcript for the
legacy `AiDe.Mcp` stdio transport. `requests.ndjson` is sourced from the exact
wire request lines in proof `docs/proof/rust-baseline-mcp-stdio.md` at blob
`53fe9f8d5536a90fa0772de9cf5329294b966a7b`; consumers send all three UTF-8
lines in order and then close stdin.

Run the checker on a captured stdout file; it uses only the Python standard
library and never starts a server:

```text
python check_stdout.py PATH_TO_STDOUT
```

The checker accepts only two JSON-RPC 2.0 success objects with integer IDs 1
and 2, protocol `2024-11-05`, and the five ordered advertised tool names. It
intentionally does not hardcode server identity, a historical capture digest
or byte size, or the full tool schema.

**Unverified scope:** server registration and permissions, invoking any tool,
release/shipped discovery, and Rust parity. A passing capture verifies only
this discovery contract for that captured process.