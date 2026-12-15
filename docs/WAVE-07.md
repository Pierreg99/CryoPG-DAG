# Wave 07 — DAG Studio

Prior head 8a118033867877818e0ae45818090891e024718c verified with 80 tests. Static local graph editor: model, SVG canvas, forms for nodes/edges, validation status, timeline, critical path, IR import/export, browser regression, accessible labels and table. 8 Node tests and a real browser harness authored; CI pending. Lower editor limits: 200 nodes, 1000 edges; no persistence, drag-drop, authenticated remote access or WCAG audit claimed. No task execution and no external network requests from the UI.

Run:
- node --test studio/model.test.cjs
- python3 scripts/browser_smoke.py (installed Chrome/Chromium required; sandbox stays enabled)
- python3 -m http.server 8000 --bind 127.0.0.1 --directory studio

Open http://127.0.0.1:8000. Browser harness checks actual DOM, SVG, cycle rejection, edit, import/export and path calculations. Accessibility independent review remains open.
