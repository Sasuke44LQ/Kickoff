---
name: H3 - Ventas en cola offline
about: Registrar ventas offline con outbox persistente e idempotencia
title: "[H3] Registrar ventas en cola offline con idempotencia"
labels: enhancement
assignees: ""
---

## Objetivo
Registrar una venta sin internet y conservarla en una outbox persistente hasta sincronizarla.

## Criterios de aceptación
- [ ] Se registra una venta con la red desconectada.
- [ ] La operación tiene un UUID estable.
- [ ] Reprocesar la misma operación no duplica la venta.
- [ ] El estado pendiente de sincronización queda persistido y visible para la UI.
- [ ] La cola sobrevive al reinicio.

## Estimación
8 puntos.

## Dependencias
H2.

## Prioridad
P1.

## Responsable sugerido
Frank Alejandro Torres Perez y Luis Miguel Herrera Pena (Backend/Sincronización).

## Definition of Done
Pruebas de persistencia, reinicio e idempotencia; `cargo fmt`, `cargo clippy` y `cargo test` en verde; PR revisada.

## Referencias
Épicas E2/E4; riesgos R2/R7.
