# Kickoff — App de Gestión de Negocios Offline-First

[![CI](https://github.com/Sasuke44LQ/Kickoff/actions/workflows/ci.yml/badge.svg)](https://github.com/Sasuke44LQ/Kickoff/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/Rust-2024-blue.svg)](https://www.rust-lang.org/)
[![Dioxus](https://img.shields.io/badge/Dioxus-0.7.10-orange.svg)](https://dioxuslabs.com/)

**Aplicación de gestión de negocios para pymes que funciona 100% offline.**

Kickoff es una app de escritorio construida en Rust con Dioxus que permite a pequeños negocios gestionar ventas, compras, inventario, gastos y más — **sin necesidad de internet**. Los datos se almacenan localmente en SQLite y se sincronizan con la nube cuando hay conectividad.

---

## ✨ Características

### 📊 Dashboard
- Estadísticas en tiempo real: ventas del día, mes, año
- Gráficos interactivos: líneas (ventas vs compras), barras (top productos), pastel (categorías de gastos)
- Indicadores clave: margen de ganancia, gastos por categoría

### 💰 Ventas
- Registrar ventas con productos, cantidad, precio
- Cálculo automático de totales y descuentos
- Historial de ventas con filtros avanzados
- Integración con inventario (descuento automático de stock)

### 🛒 Compras
- Registrar compras con precio de costo y precio de venta
- Cálculo de margen de ganancia en tiempo real
- Actualización automática de inventario
- Importación masiva desde Excel

### 📦 Inventario
- Gestión de productos con stock y alertas de stock bajo
- Registro de movimientos (entradas, salidas, ajustes)
- Historial de inventario por producto

### 👥 Usuarios
- Múltiples usuarios con roles (admin, vendedor, inventario)
- Autenticación local (sin internet)
- Log de actividad por usuario

### 💸 Gastos
- Registrar gastos del negocio (transporte, salarios, alquiler, suministros)
- Categorías configurables
- Presupuesto mensual con alertas

### 📤 Importación/Exportación
- Importar ventas/compras desde Excel (.xlsx, .csv)
- Exportar IPV (IVA) en formato CSV/Excel
- Plantillas descargables para el usuario

### 💾 Backups
- Backup local automático con timestamp
- Backup en la nube (Google Drive/Dropbox) - gratuito
- Restauración desde cualquier backup

### ⚙️ Configuración
- Multi-idioma (español, inglés)
- Multi-moneda (USD, EUR, MXN, etc.) con tasas de cambio
- Temas de interfaz: claro, oscuro, basado en VS Code
- Datos del negocio para facturas e IPV

### 📚 Guía de Usuario
- Tutoriales paso a paso para cada módulo
- Guía de primera venta, importación Excel, backups, etc.
- Accesible desde la app

---

## 🚀 Instalación

### Requisitos del sistema

**Linux:**
```bash
# Debian/Ubuntu
sudo apt install webkit2gtk-4.1 libgtk-3-dev libxdo-dev

# Arch Linux
sudo pacman -S webkit2gtk gtk3 libxdo
```

**Windows:**
- Windows 10/11 con WebView2 (incluido en Windows 11, descargar para Windows 10)

### Compilar desde código fuente

```bash
# Clonar el repositorio
git clone https://github.com/Sasuke44LQ/Kickoff.git
cd Kickoff

# Compilar
cargo build --release

# Ejecutar
cargo run --release
```

### Ejecutar tests

```bash
# Tests con red
cargo test --locked

# Tests offline (sin red)
unshare -rn cargo test --locked

# Verificar código
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
```

---

## 📁 Estructura del Proyecto

```
Kickoff/
├── src/
│   ├── main.rs              # Punto de entrada Dioxus
│   ├── lib.rs               # Librería Rust
│   ├── ui/                  # Componentes de interfaz (Dioxus)
│   │   ├── dashboard.rs     # Dashboard con estadísticas
│   │   ├── ventas.rs        # Módulo de ventas
│   │   ├── compras.rs       # Módulo de compras
│   │   ├── inventario.rs    # Gestión de inventario
│   │   ├── gastos.rs        # Módulo de gastos
│   │   ├── usuarios.rs      # Gestión de usuarios
│   │   ├── config.rs        # Configuración
│   │   └── ayuda.rs         # Guía de usuario
│   ├── domain/              # Lógica de negocio
│   │   ├── venta.rs         # Reglas de ventas
│   │   ├── compra.rs        # Reglas de compras
│   │   ├── producto.rs      # Reglas de productos
│   │   ├── gasto.rs         # Reglas de gastos
│   │   └── outbox.rs        # Cola de sincronización
│   ├── persistencia/        # Capa de acceso a datos
│   │   ├── db.rs            # Conexión SQLite y migraciones
│   │   ├── ventas.rs        # CRUD ventas
│   │   ├── compras.rs       # CRUD compras
│   │   ├── inventario.rs    # CRUD inventario
│   │   ├── gastos.rs        # CRUD gastos
│   │   └── outbox.rs        # Cola outbox
│   └── sync/                # Sincronización offline→online
│       └── motor.rs         # Motor de sincronización
├── docs/                    # Documentación del proyecto
│   ├── plan-consolidado-fase1.md  # Plan de desarrollo
│   ├── decisiones.md        # ADRs (Architecture Decision Records)
│   ├── riesgos.md           # Registro de riesgos
│   ├── equipo.md            # Roles y responsabilidades
│   └── ...                  # Más documentación
├── .github/
│   └── workflows/
│       └── ci.yml           # CI/CD (GitHub Actions)
├── Cargo.toml               # Dependencias Rust
└── README.md                # Este archivo
```

---

## 🛠️ Tecnologías

| Tecnología | Versión | Propósito |
|------------|---------|-----------|
| Rust | 2024 | Lenguaje de programación |
| Dioxus | 0.7.10 | Framework UI (desktop/WebView) |
| SQLite | 3.x | Base de datos local |
| rusqlite | - | Binding Rust para SQLite |
| serde | - | Serialización/deserialización |
| uuid | - | Generación de IDs únicos |

---

## 📖 Documentación

- **[Plan de Desarrollo](docs/plan-consolidado-fase1.md)** — Plan completo de 4 fases
- **[Arquitectura](docs/arquitectura-documentacion.md)** — Estructura del proyecto
- **[Decisiones (ADRs)](docs/decisiones.md)** — Registro de decisiones arquitectónicas
- **[Riesgos](docs/riesgos.md)** — Registro de riesgos y mitigación
- **[Equipo](docs/equipo.md)** — Roles y responsabilidades
- **[Diagrama ER](docs/diagrama-er-sqlite.md)** — Esquema de base de datos

---

## 🤝 Contribuir

### Flujo de trabajo

1. **Crear issue** describiendo el problema o feature
2. **Crear rama** desde `main`: `git checkout -b feature/nombre-feature`
3. **Implementar** cambios con tests
4. **Verificar** que pasa CI:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --locked
   unshare -rn cargo test --locked  # Tests offline
   ```
5. **Crear PR** con checklist completa
6. **Esperar revisión** y aprobación (mínimo 1 aprobación)
7. **Merge** a `main` (solo el PM puede hacer merge)

### Reglas

- `main` está protegida: requiere PR + 1 aprobación
- No hacer force-push a `main`
- Registrar cada cambio con CAM en `docs/historial-cambios.md`
- Documentar decisiones como ADR en `docs/decisiones.md`

---

## 📋 Roadmap

### Fase 1: Fundamento completo (Sprint 1 - 3 semanas) ✅ En progreso
- [ ] Extender modelo SQLite
- [ ] Modelo de dominio
- [ ] Capa de persistencia
- [ ] Dashboard con estadísticas
- [ ] Módulo de ventas
- [ ] Módulo de compras
- [ ] Importación Excel
- [ ] Exportación IPV
- [ ] Backups locales y nube
- [ ] Registro de usuarios
- [ ] Módulo de gastos
- [ ] Guía de usuario
- [ ] Configuración
- [ ] Configuración de cuenta

### Fase 2: Pulido y testing (Sprint 2 - 2 semanas)
- [ ] Pulido de todos los módulos
- [ ] Testing exhaustivo
- [ ] Mejora de interfaz
- [ ] Validación Windows

### Fase 3: Sincronización (Sprint 3 - 2 semanas)
- [ ] Motor de sync
- [ ] Resolución de conflictos
- [ ] UI de sincronización

### Fase 4: Modularización (Sprint 4 - 3 semanas)
- [ ] Modularización completa
- [ ] Limpieza de código
- [ ] Documentación final
- [ ] Validación Windows final

---

## 📄 Licencia

MIT License - Ver [LICENSE](LICENSE) para más detalles.

---

## 🙏 Agradecimientos

- Equipo de desarrollo: Jose (PM), Frank (Backend), Alain (Frontend), William (QA), Roymar (DevOps)
- Comunidad Rust y Dioxus
- Todos los que contribuyan a este proyecto

---

## 📞 Contacto

- **Repository:** [github.com/Sasuke44LQ/Kickoff](https://github.com/Sasuke44LQ/Kickoff)
- **Issues:** [GitHub Issues](https://github.com/Sasuke44LQ/Kickoff/issues)
- **Discussions:** [GitHub Discussions](https://github.com/Sasuke44LQ/Kickoff/discussions)

---

**Hecho con ❤️ en Rust para pequeños negocios que merecen tecnología moderna.**
