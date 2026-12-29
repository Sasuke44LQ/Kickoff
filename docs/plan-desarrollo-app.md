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

## Fase 1: Fundamento de datos y modelo de negocio (Sprint 1, 2 semanas)

**Objetivo:** Definir e implementar el modelo de datos completo para gestión de negocios (ventas, inventario, clientes, usuarios, configuración) con validaciones, migraciones transaccionales y tests offline.

**Riesgos que se mitigan:** R4 (WebView), R9 (validación Windows), m4 (hardcodeados), m8 (modularización).

### Tareas:

1. **Extender modelo SQLite (H2)**
   - Añadir tablas `inventario` (productos + stock), `transacciones` (ventas + compras), `clientes` (ya existe), `usuarios` (para multi-usuario futuro), `configuracion_negocio`.
   - Migraciones transaccionales idempotentes (usar patrón `aplicar_migraciones` existente).
   - Validaciones CHECKs y FKs (precio ≥ 0, stock ≥ 0, FK cliente → transacción).
   - Estimación: 3 días.
   - Responsable: Frank (Backend) + Luis Miguel (si username disponible).
   - Criterio de aceptación: `cargo test --locked` verdes offline (unshare -rn).

2. **Modelo de dominio (Lógica de negocio)**
   - Módulo `src/domain` con structs: `Venta`, `Producto`, `Cliente`, `OperacionOutbox`.
   - Funciones de negocio: calcular total, actualizar stock, validar venta.
   - Manejo de errores offline-first (no bloquear UI, usar cola).
   - Estimación: 2 días.
   - Responsable: Frank + William (QA).
   - Criterio: Unit tests para reglas de negocio (no repetición, stock negativo, etc.).

3. **Capa de persistencia (Migración)**
   - Refactorizar `src/db.rs` a módulos `src/persistencia` con interfaces clean.
   - Implementar `outbox` extendido: estados `pendiente` → `en_proceso` → `sincronizada` | `error`.
   - Idempotencia por UUID y payload hash.
   - Estimación: 3 días.
   - Responsable: Luis Miguel (Sync) + Frank.
   - Criterio: Tests de idempotencia, atomicidad, persistencia tras reinicio.

4. **Documentación técnica**
   - Actualizar `docs/arquitectura-documentacion.md` con nueva estructura `src/persistencia|domain|ui`.
   - Documentar esquema SQLite en `docs/` (diagrama ER).
   - Estimación: 1 día.
   - Responsable: PM (Jose).
   - Criterio: Documento actualizado y versionado.

---

## Fase 2: UI/Dioxus funcional con datos reales (Sprint 2, 2 semanas)

**Objetivo:** Conectar el frontend Dioxus con los datos SQLite, implementando pantallas de negocio completo (ventas, inventario, clientes) con validación y UX offline-first.

**Riesgos que se mitigan:** R9 (validación UI Windows), R4 (WebView).

### Tareas:

1. **Pantallas de negocio**
   - `Ventas`: Registro venta (cliente, productos, total, fecha), listado ventas, detalle venta.
   - `Inventario`: Gestión productos (añadir/editar), listado con stock, alertas de stock bajo.
   - `Clientes`: CRUD completo, historial ventas por cliente.
   - `Dashboard`: Resumen ventas totales, top productos, alertas stock bajo.
   - Estimación: 5 días.
   - Responsable: Alain (Frontend/Dioxus).
   - Criterio: UI navegable con datos reales de SQLite, sin bloqueo en offline.

2. **Validación y UX offline**
   - Validación en tiempo real de campos (precio, stock, cliente requerido).
   - Estados de sincronización visibles (icono cola, mensaje "Sincronizando...", "Error de red").
   - Manejo de errores de negocio (stock insuficiente, cliente no encontrado).
   - Estimación: 2 días.
   - Responsable: Alain + William.
   - Criterio: UI no bloquea al usuario en offline, muestra feedback claro.

3. **Tests de UI**
   - Tests unitarios para componentes Dioxus (si se puede con `dioxus 0.7.10`).
   - Test de flujo offline: registrar venta → verificar SQLite → simular sync.
   - Estimación: 2 días.
   - Responsable: William (QA).
   - Criterio: Tests corren con `cargo test --locked` (sin red).

4. **Validación Windows**
   - Testear UI en entorno Windows (WebView2) o documentar en `riesgos.md`.
   - Actualizar `Cargo.toml` features según hallazgos.
   - Estimación: 2 días (si hay entorno Windows).
   - Responsable: Roymar (DevOps).
   - Criterio: UI arranca y funciona en Windows o riesgo documentado.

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