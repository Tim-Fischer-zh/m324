# Architektur

Die Immobilienplattform besteht aus zwei eigenständigen Mikroservices und
einer TUI als Benutzeroberfläche. Die Mikroservices und ihre Datenbanken
laufen im [Docker Stack](docker-stack.md), die TUI läuft ausserhalb.

![Architektur](Architektur.png)

## Komponenten

| Komponente | Aufgabe | User Stories |
|---|---|---|
| **TUI** | Oberfläche für den Administrator | alle |
| **Mikroservice 1: Ortschaften** | Ortschaften erfassen und auslesen | US 1, US 2 |
| **Mikroservice 2: Immobilien** | Immobilien erfassen | US 3 |
| **Postgres: ortschaften** | Datenbank von Mikroservice 1 | |
| **Postgres: immobilien** | Datenbank von Mikroservice 2 | |

US steht für User Story: US 1 Ortschaften erfassen, US 2 Alle Ortschaften
auslesen, US 3 Immobilie erfassen.

## Aufbau eines Mikroservices

Beide Mikroservices sind gleich aufgebaut und in Rust geschrieben.

| Schicht | Aufgabe |
|---|---|
| **Rust HTTP-Server** | Axum mit Controllern, stellt die HTTP-Endpoints bereit |
| **Business Layer** | Validierung und Geschäftslogik |
| **Model / Repository** | Datenmodell und Zugriff auf die eigene Datenbank |

Felder, Typen und Prüfregeln beider Services stehen im
[Datenmodell](data-model.md).

## Kommunikation

| Von | Nach | Protokoll | Zweck |
|---|---|---|---|
| TUI | Mikroservice 1 | HTTP | Ortschaften erfassen und auslesen |
| TUI | Mikroservice 2 | HTTP | Immobilien erfassen |
| Business Layer von Mikroservice 2 | HTTP-Server von Mikroservice 1 | HTTP | Ortschaft beim Erfassen einer Immobilie prüfen |
| Repository | eigene Datenbank | SQL | Daten lesen und speichern |

## Vorgaben

- Beide Mikroservices sind separate Projekte mit eigener CI/CD-Pipeline.
- Jeder Mikroservice greift nur auf seine eigene Datenbank zu.
- Mikroservice 2 liest die Ortschaften ausschliesslich über den Endpoint
  von US 2 und nie direkt aus der Datenbank von Mikroservice 1.

Die Use Cases sind im
[Use-Case-Diagramm](./diagrams/usecase_real_estate_platform.drawio)
![MS1](./diagrams/mikroservice1.drawio.png)
![MS2](./diagrams/mikroservice2.drawio.png)
beschrieben.
