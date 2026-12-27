# CAM-0019 — Cola outbox persistente con idempotencia (H3, PR #13)

- **Fecha:** 2026-12-27
- **Tipo:** decisión
- **Autor:** Frank (implementación PR #13); project-manager (integración y registro)
- **Estado:** Aceptado
- **ADR relacionado:** ADR-002, ADR-003, ADR-010
- **Issue / PR / commit:** Issue #5 · PR #13
- **Archivos afectados:** `src/db.rs`, `docs/historial-cambios.md`, `docs/cambios/CAM-0019-cola-outbox-h3.md`

## Motivación

La historia H3 exige que toda venta registrada sin red quede en una cola outbox persistente con UUID estable, escriture atómica e idempotencia ante reenvíos.

## Cambio

- Delta limpio sobre H2 (`PR #12`): migración 2 (`outbox_operaciones` con `CHECK` de `tipo` y `estado`, `payload_hash`, `intentos`, `ultimo_error` e índice determinista).
- `registrar_venta_offline` inserta venta + outbox en la **misma transacción**; valida UUID y `total_centavos >= 0`; mismo UUID + mismo payload → `Ok(false)`; mismo UUID + payload distinto → error sin alterar el original. Se elimina `insertar_venta_pendiente` para que ninguna venta pueda evadir la cola.
- `actualizar_estado_outbox` define el contrato local de transiciones: `pendiente → en_proceso → sincronizada | error`, con reintento desde `error`/`en_proceso` y `sincronizada` como estado terminal.
- `listar_outbox_pendientes` con orden determinista `creado_en ASC, operacion_id ASC`.
- 10 tests (sin red, con `unshare -rn`): idempotencia, payload distinto, UUID inválido, FK inválida sin encolar, ciclo de estados y persistencia tras reiniciar.

## Impacto

- **Documentos:** historial de cambios.
- **Alcance / plan:** completa H3 sobre H2; la sincronización real con servidor y la resolución de conflictos quedan para H5/H6.
- **Riesgos:** elimina la posible pérdida de ventas por rutas que no encolan; mantiene la UI Dioxus intacta (ADR-010).
- **Offline:** 100 % local, sin llamadas de red; verificado con `cargo fmt`, `cargo clippy`, `cargo build`, `cargo test` y `unshare -rn cargo test`.

## Sincronía de documentación

- [ ] `decisiones.md`
- [ ] `plan-de-proyecto.md`
- [ ] `equipo.md`
- [ ] `riesgos.md`
- [x] `historial-cambios.md`
- [x] Otros: `docs/cambios/CAM-0019-cola-outbox-h3.md`

## Aprobación

- **PM:** Jose Roberto Rosell Cabrera — Aceptado — Fecha: 2026-12-27

## Historial del cambio

| Versión | Fecha | Qué cambió | Commit / PR |
|---|---|---|---|
| 1 | 2026-12-27 | Integración delta sobre H2 y registro CAM | PR #13 |
