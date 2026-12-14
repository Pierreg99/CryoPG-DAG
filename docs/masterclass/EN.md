# Masterclass EN — Lesson 01

A DAG is a directed graph without cycles. A → B means A must be planned before B. Kahn's algorithm counts incoming edges, selects a ready node and decrements its dependents' counts. The ordered ready set makes output reproducible.

## Practice

1. Prepare Rust and Cargo.
2. Run cargo test --locked --offline --all-targets.
3. Run cargo run --locked --offline -- demo.
4. Compare the diamond and cycle tests in tests/graph.rs.

The graph builder may contain longer cycles before compile(). A cycle never returns a partial plan. A plan is neither task execution nor security approval. Graph size limits are not an OS sandbox.
