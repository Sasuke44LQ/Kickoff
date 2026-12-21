# Equipo (6 personas)

Decisión vigente: [ADR-007](decisiones.md#adr-007--equipo-de-6-personas-y-pm-como-po-y-sm). El PM asume **Product Owner y Scrum Master**; ADR-005 quedó reemplazado (se conserva por historial).

| # | Nombre | GitHub username | Puesto | Fortalezas / experiencia | Disponibilidad |
|---|---|---|---|---|---|
| 1 | Jose Roberto Rosell Cabrera | `@Sasuke44lq` | PM / Product Owner + Scrum Master | Rust backend y Frontend | Pendiente de confirmar |
| 2 | Frank Alejandro Torres Perez | Pendiente de confirmar | Backend / Sincronización | Pendiente de confirmar | Pendiente de confirmar |
| 3 | Alain Daniel Beltran Sanchez | Pendiente de confirmar | Frontend / UI (Slint) | Pendiente de confirmar | Pendiente de confirmar |
| 4 | William Rafael Melian Quintana | Pendiente de confirmar | QA / Pruebas | Rust backend e implementación | Pendiente de confirmar |
| 5 | Roymar Ramondys Silvera | Pendiente de confirmar | DevOps / GitHub | Pendiente de confirmar | Pendiente de confirmar |
| 6 | Luis Miguel Herrera Pena | Pendiente de confirmar | Backend / Sincronización (apoyo a Frank) | Pendiente de confirmar | Pendiente de confirmar |

> Asignación de Luis Miguel decidida el 2026-12-20: se incorpora a Backend/Sincronización para reforzar la cola outbox y la sincronización (H3, riesgos R2 y R3). Es provisional hasta confirmar su experiencia y disponibilidad. No se inventan usernames.

## Matriz RACI

**R** = ejecuta · **A** = responde/aprueba · **C** = consulta · **I** = informado

| Actividad | PM (PO+SM) | Frank (Backend) | Alain (Frontend) | William (QA) | Roymar (DevOps) | Luis Miguel (Backend apoyo) |
|---|---|---|---|---|---|---|
| Priorizar backlog | **A/R** | C | C | C | C | I |
| Facilitar eventos y retirar impedimentos | **A/R** | I | I | C | C | I |
| Arquitectura offline | C | **A/R** | C | C | I | C |
| Implementar UI | I | C | **A/R** | C | I | I |
| Pruebas sin red | I | C | C | **A/R** | I | C |
| GitHub / CI / PRs | C | C | C | C | **A/R** | I |
| Definition of Done | **A** | C | C | **R** | C | C |

> **Riesgo asumido (R8):** PO y SM recaen en el PM. Mitigación: impedimentos visibles en el tablero, William como guardián de la DoD, Roymar como guardián del flujo y facilitación de la retrospectiva rotada entre QA y DevOps.

## Pendiente de confirmar

- GitHub usernames de Frank, Alain, William, Roymar y Luis Miguel (necesarios para `--assignee`).
- Disponibilidad real de los 6 (define la capacidad del Sprint 1).
- Experiencia concreta de Frank, Alain, Roymar y Luis Miguel.
- Quién facilita la retrospectiva en cada sprint (se propone rotar entre QA y DevOps).
