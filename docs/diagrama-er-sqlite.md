# Diagrama Entidad-Relación (ER) — Base de Datos SQLite

**Propósito:** Documentar el esquema completo de la base de datos SQLite para la app de gestión de negocios offline-first. Este diagrama muestra todas las entidades, sus atributos y las relaciones entre ellas.

**Fecha:** 2026-12-30  
**Responsable:** PM (Jose) — agente Project Manager  
**ADR relacionado:** ADR-002 (stack Rust), ADR-003 (offline-first), ADR-010 (Dioxus)  
**Issue / PR:** #16 (Phase1 - Extend modelo SQLite)

---

## Entidades Principales

### 1. **clientes** (ya existe en H2)
```sql
CREATE TABLE clientes (
    id TEXT PRIMARY KEY,
    nombre TEXT NOT NULL,
    telefono TEXT,
    email TEXT,
    direccion TEXT,
    actualizado_en TEXT NOT NULL
);
```
- **Relaciones:** 1:N con `transacciones` (un cliente puede tener muchas transacciones)

### 2. **productos** (ya existe en H2, se extiende)
```sql
CREATE TABLE productos (
    id TEXT PRIMARY KEY,
    nombre TEXT NOT NULL,
    precio_centavos INTEGER NOT NULL CHECK(precio_centavos >= 0),
    stock INTEGER NOT NULL DEFAULT 0 CHECK(stock >= 0),
    stock_minimo INTEGER NOT NULL DEFAULT 0 CHECK(stock_minimo >= 0),
    actualizado_en TEXT NOT NULL
);
```
- **Relaciones:** N:M con `transacciones` (un producto puede estar en muchas transacciones, y una transacción tiene muchos productos)
- **Nota:** Se añade `stock_minimo` para alertas de inventario bajo

### 3. **transacciones** (NUEVO - Phase 1)
```sql
CREATE TABLE transacciones (
    id TEXT PRIMARY KEY,
    tipo TEXT NOT NULL CHECK(tipo IN ('venta', 'compra')),
    cliente_id TEXT,
    total_centavos INTEGER NOT NULL CHECK(total_centavos >= 0),
    fecha TEXT NOT NULL,
    estado_sync TEXT NOT NULL DEFAULT 'pendiente'
        CHECK(estado_sync IN ('pendiente', 'sincronizada', 'error')),
    creado_en TEXT NOT NULL,
    FOREIGN KEY(cliente_id) REFERENCES clientes(id)
);
```
- **Relaciones:** 1:N con `clientes` (opcional, puede ser NULL), N:M con `productos` (a través de `transacciones_productos`)
- **Nota:** `tipo` distingue entre ventas y compras; `fecha` es para reportes; `estado_sync` para sincronización offline

### 4. **transacciones_productos** (NUEVO - Phase 1)
```sql
CREATE TABLE transacciones_productos (
    transaccion_id TEXT NOT NULL,
    producto_id TEXT NOT NULL,
    cantidad INTEGER NOT NULL CHECK(cantidad > 0),
    precio_unitario_centavos INTEGER NOT NULL CHECK(precio_unitario_centavos >= 0),
    subtotal_centavos INTEGER NOT NULL CHECK(subtotal_centavos >= 0),
    PRIMARY KEY (transaccion_id, producto_id),
    FOREIGN KEY (transaccion_id) REFERENCES transacciones(id) ON DELETE CASCADE,
    FOREIGN KEY (producto_id) REFERENCES productos(id)
);
```
- **Relaciones:** N:M entre `transacciones` y `productos`
- **Nota:** Almacena la cantidad y precio unitario al momento de la transacción (para histórico)

### 5. **inventario** (NUEVO - Phase 1)
```sql
CREATE TABLE inventario (
    id TEXT PRIMARY KEY,
    producto_id TEXT NOT NULL,
    cantidad INTEGER NOT NULL CHECK(cantidad >= 0),
    motivo TEXT NOT NULL CHECK(motivo IN ('entrada', 'salida', 'ajuste')),
    fecha TEXT NOT NULL,
    FOREIGN KEY (producto_id) REFERENCES productos(id)
);
```
- **Relaciones:** N:1 con `productos`
- **Nota:** Registro de movimientos de inventario (entradas, salidas, ajustes)

### 6. **usuarios** (NUEVO - Phase 1)
```sql
CREATE TABLE usuarios (
    id TEXT PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    nombre TEXT NOT NULL,
    rol TEXT NOT NULL CHECK(rol IN ('admin', 'vendedor', 'inventario')),
    activo INTEGER NOT NULL DEFAULT 1,
    creado_en TEXT NOT NULL,
    actualizado_en TEXT NOT NULL
);
```
- **Relaciones:** N:N con `configuracion_negocio` (usuarios asignados a configuraciones)
- **Nota:** Para multi-usuario futuro; `rol` define permisos

### 7. **configuracion_negocio** (NUEVO - Phase 1)
```sql
CREATE TABLE configuracion_negocio (
    id TEXT PRIMARY KEY,
    nombre_negocio TEXT NOT NULL,
    direccion TEXT,
    telefono TEXT,
    ruc TEXT,
    moneda TEXT NOT NULL DEFAULT 'USD',
    impuesto_porcentaje INTEGER NOT NULL DEFAULT 0 CHECK(impuesto_porcentaje >= 0 AND impuesto_porcentaje <= 100),
    creado_en TEXT NOT NULL,
    actualizado_en TEXT NOT NULL
);
```
- **Relaciones:** N:N con `usuarios` (usuarios asignados a configuraciones)
- **Nota:** Datos fiscales y configuración del negocio

### 8. **outbox_operaciones** (ya existe en H3, se extiende)
```sql
CREATE TABLE outbox_operaciones (
    operacion_id TEXT PRIMARY KEY,
    tipo TEXT NOT NULL CHECK(tipo IN ('venta', 'compra', 'producto', 'cliente', 'usuario', 'configuracion')),
    entidad_id TEXT NOT NULL,
    estado TEXT NOT NULL DEFAULT 'pendiente'
        CHECK(estado IN ('pendiente', 'en_proceso', 'sincronizada', 'error')),
    creado_en TEXT NOT NULL,
    actualizado_en TEXT NOT NULL,
    payload_hash TEXT NOT NULL,
    intentos INTEGER NOT NULL DEFAULT 0 CHECK(intentos >= 0),
    ultimo_error TEXT
);
```
- **Relaciones:** N:1 con `entidad_id` (dependiendo del `tipo`)
- **Nota:** `tipo` se extiende para soportar todas las entidades; `payload_hash` para idempotencia

---

## Relaciones entre Entidades

```text
clientes (1) ──────────── (N) transacciones
productos (N) ──────────── (N) transacciones (a través de transacciones_productos)
transacciones (1) ──────── (N) transacciones_productos
productos (1) ──────────── (N) inventario
usuarios (N) ──────────── (N) configuracion_negocio
outbox_operaciones (N) ──── (1) cualquier entidad (según tipo)
```

---

## Migraciones

### Migración 1 (ya existe en H2):
- `clientes`
- `productos` (sin `stock_minimo`)
- `ventas` (renombrada a `transacciones` en Phase 1)
- `schema_migrations`

### Migración 2 (ya existe en H3):
- `outbox_operaciones`

### Migración 3 (Phase 1):
- `transacciones` (renombrada desde `ventas`)
- `transacciones_productos`
- `inventario`
- `usuarios`
- `configuracion_negocio`
- `productos` (añadir `stock_minimo`)

### Migración 4 (Phase 1):
- Actualizar `outbox_operaciones` para soportar nuevos tipos

---

## Índices Recomendados

```sql
-- Para consultas comunes
CREATE INDEX idx_transacciones_fecha ON transacciones(fecha);
CREATE INDEX idx_transacciones_cliente ON transacciones(cliente_id);
CREATE INDEX idx_transacciones_estado_sync ON transacciones(estado_sync);
CREATE INDEX idx_inventario_producto ON inventario(producto_id);
CREATE INDEX idx_outbox_estado_creado ON outbox_operaciones(estado, creado_en, operacion_id);
CREATE INDEX idx_productos_stock_minimo ON productos(stock_minimo);
```

---

## Notas de Implementación

1. **Offline-first:** Todas las tablas funcionan sin red. Los datos se persisten en SQLite local.
2. **Idempotencia:** El outbox usa UUID y payload_hash para evitar duplicados.
3. **Atomicidad:** Las transacciones (ventas/compras) se insertan en la misma transacción que el outbox.
4. **Validación:** CHECKs en cada tabla para asegurar integridad de datos.
5. **Relaciones:** FKs con `ON DELETE CASCADE` donde aplique (ej: transacciones_productos).

---

**Estado:** Este diagrama será implementado en la Issue #16 (Phase1 - Extend modelo SQLite).  
**Sincronización:** Se actualizará con cada cambio en el esquema SQLite.  
**CAM:** Este documento está cubierto por CAM-0021 (pendiente de creación cuando se implemente la Issue #16).