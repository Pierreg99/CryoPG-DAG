# Agent profiles — contracts, not deployed agents

| Role | Input | Output | Boundary |
|---|---|---|---|
| Planner | graph + declared limits | proposed plan | no execution |
| Validator | graph | plan or typed rejection | no external calls |
| Runtime (planned) | approved plan | task evidence | denied by default until execution adapter exists |
| Reviewer | commit + test logs | evidence-based decision | no automatic merge |

Sequential wave gate: one bounded development wave; review failures before proceeding. No paid provider calls, private repository data, secrets or implicit publish permissions. Profiles are documentation only.
