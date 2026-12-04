# T1: Theorie DevOps-Kultur
### Zusammengeführt von:
> Ronny Bruhin 27.11.2026

- [CALMS Modell](#calms-modell)
- [The Three Ways](#the-three-ways)
- 
# CALMS Modell

## (C)ulture

Die Kultur zwischen und in den Teams ist eine wichtige Sache. Die
Teams (Dev und Ops) müssen aktiv zusammenarbeiten und Entscheidungen
hinsichtlich interner und übergreifender Prozesse (z.B. Rollouts)
transparent und in Kollaboration treffen.

Ziel ist der Konsens im Zusammenhang mit der Vorgehensweise und die
bestmögliche Optimierung der Abläufe, also die Minimierung der
Reibung und des Zeitaufwandes in einzelnen Zwischenschritten.

## (A)utomation

Viele der repetitiven Aufgaben des _Ops_-Teams können automatisiert
werden. Dazu können unter anderem CI/CD-Pipelines verwendet werden.
Diese können beispielsweise Testing, Deployment und Monitoring
automatisieren und so selbst komplexe Rollouts extrem vereinfachen.

Wichtig ist, dass diese Pipelines aktiv verwendet werden und einen
reellen Zweck erfüllen.

## (L)ean

Zusätzlich zu immer neuen Funktionen ist es auch wichtig, dass das
Produkt laufend optimiert wird. Diese Optimierung kann mittels
Refactoring oder durch die Entfernung kaum verwendeter Features
erreicht werden.

Das Ziel der Optimierungen ist das bestmögliche Nutzererlebnis mit
Fokus auf den Kernumfang der Lösung. Zudem können auch Optimierungen
im Zusammenhang mit den Prozessen gemacht werden, welche dann Abläufe
wie Rollouts beschleunigen können.

## (M)easurement

Wichtige Informationen für die Optimierung können aus Metriken
gezogen werden. Solche Metriken können sowohl zu einzelnen Schritten
in der Entwicklung oder im Rollout als auch im Betrieb gesammelt werden. So
gibt es etwa die **Prozessmetriken**, **Betriebsmetriken** und die
**Business-Metriken**, die auf einzelne Aspekte eines Projektes
eingehen.

Diese Metriken geben dann Aufschluss über mögliche Anhaltspunkte zur
Optimierung des Projekts oder der Abläufe.

## (S)haring

Der aktive Austausch zwischen den Teams oder einzelnen Mitgliedern
ist wichtig, um die Wiederholung von Fehlern zu vermeiden und um voneinander zu lernen. Dazu sollen etwaige Fehlentscheidungen oder
bekannte Probleme aktiv dokumentiert und im konstruktiven Umfeld
diskutiert werden.

Für eine produktive Arbeitsumgebung ist es wichtig, dass die
Teammitglieder mit konstruktiver Kritik umgehen können und diese
gegebenenfalls auch formulieren können.

---

# The Three Ways

- **Systems Thinking:**
  Man optimiert den ganzen Weg von der Idee bis zum Betrieb und nicht einzelne Silos (Abteilungen oder Teams). Mittel dazu sind kleine Batches, WIP-Limits, CI/CD und das Ziel, keine Fehler an die nächste Stufe weiterzugeben.
- **Amplify Feedback Loops:**
  Schnelle Rückmeldungen von rechts nach links, also vom Betrieb zur Entwicklung, etwa durch Monitoring, automatisierte Tests und Alerting. So werden Probleme früh erkannt und an der Quelle behoben.
  Wünsche und Probleme von Ops & Kunden sollen zu Dev und den Business-Entscheidungen zurückfliessen.
- **Continual Learning and Experimentation:**
  Eine Kultur, in der man experimentieren und Risiken eingehen darf und aus Fehlern lernt, zum Beispiel mit Blameless Postmortems. Verbesserungen bekommen bewusst Zeit.

Wichtige Erkenntnisse:

- **Die Reihenfolge baut aufeinander auf:**. Ohne Flow (Systems Thinking) kann Feedback nicht verstärkt werden (Amplify Feedback Loops) und ohne Feedback kann keine kontinuierliche Verbesserung stattfinden (Continual Learning and Experimentation).
- **Die drei Wege sind kein Tool, sondern Prinzipien:**. Tools wie CI/CD-Pipelines oder Monitoring helfen bei der Umsetzung, ersetzen sie aber nicht. Sie wirken nur, wenn Kultur und Prozesse dazu passen.
- **Optimiert wird das Gesamtsystem, nicht einzelne Teams:**. Lokale Optimierung verschiebt den Engpass nur. Der Fokus gehört auf den Bottleneck (Theory of Constraints).
- **Arbeit muss sichtbar sein:** Zum Beispiel mit Kanban-Boards. Was man nicht sieht, kann man weder steuern noch verbessern.
- **Qualität entsteht an der Quelle**. Fehler sollen nicht weitergegeben werden, sondern an der Quelle behoben werden und nicht erst in der Produktion
- **Fehlerkultur braucht Rückhalt:** Wer für Fehler bestraft wird, verheimlicht sie, und dann funktionieren Feedback und Lernen nicht. Dazu gehören Blameless Postmortems und Unterstützung vom Management.
- **Verbesserung braucht eingeplante Zeit:** Sonst verdrängt das Tagesgeschäft sie, zum Beispiel wenn technische Schulden nie abgebaut werden.

# Fallstudie: Die DevOps-Transformation von TechNova Solutions

TechNova Solutions, ein mittelständisches Softwareunternehmen mit 250 Mitarbeitenden, spezialisiert auf die Entwicklung von Kundenbeziehungsmanagement-Systemen, stand vor erheblichen Herausforderungen. Zunehmende Marktkonkurrenz und sich schnell ändernde Kundenanforderungen führten zu Problemen.

Die Entwicklungszyklen waren lang. Neue Features kamen oft erst nach sechs Monaten oder später auf den Markt. Kundenrückmeldungen konnten nicht schnell genug umgesetzt werden. Die Qualität der Software litt unter der Trennung zwischen Entwicklungs- und Betriebsteams.

Die Unternehmenskultur war von Silos geprägt. Entwicklung, Test und Betrieb arbeiteten weitgehend isoliert voneinander. Fehler führten häufig zu Schuldzuweisungen. Viele Prozesse, von Tests bis Deployments, wurden manuell durchgeführt und waren fehleranfällig.

Die Geschäftsleitung entschied sich für eine DevOps-Transformation. Es wurden Workshops und Teambuilding-Aktivitäten durchgeführt, eine CI/CD-Pipeline eingeführt, Kanban-Boards eingesetzt, Metriken wie Deployment-Frequenz, Lead Time und MTTR erhoben und der Wissensaustausch über Wiki, interne Lernformate und Erfahrungsberichte gefördert.

Nach 18 Monaten stieg die Deployment-Frequenz von halbjährlichen Releases auf wöchentliche Releases. Die Kundenzufriedenheit verbesserte sich, Feedback konnte schneller umgesetzt werden und die Zusammenarbeit zwischen Entwicklung und Betrieb wurde stabiler.

# Aufgaben

## 1. Verständnis CALMS

- **Culture:** Geschäftsleitung entschied sich für Workshops und Teambuilding-Aktivitäten.
- **Automation:** Bei TechNova wurden Tests & Deployments manuell durchfeführt und waren fehleranfällig. Mit der CI/CD-Pipeline laufen diese Schritte automatisch und bei jeder Änderung gleich ab. Dadurch sinkt ide Fehlerquote und häufigere Releases werden erst möglich.
- **Lean:** Learn wird in der Fallstudie nicht explizit erwähnt, ist aber durhcaus vorhanden. Die Kanban-Boards stammen aus dem Lean-Ansatz und machen Arbeit und Engpässe sichtbar. Durch die Automatisierung fallen manuelle, Schritte weg, also Waste.
Der Wechsel von halbjährlichen zu wöchentlichen Releases Releases entspricht dem Lean-Prinzip kleienr Arbeitspakete.
- **Measurement:** Deployment-Frequenz, Lead Time und MTTR erhoben.
- **Sharing:** Wissensaustausch via Wiki, interne Lernformate und Erfahrungsberichte

## 2. Verständnis der Three Ways

- **Systems Thinking:** Einführung von Kanban-Boards, sie machen den ganzen Arbeitsablauf sichtbar und lässt uns Engpässe erkennen.
- **Amplify Feedback Loops:** Früher kamen Fehler und Kudnenwünsche erst nach Monaten zurück zum Dev-Team, weil nur halbjährlich released wurde. Die automatisierten Tests in der CI/CD-Pipeline melden Fehler jetzt direkt nach dem COmmit und mit der MTTR wird gemessen, wie schnell Probleme im Betrieb behoben werden. Die höhere Kundenzufriedenheit ist das **Ergebnis** dieser schnelleren Rückkopplung. 
- **Continual Learning and Experimentation:** Wissensaustausch via Wiki, interne Lernformate und Erfahrungsberichte. Vorher führten Fehler zu Schuldzuweisungen, durch die Erfahrungsberichte wird jetzt offen darüber gesprochen.

## 3. Vergleich

| gemeinsame Idee                  | CALMS-Bezug      | Three-Ways-Bezug                                     | Beispiel aus Fallstudie                                                                                     | eigene Einschätzung                                                |
| -------------------------------- | ---------------- | ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Zusammenarbeit zwischen Teams    | Culture, Sharing | Feedback Loops, Continual Learning & Experimentation | Workshops & Teambuilding-Aktivitäten, Wissensaustausch via Wiki, interne Lernformate und Erfahrungsberichte | Sehr wichtig, da ohne Zusammenarbeit keine Optimierung möglich ist |
| Automatisierung & Fehlerbehebung | Automation       | Amplify Feedback Loops                                | Einführung einer CI/CD-Pipeline sowie Messung von Deployment-Frequenz, Lead Time und MTTR                   | Wichtig, um Fehler schneller zu erkennen und zu beheben.            |
| Optimierung der Prozesse         | Lean | Systems Thinking | Einführung von Kanban-Boards, Messung von Deployment-Frequenz, Lead Time und MTTR | Sehr wichtig, um Engpässe zu erkennen und Prozesse zu optimieren. |


## 4. Bewertung der Transformation

### Kürzere Release-Zyklen**:
1. Massnahme: Die Einführung von wöchentlichen Releases im Vergleich zu den vorher halbjährlichen Releases zeigt eine signifikante Verbesserung in der Softwarebereitstellung. Dies ermöglicht eine schnellere Reaktion auf Kundenfeedback und Marktanforderungen.
2. CALMS-Bezug: **Automation** - Durch die Automatisierung des Release-Prozesses wird die Zeit zwischen der Entwicklung und der Bereitstellung erheblich reduziert.
3. Three-Ways-Bezug: **Amplify Feedback Loops** - Kürzere Release-Zyklen ermöglichen es, schneller Feedback zu erhalten und auf Änderungen zu reagieren.
4. Warum grösster Nutzen: Kürzere Release-Zyklen haben den grössten Nutzen, da sie die Reaktionsfähigkeit des Unternehmens auf Kundenbedürfnisse erheblich verbessern. Kürzere Release-Intervale führen auch zu schnellerem Feedback und ermöglichen eine kontinuierliche Verbesserung der Software.

**Teambuilding und Workshops**: Die Zusammenarbeit zwischen den Teams wurde durch gezielte Workshops und Teambuilding-Massnahmen gestärkt. Die Einführung von Kanban-Boards hilft, die Arbeit sichtbar zu machen und Engpässe zu identifizieren.

## 5. Transfer


In unserem Betrieb haben wir eine Web-Applikation (Extranet) zur Erfassung von Arbeitszeiten, Noten etc. Diese basiert auf drei Services **Core**, **Account** und **Notification**. Diese sind auf fünf Haupt-Repositories verteilt(`core/app`, `core/frontend`, `account/backend`, `account/frontend`, `notification/app`, `notification/frontend`) die alle vom gleichen Team betreut werden. Da vor allem im Core-Service viele Tasks gleichzeitig in verschiedenen Feature-Branches bearbeitet werden, ist es schwierig, die Arbeit zu koordinieren und den Überblick zu behalten.
Dazu kommen Abhängigkeiten zwischen den Repositories - insbesondere zwischen Backend und Frontend von Core, da die API-Clients erst nach einem Merge in den Backend-`master` erzeugt werden können und Frotend-Tasks so lange auf fertige Backend-Branches warten müssen. Nach dem Merge in `master`(automatisches Deployment auf die Testumgebung) folgt der Weg über `staging` nach `production`, wobei in den Backends auf Staging und Production keine automatisierten Tests mehr laufen.

### CALMS-Elemente: 
- **Lean:**
  Vor allem im Core-Service (`core/app` und `core/frontend`) wird mit vielen offenen Feature-Branches parallel gearbeitet, was zu Wartezeiten und Unterbrüchen führt. Weniger gleichzeitige Tasks, kleinere Arbeitspakete sowie das Aufräumen alter Branches würde diese Probleme reduzieren.

- **Automation:**
  Jedes Repository testet nur sich selbst, während repository-übergreifende Tests, Release-Feature-Flags für unfertige Funktionen sowie automatisierte Backend-Tests auf `staging` und `production` fehlen. durch solche Tests und Release-Flags liessen sich kleine Teilschritte früher und ohne Risiko für Kunden in `master` integrieren.

### Three-Ways-Bezug:
- **Systems Thinking:**
  Der Workflow bis nach Production (`master` →  Testumgebung → `staging` → `production`) staut sich, weil Frontend-Tasks warten müssen, bis der entsprechende Backend-Branch in `master` gemerged und der neue API-Client erzeugt wurde. Eine klare Integrationsreihenfolge und häufigere kleine Merges bringen wieder Tempo in den Ablauf.

- **Amplify Feedback Loops:**
  Da Feature-Branches lange getrennt bleiben, nur isoliert getestet werden und auf `staging` sowie `production` in den Backends keine automatisierten Tests laufen, fallen Integrationsfehler zwischen Backend und Frontend erst sehr spät auf. Durch das frühere Zusammenführen kleiner Schritte und repository-übergreifende Tests erhält das Team viel schnelleres Feedback.