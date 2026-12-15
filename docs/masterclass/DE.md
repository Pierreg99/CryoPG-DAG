# Masterclass DE — Lektion 01

Ein DAG ist ein gerichteter Graph ohne Zyklen. A → B bedeutet: A muss vor B eingeplant werden. Kahn zählt eingehende Kanten, wählt einen Knoten ohne offene Vorgänger und reduziert die Zähler seiner Nachfolger. Die sortierte Bereitschaftsmenge macht das Ergebnis reproduzierbar.

## Praxis

1. Rust und Cargo bereitstellen.
2. cargo test --locked --offline --all-targets ausführen.
3. cargo run --locked --offline -- demo ausführen.
4. In tests/graph.rs das Diamond-Beispiel und den Zyklustest vergleichen.

Der Graph kann vor compile() längere Zyklen enthalten. Bei einem Zyklus wird kein Teilplan ausgegeben. Ein Plan bedeutet keine Task-Ausführung oder Sicherheitsfreigabe. Die Grenzen für Knoten und Kanten sind keine OS-Sandbox.

## Lektion 02 — Graph-IR und kritischer Pfad

CRYODAG 1 ist ein versioniertes UTF-8-Zeilenformat. Knoten erhalten positive ganzzahlige Dauern. Kanten folgen auf Knoten. Der Export sortiert IDs und Kanten deterministisch. Fehler liefern Zeilennummern oder einen geschlossenen Zykluspfad. Die Importgröße ist auf 16 MiB begrenzt.

Übung: `cargo run --locked --offline -- critical < examples/diamond.dag`. Erwartung: Dauer 8, Pfad a → b → d. Das ist ein Abhängigkeitsmodell ohne Ressourcenbeschränkung, keine gemessene Laufzeit. CI-Nachweis: Run 49421726752, 30 Tests bestanden. [Spezifikation](../IR-V1.md).

## Lektion 03 — Scheduler

Eine Lease reserviert einen Slot bis zur bestätigten Beendigung. Prioritäten werden absteigend, IDs bei Gleichstand aufsteigend sortiert. Fehler blockieren Nachfolger; Wiederholungen sind begrenzt. Zeitüberschreitung und Abbruch beenden keine fremden Threads. Der vertrauenswürdige Callback-Adapter führt echte Threads aus und wartet auf deren Abschluss. Keine OS-Sandbox. Übung: `cargo test --locked --offline --test scheduler`. CI-Nachweis: Run 49430987192, 43 Tests bestanden; harte Unterbrechung und OS-Isolation bleiben offen.

## Lektion 04 — Agenten- und Beweisgraphen

Jede Arbeitsaufgabe benötigt eine erlaubte Fähigkeit und einen direkten Genehmigungsvorgänger. Die Genehmigung wird vor dem Callback erneut geprüft. Ein Beweis verwendet vertrauenswürdige Axiome und explizite Horn-Regeln; jede Ableitung muss exakt ihre verifizierten Voraussetzungen besitzen. Herkunftsdaten speichern Regel und Elternknoten. Kein externer Agent, keine allgemeine Beweismaschine. Übung: `cargo test --locked --offline --test agent_proof`.

## Lektion 05 — Persistente Zustände

SQLite speichert Zustandsänderung und Ereignis in einer Transaktion. Revisionsprüfung verhindert veraltete Änderungen; identische Ereignisse sind wiederholbar. Der Checkpoint enthält einen SHA-256-Prüfwert. Wiederanlauf vergleicht Journal und gespeicherten Zustand; laufende Aufgaben bleiben ungeklärt und werden nicht automatisch erneut ausgeführt. Übung: `python3 -m unittest discover -s tests_py -v`. Rust-Anbindung und PostgreSQL sind offen.

## Lektion 06 — Sicherheitsgrenzen

Nur fest konfigurierte und genehmigte Aktionen dürfen starten. Eine atomare Reservierung begrenzt Kostenmodelleinheiten und Parallelität. Der Linux-Adapter beendet vertrauenswürdige Prozessgruppen bei Fristüberschreitung; er ist keine OS-Sandbox. Ist Isolation erforderlich, wird die Ausführung verweigert. Übung: `python3 -m unittest discover -s tests_py -v`.

## Lektion 07 — DAG Studio

Starte lokal `python3 -m http.server 8000 --bind 127.0.0.1 --directory studio`. Bearbeite Knoten und Kanten, prüfe die Zeittabelle und exportiere CRYODAG 1. Der Editor begrenzt die Graphgröße und führt keine Aufgaben aus. Ein Zyklus oder ungültiger Import wird abgewiesen. Browserprüfung: `python3 scripts/browser_smoke.py`.

## Lektion 08 — SDK und Schnittstellen

Die SDKs verwenden den echten kompilierten Rust-Kern. REST ist auf Loopback und reine Analyse begrenzt. MCP verwendet pro Anfrage versionierte Metadaten und bietet ausschließlich dag_analyze. Kein externer Dienst und keine vollständige Protokollzertifizierung. Die Reproduktionsbefehle stehen in `docs/WAVE-08.md`.

## Lektion 09 — Plattformen und Federation

Die Plattformprüfung arbeitet sequenziell. Ein kleiner WASM-ABI ruft den Rust-Kern auf; Android-Cross-Builds ersetzen keinen Gerätetest. Das neutrale Federation-Manifest prüft Versionen und erlaubt ausschließlich Graphanalyse. Befehle: `docs/WAVE-09.md`.

## Lektion 10 — Benchmark und Release-Abnahme

Miss fünf Proben je Graphgröße mit `cargo run --locked --offline --release --example benchmark`. Prüfe Stress- und Mutationstests. Erzeuge zwei identische Quellarchive; die SBOM erfasst nur versionierte Quellen. Ein grüner Testlauf ersetzt keine Rechteprüfung, OS-Isolation oder Produktionsfreigabe. Die offenen Prüfpunkte stehen in `docs/RELEASE-GATE.md`.

## Verifizierter Stand

Run 49433457466: 106 Linux-Tests, 63 Windows-Rust-Tests, Browser, WASM, Android-Cross-Build und Offline-Paketierung erfolgreich. 78 Phasen im dokumentierten Umfang abgenommen. Keine Produktionsfreigabe. [Nachweise](../WAVE-10.md).
