# Changelog

Alle nennenswerten Änderungen zum Quellcode sind in dieser Datei zu
dokumentieren.

Der Aufbau des Dokuments erfolgt nach den Ausführungen von
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) und die
Versionierung hält sich an das
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Crate `ortschaften` (Mikroservice 1) als eigenes Binary im Workspace.
- Unit Tests für die CORS-Prüfung `is_localhost_origin`.
- Port per Umgebungsvariable `PORT` (Standard: immobilien 3000, ortschaften 3001).
- Datenmodell Ortschaft und Immobilie mit Validierung und Migration (#14, #17).
- Docker Stack mit eigener Postgres-Datenbank für die Ortschaften (#14).

### Changed

- Gemeinsame axum-Logik (Router mit CORS, `/health`, DB-Pool) aus `immobilien`
  in die Workspace-Library `shared` verschoben; beide Services nutzen sie.
- Dependency-Versionen, Edition, MSRV und Lints zentral im Workspace-`Cargo.toml`.
- `Cargo.lock` wird versioniert (reproduzierbare Builds in CI).
- Mock-Pool `SqlitePool` in `DbPool` umbenannt (Datenbank wird Postgres).

### Removed

- Alte SQLite-Dateien ausserhalb von `ortschaften/src`.

