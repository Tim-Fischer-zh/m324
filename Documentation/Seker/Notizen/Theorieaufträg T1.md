# Theorieauftrag T1

- Die fünf CALMS-Bereiche in eigenen Worten erklären.
    - **C**ulture: Die gemeinsame Arbeitskultur. Sie definiert, wie die Zusammenarbeit im Team erfolgt – unabhängig von den Rollen (Dev und Ops arbeiten zusammen statt nebeneinander). Häufige Releases, bei denen Fehler schnell erkannt und behoben werden, lassen sich nur effizient umsetzen, wenn die Arbeitskultur stimmt.
    - **A**utomation: Möglichst viele wiederkehrende Aufgaben (Build, Tests, Deployment) sollen automatisiert werden. Das erhöht die Geschwindigkeit und reduziert manuelle Fehler. Wichtig: **DevOps ≠ Automation** – Automatisierung ist nur ein Teil davon, ohne passende Kultur bringt sie wenig.
    - **L**ean: Effizient arbeiten und alles entfernen, was keinen Mehrwert bringt (Verschwendung vermeiden). Dazu gehören kleine Arbeitspakete und ein gleichmässiger Arbeitsfluss.
    - **M**easurement: Prozesse und Systeme messen (z. B. Deployment-Frequenz, Lead Time, MTTR), um Probleme leichter zu finden und Verbesserungen belegen zu können.
    - **S**haring: Wissen und Verantwortung teilen – gemeinsame Dokumentation, gemeinsames Lernen, offener Austausch über Erfolge und Fehler.
- Die drei Prinzipien von The Three Ways in eigenen Worten erklären.
    1. **The First Way: Systems Thinking**
        - Das gesamte System und den Arbeitsfluss von der Entwicklung (Dev) über den Betrieb (Ops) bis zum Kunden verstehen, statt nur den eigenen Bereich zu optimieren. Alle Arbeiten sollen sichtbar und transparent sein (z. B. Kanban-Board).
    2. **The Second Way: Amplify Feedback Loops**
        - Die Gegenrichtung zum ersten Weg: Wünsche und Probleme von Ops und Kunden sollen schnell zurück zu Dev und zu den Business-Entscheidungen fliessen. Das funktioniert, wenn den Nutzern häufig Änderungen zur Verfügung gestellt werden. Probleme werden als Basis für Verbesserungen genutzt. Die Feedbackschleife über bereits ausgerollten Code ist am langsamsten und teuersten, deshalb sind automatisierte Tests wichtig: möglichst viel automatisieren und Tests so einfach wie möglich halten.
    3. **The Third Way: Continual Learning and Experimentation**
        - Fokus auf Offenheit, stetiges Lernen und das Ausprobieren von Neuem. Fehler werden nicht ignoriert, sondern schnell behoben und als Lerngelegenheit angesehen. Dafür ist es sehr wichtig, dass die Arbeitskultur stimmt und sich das Team regelmässig austauscht.
- Gemeinsamkeiten und Unterschiede beider Ansätze nachvollziehbar vergleichen.
    - **Gemeinsamkeiten**
        - **The Third Way** setzt **C**ulture voraus und hängt eng mit **S**haring zusammen: Lernen aus Fehlern funktioniert nur in einer offenen Kultur, in der Wissen geteilt wird.
        - **The Second Way** und **A**utomation teilen die hohe Priorität der Automatisierung, z. B. durch automatisierte Tests für schnelles Feedback.
        - **The Second Way** und **M**easurement gehören zusammen: Ohne Messungen gibt es kein verlässliches Feedback.
        - **The First Way** und **L**ean verfolgen beide einen schnellen, durchgängigen Arbeitsfluss ohne unnötige Zwischenschritte.
    - **Unterschiede**
        - **CALMS** ist ein Raster aus fünf Bereichen, mit dem man prüfen kann, wo ein Team bei DevOps steht (eher ein Bewertungsmodell).
        - **The Three Ways** beschreibt die Richtung, in die sich die Arbeit entwickeln soll: zuerst Flow, dann Feedback, dann kontinuierliches Lernen (eher ein Vorgehensmodell).
        - **Lean** ist bei CALMS ein eigener Bereich, bei The Three Ways steckt der Gedanke vor allem im First Way und wird nicht separat genannt.
- Konkrete Aussagen aus einer Fallstudie einem oder mehreren Kulturprinzipien zuordnen.
    - **Die DevOps-Transformation von TechNova Solutions**:
        - «_Die Entwicklungszyklen waren lang. Neue Features kamen oft erst nach sechs Monaten oder später auf den Markt. Kundenrückmeldungen konnten nicht schnell genug umgesetzt werden. Die Qualität der Software litt unter der Trennung zwischen Entwicklungs- und Betriebsteams._»
            - Lange Entwicklungszyklen → es fehlen **The First Way** (Flow) und **L**ean.
            - Kundenrückmeldungen werden zu langsam umgesetzt → es fehlt **The Second Way** (Feedback).
            - Trennung zwischen Dev und Ops → es fehlen **C**ulture und **S**haring.
        - «_Die Geschäftsleitung entschied sich für eine DevOps-Transformation. Es wurden Workshops und Teambuilding-Aktivitäten durchgeführt, eine CI/CD-Pipeline eingeführt, Kanban-Boards eingesetzt, Metriken wie Deployment-Frequenz, Lead Time und MTTR erhoben und der Wissensaustausch über Wiki, interne Lernformate und Erfahrungsberichte gefördert._»
            - Workshops und Teambuilding → **C**ulture
            - CI/CD-Pipeline → **A**utomation, **The First Way**, **The Second Way**
            - Kanban-Boards → **The First Way** (Sichtbarkeit), **L**ean
            - Metriken (Deployment-Frequenz, Lead Time, MTTR) → **M**easurement, **The Second Way**
            - Wiki, Lernformate, Erfahrungsberichte → **S**haring, **The Third Way**
- Beurteilen, welche kulturellen, prozessualen oder technischen Veränderungen für eine DevOps-Transformation besonders wichtig sind.
    - **Kulturell:** Ein gutes Klima im Team finde ich persönlich am wichtigsten. Niemand sollte Angst haben, Fehler zuzugeben oder Fragen zu stellen. Zudem braucht es einen stetigen Austausch, und jede Arbeit sollte für alle transparent sein (**C**ulture, **The First Way**, **The Third Way**).
    - **Prozessual:** Das Dokumentieren und Teilen von Wissen ist essenziell. Es vereinfacht die Einarbeitung von neuen Teammitgliedern, hilft beim Verstehen komplexer Systeme und stärkt das Vertrauen untereinander (**S**haring, **The First Way**, **The Third Way**).
    - **Technisch:** Es ist wichtig, so viel wie möglich zu automatisieren. Dadurch steigt die Effizienz, und Fehler werden schnell ersichtlich (**A**utomation, **The Second Way**).
- Eigene Schlussfolgerungen formulieren, statt nur Theoriebegriffe wiederzugeben.
    - Die Prinzipien decken viele verschiedene Aspekte eines DevOps-Teams ab. Nicht nur das Technische ist wichtig, auch das Soziale wird stark gewichtet. Jedes Teammitglied soll seine Arbeit transparent machen und sein Wissen teilen. Durch Automatisierung wird die Effizienz gesteigert, und durch Messungen werden auch die Prozesse im System transparent.
    - Für mich bedeutet das: Tools wie eine CI/CD-Pipeline allein machen noch kein DevOps. Sie funktionieren erst richtig, wenn das Team offen zusammenarbeitet und bereit ist, aus Fehlern zu lernen.
