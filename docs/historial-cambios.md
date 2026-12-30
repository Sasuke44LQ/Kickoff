# Historial de cambios de la documentación

Registro de cambios del proyecto bajo control de versiones. Formato obligatorio: [plantilla-cambio.md](plantillas/plantilla-cambio.md). Normas: [arquitectura-documentacion.md](arquitectura-documentacion.md).

> Repositorio local inicializado en `main` con commit inicial `5099f6a`; el remoto está pendiente. CAM-0001 a CAM-0007 ya están incluidos en ese commit. Los cambios posteriores se registran aquí y se vinculan a su commit/PR cuando se versionen.

| ID | Fecha | Tipo | Resumen | ADR | Archivos afectados | Estado | Commit / PR |
|---|---|---|---|---|---|---|---|
| CAM-0001 | 2026-12-20 | herramienta | Creación de los agentes `project-manager` y `revisor-pr` | N/A | `.opencode/agents/` | Aceptado | `5099f6a` |
| CAM-0002 | 2026-12-20 | decisión | Problema A, stack Rust y DoD offline-first | ADR-001, ADR-002, ADR-003 | `decisiones.md`, `plan-de-proyecto.md` | Aceptado | `5099f6a` |
| CAM-0003 | 2026-12-20 | documento | Documentación base: plan, equipo, decisiones y riesgos | N/A | `docs/` | Aceptado | `5099f6a` |
| CAM-0004 | 2026-12-20 | herramienta | Agente dueño de la documentación y skills `gestion-proyectos` / `rust-desarrollo` | ADR-006 | `.opencode/agents/`, `.opencode/skills/`, `decisiones.md`, `plan-de-proyecto.md` | Aceptado | `5099f6a` |
| CAM-0005 | 2026-12-20 | decisión | Equipo de 6 personas y PM como PO + SM (reemplaza ADR-005) | ADR-007 | `equipo.md`, `decisiones.md`, `plan-de-proyecto.md`, `riesgos.md` | Aceptado | `5099f6a` |
| CAM-0006 | 2026-12-20 | decisión | Luis Miguel a Backend/Sincronización; UI en Rust con Slint | ADR-004, ADR-007 | `equipo.md`, `decisiones.md`, `plan-de-proyecto.md`, `riesgos.md` | Aceptado | `5099f6a` |
| CAM-0007 | 2026-12-20 | reunión | Guion y acta de la reunión inicial con el equipo | N/A | `reunion-inicial.md`, `plan-de-proyecto.md` | Aceptado | `5099f6a` |
| CAM-0008 | 2026-12-21 | documento | Arquitectura de documentación, plantilla de cambios y este historial | ADR-008 | `arquitectura-documentacion.md`, `plantillas/plantilla-cambio.md`, `historial-cambios.md` | Aceptado | `f66e437` |
| CAM-0009 | 2026-12-21 | documento | Consolidación de la documentación en la carpeta canónica `Kickoff/` y actualización del estado Git | ADR-008 | `docs/`, `.opencode/agents/`, `.opencode/skills/` | Aceptado | `5099f6a` |
| CAM-0010 | 2026-12-21 | herramienta | Plantillas de issues para Sprint 0 y Sprint 1, sin publicarlas en GitHub | ADR-008 | `.github/ISSUE_TEMPLATE/`, `docs/plan-de-proyecto.md`, `docs/arquitectura-documentacion.md`, `docs/cambios/CAM-0010-tareas-sprint-0-1.md` | Aceptado | `49f1ab6` |
| CAM-0011 | 2026-12-21 | documento | Usernames de GitHub de Frank, William y Roymar; pendientes reducidos a Alain y Luis Miguel | ADR-007 | `docs/equipo.md`, `docs/cambios/CAM-0011-usernames-github-equipo.md`, `docs/historial-cambios.md` | Aceptado | `49f1ab6` |
| CAM-0012 | 2026-12-21 | herramienta | Repo público, CODEOWNERS y `main` protegida: merge solo vía PR aprobado por el PM | ADR-009 | `.github/CODEOWNERS`, `docs/decisiones.md`, `docs/plan-de-proyecto.md`, `docs/cambios/CAM-0012-repo-publico-y-proteccion-main.md` | Aceptado | `7f5ecfc` + config. GitHub |
| CAM-0013 | 2026-12-22 | herramienta | Tablero GitHub Projects con flujo `Todo → En progreso → En revisión → Done`, 8 issues en `Todo` y equipo como colaborador `WRITER` | N/A | `docs/plan-de-proyecto.md`, `docs/cambios/CAM-0013-tablero-github-projects.md`, `docs/historial-cambios.md` | Aceptado | `6a6bb3a` |
| CAM-0014 | 2026-12-27 | herramienta | CI, flujo Git y plantilla de PR con checklist offline-first | ADR-003, ADR-008, ADR-009 | `.github/workflows/ci.yml`, `.github/pull_request_template.md`, `docs/flujo-git.md`, `docs/cambios/CAM-0014-ci-y-plantilla-pr.md`, `docs/historial-cambios.md` | Aceptado | PR #9 |
| CAM-0015 | 2026-12-27 | documento | Flujo operativo de seguimiento en GitHub Projects | ADR-003, ADR-008, ADR-009 | `docs/flujo-seguimiento.md`, `docs/plan-de-proyecto.md`, `docs/arquitectura-documentacion.md`, `docs/historial-cambios.md`, `docs/cambios/CAM-0015-flujo-seguimiento.md` | Aceptado | PR #10 |
| CAM-0016 | 2026-12-23 | decisión | Cambio de framework de UI: Slint → Dioxus, con requisitos de despliegue Windows/Linux | ADR-010 | `docs/decisiones.md`, `docs/plan-de-proyecto.md`, `docs/riesgos.md`, `docs/equipo.md`, `docs/cambios/CAM-0016-cambio-ui-dioxus.md`, `src/main.rs`, `Cargo.toml`, `Cargo.lock` | Aceptado | `e6952ff` + `1f7b41d` + `90922b1`; PR #11 mergeada → `726ccf4` |
| CAM-0017 | 2026-12-26 | documento | Reflexión sobre uso de IA en backend (H2/H3); entrega de Frank | N/A | `docs/uso-ia-backend.md`, `docs/cambios/CAM-0017-uso-ia-backend.md`, `docs/historial-cambios.md` | Aceptado | PR #14 mergeada → `439e470` |
| CAM-0018 | 2026-12-27 | decisión | Modelo local SQLite con migraciones y pruebas offline (H2) | ADR-002, ADR-003, ADR-010 | `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/db.rs`, `docs/historial-cambios.md`, `docs/cambios/CAM-0018-modelo-sqlite-h2.md` | Aceptado | PR #12 |
| CAM-0019 | 2026-12-27 | decisión | Cola outbox persistente con idempotencia por UUID (H3) | ADR-002, ADR-003, ADR-010 | `src/db.rs`, `docs/historial-cambios.md`, `docs/cambios/CAM-0019-cola-outbox-h3.md` | Aceptado | PR #13 |
| CAM-0020 | 2026-12-29 | documento | Plan de desarrollo completo para app de gestión de negocios offline-first | ADR-001, ADR-003, ADR-007, ADR-010 | `docs/plan-desarrollo-app.md`, `docs/historial-cambios.md`, `docs/arquitectura-documentacion.md` | Aceptado | Pendiente commit |

## Convención para nuevas entradas

1. Copiar `plantillas/plantilla-cambio.md` con el siguiente ID correlativo.
2. Rellenar todos los campos; marcar lo desconocido como *Pendiente*.
3. Añadir una fila a la tabla con el mismo ID.
4. Completar *Commit / PR* cuando el cambio se versione.
| CAM-0021 | 2026-12-30 | documento | Plan consolidado Fase 1 + README + limpieza docs | N/A | `docs/plan-consolidado-fase1.md`, `README.md`, `docs/diagrama-er-sqlite.md`, `docs/uso-ia-backend.md` (eliminado), `docs/plan-desarrollo-app.md`, `docs/riesgos.md`, `docs/arquitectura-documentacion.md` | Aceptado | Pendiente de commit |
