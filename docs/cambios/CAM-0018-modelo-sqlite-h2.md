# CAM-0018 — Modelo local SQLite con migraciones (H2, PR #12)

- **Fecha:** 2026-12-27
- **Tipo:** decisión
- **Autor:** Frank (implementación PR #12); project-manager (integración y registro)
- **Estado:** Aceptado
- **ADR relacionado:** ADR-002, ADR-003, ADR-010
- **Issue / PR / commit:** Issue #4 · PR #12
- **Archivos afectados:** `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/db.rs`, `docs/historial-cambios.md`, `docs/cambios/CAM-0018-modelo-sqlite-h2.md`

## Motivación

La historia H2 exige persistencia local en SQLite, sin red, con migraciones transaccionales e idempotentes, claves foráneas activas y pruebas de persistencia tras reinicio.

## Cambio

- Nueva librería `src/lib.rs` exponiendo el módulo `db`; la UI Dioxus de `src/main.rs` permanece intacta (ADR-010).
- `src/db.rs`: `abrir_conexion` con `PRAGMA foreign_keys = ON` verificado; migración 1 transaccional (`schema_migrations`, `clientes`, `productos`, `ventas` con `CHECK` e índices); rechazo de esquemas futuros; CRUD mínimo y tests de idempotencia, constraints y persistencia en archivo tras reinicio.
- Dependencias `rusqlite` (bundled) y `uuid`, con `Cargo.lock` versionado.

## Impacto

- **Documentos:** historial de cambios.
- **Alcance / plan:** completa H2; la cola outbox (H3) se integra en la PR #13 sobre esta base.
- **Riesgos:** mitiga el riesgo de pérdida de datos offline; sin llamadas de red.
- **Offline:** 100 % local; verificado con `cargo fmt`, `cargo clippy`, `cargo build`, `cargo test` sin conectividad.

## Sincronía de documentación

- [ ] `decisiones.md`
- [ ] `plan-de-proyecto.md`
- [ ] `equipo.md`
- [ ] `riesgos.md`
- [x] `historial-cambios.md`
- [x] Otros: `docs/cambios/CAM-0018-modelo-sqlite-h2.md`

## Aprobación

- **PM:** Jose Roberto Rosell Cabrera — Aceptado — Fecha: 2026-12-27

## Historial del cambio

| Versión | Fecha | Qué cambió | Commit / PR |
|---|---|---|---|
| 1 | 2026-12-27 | Integración sobre main y registro CAM | PR #12 |
