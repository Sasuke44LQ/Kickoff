# Decisiones del proyecto (ADR simple)

Formato: **contexto → decisión → consecuencias**. Una decisión solo se marca *Aceptada* cuando el PM la confirma.

---

## ADR-001 — Problema de la comunidad: ventas e inventario offline

- **Fecha:** 2026-12-20
- **Estado:** Aceptada por el PM

### Contexto
El proyecto es colaborativo y debe resolver un problema real de la comunidad con requisito de funcionamiento **offline**. El PM ya trabajó antes en un sistema de gestión de negocios. Se evaluaron tres opciones con criterios de valor para la comunidad, simplicidad, coste, tiempo, robustez offline y reversibilidad:

- **A.** Registro de ventas e inventario para pequeños comercios con internet intermitente.
- **B.** Pedidos y stock compartidos entre puestos de un mercado/cooperativa.
- **C.** Gestión de cobros y microcréditos comunitarios.

### Decisión
Adoptar la **opción A**: una aplicación para que pequeños comercios de la comunidad registren ventas e inventario aunque no tengan conectividad, sincronizando después.

### Consecuencias
- **Positivas:** valor inmediato y verificable; el modo offline es una necesidad real, no un añadido; aprovecha la experiencia previa del PM; alta reversibilidad (el alcance puede ampliarse a B en el futuro).
- **Negativas:** la sincronización introduce complejidad (cola, conflictos, idempotencia).
- **Riesgos:** pérdida de ventas si la cola no se sincroniza o no se respalda; se gestiona con la cola/outbox y una política de respaldo por decidir.
- **Descartadas:** B (conflictos de stock entre dispositivos, mayor complejidad) y C (datos sensibles, implicaciones legales).

---

## ADR-002 — Stack principal: Rust

- **Fecha:** 2026-12-20
- **Estado:** Aceptada por el PM

### Contexto
El PM tiene experiencia previa con Rust. El equipo se forma con 5 personas y aún no tiene nombres asignados. El requisito offline obliga a persistencia local y sincronización fiable.

### Decisión
Usar **Rust** como stack principal del proyecto.

### Consecuencias
- Aprovecha conocimiento existente y reduce la curva del PM.
- La capa de datos local se propone con SQLite (`rusqlite`) y una tabla *outbox* para la cola de operaciones; queda sujeta a validación en el Sprint 0.
- La elección del framework de UI en Rust quedó **pendiente** en su momento (ver ADR-004); hoy está resuelta en **ADR-010 (Dioxus)**.

---

## ADR-003 — Definition of Done offline-first

- **Fecha:** 2026-12-20
- **Estado:** Aceptada por el PM

### Contexto
En un proyecto offline-first, "compila" no equivale a "terminado". Sin una DoD explícita, se pueden cerrar historias que fallan justo cuando no hay red.

### Decisión
Toda historia debe cumplir, antes de cerrarse: criterios de aceptación verificados; revisión de PR; `cargo fmt`, `cargo clippy` y `cargo test` en verde; arranque y funcionamiento **sin red**; persistencia en SQLite local; escrituras en cola *outbox* con UUID estable e idempotencia; reanudación de la sincronización; regla de conflictos documentada y probada; prueba con red cortada **y tras reiniciar**; ninguna pantalla crítica dependiente de un servicio remoto.

### Consecuencias
- Las pruebas sin conectividad dejan de ser opcionales y pasan a ser parte del checklist de PR.
- El coste por historia es mayor, pero evita regresiones caras en el requisito central del proyecto.
- QA actúa como guardián de la DoD; el PM (PO) aprueba el incremento.

---

## ADR-004 — Framework de UI en Rust: Slint

- **Fecha:** 2026-12-20
- **Estado:** Reemplazada por ADR-010 (2026-12-23). Se conserva para no borrar el historial.

### Contexto
Rust permite varias aproximaciones de interfaz; la decisión afecta a la portabilidad, a las pruebas offline y a la curva de aprendizaje del equipo. El PM pidió cerrar esta decisión en este turno.

### Opciones evaluadas
- **Slint / iced (nativo):** binario único, sin dependencias externas en tiempo de ejecución y comportamiento offline determinista; a cambio de un ecosistema de UI más pequeño y mayor tiempo de maquetación.
- **Tauri + frontend web:** interfaz más flexible y aprovecha habilidades web; añade dependencia de WebView del sistema (en Linux, WebKitGTK) y aumenta el tamaño del paquete — riesgo de despliegue en equipos sin esa librería.
- **CLI primero:** más simple y rápido de implementar; poco valor para un comercio que necesita registrar ventas con una interfaz usable.

### Decisión
Adoptar **Slint** como framework de UI. La opción iced queda como respaldo si la validación del Sprint 0 falla. Cualquier cambio de framework requiere un ADR nuevo.

### Consecuencias
- La historia H4 (pantalla de registro de venta) queda desbloqueada y conserva su estimación de 5 puntos.
- El equipo valida en el Sprint 0 que Slint compila y arranca en el entorno objetivo sin red.
- Se mantiene la separación dominio / persistencia / UI: la lógica de ventas no depende del framework.

---

## ADR-005 — Organización Scrum del equipo

- **Fecha:** 2026-12-20
- **Estado:** Reemplazada por ADR-007 (2026-12-20). Se conserva para no borrar el historial.

### Contexto
El equipo será de 5 personas y el usuario asume el rol de Project Manager. En Scrum, concentrar Product Owner y Scrum Master en la misma persona debilita la separación de responsabilidades.

### Decisión
El PM actúa como **Product Owner**; el puesto de **DevOps/GitHub** actúa como **Scrum Master** (rotatable). Los cinco puestos son: PM/PO, Backend/Sincronización, Frontend/UI, QA/Pruebas y DevOps/GitHub.

### Consecuencias
- No se inventan nombres: los responsables reales se asignarán cuando el PM los confirme.
- QA guarda la DoD; DevOps facilita el ritmo y mantiene el tablero y las PRs.
- Si la disponibilidad real cambia, se rebalancea la matriz RACI en `equipo.md`.

---

## ADR-006 — Skills de apoyo del agente PM

- **Fecha:** 2026-12-20
- **Estado:** Aceptada por el PM

### Contexto
El agente `project-manager` debe apoyar tanto la gestión ágil como el código Rust del proyecto offline-first. Incluir todas esas guías en el prompt del agente sería redundante y difícil de mantener.

### Decisión
Crear dos skills en `.opencode/skills/`: `gestion-proyectos` (Scrum, ADRs, documentación, riesgos y `gh`) y `rust-desarrollo` (cargo, errores, SQLite local, cola outbox y pruebas sin red). El agente las carga con la herramienta `skill` cuando la tarea lo requiere.

### Consecuencias
- El prompt del agente queda más corto y las guías se actualizan en un solo lugar.
- Las skills no imponen decisiones técnicas nuevas: ADR-004 (UI en Rust) quedó pendiente del Sprint 0; hoy la UI se rige por **ADR-010 (Dioxus)**.
- Cualquier cambio de fondo en las skills debe reflejarse en `docs/plan-de-proyecto.md` si afecta a la forma de trabajar del equipo.

---

## ADR-007 — Equipo de 6 personas y PM como PO y SM

- **Fecha:** 2026-12-20
- **Estado:** Aceptada por el PM. **Reemplaza a ADR-005.**

### Contexto
El PM aportó los nombres del equipo: Jose Roberto Rosell Cabrera (`@Sasuke44lq`, PM), Frank Alejandro Torres Perez (Backend), Alain Daniel Beltran Sanchez (Frontend), William Rafael Melian Quintana (QA), Roymar Ramondys Silvera (DevOps) y Luis Miguel Herrera Pena (sin puesto asignado en ese momento; ver consecuencias). El acuerdo inicial era de 5 personas y ADR-005 separaba los roles de PO y SM. El PM decidió ampliar el equipo a 6 y asumir ambos roles. Los usernames y la disponibilidad, salvo los del PM, están pendientes.

### Decisión
Ampliar el equipo a **6 personas** y que el PM actúe simultáneamente como **Product Owner y Scrum Master**. ADR-005 queda reemplazado, pero se conserva para no borrar el historial. William (QA) es guardián de la DoD y Roymar (DevOps) guardián del flujo.

### Consecuencias
- `docs/equipo.md` y su matriz RACI se rehacen con los nombres reales; Luis Miguel fue asignado a Backend/Sincronización (apoyo) el 2026-12-20 para reforzar H3 y los riesgos R2/R3.
- La capacidad teórica sube a ~30 puntos, pero sin disponibilidad confirmada el Sprint 1 se compromete a 26 puntos.
- Riesgo R8 (concentración de PO y SM): mitigado con impedimentos visibles, guardianes de la DoD y del flujo, y facilitación rotada de la retrospectiva.
- No se añaden `--assignee` hasta tener los usernames; el único confirmado es `@Sasuke44lq`.

---

## ADR-008 — Arquitectura de la documentación y plantilla de cambios

- **Fecha:** 2026-12-21
- **Estado:** Aceptada por el PM

### Contexto
El proyecto tiene documentos canónicos en `docs/` y el agente `project-manager` es su dueño único. Sin una estructura acordada, convenciones y un registro de cambios, la documentación puede duplicarse, contradecirse o perder trazabilidad al versionarse con Git.

### Decisión
Adoptar **docs-as-code**: Markdown plano dentro de `docs/`, versionado con Git y revisado por PR, legible sin red. Definir `arquitectura-documentacion.md` como norma (principios, estructura, mapa de documentos, flujo de cambio y DoD documental), `plantillas/plantilla-cambio.md` como plantilla obligatoria con IDs `CAM-0001…`, e `historial-cambios.md` como registro de todos los cambios. Todo cambio documental actualiza los archivos afectados en el mismo turno y se vincula a un commit o PR cuando exista.

### Consecuencias
- La documentación no depende de servicios externos y puede trabajarse offline.
- Cada cambio queda trazable (ID, fecha, tipo, ADR, archivos y commit/PR).
- El repositorio local ya existe (commit inicial `5099f6a`, rama `main`), pero no tiene remoto: las referencias de PR siguen como *Pendiente*.
- Si se decide usar un generador de sitio estático, hará falta un ADR nuevo que reemplace esta decisión.
- *(Corrección 2026-12-21: la frase original decía que el repositorio no tenía remoto. Ya lo tiene — `github.com/Sasuke44LQ/Kickoff` — y `main` está protegida según ADR-009; las referencias de PR pendientes de este ADR quedan resueltas.)*

---

## ADR-009 — Cambios en `main` solo vía PR aprobados por el PM

- **Fecha:** 2026-12-21
- **Estado:** Aceptada por el PM

### Contexto
El equipo trabajará sobre `main` con la convención "una rama por issue", pero hasta ahora no había ninguna restricción técnica: cualquiera con acceso podría pushear directamente. La protección de ramas de GitHub **no está disponible en repos privados con plan Free** (HTTP 403: *"Upgrade to GitHub Pro or make this repository public"*). El PM eligió hacer el repositorio **público** para habilitarla sin coste, y prefirió que la regla no se aplique a él: como GitHub prohíbe auto-aprobarse un PR, aplicarla también al PM le dejaría bloqueado en sus propios cambios.

### Decisión
- Repositorio **público** y `main` **protegida** mediante branch protection:
  - Merge solo vía pull request con **1 aprobación mínima**.
  - `require_code_owner_reviews` activado con `.github/CODEOWNERS` (`* @Sasuke44LQ`): **solo el PM cuenta como aprobador**.
  - `dismiss_stale_reviews`: una aprobación caduca si el autor añade commits nuevos.
  - `enforce_admins` desactivado: el PM conserva bypass para sus propios PRs.
  - Sin force push ni borrado de `main`.
  - `required_status_checks` vacío hasta que H1 (issue #3) cree el CI; se añadirá después.

### Consecuencias
- Nadie puede cambiar `main` sin la aprobación del PM; el PM integra según su criterio.
- El código del proyecto queda visible públicamente. Si se vuelve a poner privado, la protección se desactiva (habría que pagar GitHub Pro para conservarla).
- El flujo del equipo es ahora: rama por issue → PR → revisión `revisor-pr` → aprobación del PM → merge.
- Pendiente: añadir los status checks de CI a la protección cuando exista (H1).

---

## ADR-010 — Framework de UI: Slint → Dioxus

- **Fecha:** 2026-12-23
- **Estado:** Aceptada por el PM
- **Reemplaza:** ADR-004

### Contexto
ADR-004 eligió Slint y el prototipo del Sprint 0 lo validó (compila, abre ventana y funciona sin red con `unshare -n`). El PM pidió conocer cómo trabaja Slint y expresó preferencia por **Dioxus**. Con datos verificados en crates.io (2026-12-23): Dioxus **0.7.10** estable, renderer de escritorio basado en **WebView** (WRY); el renderer nativo (Blitz) sigue en 0.8-alpha. El PM decidió **cambiar ya** (el cambio más barato es antes de H4) y confirmó que la app debe correr en **Windows y Linux**.

### Opciones evaluadas
- **Mantener Slint (ADR-004):** binario autocontenido sin dependencias de sistema, ya validado; lenguaje propio (.slint) que todo el equipo tendría que aprender.
- **Cambiar a Dioxus:** modelo `rsx!` estilo React, familiar si hay experiencia web; CSS para estilos; ecosistema mayor y comunidad más grande. Contras: dependencia de WebView del sistema (WebView2 en Windows — integrado en Win10/11; WebKitGTK en Linux — requiere instalación) y renderer nativo aún inestable (0.8-alpha).
- **Respaldo:** Slint/iced (los dos sin dependencias de sistema) si la validación de Dioxus falla.

### Decisión
Adoptar **Dioxus 0.7.10** (`dioxus-desktop` + WRY) como framework de UI. Requisitos de despliegue: **Windows** → WebView2 (preinstalado en Win10/11); **Linux** → WebKitGTK (instalar en cada equipo). Cualquier cambio posterior de framework requiere un ADR nuevo. Slint/iced quedan como respaldo documentado si la validación de Dioxus falla.

### Consecuencias
- Se rehace el prototipo de validación del Sprint 0 en Dioxus con la misma prueba offline (`unshare -n`).
- H4 se estimó en 5 puntos con Slint: revisar la estimación si la curva de `rsx!` la alarga.
- Nuevos requisitos de despliegue documentados en `plan-de-proyecto.md` (sección Despliegue): Linux → WebKitGTK (runtime) y `libxdo` (build); Windows → WebView2.
- Se actualizan plan-de-proyecto (E5, H4, Sprint 0), riesgos (R4 renovado, R9 nuevo) y equipo.
