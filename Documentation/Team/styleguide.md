# Styleguide

> **TODO:** Muss noch mit dem Team besprochen werden.

## Arbeiten mit Git

### Immutable Main Branch

Der Main-Branch ist geschützt und Änderungen sollen niemals direkt
darauf gepushed werden. Änderungen müssen per separatem Branch und
Pull Request angewendet werden.

### Benennung von Branches

| Typ | Namensgebung | Beispiel |
|---|---|---|
| **Feature** | `feat/<#issue>-<name>` | `feat/#42-example-feature` |
| **Bugfix** | `fix/<#issue>-<name>` | `fix/#39-fix-that-bug` |
| **Theorie** | `theory/<id>-<name>` | `theory/t1-devops-culture` |
| **Dokumentation** | `docs/<id>-<name>` | `docs/d1-documentation` |

## Rust Code

### Benennungsregeln

| Typ | Benennung |
| ---- | ---------- |
| Crates | `snake_case` (but prefer single word) |
| Modules | `snake_case` |
| Types | `UpperCamelCase` |
| Traits | `UpperCamelCase` |
| Enum variants | `UpperCamelCase` |
| Functions | `snake_case` |
| Methods | `snake_case` |
| General constructors | `new` or `with_more_details` |
| Conversion constructors | `from_some_other_type` |
| Local variables | `snake_case` |
| Static variables | `SCREAMING_SNAKE_CASE` |
| Constant variables | `SCREAMING_SNAKE_CASE` |
| Type parameters | concise `UpperCamelCase`, usually single uppercase letter: `T` |
| Lifetimes | short, lowercase: `'a` |

Quelle: [Rust RFC 430](https://github.com/rust-lang/rfcs/blob/main/text/0430-finalizing-naming-conventions.md?plain=1)

