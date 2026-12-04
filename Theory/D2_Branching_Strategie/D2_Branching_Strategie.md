# D2_Branching_Strategie
## Namensgebung
| Typ | Namensgebung | Beispiel |
|---|---|---|
| **Feature** | `feat/<#issue>-<name>` | `feat/#42-example-feature` |
| **Bugfix** | `fix/<#issue>-<name>` | `fix/#39-fix-that-bug` |
| **Theorie** | `theory/<id>-<name>` | `theory/t1-devops-culture` |
| **Dokumentation** | `docs/<id>-<name>` | `docs/d1-documentation` |

Protected Main branch.
## Workflow
Automatisierte Linter und tests auf jeden branch push.
Staging branch, von Staging zu Main. Staging mutable.
Vor jedem Feature branch PR, wird der Main branch in den Feature branch gemerged damit der aktuelle Main und es keine Merge Konflikte gibt.