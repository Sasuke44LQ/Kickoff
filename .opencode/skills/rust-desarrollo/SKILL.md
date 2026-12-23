---
name: Desarrollo Rust (offline-first)
description: Usar cuando se escriba, revise o planifique código Rust del proyecto: cargo, manejo de errores, SQLite local, cola outbox, sincronización y pruebas sin red
---

# Desarrollo Rust para este proyecto

Aplica estas guías cuando el trabajo toque código Rust del sistema de ventas e inventario offline.

## Flujo obligatorio

1. Leer `docs/decisiones.md` antes de proponer una decisión técnica; si no está tomada, proponer un ADR en lugar de asumirla.
2. Ejecutar `cargo fmt --check`, `cargo clippy` y `cargo test` antes de dar una tarea por terminada.
3. Toda PR debe incluir la checklist offline de la DoD (ver `docs/plan-de-proyecto.md`).

## Diseño offline-first

- Persistencia local con SQLite (`rusqlite` propuesto en ADR-002); esquema con migraciones versionadas.
- Escrituras en tabla `outbox` con ID UUID estable, estado `pending`/`synced` e idempotencia.
- La aplicación debe arrancar y operar **sin red**; la conectividad solo se usa para sincronizar.
- La resolución de conflictos necesita una regla explícita, documentada y probada antes de habilitar multidispositivo.
- Ninguna pantalla crítica puede depender de un servicio remoto para abrirse.

## Estilo Rust

- Preferir `Result<T, E>` y el operador `?`; errores de dominio con `thiserror` (propuesta, sujeta a ADR).
- Separar dominio, persistencia e interfaz: la lógica de negocio no vive en la UI.
- Evitar `unwrap`/`expect` en rutas accesibles por el usuario; usar `match`/`?` con mensajes claros.
- Los tipos del dominio (`Venta`, `Producto`, `Movimiento`) deben preservar sus invariantes en el constructor.
- Tests unitarios para reglas de negocio; tests de integración para persistencia y cola de operaciones.

## UI decidida

- El framework de UI es **Dioxus 0.7** (ADR-010). No cambiarlo sin un ADR nuevo; Slint/iced quedan como respaldo (ADR-004, reemplazado).
- Requisitos de entorno: Linux necesita `libxdo` (build) y `webkit2gtk-4.1` + `gtk3` (runtime); Windows usa WebView2 integrado (riesgo R9).
- Validar en el Sprint 0 que compila y arranca en el entorno objetivo sin depender de la red.
