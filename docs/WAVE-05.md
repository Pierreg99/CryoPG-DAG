# Wave 05 — SQLite memory and recovery

Previous head 1c9b433fb48295663318e64efef2af94eb3d565d passed 56 Rust tests. New Python standard-library adapter uses SQLite WAL, FULL synchronous transactions, bounded event counts and revision compare-and-set. Schema v1 to v2 migration, idempotency conflict detection, SHA-256 checkpoint, journal replay, unresolved running tasks and crash tests. No automated replay of side effects. 12 Python tests authored; CI pending.

041 state schema; 042 actual SQLite adapter; 043 transaction; 044 checkpoint; 045 replay; 046 idempotency; 047 abrupt process crash tests; 049 migration tests. 048 PostgreSQL and 050 production persistence acceptance remain open. Integration with Rust scheduler not yet implemented; no distributed worker, remote database, authenticated checkpoint or disk quota claim.

Run `python3 -m unittest discover -s tests_py -v`. Database path and permissions are caller-controlled. PostgreSQL migration must preserve CAS revision, unique event IDs, transaction isolation and fencing semantics; no live PostgreSQL test yet.
