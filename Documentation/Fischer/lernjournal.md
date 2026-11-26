# Lernjournal 13.11.2026 Tag 1

## CALMS
CALMS, steht für Culture, Automation, Lean, Measurement, Sharing.
Wobei Lean oft als optional betrachtet wird, deswegen mehrheitlich CAMS.

### Culture
Zusammenarbeit im Team, unabhängig von den Rolen. Anstatt das Teams abgeschottet sind, arbeiten sie zusammen.
Kultur ist entscheidend weil nur in der Zusammenarbeit ein Feature oder Produkt effizient geshipped werden kann. Deswegen müssen die Teams organisatorisch zusammen arbeiten.

### Automation
"Möglichst viele Aufgaben automatisieren" wenige manuelle Schritte, möglichst viel Zeitsparen. Automatisierte Tests, Artefakte, Monitoring.
Automatisierung darf nicht mit == DevOps gesetzt werden.
CI/CD ist ein technischer Bestandteil, eine Teilmenge.

### Lean
Eliminierung von Waste. Alles ohne Mehrwert soll entfernt werden.
"In der Praxis bedeutet das, so viel Vertrauen in das Team und die Software zu haben, dass gut getestete Experimente auf Produktivsystemen durchgeführt werden können."

### Measurement
Entscheidungen treffen die basieren auf Metriken. Quantifizierbare Daten liefern. (Metriken)

### Sharing
Hauptpunkt von den anderen Lernen. Knowledge Sharing. Probleme und Lernerfahrungen dokumentieren und präsentieren.
Bei uns im Betrieb habe ich oft Präsentationen, momentan gerade über einen Monitoring Stack den ich implementiert habe.

## The three ways 
The Three Ways kommen von Gene Kim (The Phoenix Project, The DevOps Handbook). Sie beschreiben die Grundprinzipien, auf denen DevOps aufbaut. Jeder Way baut auf dem vorherigen auf.

### The first way: System Thinking 
Fluss der Arbeit von links nach rechts, also von der Entwicklung über Operations bis zum Kunden. Man schaut auf das ganze System und nicht nur auf das eigene Team.
Ein einzelnes Silo zu optimieren bringt nichts, wenn die Arbeit danach beim nächsten Team liegen bleibt. Arbeit sichtbar machen, kleine Batches, wenig Work in Progress und Engpässe erkennen. Fehler sollen nicht an die nächste Stelle weitergegeben werden.
Wir nutzen im Team ein Kanban Board auf GitHub, damit sieht jeder woran gerade gearbeitet wird.

### The second way: Amplify Feedback Loops
Feedback fliesst von rechts nach links zurück, also vom Betrieb und vom Kunden zurück zur Entwicklung. Je schneller das Feedback kommt, desto früher und günstiger kann ein Fehler behoben werden.
Automatisierte Tests, Monitoring und Alerting sorgen dafür, dass Probleme sofort auffallen und nicht erst beim Kunden. Probleme werden dort behoben, wo sie entstehen.
"Andon Cord" aus der Toyota Produktion: jede Person darf die Linie anhalten, wenn sie einen Fehler sieht.
Der Monitoring Stack, den ich im Betrieb implementiert habe, ist genau so ein Feedback Loop.

### The third way: Continual Experimentation and Learning
Kultur, in der experimentiert werden darf und Fehler als Chance zum Lernen gesehen werden. Anstatt einen Schuldigen zu suchen, wird geschaut was im System schiefgelaufen ist (Blameless Postmortem).
Durch Wiederholung und Übung wird man besser. Zeit für Verbesserungen muss bewusst eingeplant werden, sonst geht sie im Alltag unter.
Hängt stark mit Culture und Sharing aus CALMS zusammen.

## Fazit Schultag
Am ersten Schultag haben wir die Gruppen gebildet und uns untereinander koordiniert, wer was übernimmt. Danach habe ich die Theorie zu CALMS und The Three Ways gelesen und im Journal festgehalten.
Die beiden Themen hängen stark zusammen, bei beiden steht die Zusammenarbeit im Team und das Lernen aus Feedback im Mittelpunkt.
