# Plan de Desarrollo: Kickoff — App de Gestión de Negocios Offline-First

**Propósito:** Este plan define la estrategia de desarrollo de la aplicación para que sea funcional como un sistema de gestión de negocios offline-first. Cubre todas las fases desde el fundamento de datos hasta la sincronización online, pulido y modularización, con tareas concretas y criterios de aceptación basados en los principios de negocio y las decisiones vigentes (ADR-001 a ADR-010).

**Stack actual:** Rust 2024, Dioxus 0.7.10 (desktop/WebView), SQLite local (bundled), cola outbox persistente con idempotencia, CI GitHub Actions con `cargo fmt/clippy/build/test --locked`.

**Principios rectores:**
- Offline-first: La app funciona sin red. Persistencia local SQLite, cola outbox para sincronización futura. Cada PR debe pasar `cargo test --locked` y validaciones offline (ADR-003).
- Documentación sincronizada: Toda decisión, cambio o nuevo riesgo se registra con un ID CAM en `docs/historial-cambios.md` en el mismo turno (ADR-008).
- Equipo de 6 personas con roles definidos (ADR-007).

**Estado actual (post-H2/H3):**
- H2 (modelo SQLite) y H3 (outbox) integrados y mergeados. 20 tests offline verdes.
- UI base Dioxus integrada en `src/main.rs`.
- Gobernanza: `main` protegida (ADR-009), CODEOWNERS `@Sasuke44LQ`, check `rust` exigido.
- Riesgos abiertos: R4 (WebView/validación Windows), R9 (validación Windows), m4 (hardcodeados), m8 (modularización), o2-o5 (limpiezas).

---

## Fase 1: Fundamento completo de la app (Sprint 1, 3 semanas)

**Objetivo:** Construir TODOS los módulos básicos de la app de gestión de negocios con interfaz funcional, datos reales en SQLite, importación/exportación, backups y configuración.

**Alcance completo:**
- Dashboard con estadísticas y gráficos
- Módulo de ventas
- Módulo de compras (con precio de costo y precio de venta)
- Importación de ventas/compras desde Excel
- Exportación de IPV (IVA)
- Backups locales y en la nube (gratuito)
- Registro y administración de usuarios
- Gastos del negocio (transporte, salarios, etc.)
- Guía de usuario con tutoriales
- Configuración (idioma, moneda, tasas de cambio, tema claro/oscuro/VS Code)
- Configuración de cuenta (datos para facturas e IPV)

**Riesgos que se mitigan:** R4 (WebView), R9 (validación Windows), m4 (hardcodeados), m8 (modularización).

### Tareas:

1. **Extender modelo SQLite (H2)**
   - Añadir tablas: `inventario` (productos + stock), `transacciones` (ventas + compras), `clientes`, `usuarios`, `configuracion_negocio`, `gastos`, `backup_log`.
   - Migraciones transaccionales idempotentes (usar patrón `aplicar_migraciones` existente).
   - Validaciones CHECKs y FKs (precio ≥ 0, stock ≥ 0, FK cliente → transacción).
   - Estimación: 3 días.
   - Responsable: Frank (Backend).
   - Criterio de aceptación: `cargo test --locked` verdes offline (unshare -rn).

2. **Modelo de dominio (Lógica de negocio)**
   - Módulo `src/domain` con structs: `Venta`, `Compra`, `Producto`, `Cliente`, `Gasto`, `Usuario`, `ConfiguracionNegocio`, `OperacionOutbox`.
   - Funciones de negocio: calcular total venta, calcular ganancia (venta - costo), actualizar stock, validar venta, gestionar gastos, calcular IPV.
   - Manejo de errores offline-first (no bloquear UI, usar cola).
   - Estimación: 3 días.
   - Responsable: Frank + William (QA).
   - Criterio: Unit tests para reglas de negocio (no repetición, stock negativo, cálculo IPV, etc.).

3. **Capa de persistencia (Migración)**
   - Refactorizar `src/db.rs` a módulos `src/persistencia` con interfaces clean.
   - Implementar `outbox` extendido: estados `pendiente` → `en_proceso` → `sincronizada` | `error`.
   - Idempotencia por UUID y payload hash.
   - Estimación: 3 días.
   - Responsable: Frank (Luis Miguel no disponible).
   - Criterio: Tests de idempotencia, atomicidad, persistencia tras reinicio.

4. **Módulo Dashboard con estadísticas y gráficos**
   - Pantalla Dashboard con: ventas del día/mes/año, compras, gastos, ganancia neta.
   - Gráficos de líneas (ventas vs compras), gráfico de barras (top productos), gráfico de pastel (categorías de gastos).
   - Estimación: 3 días.
   - Responsable: Alain (Frontend).
   - Criterio: Dashboard muestra datos reales de SQLite, gráficos interactivos, sin bloqueo en offline.

5. **Módulo de Ventas**
   - Pantalla de ventas: crear venta (seleccionar productos, cantidad, precio), listar ventas, ver detalle venta.
   - Cálculo automático de total, descuento opcional.
   - Integración con inventario (descuento de stock).
   - Estimación: 3 días.
   - Responsable: Alain (Frontend).
   - Criterio: CRUD completo, validación en tiempo real, stock actualizado, sin bloqueo en offline.

6. **Módulo de Compras**
   - Pantalla de compras: registrar compra (productos, cantidad, precio de costo), listar compras, ver detalle.
   - Cálculo de precio de venta sugerido (costo + margen configurable).
   - Actualización de inventario (incremento de stock).
   - Estimación: 3 días.
   - Responsable: Alain (Frontend).
   - Criterio: CRUD completo, cálculo de precio de venta, stock actualizado.

7. **Importación de Excel**
   - Importar ventas/compras desde archivos `.xlsx` o `.csv`.
   - Validación de formato, manejo de errores (mostrar filas con error).
   - Plantilla descargable para el usuario.
   - Estimación: 3 días.
   - Responsable: Frank (Backend) + Alain (Frontend).
   - Criterio: Importa ventas/compras correctamente, muestra errores de validación, funciona offline.

8. **Exportación de IPV (IVA)**
   - Generar reporte IPV mensual/anual en formato CSV o Excel.
   - Incluir: ventas gravadas, IVA cobrado, compras con IVA, IVA pagado, neto a pagar.
   - Estimación: 2 días.
   - Responsable: Frank (Backend).
   - Criterio: Exporta IPV correcto, funciona sin red, formato válido para Hacienda.

9. **Backups locales y en la nube**
   - Backup local: guardar copia de la BD SQLite en carpeta del usuario (con timestamp).
   - Backup en la nube: sincronizar backup a Google Drive/Dropbox (gratuito, API OAuth).
   - Restaurar desde backup local o nube.
   - Estimación: 4 días.
   - Responsable: Frank (Backend) + Roymar (DevOps).
   - Criterio: Backup local funciona, backup nube funciona (con credenciales), restauración correcta.

10. **Registro de Usuarios**
    - Pantalla de usuarios: crear/editar/eliminar usuarios, asignar roles (admin, vendedor, inventario).
    - Autenticación local (hash de contraseña, sin red).
    - Historial de operaciones por usuario.
    - Estimación: 2 días.
    - Responsable: Frank (Backend) + Alain (Frontend).
    - Criterio: CRUD completo, autenticación local, historial visible.

11. **Módulo de Gastos**
    - Pantalla de gastos: registrar gastos (transporte, salarios, alquiler, suministros, otros).
    - Categorías de gastos configurables.
    - Listado con filtros por fecha/categoría, total mensual.
    - Estimación: 2 días.
    - Responsable: Alain (Frontend).
    - Criterio: CRUD completo, categorización, totales calculados.

12. **Guía de Usuario**
    - Sección "Ayuda" con tutoriales paso a paso para cada módulo.
    - Tutoriales: cómo crear primera venta, cómo importar Excel, cómo hacer backup, etc.
    - Formato: texto + capturas de pantalla + videos cortos (opcional).
    - Estimación: 3 días.
    - Responsable: PM (Jose) + Alain.
    - Criterio: Guía completa para todos los módulos, accesible desde la app.

13. **Configuración (idioma, moneda, tema)**
    - Pantalla de configuración: cambiar idioma (español, inglés), moneda (USD, EUR, MXN, etc.), tasas de cambio entre monedas.
    - Tema de interfaz: claro, oscuro, basado en VS Code.
    - Estimación: 3 días.
    - Responsable: Alain (Frontend).
    - Criterio: Configuración persiste tras reinicio, cambio de tema en tiempo real, cambio de moneda actualiza precios.

14. **Configuración de Cuenta (datos para facturas/IPV)**
    - Pantalla para ingresar datos del negocio: nombre, dirección, teléfono, RUC/NIT, correo.
    - Estos datos se usan en facturas generadas y reportes IPV.
    - Estimación: 2 días.
    - Responsable: Alain (Frontend) + Frank (Backend).
    - Criterio: Datos persisten, se usan en facturas e IPV, validación de campos.

15. **Documentación técnica**
    - Actualizar `docs/arquitectura-documentacion.md` con nueva estructura `src/persistencia|domain|ui`.
    - Documentar esquema SQLite en `docs/` (diagrama ER).
    - Estimación: 1 día.
    - Responsable: PM (Jose).
    - Criterio: Documento actualizado y versionado.

---

## Fase 2: Pulido de módulos y testing exhaustivo (Sprint 2, 2 semanas)

**Objetivo:** Pulir cada módulo implementado en Fase 1 (dashboard, ventas, compras, gastos, usuarios, configuración), implementar pruebas contundentes en toda la app y mejorar la interfaz de usuario.

**Riesgos que se mitigan:** R9 (validación UI Windows), R4 (WebView), m4 (hardcodeados), m8 (modularización).

### Tareas:

1. **Pulido de Dashboard**
   - Mejorar gráficos: tooltips interactivos, filtros por fecha (hoy, semana, mes, año).
   - Añadir indicadores clave: ventas hoy, compras mes, gastos mes, margen ganancia.
   - Exportar reportes desde dashboard (CSV/PDF).
   - Estimación: 2 días.
   - Responsable: Alain (Frontend).
   - Criterio: Dashboard interactivo, filtros funcionales, exportación correcta.

2. **Pulido de Ventas**
   - Mejorar flujo de venta: búsqueda de productos, autocompletado, atajos de teclado.
   - Añadir descuentos por producto y global.
   - Historial de ventas con filtros avanzados (fecha, cliente, producto).
   - Estimación: 2 días.
   - Responsable: Alain (Frontend).
   - Criterio: UX mejorada, validación robusta, búsqueda rápida.

3. **Pulido de Compras**
   - Mejorar registro de compra: importación masiva, plantillas.
   - Cálculo de margen de ganancia visible en tiempo real.
   - Historial de compras con filtros.
   - Estimación: 2 días.
   - Responsable: Alain (Frontend).
   - Criterio: UX mejorada, cálculos correctos, importación robusta.

4. **Pulido de Gastos**
   - Añadir categorías predefinidas (transporte, salarios, alquiler, suministros, impuestos, otros).
   - Gráficos de gastos por categoría.
   - Presupuesto mensual con alertas al exceder.
   - Estimación: 2 días.
   - Responsable: Alain (Frontend).
   - Criterio: Categorización completa, gráficos, alertas de presupuesto.

5. **Pulido de Usuarios**
   - Mejorar autenticación: recordar usuario, cambiar contraseña.
   - Permisos por rol (admin, vendedor, inventario) aplicados en UI.
   - Log de actividad (quién hizo qué y cuándo).
   - Estimación: 2 días.
   - Responsable: Frank (Backend) + Alain (Frontend).
   - Criterio: Autenticación robusta, permisos funcionales, log completo.

6. **Pulido de Configuración**
   - Mejorar UI de configuración: secciones claras, validación en tiempo real.
   - Añadir exportar/importar configuración (backup de configuración).
   - Temas: previsualización antes de aplicar.
   - Estimación: 2 días.
   - Responsable: Alain (Frontend).
   - Criterio: UI clara, export/import funciona, previsualización de temas.

7. **Testing exhaustivo de la app**
   - Tests unitarios para TODOS los módulos (dashboard, ventas, compras, gastos, usuarios, config).
   - Tests de integración: flujo completo (crear venta → verificar stock → verificar outbox → verificar dashboard).
   - Tests de UI: cada pantalla responde correctamente, validaciones funcionan.
   - Tests offline: `unshare -rn cargo test --locked` para TODOS los tests.
   - Estimación: 4 días.
   - Responsable: William (QA) + Frank.
   - Criterio: Cobertura >80%, todos los tests verdes en CI, tests offline pasan.

8. **Mejora de interfaz general**
   - Consistencia visual: tipografía, colores, espaciados, iconos.
   - Responsividad: pantallas se adaptan a diferentes tamaños.
   - Accesibilidad: contraste, navegación por teclado, etiquetas ARIA.
   - Animaciones sutiles: transiciones entre pantallas, feedback visual.
   - Estimación: 3 días.
   - Responsable: Alain (Frontend).
   - Criterio: UI profesional, accesible, consistente en todas las pantallas.

9. **Validación Windows completa**
   - Testear TODA la app en Windows (WebView2): todas las pantallas, todas las funciones.
   - Corregir bugs específicos de Windows (rutas, fuentes, rendimiento).
   - Documentar requisitos de instalación en Windows.
   - Estimación: 3 días.
   - Responsable: Roymar (DevOps).
   - Criterio: App completa funciona en Windows, bugs corregidos, docs actualizados.

10. **Documentación de pulido**
    - Actualizar `docs/arquitectura-documentacion.md` con mejoras.
    - Crear `docs/testing-guide.md` con guía de testing.
    - Actualizar `docs/riesgos.md` con estado post-pulido.
    - Estimación: 1 día.
    - Responsable: PM (Jose).
    - Criterio: Documentación completa y sincronizada.

---

## Fase 3: Sincronización offline→online (Sprint 3, 2 semanas)

**Objetivo:** Implementar flujo completo de sincronización: ventas offline → servidor cuando hay red → conflictos resueltos → estado actualizado.

**Riesgos que se mitigan:** R4 (WebView), dependencia de red (mínima).

### Tareas:

1. **Motor de sync (backend simulado)**
   - Endpoint REST simulado (en Rust o Node.js) que reciba POST de ventas y responda `200 OK`.
   - Lógica en `src/persistencia` que lea `outbox_operaciones` con estado `pendiente` y envíe.
   - Manejo de respuestas: 200 → `sincronizada`, 4xx/5xx → `error` con retry.
   - Estimación: 3 días.
   - Responsable: Luis Miguel + Roymar.
   - Criterio: Test end-to-end: registrar venta offline → simular sync → verificar estado `sincronizada`.

2. **Resolución de conflictos**
   - Algoritmo simple: último-writer-wins con registro en BD.
   - Manejo de conflictos: si el usuario modificó venta offline y llega cambio del servidor, crear versión conflictiva con marca.
   - Estimación: 2 días.
   - Responsable: Luis Miguel.
   - Criterio: Tests de conflicto verifican comportamiento esperado.

3. **UI de sync**
   - Menú o botón "Sincronizar pendientes" en la app.
   - Muestra de cola outbox con estado (pendiente, en proceso, error).
   - Estimación: 2 días.
   - Responsable: Alain.
   - Criterio: Botón funcional, actualiza estado en tiempo real.

4. **Testing de red**
   - Tests con `unshare -rn` que simulan pérdida y recuperación de red.
   - Estimación: 1 día.
   - Responsable: William.
   - Criterio: Tests pasan en entorno sin red.

---

## Fase 4: Pulido y escalabilidad (Sprint 4, 3 semanas)

**Objetivo:** Modularización completa (m8), limpieza (m4), documentación final, y preparar para futuras funcionalidades (reportes, multi-usuario, plugins).

**Riesgos que se mitigan:** m4 (hardcodeados), m8 (modularización), R9 (Windows).

### Tareas:

1. **Modularización completa (m8)**
   - Separar `src/` en `ui`, `domain`, `persistencia`, `sync`, `reportes`.
   - Interfaces clean entre módulos (exponer solo lo necesario).
   - Estimación: 5 días.
   - Responsable: Frank + Luis Miguel + Roymar.
   - Criterio: Código organizado, fácil test y cambio.

2. **Limpieza de hardcodeados (m4)**
   - Revisar `src/` en busca de valores duros (URLs, credenciales, rutas).
   - Extraer a configuración (`src/configuracion` o `src/constantes`).
   - Estimación: 2 días.
   - Responsable: Frank + William.
   - Criterio: Ningún valor hardcodeado en código fuente.

3. **Documentación final**
   - Actualizar `docs/` con estructura modular.
   - Diagramas de arquitectura (offline-first, sync, componentes).
   - Guía de usuario para uso offline/online.
   - Estimación: 3 días.
   - Responsable: PM (Jose).
   - Criterio: Documento completo y coherente.

4. **Validación Windows final**
   - Test completo en entorno Windows (físico o VM).
   - Actualizar `Cargo.toml`, `src/main.rs` según hallazgos.
   - Estimación: 2 días.
   - Responsable: Roymar.
   - Criterio: UI Dioxus funciona en Windows sin errores.

5. **Preparación para futuro**
   - Dejar hooks para reportes (agregar campo `fecha` en transacciones, índice para consultas).
   - Documentar extensiones posibles (plugin sistema, multi-usuario).
   - Estimación: 1 día.
   - Responsable: PM (Jose).
   - Criterio: Documentado en `docs/`.

---

## Cronograma general

| Sprint | Duración | Objetivo principal | Riesgos mitigados | Tareas clave |
|--------|----------|-------------------|-------------------|--------------|
| **Sprint 1** | 2 semanas | Modelo de datos completo | m4, m8, R4 | Extender SQLite, modelo de dominio, persistencia |
| **Sprint 2** | 2 semanas | UI funcional con datos reales | R9, R4 | Pantallas, validación, UX offline, test UI |
| **Sprint 3** | 2 semanas | Sincronización offline→online | R4 | Motor sync, conflictos, UI sync |
| **Sprint 4** | 3 semanas | Modularización y pulido | m4, m8, R9 | Modularización, limpieza, documentación, Windows |

---

## Tareas de soporte (paralelo a sprints)

1. **Usernames GitHub (PM)**
   - Invitaciones a Alain, Luis Miguel, William.
   - Estimación: 1 día (gestión).
   - Responsable: PM (Jose).
   - Criterio: Usernames confirmados y con permisos `WRITER` en el proyecto.

2. **Documentación CAM (PM + equipo)**
   - Cada decisión, cambio o nuevo riesgo se registra con CAM en el mismo turno (regla ADR-008).
   - Estimación: 0.5 día/semana (inclusión en flujo de trabajo).
   - Responsable: PM (Jose).
   - Criterio: Documento `docs/historial-cambios.md` al día.

3. **Tests de calidad (QA)**
   - Mantener `cargo fmt/clippy/test --locked` verdes en cada PR.
   - Estimación: 0.5 día/PR.
   - Responsable: William (si username disponible) o Frank/Roymar.
   - Criterio: CI corriendo sin errores.

---

## Resumen ejecutivo para el PM

Este plan transforma la app "super cruda" actual en una **app de gestión de negocios funcional offline-first** en **9 semanas**. Cada fase entrega valor concreto:

1. **Sprint 1**: Datos robustos (SQLite extendido, outbox, modelo dominio).  
2. **Sprint 2**: UI usable (pantallas, validación, UX offline).  
3. **Sprint 3**: Conexión online (sync completo, conflictos).  
4. **Sprint 4**: Escalabilidad (modularización, limpieza, Windows).  

**Riesgos clave:** R4/R9 (validación Windows) se mitigan en Sprint 2/4. m4/m8 (técnicos) se abordan en Sprint 4.  
**Usernales:** Pueden bloquear avance de Alain/Luis Miguel/William; gestionar en paralelo.  
**Offline-first:** Se verifica en cada sprint con `unshare -rn cargo test --locked`.  
**Documentación:** Se mantiene al día con CAM-0020 a CAM-0030 (aprox) a lo largo del plan.  

---

**Estado de este documento:**  
- Creado por el agente Project Manager (PM) como plan de desarrollo guía.  
- Aceptado por el PM para orientar el desarrollo.  
- Puede ser actualizado con cada sprint planning o cambio de alcance.  

**Firmas:**  
- PM (Jose Roberto Rosell Cabrera): Aceptado — Fecha: 2026-12-29  
- Equipo: Pendiente de confirmar usernames y disponibilidad.  

**Referencias:**  
- `docs/decisiones.md`: ADR-001 a ADR-010  
- `docs/riesgos.md`: R1 a R9  
- `docs/equipo.md`: roles y responsabilidades  
- `docs/plan-de-proyecto.md`: visión, épicas, sprints, historias, estimaciones, dependencias y DoD  
- `docs/historial-cambios.md`: registro de cambios CAM-0001 a CAM-0019