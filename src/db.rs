#![allow(dead_code)]

use rusqlite::{Connection, Result, params};
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Cliente {
    pub id: String,
    pub nombre: String,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
    pub actualizado_en: String,
}

#[derive(Debug, Clone)]
pub struct Producto {
    pub id: String,
    pub nombre: String,
    pub precio_centavos: i64,
    pub stock: i64,
    pub actualizado_en: String,
}

#[derive(Debug, Clone)]
pub struct Venta {
    pub id: String,
    pub cliente_id: Option<String>,
    pub total_centavos: i64,
    pub estado_sync: String,
    pub creado_en: String,
}

#[derive(Debug, Clone)]
pub struct OperacionOutbox {
    pub operacion_id: String,
    pub tipo: String,
    pub entidad_id: String,
    pub estado: String,
    pub creado_en: String,
}

pub fn abrir_conexion<P: AsRef<Path>>(ruta: P) -> Result<Connection> {
    let conn = Connection::open(ruta)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(conn)
}

pub fn aplicar_migraciones(conn: &mut Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )?;

    let version_actual: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    if version_actual < 1 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE clientes (
                id TEXT PRIMARY KEY,
                nombre TEXT NOT NULL,
                telefono TEXT,
                email TEXT,
                direccion TEXT,
                actualizado_en TEXT NOT NULL
            );

            CREATE TABLE productos (
                id TEXT PRIMARY KEY,
                nombre TEXT NOT NULL,
                precio_centavos INTEGER NOT NULL CHECK(precio_centavos >= 0),
                stock INTEGER NOT NULL DEFAULT 0 CHECK(stock >= 0),
                actualizado_en TEXT NOT NULL
            );

            CREATE TABLE ventas (
                id TEXT PRIMARY KEY,
                cliente_id TEXT,
                total_centavos INTEGER NOT NULL CHECK(total_centavos >= 0),
                estado_sync TEXT NOT NULL DEFAULT 'pendiente',
                creado_en TEXT NOT NULL,
                FOREIGN KEY(cliente_id) REFERENCES clientes(id)
            );",
        )?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, datetime('now'))",
            params![1],
        )?;
        tx.commit()?;
    }

    if version_actual < 2 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE outbox_operaciones (
                operacion_id TEXT PRIMARY KEY,
                tipo TEXT NOT NULL,
                entidad_id TEXT NOT NULL,
                estado TEXT NOT NULL DEFAULT 'pendiente',
                creado_en TEXT NOT NULL
            );",
        )?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, datetime('now'))",
            params![2],
        )?;
        tx.commit()?;
    }

    Ok(())
}

pub fn insertar_cliente(conn: &Connection, nombre: &str) -> Result<String> {
    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO clientes (id, nombre, telefono, email, direccion, actualizado_en)
         VALUES (?1, ?2, NULL, NULL, NULL, datetime('now'))",
        params![id, nombre],
    )?;
    Ok(id)
}

pub fn insertar_producto(
    conn: &Connection,
    nombre: &str,
    precio_centavos: i64,
    stock: i64,
) -> Result<String> {
    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO productos (id, nombre, precio_centavos, stock, actualizado_en)
         VALUES (?1, ?2, ?3, ?4, datetime('now'))",
        params![id, nombre, precio_centavos, stock],
    )?;
    Ok(id)
}

pub fn insertar_venta_pendiente(
    conn: &Connection,
    cliente_id: Option<&str>,
    total_centavos: i64,
) -> Result<String> {
    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO ventas (id, cliente_id, total_centavos, estado_sync, creado_en)
         VALUES (?1, ?2, ?3, 'pendiente', datetime('now'))",
        params![id, cliente_id, total_centavos],
    )?;
    Ok(id)
}

pub fn registrar_venta_offline(
    conn: &mut Connection,
    operacion_id: &str,
    cliente_id: Option<&str>,
    total_centavos: i64,
) -> Result<bool> {
    let tx = conn.transaction()?;
    let insertadas = tx.execute(
        "INSERT OR IGNORE INTO outbox_operaciones (operacion_id, tipo, entidad_id, estado, creado_en)
         VALUES (?1, 'venta', ?1, 'pendiente', datetime('now'))",
        params![operacion_id],
    )?;

    if insertadas == 0 {
        return Ok(false);
    }

    tx.execute(
        "INSERT INTO ventas (id, cliente_id, total_centavos, estado_sync, creado_en)
         VALUES (?1, ?2, ?3, 'pendiente', datetime('now'))",
        params![operacion_id, cliente_id, total_centavos],
    )?;
    tx.commit()?;
    Ok(true)
}

pub fn listar_outbox_pendientes(conn: &Connection) -> Result<Vec<OperacionOutbox>> {
    let mut stmt = conn.prepare(
        "SELECT operacion_id, tipo, entidad_id, estado, creado_en
         FROM outbox_operaciones
         WHERE estado = 'pendiente'
         ORDER BY creado_en ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(OperacionOutbox {
            operacion_id: row.get(0)?,
            tipo: row.get(1)?,
            entidad_id: row.get(2)?,
            estado: row.get(3)?,
            creado_en: row.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn listar_clientes(conn: &Connection) -> Result<Vec<Cliente>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre, telefono, email, direccion, actualizado_en FROM clientes ORDER BY nombre",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Cliente {
            id: row.get(0)?,
            nombre: row.get(1)?,
            telefono: row.get(2)?,
            email: row.get(3)?,
            direccion: row.get(4)?,
            actualizado_en: row.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn listar_productos(conn: &Connection) -> Result<Vec<Producto>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre, precio_centavos, stock, actualizado_en FROM productos ORDER BY nombre",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Producto {
            id: row.get(0)?,
            nombre: row.get(1)?,
            precio_centavos: row.get(2)?,
            stock: row.get(3)?,
            actualizado_en: row.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn listar_ventas(conn: &Connection) -> Result<Vec<Venta>> {
    let mut stmt = conn.prepare(
        "SELECT id, cliente_id, total_centavos, estado_sync, creado_en FROM ventas ORDER BY creado_en DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Venta {
            id: row.get(0)?,
            cliente_id: row.get(1)?,
            total_centavos: row.get(2)?,
            estado_sync: row.get(3)?,
            creado_en: row.get(4)?,
        })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn ruta_temporal() -> PathBuf {
        std::env::temp_dir().join(format!("kickoff_test_{}.db", Uuid::new_v4()))
    }

    #[test]
    fn test_migraciones_idempotentes() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let version: i64 = conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(version, 2);
    }

    #[test]
    fn test_persistencia_sobrevive_al_reinicio() {
        let ruta = ruta_temporal();

        {
            let mut conn = abrir_conexion(&ruta).unwrap();
            aplicar_migraciones(&mut conn).unwrap();

            let cliente_id = insertar_cliente(&conn, "Ana").unwrap();
            let producto_id = insertar_producto(&conn, "Café", 1200, 5).unwrap();
            let venta_id = insertar_venta_pendiente(&conn, Some(&cliente_id), 1200).unwrap();

            assert!(!cliente_id.is_empty());
            assert!(!producto_id.is_empty());
            assert!(!venta_id.is_empty());
        }

        {
            let conn = abrir_conexion(&ruta).unwrap();
            let clientes = listar_clientes(&conn).unwrap();
            let productos = listar_productos(&conn).unwrap();
            let ventas = listar_ventas(&conn).unwrap();

            assert_eq!(clientes.len(), 1);
            assert_eq!(clientes[0].nombre, "Ana");
            assert_eq!(productos.len(), 1);
            assert_eq!(productos[0].precio_centavos, 1200);
            assert_eq!(ventas.len(), 1);
            assert_eq!(ventas[0].estado_sync, "pendiente");
        }

        let _ = std::fs::remove_file(ruta);
    }

    #[test]
    fn test_idempotencia_venta_offline() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let op_id = Uuid::new_v4().to_string();
        let primera = registrar_venta_offline(&mut conn, &op_id, None, 2500).unwrap();
        let segunda = registrar_venta_offline(&mut conn, &op_id, None, 2500).unwrap();

        assert!(primera);
        assert!(!segunda);

        let ventas = listar_ventas(&conn).unwrap();
        let outbox = listar_outbox_pendientes(&conn).unwrap();
        assert_eq!(ventas.len(), 1);
        assert_eq!(outbox.len(), 1);
        assert_eq!(ventas[0].estado_sync, "pendiente");
        assert_eq!(outbox[0].operacion_id, op_id);
    }

    #[test]
    fn test_outbox_sobrevive_al_reinicio() {
        let ruta = ruta_temporal();
        let op_id = Uuid::new_v4().to_string();

        {
            let mut conn = abrir_conexion(&ruta).unwrap();
            aplicar_migraciones(&mut conn).unwrap();
            assert!(registrar_venta_offline(&mut conn, &op_id, None, 3000).unwrap());
        }

        {
            let conn = abrir_conexion(&ruta).unwrap();
            let outbox = listar_outbox_pendientes(&conn).unwrap();
            assert_eq!(outbox.len(), 1);
            assert_eq!(outbox[0].operacion_id, op_id);
            assert_eq!(outbox[0].estado, "pendiente");
        }

        let _ = std::fs::remove_file(ruta);
    }
}
