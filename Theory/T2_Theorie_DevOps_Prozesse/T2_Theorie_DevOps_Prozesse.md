

# DevOps Prozesse 
### Geschrieben von:
> Tim Fischer 27.11.2026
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

## Aufgaben
### Was ist SDLC (Software Development Life Cycle), und wie gliedert sich dieser Prozess?
- Welche Schritte umfasst der SDLC, und wie tragen diese zur Entwicklung und Bereitstellung von Software bei?
    - SDLC ist eine strukturierte und iterative Methodik, um qualitativ hochwertige und kosteneffiziente Software zu erstellen, auszuliefern und zu warten. Er besteht aus 7 Phasen: Planung, Analyse, Design, Codierung, Testen, Bereitstellung und Wartung (siehe oben).
    - Jede Phase hat eigene Ziele und Ergebnisse (z.B. das SRS in der Planung oder das SDD im Design), die als Grundlage für die nächste Phase dienen. So entsteht eine Roadmap, welche die Anforderungen der Stakeholder und die Erwartungen der Kunden abdeckt.
    - Dadurch werden Projekte eher in Zeit und Budget fertig, Risiken fallen früh auf, Kosten und Ressourcen können vor dem Start geschätzt werden und durch die Dokumentation ist der Stand für alle Stakeholder transparent.
- Wie wird der SDLC typischerweise in einem Projekt angewendet und gesteuert?
    - Je nach Projekt wählt man ein Vorgehensmodell: Wasserfall (Phasen strikt nacheinander), V-Modell (zu jeder Entwicklungsphase gehört eine Testphase), Agile (Sprints mit kleinen Inkrementen), Lean, Iterativ, Spiral, Big Bang oder RAD. Entscheidend ist, wie klar die Anforderungen sind, wie komplex das Projekt ist und wie erfahren das Team ist.
    - Gesteuert wird über Dokumente (SRS, SDD, Projektplan), Kosten- und Zeitschätzungen, Risikomanagement, Scope Management (gegen Scope Creep) und das Messen vom Fortschritt.
    - Rollen: Der Projektmanager teilt die Arbeit in Tasks auf und koordiniert, die Entwickler prüfen Anforderungen und Abhängigkeiten und das QA Team testet. In Scrum übernehmen PO und Scrum Master die Steuerung, in Kanban hilft ein Kanban Board.

### Was ist der DevOps Lifecycle, und wie ist er strukturiert?
- Wie ist der DevOps Lifecycle definiert, und welche Kernphasen beinhaltet er?
    - Der DevOps Lifecycle ist ein kontinuierlicher, iterativer Prozess für die Entwicklung und Bereitstellung von Software, bei dem Entwicklung (Dev) und Betrieb (Ops) als ein Team zusammenarbeiten. Die Software läuft von der Idee über Production und Feedback wieder zurück zur Idee.
    - Er wird als Endlosschleife dargestellt mit 8 Phasen: Planung, Code, Build und Test auf der Dev Seite, Release, Deployment, Betrieb und Monitoring auf der Ops Seite (siehe oben).
    - Die Phasen sind stark automatisiert (CI/CD Pipeline) und jeder Durchlauf soll schneller, sicherer und automatisierter sein als der vorherige.
- Welche Ziele verfolgt der DevOps Lifecycle im Vergleich zu traditionellen Entwicklungsansätzen?
    - Beim Wasserfall arbeiten die Teams in Silos und Änderungen sind teuer und langsam. Agile ist flexibler, konzentriert sich aber nur auf die Entwicklung und lässt den Betrieb aussen vor.
    - DevOps will Dev und Ops zusammenbringen und durch Automatisierung (CI/CD, IaC, Monitoring) schneller und häufiger releasen.
    - Ziele sind bessere Softwarequalität durch kontinuierliches Testen, eine kürzere Zeit von der Integration bis zum Deployment (von Wochen auf Minuten), weniger Risiko und Ausfallzeit durch kleine Updates (tiefere MTTR), mehr Transparenz durch Dashboards und Feedback und mehr Produktivität, weil manuelle Schritte automatisiert werden.

### Welche Unterschiede gibt es zwischen dem SDLC und dem DevOps Lifecycle?
- Wie unterscheiden sich die Ansätze, Prozesse und Ziele dieser beiden Modelle?

| Aspekt | SDLC | DevOps Lifecycle |
|----|----|----|
| Ansatz | Rahmen mit Phasen, je nach Modell nacheinander oder iterativ | Kein einzelnes Modell, sondern Kultur, Praktiken und Tools |
| Ablauf | Phasen mit Ergebnissen und Dokumenten als Übergabe | Endlosschleife, alle Phasen laufen dauerhaft |
| Teams | Entwicklung, QA und Betrieb oft getrennt | Dev und Ops teilen die Verantwortung |
| Testen | Oft eine eigene Phase nach der Codierung | Automatisiert in der Pipeline bei jedem Commit |
| Wartung | Eigene Phase am Ende | Laufende Aktivität durch Betrieb und Monitoring |
| Releases | Wenige, grosse Releases | Kleine, häufige Releases |
| Ziel | Standardisiertes, planbares Vorgehen (Zeit, Budget, Dokumentation) | Schnelle, zuverlässige Releases mit Automatisierung und Feedback |

- Welche Auswirkungen haben diese Unterschiede auf die Entwicklung, Bereitstellung und den Betrieb von Software?
    - Entwicklung: Bei DevOps arbeitet man mit kleinen Änderungen und häufigen Commits, die CI gibt nach jedem Commit Feedback. Fehler fallen früher auf und sind günstiger zu beheben. Im klassischen SDLC (z.B. Wasserfall) werden Fehler oft erst in der Testphase entdeckt.
    - Bereitstellung: Bei DevOps ist das Deployment automatisiert (CD, IaC) und kann mehrmals am Tag passieren, mit Strategien wie Blue-Green oder Canary. Im SDLC ist die Bereitstellung eher ein grösseres, geplantes Event (z.B. mit einer Beta vor dem GA Release) mit mehr Risiko.
    - Betrieb: Bei DevOps ist der Betrieb von Anfang an Teil vom Prozess, durch Monitoring und Observability fallen Probleme früh auf und kleine Updates senken die MTTR. Im SDLC übernimmt nach dem Rollout oft ein separates Team die Wartung, und Feedback kommt erst spät zurück in die Entwicklung.

### Was ist ein MVP (Minimum Viable Product), und welche Bedeutung hat es im DevOps Lifecycle?
- Wie wird ein MVP definiert, und welche Kernmerkmale zeichnen es aus?
    - Ein MVP ist die erste minimal funktionsfähige Version eines Produkts. Es hat nur die nötigsten Kernfunktionen, bietet aber schon einen echten Nutzen, sodass die User es wirklich verwenden können. Der Begriff kommt aus dem Lean Startup, geprägt 2001 von Frank Robinson und bekannt gemacht durch Steve Blank und Eric Ries.
    - Kernmerkmale: schnell und einfach erstellt, Fokus auf das Wesentliche (z.B. mit User Story Mapping), früh für Early Adopters verfügbar und es dient zur Validierung, ob das Produkt überhaupt gebraucht wird. Bei einem Onlineservice kann das MVP z.B. auch nur eine Landingpage sein.
- Welche Rolle spielt das MVP in den verschiedenen Phasen des DevOps Lifecycles, insbesondere im Hinblick auf schnelles Feedback und iterative Verbesserung?
    - Das MVP ist der erste Durchlauf durch den DevOps Kreislauf, danach wird es mit jedem Durchlauf erweitert.
    - Planung: Man plant nur die Kernfunktionen als kleinen Scope im Backlog, alles andere kommt später.
    - Code, Build, Test: Weil das MVP klein ist, kann die CI/CD Pipeline von Anfang an mitgebaut werden und jede Änderung wird automatisch gebaut und getestet.
    - Release, Deployment: Das MVP kann schnell ausgerollt werden, z.B. als Canary nur an Early Adopters. Dadurch ist die Time-to-Market kurz.
    - Betrieb, Monitoring: Mit Monitoring und User Feedback sieht man, wie das MVP genutzt wird und wo es Probleme gibt.
    - Das Feedback fliesst zurück in die Planung und das MVP wird iterativ verbessert. So entwickelt man nicht an den Anforderungen der User vorbei und investiert nur in Features, die wirklich gebraucht werden.


# Quellen

| Quelle | Abgerufen am | 
|----|----| 
| https://www.ibm.com/think/topics/sdlc | 27.11.2026 |
| https://medium.com/@jilvanpinheiro/software-development-life-cycle-sdlc-phases-40d46afbe384 | 27.11.2026 |
| https://www.ibm.com/think/topics/devops-lifecycle | 27.11.2026 |
| https://de.wikipedia.org/wiki/Minimum_Viable_Product | 27.11.2026 |
| https://www.atlassian.com/agile/product-management/minimum-viable-product | 27.11.2026 |

# KI Nachweis
[KI Nachweis](../../Documentation/Fischer/KI_Nachweis/27.11.2026.md)