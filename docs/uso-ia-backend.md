# Uso de Inteligencia Artificial en el Backend (H2 y H3)

## Contexto
Para el desarrollo del modelo local SQLite (H2, issue #4) y la cola offline con idempotencia (H3, issue #5) se utilizó un asistente de IA como apoyo educativo y de revisión, dada la limitación de trabajar desde un teléfono con Termux y sin experiencia previa en Rust.

## Buenas prácticas aplicadas
- **Verificación paso a paso:** cada comando y fragmento de código fue ejecutado y comprobado con `cargo fmt`, `cargo clippy` y `cargo test`.
- **Pruebas aisladas:** se validó la lógica de base de datos en un entorno ligero (`prueba_db`) para evitar descargas innecesarias de UI y ahorrar datos móviles.
- **Trazabilidad:** las decisiones y cambios quedaron registrados en ramas (`issue-4`, `issue-5`), commits y Pull Requests (#12, #13) vinculados a los issues.
- **Revisión humana:** ningún cambio se integró a `main` sin la revisión del jefe de equipo (code owner).

## Limitaciones encontradas
- La IA puede proponer código o dependencias que no están adaptadas al entorno (por ejemplo, Rust con UI Dioxus en un teléfono).
- Puede haber diferencias entre el ejemplo teórico y la estructura real del repositorio; por eso se leyó primero `Cargo.toml`, `src/main.rs` y `docs/`.
- No sustituye la comprensión del equipo ni la revisión de los compañeros.

## Oportunidades de mejora
- Documentar mejor desde el inicio las dependencias del proyecto para evitar descargas pesadas.
- Incluir pruebas automáticas en CI (GitHub Actions) cuando el equipo configure el flujo.
- Usar la IA como tutora para explicar conceptos (SQLite, migraciones, idempotencia) y no solo para generar código.
