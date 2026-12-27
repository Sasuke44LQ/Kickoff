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

pub fn abrir_conexion<P: AsRef<Path>>(ruta: P) -> Result<Connection> {
    let conn = Connection::open(ruta)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(conn)
}

pub fn aplicar_migraciones(conn: &mut Connection) -> Result<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    let foreign_keys: i64 = conn.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
    if foreign_keys != 1 {
        return Err(rusqlite::Error::InvalidParameterName(
            "no se pudo activar foreign_keys".to_string(),
        ));
    }

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )?;

    let version_actual: i64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;

    if version_actual > 1 {
        return Err(rusqlite::Error::InvalidParameterName(
            "la version del esquema es incompatible con esta aplicacion".to_string(),
        ));
    }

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
                estado_sync TEXT NOT NULL DEFAULT 'pendiente'
                    CHECK(estado_sync IN ('pendiente', 'sincronizada', 'error')),
                creado_en TEXT NOT NULL,
                FOREIGN KEY(cliente_id) REFERENCES clientes(id)
            );
            CREATE INDEX IF NOT EXISTS idx_ventas_cliente_id ON ventas(cliente_id);
            CREATE INDEX IF NOT EXISTS idx_ventas_estado_sync ON ventas(estado_sync);",
        )?;

        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, datetime('now'))",
            params![1],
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
        assert_eq!(version, 1);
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
            let mut conn = abrir_conexion(&ruta).unwrap();
            aplicar_migraciones(&mut conn).unwrap();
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
    fn test_rechaza_cliente_fk_invalida() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let resultado = insertar_venta_pendiente(&conn, Some("cliente-inexistente"), 1200);

        assert!(resultado.is_err());
    }

    #[test]
    fn test_rechaza_total_negativo() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let resultado = insertar_venta_pendiente(&conn, None, -1);

        assert!(resultado.is_err());
    }

    #[test]
    fn test_rechaza_version_futura() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (999, datetime('now'))",
            [],
        )
        .unwrap();

        let resultado = aplicar_migraciones(&mut conn);

        assert!(resultado.is_err());
    }
}
