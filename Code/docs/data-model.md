# Datenmodell

Das Datenmodell zeigt, welche Daten die Immobilienplattform verwaltet und
welche Regeln für sie gelten. Grundlage sind die Abnahmekriterien (AK) von
US 1 bis US 3 und die [Architektur](architecture.md).

Es gibt zwei Entitäten. Jede gehört zu genau einem Mikroservice und liegt in
dessen eigener Datenbank:

| Entität | Tabelle | Mikroservice | User Stories |
|---|---|---|---|
| Ortschaft | `localities` | Mikroservice 1: Ortschaften | US 1, US 2 |
| Immobilie | `properties` | Mikroservice 2: Immobilien | US 3 |

## ERD

```mermaid
erDiagram
    localities {
        bigint id PK "automatisch vergeben"
        text name "1 bis 100 Zeichen"
        text postal_code UK "vierstellig, 1000 bis 9999"
        date founding_date "nicht in der Zukunft"
        integer population "0 oder mehr"
    }
    properties {
        bigint id PK "automatisch vergeben"
        text property_type "house oder apartment"
        numeric rooms "halbe Schritte, 0.5 bis 99.5"
        integer living_area_m2 "ganze m2, grösser als 0"
        bigint locality_id "id einer Ortschaft, kein Fremdschlüssel"
        bigint sale_price_chf "ganze Franken, grösser als 0"
        date sale_date "leer bis zum Verkauf"
    }
    localities ||..o{ properties : "geprüft über US 2"
```

## Ortschaft

Eine Ortschaft ist ein Ort, in dem Immobilien liegen. Der Administrator erfasst
sie mit US 1 und liest alle Ortschaften mit US 2 aus. US 2 liefert dabei alle
Attribute zurück, auch die ID (US 2 AK 2).

| Attribut | Name | Typ | Regel | Beispiel | AK |
|---|---|---|---|---|---|
| ID | `id` | bigint | eindeutig, wird beim Erfassen automatisch vergeben | 1 | US 1 AK 5 |
| Name | `name` | text | Pflicht, 1 bis 100 Zeichen | Niederhasli | US 1 AK 1 |
| Postleitzahl | `postal_code` | text | Pflicht, vier Ziffern von 1000 bis 9999, kommt nur einmal vor | 8032 | US 1 AK 2, AK 7 |
| Gründungsdatum | `founding_date` | date | Pflicht, nicht in der Zukunft | 15.05.1899 | US 1 AK 3 |
| Einwohnerzahl | `population` | integer | Pflicht, ganze Zahl, 0 oder mehr | 5543 | US 1 AK 4, AK 7 |

## Immobilie

Eine Immobilie ist ein Haus oder ein Apartment, das zum Verkauf steht oder
verkauft wurde. Der Administrator erfasst sie mit US 3.

| Attribut | Name | Typ | Regel | Beispiel | AK |
|---|---|---|---|---|---|
| ID | `id` | bigint | eindeutig, wird beim Erfassen automatisch vergeben | 1 | |
| Typ | `property_type` | text | Pflicht, Haus (`house`) oder Apartment (`apartment`) | Haus | US 3 AK 1 |
| Anzahl Zimmer | `rooms` | numeric | Pflicht, grösser als 0, höchstens 99.5, in halben Schritten | 5.5 | US 3 AK 2, AK 7 |
| Wohnfläche | `living_area_m2` | integer | Pflicht, ganze Quadratmeter, grösser als 0 | 120 | US 3 AK 3, AK 7 |
| Ortschaft | `locality_id` | bigint | Pflicht, ID einer erfassten Ortschaft | 1 | US 3 AK 4 |
| Verkaufspreis | `sale_price_chf` | bigint | Pflicht, ganze Franken, grösser als 0 | 1'200'000 | US 3 AK 5, AK 7 |
| Verkaufsdatum | `sale_date` | date | leer, bis der Verkauf abgeschlossen ist, danach nicht in der Zukunft | leer | US 3 AK 6 |

## Beziehung

Jede Immobilie liegt in genau einer Ortschaft. In einer Ortschaft können keine,
eine oder viele Immobilien liegen.

Die Linie im ERD ist gestrichelt, weil die Beziehung über die Grenze zwischen
den beiden Mikroservices geht. Ortschaften und Immobilien liegen in getrennten
Datenbanken. Darum gibt es keinen Fremdschlüssel: Die Immobilie speichert nur
die ID ihrer Ortschaft. Beim Erfassen einer Immobilie prüft der Immobilien
Service über US 2, ob es diese Ortschaft gibt. Direkt in der Datenbank der
Ortschaften liest er nie.

## Regeln über mehrere Datensätze

| Regel | Grund |
|---|---|
| Eine Postleitzahl kommt nur bei einer Ortschaft vor. | US 1 AK 7 |
| Die Ortschaft einer Immobilie muss erfasst sein. | US 3, Prüfung über US 2 |

## Fachliche Annahmen

| Annahme | Begründung |
|---|---|
| Nur Schweizer Postleitzahlen | Die Beispiele der User Stories sind Schweizer Ortschaften. |
| Postleitzahl als Text | Eine Postleitzahl ist eine Kennung. Mit ihr wird nicht gerechnet. |
| Zimmer in halben Schritten | In der Schweiz werden Zimmer so gezählt, z. B. 3.5 oder 4.5 Zimmer. |
| Wohnfläche in ganzen Quadratmetern | Immobilien werden mit ganzen Quadratmetern ausgeschrieben. |
| Preis in ganzen Franken | Rappen spielen bei Immobilienpreisen keine Rolle. |
| Typen vorerst nur Haus und Apartment | Das sind die Beispiele aus US 3. Weitere Typen kommen bei Bedarf dazu. |
| Leeres Verkaufsdatum heisst «noch nicht verkauft» | So verlangt es US 3 AK 6. |
| Daten ohne Uhrzeit | Für Gründung und Verkauf zählt nur der Tag. |
