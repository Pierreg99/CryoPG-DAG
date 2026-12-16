# README audit / Design-Abnahme

Source main `7da4ee499c85efa12c4eea1bffc57c9cdf73b09e`. Evidence run 49442507247. Documentation-only patch; no runtime behavior change.

| Gate | State / evidence |
|---|---|
| Relative Markdown links | PASS: 100 Markdown link occurrences inspected in modified docs before this audit, relative targets checked against repository tree and proposed files; external links and GitHub Actions routes not treated as filesystem paths |
| CTA assets | PASS: 10 local SVGs generated, title/description present; static checks found no scripts, handlers, foreign objects or external href/src |
| Contrast | Computed sRGB ratios on #080D26: #E8EBFF 16.20:1, #C4CFEF 12.34:1, #58F4EC 14.20:1, #9898FF 7.55:1, #EE84D6 8.13:1. Text/background pairing only; not a full accessibility audit |
| Claims | PASS: 80/100 ledger checkboxes counted; 125 Linux and 63 Windows executions tied to CI logs; open release gates retained |
| Bilingual navigation | PASS: DE/EN labels, text fallbacks and safety boundaries preserved |
| Actual GitHub rendering and keyboard/mobile QA | NOT_RUN; static review only |
| Candidate CI | NOT_RUN at authoring; see draft PR checks |

No project license assigned; no private design source contents copied, no merge or release. Rollback: revert documentation-only commit on feature branch or close draft PR.
