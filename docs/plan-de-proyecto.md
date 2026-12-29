# Plan de proyecto — Sistema de gestión de ventas e inventario offline

## Objetivo

Permitir que pequeños comercios de la comunidad registren ventas e inventario **sin conectividad**, conservando los datos localmente y sincronizándolos cuando vuelva la red.

- Problema y alcance: [ADR-001](decisiones.md#adr-001--problema-de-la-comunidad-ventas-e-inventario-offline)
- Stack: Rust ([ADR-002](decisiones.md#adr-002--stack-principal-rust))
- UI: Dioxus 0.7 ([ADR-010](decisiones.md#adr-010--framework-de-ui-slint--dioxus)) — Slint/iced como respaldo ([ADR-004](decisiones.md#adr-004--framework-de-ui-en-rust-slint), reemplazado)
- Despliegue: **Windows** con WebView2 (preinstalado en Win10/11); **Linux** con `webkit2gtk-4.1` + `gtk3` (runtime) y `libxdo` para compilar (Arch: AUR `libxdo3` + symlink `libxdo.so`; sin él el binario no enlaza) — requisitos de ADR-010
- Definition of Done: [ADR-003](decisiones.md#adr-003--definition-of-done-offline-first)
- Equipo y RACI: [equipo.md](equipo.md)
- Riesgos: [riesgos.md](riesgos.md)

## Épicas

| ID | Épica | Descripción |
|---|---|---|
| E1 | Fundamentos offline | Modelo de datos local, SQLite, migraciones, arranque sin red |
| E2 | Registro de ventas | Crear ventas sin conectividad y encolarlas |
| E3 | Inventario | Productos, stock y movimientos |
| E4 | Sincronización | Cola/outbox, reanudación, idempotencia y conflictos |
| E5 | Interfaz de usuario | Pantallas Dioxus (rsx!), estados online/offline, usabilidad |
| E6 | Calidad y entrega | CI, plantillas de PR, DoD, tablero y métricas |

## Sprint 0 — Fundamentos y validación (1 semana)

| Tarea | Propósito | Responsable sugerido |
|---|---|---|
| Confirmar problema y stack | Cerrar ADR-001 y ADR-002 | PM (PO) |
| Validar Dioxus en el entorno objetivo | Comprobar build y arranque sin red (ADR-010); Slint/iced como respaldo | Alain + Frank |
| Inicializar repositorio y CI | `main` + rama por issue, `cargo fmt/clippy/test` | DevOps |
| Crear labels, milestones y plantilla de PR | Incluir checklist offline en la plantilla | DevOps + QA |

Las plantillas para crear las issues están en [`.github/ISSUE_TEMPLATE/`](../.github/ISSUE_TEMPLATE/). H1 consolida la inicialización de repositorio y CI prevista en Sprint 0 con la historia H1 de Sprint 1 para evitar duplicados. Estas son plantillas locales; todavía no se han creado issues en GitHub. Assignees y fechas de milestones quedan pendientes de confirmar.

## Sprint 1 — Registrar venta sin internet (2 semanas)

**Sprint Goal:** *Registrar una venta sin internet y conservarla localmente hasta poder sincronizar.*

| ID | Historia | Criterios de aceptación (resumen) | Pts | Depende | Prioridad | Responsable sugerido |
|---|---|---|---|---|---|---|
| H1 | Inicializar repo y CI | `main` + rama por issue; CI con `cargo build/test`; plantilla PR con checklist offline | 3 | — | P0 | DevOps |
| H2 | Modelo de datos local | Esquema clientes/productos/ventas + migraciones con SQLite; arranca sin red; tests de persistencia | 5 | — | P0 | Frank (Backend) |
| H3 | Registrar venta en cola offline | Venta sin red; queda en outbox; UUID estable; idempotente | 8 | H2 | P1 | Frank + Luis Miguel (Backend) |
| H4 | Pantalla de registro de venta | Formulario en Dioxus (rsx!); indicador "pendiente de sincronizar"; accesible sin red | 5 (provisional — ADR-010) | H2, H3 | P1 | Alain (Frontend) |
| H5 | Arranque y persistencia sin red | Prueba con red cortada + reinicio; sin pérdida de datos | 3 | H2 | P1 | William (QA) |
| H6 | DoD y checklist de PR | Documento en `docs/` aprobado; checklist vigente en PRs | 2 | — | P0 | William + Roymar |

**Total estimado:** 26 puntos. Con el equipo ampliado a 6 personas (ADR-007) la capacidad teórica sería de ~30 puntos, pero la disponibilidad real está pendiente de confirmar: se mantiene **26 puntos** como compromiso del Sprint 1.

**Ruta crítica:** H2 → H3 → H4. Si H3 o H4 no se completan, el Sprint Goal no se cumple.

## Seguimiento

- `main` está **protegida** (ADR-009): merge solo vía PR con tu aprobación como code owner (`@Sasuke44LQ`); una rama por issue. El repo es público desde el 2026-12-21.
- Tablero: **[GitHub Projects #2](https://github.com/users/Sasuke44LQ/projects/2)** — flujo operativo detallado en [flujo-seguimiento.md](flujo-seguimiento.md); estado `Todo → En progreso → En revisión → Done`, con las 8 issues del Sprint 0 y Sprint 1 y rol `WRITER` (CAM-0013).
- Cada PR debe pasar por el subagente `revisor-pr` y pegar su informe con `gh pr comment`.
- Solo se cierra una issue si la DoD está completamente marcada.
- Daily de 15 min; retrospectiva al final de cada sprint; los hallazgos alimentan `riesgos.md`.

## Herramientas del agente

El agente `project-manager` carga dos skills de `.opencode/skills/` cuando corresponda: `gestion-proyectos` (planificación, ADRs, riesgos y documentación) y `rust-desarrollo` (código Rust, persistencia local, cola outbox y pruebas sin red). Decisión registrada en [ADR-006](decisiones.md#adr-006--skills-de-apoyo-del-agente-pm).

## Equipo

El equipo tiene 6 personas (ADR-007): Jose (PM/PO+SM), Frank (Backend), Alain (Frontend/Dioxus), William (QA), Roymar (DevOps) y Luis Miguel (Backend/Sincronización, apoyo). Nombres, usernames y RACI en [equipo.md](equipo.md).

## Reuniones

- Guion y acta de la reunión inicial: [reunion-inicial.md](reunion-inicial.md).
- Las actas de sprint planning, daily, review y retrospectiva se guardarán en `docs/`.

## Arquitectura de la documentación

Normas, estructura, convenciones y DoD documental: [arquitectura-documentacion.md](arquitectura-documentacion.md). Registro de cambios: [historial-cambios.md](historial-cambios.md). Plantilla obligatoria: [plantilla-cambio.md](plantillas/plantilla-cambio.md).
