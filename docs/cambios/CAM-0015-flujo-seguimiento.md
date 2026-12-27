# CAM-0015 — Flujo de seguimiento

- **Fecha:** 2026-12-27
- **Tipo:** documento
- **Autor:** project-manager
- **Estado:** Aceptado
- **ADR relacionado:** ADR-003, ADR-008, ADR-009
- **Issue / PR / commit:** Issue #1 · PR #10
- **Archivos afectados:** `docs/flujo-seguimiento.md`, `docs/plan-de-proyecto.md`, `docs/arquitectura-documentacion.md`, `docs/historial-cambios.md`, `docs/cambios/CAM-0015-flujo-seguimiento.md`

## Motivación

La PR #10 documentó las columnas del tablero, pero debía enlazarse con Projects #2, CAM-0013, las responsabilidades del equipo y la DoD.

## Cambio

- Se definieron las transiciones mínimas de `Todo`, `En progreso`, `En revisión` y `Done`.
- Se indicó el responsable que mueve las tarjetas y los gates de revisión y aprobación.
- Se hizo `docs/flujo-seguimiento.md` la fuente operativa y se redujo el duplicado en `docs/plan-de-proyecto.md`.

## Impacto

- **Documentos:** plan, arquitectura documental e historial.
- **Alcance / plan:** no modifica el alcance de Sprint 0 o Sprint 1.
- **Riesgos:** mejora trazabilidad y cierre verificable de issues.
- **Offline:** `Done` continúa exigiendo persistencia y pruebas offline según ADR-003.

## Sincronía de documentación

- [x] `arquitectura-documentacion.md`
- [x] `plan-de-proyecto.md`
- [x] `historial-cambios.md`
- [x] Otros: flujo de seguimiento

## Aprobación

- **PM:** Jose Roberto Rosell Cabrera — Aceptado — Fecha: 2026-12-27

## Historial del cambio

| Versión | Fecha | Qué cambió | Commit / PR |
|---|---|---|---|
| 1 | 2026-12-27 | Creación del registro | PR #10 |
