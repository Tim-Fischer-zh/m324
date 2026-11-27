# DevOps Prozesse 
## SDLC (Software Developement Life Cycle)

![SDLC](SDLC.png)
> Abbildung [SDLC](https://medium.com/@jilvanpinheiro/software-development-life-cycle-sdlc-phases-40d46afbe384)

SDLC unterteilt in 7 iterative wiederholbare Phasen:
- Planung
- Analyse
- Entwerfen
- Codierung
- Testen
- Bereitstellung
- Wartung

### 1. Planung
In der Projektplanungsphase werden die Ziele und der Umfang des Projekts festgelegt.
Es beginnt mit einer Ideensammlung, die nicht nur limitiert zu den Entwickler ist, sondern auch andere Stakeholder können inputs geben.
In der Planung möchte man Ziele und Aspekte die nicht gebraucht werden, festlegen.
Man schreibt ein SRS (Software Requirements Specification) Dokument, es beschreibt die Funktionen, Ressourcen, was nicht benötigt wird, die Risiken und den Projektzeitplan.

### 2. Analyse
Bei der Analysephase sammelt und analysiert das Team Informationen zu dem Projekt.

Die Analyse umfasst die  Benutzeranforderungen, die Durchführung von Marktforschungen und Machbarkeitstests, die Bewertung von Prototypen und die Zuweisung von Ressourcen. Die Entwickler können nach S von CAlMS (Sharing) Wissen austauschen.

Am Ende von dieser Phase soll der PO und das Team den Umfang des Projektes verstehen.

### 3. Design
Die Entwurfsphase definiert die Architektur des Projekts, dazu gehören Mockups und auch ERM Designs. Die Entwickler überprüfen die Anforderungen, um herauszufinden, wie das Projekt am besten umgesetzt werden kann. In der Designphase werden oft frühe Prototypen für die Stakeholdern erstellt um früh Feedback einzuholen.

### 4. Codierung
Hier beginnt das Team mit dem Schreiben des Codes, basierend auf den Dokumenten die man in den vorherigen Phasen erstellt hat, z.B. SRS.
In dieser Phase macht man auch den Aufbau zusätzlicher Systeme oder APIs. Hier werden auch Tests geschrieben und aktiv ausgeführt. 

### 5. Testen
Die Testphase beginnt, nachdem das Entwicklungsteam eine funktionsfähige Software erstellt hat. In dieser Phase sucht das Team nach Defects dann werden diese  Fehler zu beseitigt und das Endprodukt zu verbessert.
Für die Qualitätssicherung können Komponententests, Integration Testing, Manual Tests, Abnahmetests und andere Arten von Tests durchgeführt werden, um sicherzustellen, dass alle Teile der Software wie vorgegeben funktionieren.

### 6. Bereitstellung
In dieser Phase wird die Software auf Production ausgerollt.
Dies kann auch durch eine Beta Software gelingen, das Ziel ist nicht nur die Software zu veröffentlichen sondern feedback von den usern zu erhalten oder das Verhalten zu tracken.

### 7. Wartung
In der Wartung ist es wichtig das die Software einen effektiven Observability Stack hat, damit Fehler ob Technisch oder Fachlich frühzeitig auffallen und die Entwickler Verbesserungen liefern können. Kontinuierliche Wartung und Unterstützung sind notwendig!



## DevOps Life Cycle
![DevOps](DevOps_lifecycle.png)
> Abbildung [IBM](https://www.ibm.com/think/topics/devops-lifecycle)

DevOps Life Cycle ist ein kontinuierlicher Kreislauf (Endlosschleife) mit 8 Phasen. Links sind die Entwicklungsphasen, rechts die Betriebsphasen:
- Planung
- Code
- Build
- Test
- Release
- Deployment
- Betrieb
- Monitoring

### 1. Planung
In der Planungsphase werden Geschäftsanforderungen und Feedback von den Usern in priorisierte Arbeitspakete übersetzt. Vision, Umfang und Roadmap werden geklärt.
Das Product Backlog wird priorisiert (neue Features, Fixes, technische Schulden) und die Arbeit wird in Epics, User Stories und Tasks aufgeteilt und geschätzt.
Zusätzlich definiert man KPIs, SLIs (Service Level Indicators) und SLOs (Service Level Objectives).

### 2. Code
Die Entwickler setzen die geplanten Anforderungen in Code um, nicht nur Features und Fixes sondern auch nicht funktionale Anforderungen wie Security.
Es werden kleine, häufige Commits in ein gemeinsames Repository gepusht. Unit Tests werden direkt mitgeschrieben, damit die CI nach jedem Commit validieren kann.

### 3. Build
Der Code wird automatisch kompiliert, die Abhängigkeiten werden aufgelöst und alles wird in ein bereitstellbares Artefakt verpackt, z.B. ein Docker Image oder eine Binärdatei.
Im Build laufen schon erste automatisierte Tests. Schlägt der Build fehl, bleibt er in dieser Phase, sonst geht er weiter.

### 4. Test
In der Testphase wird geprüft, ob die Änderung unter realen Bedingungen funktioniert, auf Funktion, Security und Performance. Die Tests sind in die CI/CD Pipeline integriert, damit die Entwickler automatisch Feedback erhalten.
Ziel ist es, Fehler möglichst früh zu finden  und sicherzustellen, dass neue Änderungen bestehende Funktionen nicht kaputt machen.

### 5. Release
Das Release ist das Gate zwischen getestetem Build und Production. Hier wird entschieden, ob die Version bereit ist und wann sie ausgerollt wird.
Es gibt finale Qualitäts-, Security- und Compliance-Checks anhand von Akzeptanzkriterien (DOD), die Artefakte bekommen eine Version und man schreibt Changelogs. Für mögliche Risiken plant man schon vorher einen Rollback.

### 6. Deployment
Der getestete Code wird automatisch auf Staging oder Production ausgerollt. Mit IaC (Infrastructure as Code) und Konfigurationsmanagement wird die Infrastruktur wiederholbar aufgesetzt, Container laufen z.B. auf Kubernetes.
Bekannte Strategien sind:
- Blue-Green Deployment: Zwei Production Umgebungen, Blau ist live, Grün bekommt die neue Version. Nach der Validierung wird Grün live, Blau bleibt für einen Rollback bereit.
- Canary Deployment: Die neue Version geht zuerst an eine kleine Usergruppe und wird schrittweise für alle freigegeben, wenn keine Fehler auffallen.

### 7. Betrieb
Im Betrieb soll das System stabil, performant, sicher und verfügbar bleiben. Dazu gehören Skalierung und Kapazitätsplanung, Probleme beheben (Fix oder Rollback), Security Patches einspielen und Zugriffskontrollen durchsetzen.
Der Betrieb ist nicht das Ende, die Erkenntnisse fliessen wieder zurück in die früheren Phasen.

### 8. Monitoring
Beim Monitoring wird die Software in Production laufend überwacht, mit Observability Daten wie Metriken, Logs und Traces. Mit Schwellenwerten und Alarmen fallen Anomalien früh auf, z.B. hohe API Latenzen oder verdächtige Zugriffe.
Gefundene Fehler oder Usability Probleme landen im Issue Tracker bzw. Backlog und damit wieder in der Planung, so schliesst sich der Kreis.




# Quellen

| Quelle | Abgerufen am | 
|----|----| 
| https://www.ibm.com/think/topics/sdlc | 27.11.2026 |
| https://medium.com/@jilvanpinheiro/software-development-life-cycle-sdlc-phases-40d46afbe384 | 27.11.2026 |
| https://www.ibm.com/think/topics/devops-lifecycle | 27.11.2026 |

