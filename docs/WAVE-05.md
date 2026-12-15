# Wave 05 — SQLite memory and recovery

Previous head 1c9b433fb48295663318e64efef2af94eb3d565d passed 56 Rust tests. New Python standard-library adapter uses SQLite WAL, FULL synchronous transactions, bounded event counts and revision compare-and-set. Schema v1 to v2 migration, idempotency conflict detection, SHA-256 checkpoint, journal replay, unresolved running tasks and crash tests. No automated replay of side effects. 12 Python tests authored; CI pending.

041 state schema; 042 actual SQLite adapter; 043 transaction; 044 checkpoint; 045 replay; 046 idempotency; 047 abrupt process crash tests; 049 migration tests. 048 PostgreSQL and 050 production persistence acceptance remain open. Integration with Rust scheduler not yet implemented; no distributed worker, remote database, authenticated checkpoint or disk quota claim.

Run `python3 -m unittest discover -s tests_py -v`. Database path and permissions are caller-controlled. PostgreSQL migration must preserve CAS revision, unique event IDs, transaction isolation and fencing semantics; no live PostgreSQL test yet.

## CI acceptance
Run [49431452285](../../actions/runs/49431452285), head 5365e00b01d3eb91c2b4430fea571bef9fb98929, job 152157369300: 56 Rust tests and 12 Python tests passed, including actual crash rollback, persistence after abrupt exit, migration and tamper detection. Release and CLI checks passed. 041–047 and 049 accepted for the SQLite reference adapter; 048 and 050 open (PostgreSQL and integrated scheduler persistence).
