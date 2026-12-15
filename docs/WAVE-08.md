# Wave 08 — local interfaces

Prior head 68b08ad9134456d594bfe7db30b64b0e590732f2 verified: 88 tests plus actual browser E2E. New Rust analysis API and CLI validate/plan/explicit local file input, Python SDK over actual compiled Rust binary, TypeScript-declared Node client, loopback-only read-only REST, and modern MCP 2026-07-28 stdio subset. Three Rust, four Python and two Node tests authored. CI pending.

REST: POST /v1/analyze, GET /v1/health. Exact loopback Host, no Origin or transfer encoding, 2 MiB request limit and 1 MiB IR limit, sequential request handling, 5-second compiler invocation timeout. No public deployment, authentication or execution endpoint. Explicit binary path is trusted host configuration, not request data. TypeScript duration is a decimal string to preserve u64. See openapi-v1.json.

MCP: stateless metadata, server/discover, ping, tools/list, tools/call; one read-only tool dag_analyze. Unknown versions rejected. No legacy handshake, subscriptions, HTTP transport, external SDK or conformance-suite certification. Reference: https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning and /server/discover and /server/tools.

```sh
cargo build --locked --offline --release
export DAG_BINARY="$PWD/target/release/cryopg-dag"
export PYTHONPATH="$PWD/sdk/python"
python3 -m unittest discover -s tests_sdk -v
node --test sdk/typescript/integration.test.mjs
python3 -m cryopg_dag_sdk.rest --binary "$DAG_BINARY" --port 8001
python3 -m cryopg_dag_sdk.mcp --binary "$DAG_BINARY"
```

Source distributions are private/local only; no registry upload. Independent protocol conformance and SDK packaging acceptance remain separate gates.
