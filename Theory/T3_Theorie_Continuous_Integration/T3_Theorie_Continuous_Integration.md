# Continuous Integration

## 1. Was ist Continuous Integration (CI) und wie wird es umgesetzt?

- Welche Bedeutung hat Continuous Integration im Softwareentwicklungsprozess?
    - **CI** ist eine Methode, mit der der Code von mehreren Mitarbeitenden an einem Softwareprojekt automatisch zusammengeführt wird[^1]. Sie ist wichtig, weil sie die Zusammenarbeit von mehreren Personen an einem Projekt vereinfacht und Prozesse wie das Testing automatisiert. Projekte, die sich ständig ändern, können über das Versionskontrollsystem automatisch auf Fehler geprüft, kompiliert und bei Bedarf deployed werden. Dadurch steigen die Fehlerresilienz und die Konformität.
- Welche technischen Prozesse und Werkzeuge ermöglichen eine erfolgreiche Implementierung von CI?

| Technische Prozesse | Werkzeuge |
| --- | --- |
| **Versionskontrolle & Commit:** Entwickler committen kleine Änderungen und pushen sie in ein zentrales Versionskontrollsystem wie Git. | **GitHub Actions & GitLab CI/CD:** Pipeline-Lösungen, bei denen die Workflows über Konfigurationsdateien gesteuert werden. |
| **Pipeline-Trigger:** Ein Webhook oder ein Ereignis im Repository löst die CI-Pipeline automatisch aus. | **Jenkins:** Open-Source-Automatisierungsserver, der selbst gehostet werden kann. |
| **Automatisierter Build:** Der ganze Code wird kompiliert und bei Bedarf auch veröffentlicht. | **Bitbucket Pipelines & Azure Pipelines:** Etablierte CI/CD-Dienste für automatisierte Workflows. |

- Welche Rolle spielt CI in der Automatisierung und Zusammenarbeit in Teams?
    - **Frühzeitige Fehlererkennung:** Änderungen, die einzelne Teammitglieder pushen, werden direkt von einer Test-Pipeline auf Fehler geprüft. So erkennt man Probleme, bevor etwas deployed wird.
    - **Automatisierte Builds:** Der Quellcode wird automatisch kompiliert und paketiert. Es wird sofort geprüft, ob der Code überhaupt lauffähig ist.
    - **Reproduzierbarkeit:** CI-Systeme nutzen oft Container oder virtuelle Maschinen. Das Problem «*Auf meinem Rechner funktioniert es aber*» fällt weg.

## 2. Was sind die Vor- und Nachteile von CI?

- Welche Vorteile bringt die Einführung von CI für die Softwareentwicklung?
    - **Vorteile:**
        - Testing, Building und Deployment werden automatisiert.
        - Die Zusammenarbeit wird einfacher, weil man schnell Feedback zu Fehlern erhält und es weniger Merge-Konflikte gibt.
        - Transparenz und Vertrauen, weil alle den aktuellen Stand des Codes sehen.
    - **Nachteile:**
        - Hoher Aufwand beim Einrichten.
        - Laufende Wartungskosten.
        - Neuer Code muss mit passenden Tests ergänzt werden, sonst verliert die CI ihren Nutzen.
        - Die Teammitglieder müssen diszipliniert arbeiten (kleine Commits, Tests schreiben, kaputte Builds sofort beheben).
- Welche Herausforderungen können bei der Implementierung und im Betrieb von CI auftreten?
    - **Fehlende Testabdeckung bei bestehenden Systemen:** Ältere Projekte haben oft kaum automatisierte Tests. Diese müssen nachträglich geschrieben werden, was den Start erschwert.
    - **Schwierige Nachbildung von Produktivumgebungen:** Datenbanken, APIs oder Netzwerkkonfigurationen sind oft schwer nachzubilden.
    - **Langsame Pipelines:** Wenn die Pipeline zu lange dauert, warten die Entwickler auf Feedback oder umgehen sie.
- Wie beeinflusst CI langfristig die Produktqualität und den Workflow in einem Team?
    - **Produktqualität:** Fehler werden früh gefunden, wenn sie noch klein und günstig zu beheben sind. Mit der Zeit wächst die Testabdeckung und die Software wird stabiler.
    - **Workflow:** Das Team gewöhnt sich an kleine, häufige Commits. Es gibt weniger grosse Merges, die viel Zeit kosten. Ein roter Build hat Vorrang und wird vom ganzen Team ernst genommen.
    - **Vertrauen:** Weil jede Änderung automatisch geprüft wird, trauen sich die Entwickler eher, Code zu ändern oder zu verbessern.

## 3. Was ist Continuous Testing, und wie wird es umgesetzt?

- Wie unterscheidet sich Continuous Testing von traditionellen Testmethoden?
    - **Traditionell:** Getestet wird erst am Ende der Entwicklung, oft manuell und von einem separaten Testteam. Fehler werden spät gefunden und sind teuer zu beheben.
    - **Continuous Testing:** Getestet wird automatisch bei jeder Änderung, während der ganzen Entwicklung. Die Tests laufen in der Pipeline und geben sofort Feedback.
- Welche Rolle spielt Continuous Testing im Entwicklungszyklus?
    - Es ist ein fester Teil der CI/CD-Pipeline. Jede Änderung muss die Tests bestehen, bevor sie weitergeht. So wird verhindert, dass fehlerhafter Code ins nächste Stadium oder in die Produktion kommt.
- Welche Arten von Tests werden dabei typischerweise automatisiert, und wie wird ihre Effektivität sichergestellt?
    - **Unit-Tests:** Testen einzelne Funktionen oder Klassen. Sie sind schnell und es gibt viele davon.
    - **Integrationstests:** Testen, ob mehrere Komponenten zusammen funktionieren (z. B. Service und Datenbank).
    - **End-to-End-Tests:** Testen den ganzen Ablauf aus Sicht des Benutzers. Sie sind langsam, darum gibt es nur wenige davon.
    - **Weitere:** Statische Codeanalyse (Linter), Sicherheitsscans, Performancetests.
    - **Effektivität sicherstellen:**
        - Testabdeckung (Code Coverage) messen.
        - Tests schnell und zuverlässig halten. Tests, die mal bestehen und mal nicht (Flaky Tests), werden repariert oder entfernt.
        - Die Testpyramide beachten: viele Unit-Tests, weniger Integrationstests, wenige End-to-End-Tests.

## 4. Was ist eine Branching-Strategie, und welches sind die bekanntesten Ansätze?

- Warum sind Branching-Strategien für die Versionskontrolle wichtig?
    - Eine Branching-Strategie legt fest, wie ein Team Branches erstellt, benennt und wieder zusammenführt. Ohne klare Regeln arbeitet jeder anders, es entstehen viele Merge-Konflikte und man weiss nicht, welcher Stand gerade lauffähig ist.
- Wie beeinflussen unterschiedliche Strategien die Code-Organisation und den Arbeitsfluss in Teams?
    - **Langlebige Branches:** Änderungen bleiben lange getrennt. Das Zusammenführen ist aufwändig und Fehler werden spät gefunden.
    - **Kurzlebige Branches:** Änderungen werden schnell zusammengeführt. Das passt gut zu CI, weil die Pipeline oft und mit kleinen Änderungen läuft.
- Welche Branching-Strategien werden häufig verwendet, und worin unterscheiden sie sich?

| Strategie | Funktionsweise | Geeignet für |
| --- | --- | --- |
| **Git Flow** | Mehrere langlebige Branches (`main`, `develop`) und zusätzliche Branches für Features, Releases und Hotfixes. | Software mit festen Release-Versionen. Eher komplex. |
| **GitHub Flow** | Nur `main`. Für jede Änderung wird ein Feature-Branch erstellt und über einen Pull Request zurück in `main` gemergt. | Kleine Teams und Webanwendungen, die oft deployt werden. |
| **GitLab Flow** | Wie GitHub Flow, aber mit zusätzlichen Umgebungs-Branches (z. B. `staging`, `production`). | Teams mit mehreren Umgebungen. |
| **Trunk-Based Development** | Alle arbeiten direkt auf `main` (dem Trunk) oder auf sehr kurzlebigen Branches (höchstens ein bis zwei Tage). Unfertige Features werden mit Feature Flags versteckt. | Teams mit guter Testabdeckung, die Continuous Integration und Continuous Deployment konsequent umsetzen. |

- **Vergleich Trunk-Based Development:**
    - Im Gegensatz zu Git Flow gibt es keine langlebigen Branches. Dadurch gibt es kaum Merge-Konflikte und alle arbeiten immer auf dem aktuellen Stand.
    - Trunk-Based Development ist am nächsten an der Idee von CI, weil jede Änderung mindestens einmal täglich integriert wird.
    - Der Nachteil ist, dass es viel Disziplin und gute automatisierte Tests braucht. Sonst ist `main` schnell kaputt.

## 5. Wie kann man Commits und Branches und User Stories verknüpfen?

- Warum ist es sinnvoll, Codeänderungen mit User Stories zu verknüpfen?
    - **Kontext**: Man sieht nicht nur was geändert wurde, sonder auch _warum_. Hilft bei Reviews und Debugging.
    - **Rückverfolgbarkeit**: Bei Fehlern findet man schnell die zuständigen Commits und Branches.
- Welche Praktiken und Namenskonventionen können helfen, diese Verknüpfung effektiv umzusetzen?
    - **Branch-Namen**: `feature/MOB-123-login-form` (Typ/Ticket-ID/Beschreibung).
    - Eine Story pro Branch: kurze, klar zuordenbare Branches
    - PRs referenzieren die Story: z. B. Closes #123 → Ticket-Status ändert sich automatisch beim Mergen
    - Conventional Commits: feat:, fix: → automatische Changelogs
- Wie unterstützen Tools die Verbindung zwischen Aufgabenmanagement und Code-Repositorie
    - Integrationen: Jira/GitHub/GitLab sind verknüpfbar; Branches direkt aus Tickets erstellen, Commits/PRs werden automatisch zugeordnet.
    - Automatische Status-Updates: Bei PR-Eröffnung/Merge wandert das Ticket z. B. zu «In Review» oder «Done».
    - Traceability-Reports: Man sieht, welche Tickets von welchen Commits betroffen sind (nützlich für Audits/Release Notes).
    - CI/CD-Rückkopplung: Pipelines pro Branch/Ticket triggern und Build-Status im Ticket melden.

## Quellen

[^1]: Atlassian, Max Rehkopf, Zugriff 04.12.2026, [https://www.atlassian.com/de/continuous-delivery/continuous-integration](https://www.atlassian.com/de/continuous-delivery/continuous-integration)
