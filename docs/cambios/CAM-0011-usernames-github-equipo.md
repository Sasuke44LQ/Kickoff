# CAM-0011 — Actualizar usernames de GitHub del equipo

- **Fecha:** 2026-12-21
- **Tipo:** documento
- **Autor:** `project-manager` (a solicitud del PM)
- **Estado:** Aceptado
- **ADR relacionado:** ADR-007
- **Issue / PR / commit:** `49f1ab6`
- **Archivos afectados:** `docs/equipo.md`, `docs/historial-cambios.md`

## Motivación

El PM confirmó los usernames de GitHub de Frank, William y Roymar. Sin ellos no es posible asignar issues con `--assignee`, por lo que la tabla del equipo y su lista de pendientes quedaron desactualizadas.

## Cambio

- Se rellenan `@Frank-Dev-Uci` (Frank), `@Williammelian` (William) y `@roymarxd06-art` (Roymar) en la tabla de `equipo.md`.
- Se corrige la cabecera de la matriz RACI: `PM (PO+SM)` → `Jose (PO+SM)` para usar el nombre real.
- Se actualiza la sección *Pendiente de confirmar*: quedan solo los usernames de **Alain** y **Luis Miguel**. No se inventan usernames.

## Impacto

- **Documentos:** `equipo.md` queda coherente con la tabla; el historial registra el cambio.
- **Alcance / plan:** no cambia; habilita la asignación de issues del Sprint 0 y Sprint 1.
- **Riesgos:** no se abren ni cierran riesgos (R6 parcialmente mitigado al conocer 4 de 6 usernames).
- **Offline:** no aplica.

## Sincronía de documentación

- [ ] `decisiones.md` (no aplica)
- [ ] `plan-de-proyecto.md` (no aplica)
- [x] `equipo.md`
- [ ] `riesgos.md` (no aplica)
- [x] `historial-cambios.md`
- [ ] `arquitectura-documentacion.md` (no aplica)

## Aprobación

- **PM:** Jose Roberto Rosell Cabrera — Aceptado — Fecha: 2026-12-21

## Historial del cambio

| Versión | Fecha | Qué cambió | Commit / PR |
|---|---|---|---|
| 1 | 2026-12-21 | Usernames de Frank, William y Roymar; RACI con nombre real; pendientes reducidos a Alain y Luis Miguel | `49f1ab6` |
