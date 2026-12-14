# Masterclass DE — Lektion 01

Ein DAG ist ein gerichteter Graph ohne Zyklen. A → B bedeutet: A muss vor B eingeplant werden. Kahn zählt eingehende Kanten, wählt einen Knoten ohne offene Vorgänger und reduziert die Zähler seiner Nachfolger. Die sortierte Bereitschaftsmenge macht das Ergebnis reproduzierbar.

## Praxis

1. Rust und Cargo bereitstellen.
2. cargo test --locked --offline --all-targets ausführen.
3. cargo run --locked --offline -- demo ausführen.
4. In tests/graph.rs das Diamond-Beispiel und den Zyklustest vergleichen.

Der Graph kann vor compile() längere Zyklen enthalten. Bei einem Zyklus wird kein Teilplan ausgegeben. Ein Plan bedeutet keine Task-Ausführung oder Sicherheitsfreigabe. Die Grenzen für Knoten und Kanten sind keine OS-Sandbox.
