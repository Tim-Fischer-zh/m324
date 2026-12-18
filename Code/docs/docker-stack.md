# Docker Stack

Im Docker Stack laufen die Datenbanken der Mikroservices. Jeder Mikroservice
bekommt seine eigene Postgres-Datenbank in einem eigenen Container (siehe
[Architektur](architecture.md)). SQLite wird nicht verwendet: Entwicklung,
Tests und Betrieb laufen auf derselben Datenbank wie später in Produktion.

Stand heute enthält der Stack die Datenbank der Ortschaften (#14). Die
Datenbank der Immobilien folgt mit #17 nach dem gleichen Muster.

```mermaid
flowchart LR
    ms1["Mikroservice 1: Ortschaften"] -->|"SQL über Port 5432"| db1
    subgraph stack["Docker Stack"]
        db1[("ortschaften-db<br/>Postgres 17")]
        vol1[("Volume<br/>ortschaften-db-data")]
        db1 --- vol1
    end
```

## Container

| Container | Image | Port auf dem Rechner | Daten |
|---|---|---|---|
| `ortschaften-db` | Postgres 17 (Alpine) | 5432, nur über localhost erreichbar | Volume `ortschaften-db-data` |

Die Daten liegen in einem Volume und bleiben erhalten, wenn der Container neu
startet oder gelöscht wird. Ein Healthcheck meldet den Container erst als
bereit, wenn Postgres Verbindungen annimmt.

## Konfiguration

Die Zugangsdaten stehen fest im Stack. Das ist ein bewusster Entscheid vom
18.12.2026: Es ist ein Schulprojekt, die Datenbank enthält nur Testdaten und
ist nur vom eigenen Rechner aus erreichbar. Für einen echten Betrieb gehören
die Zugangsdaten in eine Konfiguration ausserhalb des Repositorys.

| Einstellung | Wert |
|---|---|
| Datenbank | ortschaften |
| Benutzer | ortschaften |
| Passwort | ortschaften |
| Host und Port | localhost, 5432 |

## Tabellen

Die Datenbank startet leer. Die Tabellen aus dem [Datenmodell](data-model.md)
legt der Mikroservice selbst an: Beim Start führt er alle noch offenen
Migrationen aus (Entscheid vom 18.12.2026). So bekommt auch eine bestehende
Datenbank neue Änderungen am Datenmodell, ohne dass Daten verloren gehen. Die
Anbindung des Mikroservices an die Datenbank ist ein eigener Schritt von #14.

## Bedienung

Alle Befehle laufen im Ordner `Code`.

| Zweck | Befehl |
|---|---|
| Stack starten | `docker compose up -d` |
| Status und Healthcheck ansehen | `docker compose ps` |
| Logs der Datenbank ansehen | `docker compose logs ortschaften-db` |
| Stack stoppen, Daten behalten | `docker compose down` |
| Stack stoppen und alle Daten löschen | `docker compose down -v` |
