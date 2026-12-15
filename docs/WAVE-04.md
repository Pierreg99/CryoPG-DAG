# Wave 04 — agent and proof DAG

Parent c7352303efeddd1eb5121a6073f0fdae1c7042dd verified with 43 tests.
Scope: 031 typed tasks, 032 manifests, 033 trusted agent dispatch, 034 approval dependency, 035 reasoning contract, 036 typed proof nodes, 037 verification, 038 provenance, 039 local Horn-rule symbolic adapter, 040 regression. 13 new tests authored; CI pending.

AgentRuntime consumes a trusted host approval set and checks the direct dependency and manifest at construction. Approvals are checked again at dispatch. No identity authentication, live providers, cryptographic signatures or OS isolation. No arbitrary commands.

Proof verifier accepts caller-trusted axioms and nonempty propositional Horn rules, exact verified parent facts, unique fact per premise, no cyclic or partial proof. Provenance records rule or axiom and parent IDs. Not a general theorem prover, not an external Synapse integration. External agent and symbolic federation remain unverified.

Reproduce: cargo test --locked --offline --all-targets.

## CI acceptance
Run [49431228273](../../actions/runs/49431228273), head 1c9b433fb48295663318e64efef2af94eb3d565d, job 152156595803: 56 tests passed, zero failed; release and CLI checks succeeded. Local typed agent/proof functionality accepted. 033 and 039 remain partial for live/external integration; 031–032, 034–038, 040 accepted in scope.
