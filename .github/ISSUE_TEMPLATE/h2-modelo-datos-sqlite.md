---
name: H2 - Modelo de datos SQLite
about: Implementar el modelo de datos local y sus migraciones
title: "[H2] Crear modelo de datos local con SQLite"
labels: enhancement
assignees: ""
---

## Objetivo
Implementar el modelo local de clientes, productos y ventas con migraciones SQLite.

## Criterios de aceptación
- [ ] Esquema inicial gestionado mediante migraciones.
- [ ] Persistencia comprobada con la red desconectada.
- [ ] Los datos sobreviven al reinicio de la aplicación.
- [ ] Hay pruebas de persistencia y migraciones.

## Estimación
5 puntos.

## Dependencias
Ninguna.

## Prioridad
P0.

## Responsable sugerido
Frank Alejandro Torres Perez (Backend/Sincronización).

## Definition of Done
`cargo fmt`, `cargo clippy` y `cargo test` en verde; prueba sin red y tras reiniciar; PR revisada.

## Referencias
Épicas E1/E2/E3; ADR-002 y ADR-003.
