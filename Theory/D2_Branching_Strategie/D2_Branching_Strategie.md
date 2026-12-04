# D2_Branching_Strategie
## Geschrieben von 
> Tim Kral 4.12.2026

> Tim Fischer 4.12.2026

![Branching](D2.png)

## Namensgebung
| Typ | Namensgebung | Beispiel |
|---|---|---|
| **Feature** | `feat/<#issue>-<name>` | `feat/#42-example-feature` |
| **Bugfix** | `fix/<#issue>-<name>` | `fix/#39-fix-that-bug` |
| **Theorie** | `theory/<id>-<name>` | `theory/t1-devops-culture` |
| **Dokumentation** | `docs/<id>-<name>` | `docs/d1-documentation` |



## Main Branch 
- Protected Main Branch.
- Wird nur von PR Staging zu Main updated.

## Staging Branch
- Alle Feature Branches landen zuerst in staging Branch.

## Feature Branches
- Immer basierend auf Staging 

## Pull Requests
- Target wird vor jedem PR in den Source Branch gemerged, damit merge Konflikte auf dem Source Branch gelöst werden können.

## Workflow
Automatisierte Linter und tests auf jeden branch push.
Staging branch, von Staging zu Main. Staging mutable.
Vor jedem Feature branch PR, wird der Main branch in den Feature branch gemerged damit der aktuelle Main und es keine Merge Konflikte gibt.

## Versioning 
- Für die Versionierung verwenden wir SemVer 2.0.0 und führen aktiv ein Changelog mit KeepAChangelog 1.0.0
