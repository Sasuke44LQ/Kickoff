---
name: H6 - Definition of Done offline-first
about: Publicar el checklist de validación offline-first para PRs
title: "[H6] Formalizar Definition of Done y checklist de PR offline-first"
labels: documentation
assignees: ""
---

## Objetivo
Publicar un checklist para que la revisión de cada PR valide los requisitos offline-first.

## Criterios de aceptación
- [ ] La plantilla de PR incluye criterios de aceptación y revisión.
- [ ] Incluye `cargo fmt`, `cargo clippy` y `cargo test`.
- [ ] Incluye funcionamiento sin red, persistencia SQLite, UUID e idempotencia de outbox y prueba tras reinicio cuando aplique.
- [ ] QA puede verificar la DoD antes de cerrar una issue.

## Estimación
2 puntos.

## Dependencias
Ninguna.

## Prioridad
P0.

## Responsable sugerido
William Rafael Melian Quintana (QA), con Roymar Ramondys Silvera (DevOps/GitHub).

## Referencias
ADR-003; épica E6.
