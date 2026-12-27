# CAM-0014 — CI, flujo Git y plantilla de PR offline-first

- **Fecha:** 2026-12-27
- **Tipo:** herramienta
- **Autor:** Roymar Baltazar (PR #9); project-manager (completado tras revisión)
- **Estado:** Aceptado
- **ADR relacionado:** ADR-003, ADR-008, ADR-009
- **Issue / PR / commit:** Issue #3 · PR #9
- **Archivos afectados:** `.github/workflows/ci.yml`, `.github/pull_request_template.md`, `docs/flujo-git.md`, `docs/historial-cambios.md`, `docs/cambios/CAM-0014-ci-y-plantilla-pr.md`

## Motivación

La issue #3 (H1) exige CI con `cargo fmt/clippy/build/test`, flujo `main` + rama por issue y plantilla de PR con la checklist offline-first definida en H6.

## Cambio

- Workflow `.github/workflows/ci.yml` con job `rust`: `fmt --check`, `clippy --all-targets --locked -- -D warnings`, `build --locked` y `test --locked`. Tras rebase sobre `main` (que ya incluye Dioxus, ADR-010), se añadieron las dependencias de sistema GTK/WebKit en el runner Linux (R4) y `permissions`/`concurrency`.
- Plantilla `.github/pull_request_template.md` ampliada con la checklist completa: arranque sin red, prueba con red cortada y tras reiniciar, SQLite local, outbox con UUID estable, idempotencia, reanudación de sincronización, regla de conflictos y sincronía documental.
- `docs/flujo-git.md`: añade CODEOWNERS, revisión `revisor-pr`, CI como gate y aprobación del PM.

## Impacto

- **Documentos:** flujo Git, plantilla de PR, historial.
- **Alcance / plan:** habilita la verificación automática de la DoD en cada PR.
- **Riesgos:** reduce el riesgo de regresiones offline en PRs futuras.
- **Offline:** la checklist exige pruebas con red cortada y tras reiniciar; el CI ejecuta comandos locales sin red.

## Sincronía de documentación

- [ ] `decisiones.md`
- [ ] `plan-de-proyecto.md`
- [ ] `equipo.md`
- [ ] `riesgos.md`
- [x] `historial-cambios.md`
- [x] Otros: `docs/flujo-git.md`, `.github/pull_request_template.md`, `.github/workflows/ci.yml`

## Aprobación

- **PM:** Jose Roberto Rosell Cabrera — Aceptado — Fecha: 2026-12-27

## Historial del cambio

| Versión | Fecha | Qué cambió | Commit / PR |
|---|---|---|---|
| 1 | 2026-12-27 | Correcciones de revisión PR #9 y registro CAM | PR #9 |
