---
name: H4 - Pantalla de venta Slint
about: Crear la interfaz offline para registrar ventas
title: "[H4] Crear pantalla Slint para registrar ventas"
labels: enhancement
assignees: ""
---

## Objetivo
Ofrecer una interfaz Slint para registrar ventas y comunicar su estado de sincronización.

## Criterios de aceptación
- [ ] Permite capturar y guardar una venta.
- [ ] Muestra claramente si está pendiente de sincronizar.
- [ ] Funciona sin conexión y no depende de servicios remotos.
- [ ] La UI usa el dominio sin acoplar la lógica de ventas a Slint.
- [ ] La pantalla es comprensible y accesible para el flujo principal.

## Estimación
5 puntos.

## Dependencias
H2 y H3.

## Prioridad
P1.

## Responsable sugerido
Alain Daniel Beltran Sanchez (Frontend/UI).

## Definition of Done
Prueba manual offline y después de reiniciar; `cargo fmt`, `cargo clippy` y `cargo test` en verde; PR revisada.

## Referencias
Épica E5; ADR-004; riesgo R4.
