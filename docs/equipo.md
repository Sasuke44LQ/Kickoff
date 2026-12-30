# Equipo (6 personas)

Decisión vigente: [ADR-007](decisiones.md#adr-007--equipo-de-6-personas-y-pm-como-po-y-sm). El PM asume **Product Owner y Scrum Master**; ADR-005 quedó reemplazado (se conserva por historial).

| # | Nombre | GitHub username | Puesto | Fortalezas / experiencia | Disponibilidad |
|---|---|---|---|---|---|
| 1 | Jose Roberto Rosell Cabrera | `@Sasuke44lq` | PM / Product Owner + Scrum Master | Rust backend y Frontend | Pendiente de confirmar |
| 2 | Frank Alejandro Torres Perez | `@Frank-Dev-Uci` | Backend / Sincronización | Pendiente de confirmar | Pendiente de confirmar |
| 3 | Alain Daniel Beltran Sanchez | Pendiente de confirmar | Frontend / UI (Dioxus) | Pendiente de confirmar | Pendiente de confirmar |
| 4 | William Rafael Melian Quintana | `@Williammelian` | QA / Pruebas | Rust backend e implementación | Pendiente de confirmar |
| 5 | Roymar Ramondys Silvera | `@roymarxd06-art` | DevOps / GitHub | Pendiente de confirmar | Pendiente de confirmar |
| 6 | Luis Miguel Herrera Pena | Pendiente de confirmar | Backend / Sincronización (apoyo a Frank) | Pendiente de confirmar | Pendiente de confirmar |

> Asignación de Luis Miguel decidida el 2026-12-20: se incorpora a Backend/Sincronización para reforzar la cola outbox y la sincronización (H3, riesgos R2 y R3). Es provisional hasta confirmar su experiencia y disponibilidad. No se inventan usernames.

## Matriz RACI

**R** = ejecuta · **A** = responde/aprueba · **C** = consulta · **I** = informado

| Actividad | Jose (PO+SM) | Frank (Backend) | Alain (Frontend) | William (QA) | Roymar (DevOps) | Luis Miguel (Backend apoyo) |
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

- GitHub usernames de Alain y Luis Miguel (necesarios para `--assignee`).
- Disponibilidad real de los 6 (define la capacidad del Sprint 1).
- Experiencia concreta de Frank, Alain, Roymar y Luis Miguel.
- Quién facilita la retrospectiva en cada sprint (se propone rotar entre QA y DevOps).

## Actualización de usernames - 2026-12-30

| Persona | Username GitHub | Estado |
|---------|----------------|--------|
| Jose Roberto Rosell Cabrera (PM) | Sasuke44LQ | ✓ Confirmado |
| Frank (Backend) | Frank-Dev-Uci | ✓ Confirmado |
| Alain Beltran (Frontend) | AlainBeltran | ✓ Confirmado |
| William Melian (QA) | WilliamMelian | ✓ Confirmado (invitación pendiente) |
| Roymar (DevOps) | roymarxd06-art | ✓ Confirmado |
| Luis Miguel Herrera Pena (Backend apoyo) | No disponible | ✗ No participa |

## Distribución de issues - Fase 1

### Frank (Backend) - 7 issues:
- #16: Extender modelo SQLite (P0)
- #17: Modelo de dominio (P0)
- #18: Capa de persistencia (P0)
- #20: Exportación IPV
- #21: Importación Excel
- #22: Backups locales y nube
- #23: Registro de usuarios

### Alain (Frontend) - 7 issues:
- #24: Dashboard con estadísticas
- #25: Módulo de ventas
- #26: Módulo de compras
- #27: Módulo de gastos
- #28: Configuración (idioma, moneda, tema)
- #29: Configuración de cuenta
- #30: Guía de usuario

### Roymar (DevOps) - 2 issues:
- #31: Validación completa en Windows
- #32: Mantenimiento y mejora del CI/CD

### William (QA) - 2 issues:
- #33: Testing exhaustivo de la aplicación
- #34: Establecer procesos de QA

### PM (Jose) - 1 issue:
- #19: Documentación técnica

## Cambio de rol - Roymar (2026-12-30)

**Roymar (roymarxd06-art)** ahora es **apoyo de Frank (Backend)** además de sus tareas de DevOps.

### Distribución actualizada:

**Frank (Backend) + Roymar (apoyo) - 7 issues:**
- #16: Extender modelo SQLite (P0) - Solo Frank
- #17: Modelo de dominio (P0) - Solo Frank
- #18: Capa de persistencia (P0) - Solo Frank
- #20: Exportación IPV - Frank + Roymar
- #21: Importación Excel - Frank + Roymar
- #22: Backups locales y nube - Frank + Roymar
- #23: Registro de usuarios - Solo Frank

**Roymar (DevOps) - 2 issues:**
- #31: Validación completa en Windows
- #32: Mantenimiento y mejora del CI/CD

**Nota:** Las tareas críticas (#16-#18) son solo de Frank para mantener el foco. Roymar apoya en tareas complementarias (#20-#22) donde su experiencia en DevOps es útil.
