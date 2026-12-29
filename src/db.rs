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

<<<<<<< HEAD
pub fn abrir_conexion<P: AsRef<Path>>(ruta: P) -> Result<Connection> {
    let conn = Connection::open(ruta)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(conn)
}

pub fn aplicar_migraciones(conn: &mut Connection) -> Result<()> {
=======
/// Operación persistida en la cola outbox (H3). `entidad_id == operacion_id == ventas.id`.
#[derive(Debug, Clone)]
pub struct OperacionOutbox {
    pub operacion_id: String,
    pub tipo: String,
    pub entidad_id: String,
    pub estado: String,
    pub creado_en: String,
    pub actualizado_en: String,
    pub intentos: i64,
    pub ultimo_error: Option<String>,
}

pub fn abrir_conexion<P: AsRef<Path>>(ruta: P) -> Result<Connection> {
    let conn = Connection::open(ruta)?;
>>>>>>> issue-5
    conn.pragma_update(None, "foreign_keys", "ON")?;
    let foreign_keys: i64 = conn.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
    if foreign_keys != 1 {
        return Err(rusqlite::Error::InvalidParameterName(
            "no se pudo activar foreign_keys".to_string(),
        ));
    }
<<<<<<< HEAD

=======
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(conn)
}

pub fn aplicar_migraciones(conn: &mut Connection) -> Result<()> {
>>>>>>> issue-5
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

<<<<<<< HEAD
    if version_actual > 1 {
=======
    if version_actual > 2 {
>>>>>>> issue-5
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
<<<<<<< HEAD

=======
>>>>>>> issue-5
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, datetime('now'))",
            params![1],
        )?;
        tx.commit()?;
    }

<<<<<<< HEAD
=======
    if version_actual < 2 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE outbox_operaciones (
                operacion_id TEXT PRIMARY KEY,
                tipo TEXT NOT NULL CHECK(tipo IN ('venta')),
                entidad_id TEXT NOT NULL,
                estado TEXT NOT NULL DEFAULT 'pendiente'
                    CHECK(estado IN ('pendiente', 'en_proceso', 'sincronizada', 'error')),
                creado_en TEXT NOT NULL,
                actualizado_en TEXT NOT NULL,
                payload_hash TEXT NOT NULL,
                intentos INTEGER NOT NULL DEFAULT 0 CHECK(intentos >= 0),
                ultimo_error TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_outbox_estado_creado
                ON outbox_operaciones(estado, creado_en, operacion_id);",
        )?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, datetime('now'))",
            params![2],
        )?;
        tx.commit()?;
    }

>>>>>>> issue-5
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

<<<<<<< HEAD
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
=======
/// Registra una venta y su operación outbox en la misma transacción.
/// Devuelve `true` si se creó, `false` si el mismo UUID con el mismo payload ya existía.
/// Un UUID repetido con payload distinto es un error (no se altera el original).
pub fn registrar_venta_offline(
    conn: &mut Connection,
    operacion_id: &str,
    cliente_id: Option<&str>,
    total_centavos: i64,
) -> Result<bool> {
    Uuid::parse_str(operacion_id).map_err(|_| {
        rusqlite::Error::InvalidParameterName("operacion_id debe ser UUID valido".to_string())
    })?;
    if total_centavos < 0 {
        return Err(rusqlite::Error::InvalidParameterName(
            "total_centavos debe ser mayor o igual a cero".to_string(),
        ));
    }

    let payload_hash = format!("cliente={:?};total={}", cliente_id, total_centavos);
    match conn.query_row(
        "SELECT payload_hash FROM outbox_operaciones WHERE operacion_id = ?1",
        params![operacion_id],
        |row| row.get::<_, String>(0),
    ) {
        Ok(hash_existente) if hash_existente == payload_hash => return Ok(false),
        Ok(_) => {
            return Err(rusqlite::Error::InvalidParameterName(
                "operacion_id ya existe con otro payload".to_string(),
            ));
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => {}
        Err(error) => return Err(error),
    }

    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO outbox_operaciones
         (operacion_id, tipo, entidad_id, estado, creado_en, actualizado_en, payload_hash)
         VALUES (?1, 'venta', ?1, 'pendiente', datetime('now'), datetime('now'), ?2)",
        params![operacion_id, payload_hash],
    )?;
    tx.execute(
        "INSERT INTO ventas (id, cliente_id, total_centavos, estado_sync, creado_en)
         VALUES (?1, ?2, ?3, 'pendiente', datetime('now'))",
        params![operacion_id, cliente_id, total_centavos],
    )?;
    tx.commit()?;
    Ok(true)
}

/// Transición local de estado del outbox (sin red).
/// Contrato: `pendiente → en_proceso → sincronizada | error`; `error → pendiente | en_proceso`.
/// `en_proceso → pendiente` permite reintentos. `sincronizada` es terminal.
/// La sincronización efectiva con el servidor y la resolución de conflictos quedan para H5/H6.
pub fn actualizar_estado_outbox(
    conn: &mut Connection,
    operacion_id: &str,
    estado_nuevo: &str,
    error: Option<&str>,
) -> Result<()> {
    let tx = conn.transaction()?;
    let estado_actual: String = tx.query_row(
        "SELECT estado FROM outbox_operaciones WHERE operacion_id = ?1",
        params![operacion_id],
        |row| row.get(0),
    )?;

    let transicion_valida = matches!(
        (estado_actual.as_str(), estado_nuevo),
        ("pendiente", "en_proceso" | "error")
            | ("en_proceso", "sincronizada" | "error" | "pendiente")
            | ("error", "pendiente" | "en_proceso")
    );
    if !transicion_valida {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "transicion de outbox no permitida: {} -> {}",
            estado_actual, estado_nuevo
        )));
    }

    tx.execute(
        "UPDATE outbox_operaciones
         SET estado = ?2,
             actualizado_en = datetime('now'),
             intentos = intentos + CASE WHEN ?2 = 'en_proceso' THEN 1 ELSE 0 END,
             ultimo_error = ?3
         WHERE operacion_id = ?1",
        params![operacion_id, estado_nuevo, error],
    )?;
    // `ventas.estado_sync` comparte el dominio de la cola menos `en_proceso` (estado interno del claim).
    let estado_venta = if estado_nuevo == "en_proceso" {
        "pendiente"
    } else {
        estado_nuevo
    };
    tx.execute(
        "UPDATE ventas SET estado_sync = ?2 WHERE id = ?1",
        params![operacion_id, estado_venta],
    )?;
    tx.commit()?;
    Ok(())
}

pub fn listar_outbox_pendientes(conn: &Connection) -> Result<Vec<OperacionOutbox>> {
    let mut stmt = conn.prepare(
        "SELECT operacion_id, tipo, entidad_id, estado, creado_en, actualizado_en,
                intentos, ultimo_error
         FROM outbox_operaciones
         WHERE estado = 'pendiente'
         ORDER BY creado_en ASC, operacion_id ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(OperacionOutbox {
            operacion_id: row.get(0)?,
            tipo: row.get(1)?,
            entidad_id: row.get(2)?,
            estado: row.get(3)?,
            creado_en: row.get(4)?,
            actualizado_en: row.get(5)?,
            intentos: row.get(6)?,
            ultimo_error: row.get(7)?,
        })
    })?;
    rows.collect()
>>>>>>> issue-5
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
<<<<<<< HEAD
        "SELECT id, cliente_id, total_centavos, estado_sync, creado_en FROM ventas ORDER BY creado_en DESC",
=======
        "SELECT id, cliente_id, total_centavos, estado_sync, creado_en
         FROM ventas ORDER BY creado_en DESC, id DESC",
>>>>>>> issue-5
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
<<<<<<< HEAD
        assert_eq!(version, 1);
=======
        assert_eq!(version, 2);
>>>>>>> issue-5
    }

    #[test]
    fn test_persistencia_sobrevive_al_reinicio() {
        let ruta = ruta_temporal();
<<<<<<< HEAD
=======
        let op_id = Uuid::new_v4().to_string();
>>>>>>> issue-5

        {
            let mut conn = abrir_conexion(&ruta).unwrap();
            aplicar_migraciones(&mut conn).unwrap();

            let cliente_id = insertar_cliente(&conn, "Ana").unwrap();
<<<<<<< HEAD
            let producto_id = insertar_producto(&conn, "Café", 1200, 5).unwrap();
            let venta_id = insertar_venta_pendiente(&conn, Some(&cliente_id), 1200).unwrap();

            assert!(!cliente_id.is_empty());
            assert!(!producto_id.is_empty());
            assert!(!venta_id.is_empty());
=======
            let _producto_id = insertar_producto(&conn, "Café", 1200, 5).unwrap();
            assert!(registrar_venta_offline(&mut conn, &op_id, Some(&cliente_id), 1200).unwrap());
>>>>>>> issue-5
        }

        {
            let mut conn = abrir_conexion(&ruta).unwrap();
            aplicar_migraciones(&mut conn).unwrap();
            let clientes = listar_clientes(&conn).unwrap();
            let productos = listar_productos(&conn).unwrap();
            let ventas = listar_ventas(&conn).unwrap();
<<<<<<< HEAD
=======
            let outbox = listar_outbox_pendientes(&conn).unwrap();
>>>>>>> issue-5

            assert_eq!(clientes.len(), 1);
            assert_eq!(clientes[0].nombre, "Ana");
            assert_eq!(productos.len(), 1);
            assert_eq!(productos[0].precio_centavos, 1200);
            assert_eq!(ventas.len(), 1);
            assert_eq!(ventas[0].estado_sync, "pendiente");
<<<<<<< HEAD
=======
            assert_eq!(outbox.len(), 1);
            assert_eq!(outbox[0].operacion_id, op_id);
>>>>>>> issue-5
        }

        let _ = std::fs::remove_file(ruta);
    }
<<<<<<< HEAD
    #[test]
    fn test_rechaza_cliente_fk_invalida() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let resultado = insertar_venta_pendiente(&conn, Some("cliente-inexistente"), 1200);

        assert!(resultado.is_err());
=======

    #[test]
    fn test_rechaza_cliente_fk_invalida_y_no_encola() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let op_id = Uuid::new_v4().to_string();
        let resultado =
            registrar_venta_offline(&mut conn, &op_id, Some("cliente-inexistente"), 1200);

        assert!(resultado.is_err());
        assert_eq!(listar_ventas(&conn).unwrap().len(), 0);
        assert_eq!(listar_outbox_pendientes(&conn).unwrap().len(), 0);
>>>>>>> issue-5
    }

    #[test]
    fn test_rechaza_total_negativo() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

<<<<<<< HEAD
        let resultado = insertar_venta_pendiente(&conn, None, -1);
=======
        let resultado = registrar_venta_offline(&mut conn, &Uuid::new_v4().to_string(), None, -1);
>>>>>>> issue-5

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
<<<<<<< HEAD
=======

    #[test]
    fn test_idempotencia_venta_offline() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let op_id = Uuid::new_v4().to_string();
        let primera = registrar_venta_offline(&mut conn, &op_id, None, 2500).unwrap();
        let segunda = registrar_venta_offline(&mut conn, &op_id, None, 2500).unwrap();

        assert!(primera);
        assert!(!segunda);
        assert_eq!(listar_ventas(&conn).unwrap().len(), 1);
        assert_eq!(listar_outbox_pendientes(&conn).unwrap().len(), 1);
    }

    #[test]
    fn test_rechaza_operacion_con_payload_distinto() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let op_id = Uuid::new_v4().to_string();
        assert!(registrar_venta_offline(&mut conn, &op_id, None, 2500).unwrap());
        let resultado = registrar_venta_offline(&mut conn, &op_id, None, 3000);

        assert!(resultado.is_err());
        assert_eq!(listar_ventas(&conn).unwrap()[0].total_centavos, 2500);
        assert_eq!(listar_outbox_pendientes(&conn).unwrap().len(), 1);
    }

    #[test]
    fn test_rechaza_operacion_id_no_uuid() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();

        let resultado = registrar_venta_offline(&mut conn, "operacion-invalida", None, 2500);

        assert!(resultado.is_err());
    }

    #[test]
    fn test_ciclo_estados_outbox() {
        let mut conn = abrir_conexion(":memory:").unwrap();
        aplicar_migraciones(&mut conn).unwrap();
        let op_id = Uuid::new_v4().to_string();
        registrar_venta_offline(&mut conn, &op_id, None, 2500).unwrap();

        actualizar_estado_outbox(&mut conn, &op_id, "en_proceso", None).unwrap();
        actualizar_estado_outbox(&mut conn, &op_id, "error", Some("sin servidor")).unwrap();
        assert_eq!(listar_ventas(&conn).unwrap()[0].estado_sync, "error");

        actualizar_estado_outbox(&mut conn, &op_id, "pendiente", None).unwrap();
        assert_eq!(listar_outbox_pendientes(&conn).unwrap()[0].intentos, 1);

        actualizar_estado_outbox(&mut conn, &op_id, "en_proceso", None).unwrap();
        actualizar_estado_outbox(&mut conn, &op_id, "sincronizada", None).unwrap();
        assert_eq!(listar_ventas(&conn).unwrap()[0].estado_sync, "sincronizada");
        assert!(listar_outbox_pendientes(&conn).unwrap().is_empty());
        assert!(actualizar_estado_outbox(&mut conn, &op_id, "pendiente", None).is_err());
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
            let mut conn = abrir_conexion(&ruta).unwrap();
            aplicar_migraciones(&mut conn).unwrap();
            let outbox = listar_outbox_pendientes(&conn).unwrap();
            assert_eq!(outbox.len(), 1);
            assert_eq!(outbox[0].operacion_id, op_id);
            assert_eq!(outbox[0].estado, "pendiente");
        }

        let _ = std::fs::remove_file(ruta);
    }
>>>>>>> issue-5
}
