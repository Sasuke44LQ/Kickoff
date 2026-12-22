# CAM-0013 — Tablero GitHub Projects con el flujo de seguimiento

- **Fecha:** 2026-12-22
- **Tipo:** herramienta
- **Autor:** `project-manager`
- **Estado:** Aceptado
- **ADR relacionado:** N/A (ejecuta el flujo previsto en `plan-de-proyecto.md` → *Seguimiento* y los criterios de la issue #1)
- **Issue / PR / commit:** Issue #1 (Sprint 0 — preparar seguimiento); commit del enlace en `plan-de-proyecto.md`: `6a6bb3a`
- **Archivos afectados:** `docs/plan-de-proyecto.md`, `docs/historial-cambios.md`, `docs/cambios/CAM-0013-tablero-github-projects.md`

## Motivación

La issue #1 exige un tablero con el flujo `Todo → En progreso → En revisión → Done`. Con el scope `project` de `gh` concedido por el PM, se creó el tablero por API.

## Cambio

- Proyecto **"Kickoff - Gestión offline (Sprint 0/1)"**: <https://github.com/users/Sasuke44LQ/projects/2>
- Campo personalizado **`Estado`** con las 4 opciones del flujo (el campo interno `Status` de GitHub no se puede borrar ni editar por API).
- Vista **`Tablero`** (BOARD_LAYOUT) además de la vista tabla por defecto.
- Las **8 issues** del Sprint 0 y Sprint 1 añadidas al proyecto y puestas en `Todo` (verificado por GraphQL).
- Colaboradores del proyecto: `roymarxd06-art`, `Frank-Dev-Uci`, `WilliamMelian` con rol `WRITER` (pueden mover sus tarjetas).

## Impacto

- **Documentos:** enlace al tablero en `plan-de-proyecto.md`; este registro y el historial.
- **Alcance / plan:** no cambia; es la infraestructura de seguimiento prevista.
- **Riesgos:** no se abren ni cierran riesgos.
- **Offline:** no aplica (configuración de GitHub). El tablero es solo de seguimiento; la fuente de verdad de estado sigue siendo la DoD y las issues.

## Sincronía de documentación

- [ ] `decisiones.md` (no aplica; el flujo ya estaba decidido en el plan)
- [x] `plan-de-proyecto.md`
- [ ] `equipo.md` (no aplica)
- [ ] `riesgos.md` (no aplica)
- [x] `historial-cambios.md`
- [ ] `arquitectura-documentacion.md` (no aplica)

## Aprobación

- **PM:** Jose Roberto Rosell Cabrera — Aceptado — Fecha: 2026-12-22

## Historial del cambio

| Versión | Fecha | Qué cambió | Commit / PR |
|---|---|---|---|
| 1 | 2026-12-22 | Creación del tablero, campo `Estado`, 8 issues en `Todo` y colaboradores del proyecto | `6a6bb3a` |
