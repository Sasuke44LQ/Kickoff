# Reunión inicial del equipo — Kickoff

> **Nota de actualización (2026-12-23):** el acta conserva lo dicho en la reunión. Desde entonces, la UI cambió de Slint a **Dioxus** (**ADR-010**, que reemplaza a ADR-004) y la validación del Sprint 0 se ejecutó con Dioxus (issue #2). Referencias vigentes: `decisiones.md`, `plan-de-proyecto.md`.

- **Fecha:** 2026-12-20
- **Hora:** Pendiente de confirmar
- **Duración propuesta:** 75 minutos (ajustable)
- **Lugar / canal:** Pendiente de confirmar
- **Facilita:** Jose Roberto Rosell Cabrera — Product Owner + Scrum Master (ADR-007)
- **Objetivo:** alinear al equipo sobre el problema, los roles, las decisiones ya tomadas y el plan del Sprint 0 y Sprint 1; recoger los datos que faltan y dejar acuerdos explícitos.

> Guion para la reunión + plantilla de acta. El agente `project-manager` es responsable de mantener este documento actualizado.

## Asistentes esperados

| Nombre | Puesto | Username | Disponibilidad |
|---|---|---|---|
| Jose Roberto Rosell Cabrera | PM / Product Owner + Scrum Master | `@Sasuke44lq` | Pendiente de confirmar |
| Frank Alejandro Torres Perez | Backend / Sincronización | Pendiente de confirmar | Pendiente de confirmar |
| Alain Daniel Beltran Sanchez | Frontend / UI (Slint) | Pendiente de confirmar | Pendiente de confirmar |
| William Rafael Melian Quintana | QA / Pruebas | Pendiente de confirmar | Pendiente de confirmar |
| Roymar Ramondys Silvera | DevOps / GitHub | Pendiente de confirmar | Pendiente de confirmar |
| Luis Miguel Herrera Pena | Backend / Sincronización (apoyo) | Pendiente de confirmar | Pendiente de confirmar |

## Orden del día propuesto

| Tiempo | Bloque | Quién | Resultado esperado |
|---|---|---|---|
| 0–5 min | Apertura y objetivo de la reunión | Jose | Entendimiento común del propósito |
| 5–15 min | Problema de la comunidad y alcance (ADR-001) | Jose | Todos entienden qué problema resolvemos y qué no |
| 15–25 min | Roles, RACI y datos del equipo | Jose + todos | Usernames y disponibilidad recogidos |
| 25–40 min | Decisiones técnicas y Definition of Done | Jose + Frank, Alain, William | Dudas registradas; DoD aceptada por el equipo |
| 40–55 min | Sprint 0 y Sprint 1 | Jose | Capacidad confirmada o ajuste de alcance |
| 55–70 min | Riesgos y próximos pasos | Todos | Acciones con responsable |
| 70–75 min | Cierre y lectura del acta | Jose | Acuerdos visibles y documentados |

## Mensaje de apertura sugerido

> "Vamos a construir una aplicación para que pequeños comercios de la comunidad registren ventas e inventario aunque no tengan internet. Ya decidimos el problema, el stack y la interfaz; hoy quiero que cada persona entienda su papel, que confirmemos la disponibilidad real y que ajustemos juntos el plan del primer sprint. Todo lo que acordemos quedará escrito en `docs/`."

## Decisiones que se presentan como ya tomadas

| ADR | Decisión | Estado |
|---|---|---|
| ADR-001 | Ventas e inventario offline para pequeños comercios | Aceptada |
| ADR-002 | Rust como stack principal | Aceptada |
| ADR-003 | Definition of Done offline-first obligatoria | Aceptada |
| ADR-004 | UI en Slint (iced como respaldo) | Aceptada |
| ADR-006 | Skills `gestion-proyectos` y `rust-desarrollo` en el agente | Aceptada |
| ADR-007 | Equipo de 6; PM = Product Owner + Scrum Master | Aceptada (reemplaza ADR-005) |

Detalle en [decisiones.md](decisiones.md).

## Plan que se presenta

- **Sprint 0 (1 semana):** confirmar decisiones, validar Slint sin red, inicializar repo y CI, crear labels/milestones/plantilla de PR.
- **Sprint 1 (2 semanas, 26 puntos):** H1 CI, H2 modelo de datos local, H3 venta en cola offline, H4 pantalla Slint, H5 prueba sin red, H6 DoD y checklist.

Ruta crítica: **H2 → H3 → H4**. Detalle completo en [plan-de-proyecto.md](plan-de-proyecto.md).

## Recordatorio de la DoD (offline-first)

- [ ] Criterios de aceptación verificados y PR revisado.
- [ ] `cargo fmt`, `cargo clippy` y `cargo test` en verde.
- [ ] Arranca y funciona **sin red**.
- [ ] Datos en SQLite local; escrituras en cola *outbox* con UUID e idempotencia.
- [ ] Sincronización se reanuda al volver la red; conflictos probados.
- [ ] Prueba con red cortada **y tras reiniciar**.

## Preguntas a resolver en la reunión

1. GitHub usernames de Frank, Alain, William, Roymar y Luis Miguel (para `--assignee`).
2. Disponibilidad real de los 6 → ¿se mantiene el compromiso de 26 puntos?
3. Experiencia concreta de Frank, Alain, Roymar y Luis Miguel.
4. ¿Qué equipo tiene cada persona para la validación de Slint del Sprint 0?
5. ¿Quién facilita la retrospectiva si el PM es PO y SM? (se propone rotar entre QA y DevOps.)
6. ¿Qué política de respaldo aplicamos si una venta no llega a sincronizar? (riesgo R2; merecerá un ADR nuevo.)
7. Hora y canal del Daily de 15 minutos.

---

# Acta de la reunión (rellenar durante o justo después)

- **Fecha real:** Pendiente de confirmar
- **Hora de inicio / fin:** Pendiente de confirmar
- **Asistentes presentes:** Pendiente de confirmar

## Decisiones tomadas en la reunión

| # | Decisión | ADR asociado | Estado |
|---|---|---|---|
| 1 | Pendiente de rellenar |  |  |
| 2 | Pendiente de rellenar |  |  |

## Acuerdos y próximos pasos

| Acción | Responsable | Fecha límite | Estado |
|---|---|---|---|
| Enviar usernames de GitHub | Pendiente de asignar | Pendiente de confirmar | Abierta |
| Confirmar disponibilidad semanal | Pendiente de asignar | Pendiente de confirmar | Abierta |
| Ajustar capacidad del Sprint 1 si hace falta | Jose (PM) | Pendiente de confirmar | Abierta |

## Impedimentos detectados

- Pendiente de rellenar.

## Riesgos nuevos

| Riesgo | Impacto | Mitigación propuesta | Responsable |
|---|---|---|---|
| Pendiente de rellenar |  |  |  |

## Preguntas sin resolver

- Pendiente de rellenar.

## Checklist posterior del agente `project-manager`

- [ ] Actualizar `equipo.md` con usernames, disponibilidad y capacidades reales.
- [ ] Recalcular la capacidad del Sprint 1 en `plan-de-proyecto.md`.
- [ ] Registrar cada decisión nueva como ADR en `decisiones.md`.
- [ ] Añadir riesgos nuevos a `riesgos.md`.
- [ ] Mostrar los comandos `gh` con `--assignee` y pedir confirmación antes de ejecutarlos.
