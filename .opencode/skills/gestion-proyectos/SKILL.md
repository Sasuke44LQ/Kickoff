---
name: Gestión de proyectos (Scrum)
description: Usar cuando se planifiquen sprints, se dividan historias, se gestionen riesgos, se escriban ADRs o se actualice la documentación del proyecto
---

# Gestión de proyectos para este equipo

## Roles y eventos

- El PM actúa como **Product Owner**; DevOps/GitHub actúa como **Scrum Master** (rotatable, ADR-005).
- Eventos: Sprint, Sprint Planning, Daily de 15 min, Sprint Review y Retrospectiva.
- Artefactos: Product Backlog, Sprint Backlog e Incremento con su Definition of Done.

## Al planificar

1. Leer antes `docs/plan-de-proyecto.md`, `docs/equipo.md`, `docs/decisiones.md` y `docs/riesgos.md`; no dupliques ni contradigas lo ya escrito.
2. Descomponer épica → historia de usuario → tareas atómicas. Cada historia lleva objetivo, criterios de aceptación, estimación, dependencias, prioridad y responsable sugerido.
3. Respetar la ruta crítica y la capacidad real; si faltan datos de disponibilidad, preguntar en lugar de asumir.
4. Convertir las historias en issues con `gh issue create`; **mostrar los comandos y pedir confirmación** antes de crear, etiquetar o asignar en masa.

## Decisiones y documentación

- Toda decisión aceptada se registra en `docs/decisiones.md` como ADR: contexto, decisión, consecuencias, fecha y estado.
- Lo pendiente se marca *Pendiente*. Si una decisión se revierte, se añade un ADR nuevo; nunca se borra el historial.
- Sincronizar la documentación **en el mismo turno** en que ocurre una decisión, un cambio de alcance, un riesgo nuevo o el cierre de un sprint.
- Seguir `docs/arquitectura-documentacion.md`: fuente única de verdad, sin duplicados y DoD documental. Todo cambio usa `docs/plantillas/plantilla-cambio.md` y se registra en `docs/historial-cambios.md` con un ID `CAM-0001…`.
- Nunca inventar nombres, usernames ni fechas de entrega; dejarlos como *Pendiente de confirmar* y preguntar al PM.

## Riesgos y cierre

- Todo riesgo lleva impacto, mitigación, responsable y estado; revisar la tabla en cada retrospectiva.
- Solo cerrar una issue si la DoD está completa, incluidas las pruebas sin conectividad.
- Guardar las actas de planning, daily, review y retrospectiva en `docs/` cuando se celebren.
