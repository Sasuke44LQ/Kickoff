# Arquitectura de la documentación del proyecto

- **Fecha:** 2026-12-21
- **Responsable:** agente `project-manager` (dueño único de la documentación)
- **Decisión:** [ADR-008](decisiones.md#adr-008--arquitectura-de-la-documentación-y-plantilla-de-cambios)

## Modelo: docs-as-code

La documentación vive en el repositorio como **Markdown plano**, se versiona con Git y se revisa con PRs. No depende de un servicio externo ni de un generador: se puede leer y editar **sin conectividad**. Si más adelante se quiere un generador de sitio estático, se decidirá con un ADR nuevo.

## Principios

1. **Fuente única de verdad:** cada dato tiene un solo dueño; los demás documentos enlazan, no copian.
2. **Sincronía en el mismo turno:** toda decisión, cambio de alcance, riesgo nuevo o cierre de sprint se refleja en el documento correspondiente de inmediato.
3. **Trazabilidad:** cada decisión tiene un ADR; cada cambio tiene un ID `CAM-0001…` en `historial-cambios.md`; cada PR enlaza una issue.
4. **Sin duplicados:** antes de escribir, se lee lo existente; si hay duplicación o contradicción, se corrige y se dice explícitamente.
5. **Offline-first documental:** archivos de texto plano, rutas relativas, sin recursos remotos necesarios para leerlos.
6. **No inventar:** lo que falta se marca *Pendiente de confirmar* y se pregunta al PM.
7. **Convenciones:** español, fechas ISO `YYYY-MM-DD`, nombres de archivo en kebab-case.

## Estructura de `docs/`

```text
docs/
├── arquitectura-documentacion.md   # este documento: estructura, convenciones y flujo
├── plan-de-proyecto.md             # visión, épicas, sprints, historias, estimaciones y DoD
├── equipo.md                       # nombres, usernames, capacidades, disponibilidad y RACI
├── decisiones.md                   # ADRs: contexto, decisión, consecuencias, fecha y estado
├── riesgos.md                      # riesgo, impacto, mitigación, responsable y estado
├── reunion-inicial.md              # guion y acta del kickoff
├── historial-cambios.md            # registro de cambios con IDs CAM-0001…
├── cambios/                        # registros de cambio redactados desde la plantilla
├── flujo-seguimiento.md            # estados y trazabilidad del tablero
├── plan-desarrollo-app.md          # plan de desarrollo completo con fases y tareas
├── diagrama-er-sqlite.md           # diagrama entidad-relación de la base de datos
├── actas/                          # (previsto) YYYY-MM-DD-<planning|daily|review|retro>.md
└── plantillas/
    ├── plantilla-cambio.md         # obligatoria para cambios bajo control de versiones
    └── plantilla-pr.md             # (previsto) checklist de PR con pruebas offline
```

## Estructura de `src/` (código fuente)

```text
src/
├── main.rs                         # punto de entrada Dioxus (UI)
├── lib.rs                          # librería Rust (exponer módulos)
├── ui/                             # componentes Dioxus (Phase 2)
│   ├── mod.rs
│   ├── ventas.rs                   # pantallas de ventas
│   ├── inventario.rs               # pantallas de inventario
│   ├── clientes.rs                 # pantallas de clientes
│   └── dashboard.rs                # dashboard de resumen
├── domain/                         # lógica de negocio (Phase 1)
│   ├── mod.rs
│   ├── venta.rs                    # struct Venta y reglas
│   ├── producto.rs                 # struct Producto y reglas
│   ├── cliente.rs                  # struct Cliente y reglas
│   └── operacion_outbox.rs         # struct OperacionOutbox y reglas
├── persistencia/                   # capa de acceso a datos (Phase 1)
│   ├── mod.rs
│   ├── db.rs                       # conexiones y migraciones
│   ├── inventario.rs               # CRUD inventario
│   ├── transacciones.rs            # CRUD transacciones
│   ├── usuarios.rs                 # CRUD usuarios
│   ├── configuracion.rs            # CRUD configuración
│   └── outbox.rs                   # cola outbox
└── sync/                           # sincronización offline→online (Phase 3)
    ├── mod.rs
    └── motor.rs                    # motor de sync
```

## Mapa de documentos

| Documento | Contiene | Se actualiza cuando | Responsable |
|---|---|---|---|
| `arquitectura-documentacion.md` | Estructura, convenciones, flujo de cambio y DoD documental | Cambia el proceso documental | Agente PM |
| `plan-de-proyecto.md` | Visión, épicas, historias, sprints, estimaciones, dependencias y DoD | Sprint planning, cambio de alcance o cierre de sprint | Agente PM |
| `plan-desarrollo-app.md` | Plan de desarrollo completo con fases, tareas, estimaciones y criterios de aceptación | Cambio de alcance, nueva fase o sprint planning | Agente PM |
| `equipo.md` | Nombres, usernames, capacidades, disponibilidad y RACI | Cambia el equipo o la disponibilidad | Agente PM |
| `decisiones.md` | ADRs con estado | Se toma, revierte o reemplaza una decisión | Agente PM |
| `riesgos.md` | Impacto, mitigación, responsable y estado | Aparece o se cierra un riesgo | Agente PM |
| `reunion-inicial.md` | Guion y acta del kickoff | Se celebra o se cierra la reunión | Agente PM |
| `historial-cambios.md` | ID, fecha, tipo, resumen, ADR, archivos, commit/PR | Se completa un cambio | Agente PM |
| `flujo-seguimiento.md` | Estados operativos `Todo → En progreso → En revisión → Done`, responsables y gates | Cambia el flujo del tablero o la DoD | Agente PM |
| `cambios/` | Registros detallados de cambios preparados con la plantilla | Se documenta un cambio | Agente PM |
| `plantillas/` | Plantillas reutilizables | Cambia el formato de cambio o PR | Agente PM |

## Flujo de cambio

1. El cambio nace de una decisión, una reunión, un hallazgo de PR o el cierre de un sprint.
2. Se redacta con `plantillas/plantilla-cambio.md` y recibe un ID correlativo `CAM-0001…`.
3. Si el cambio es una decisión, se abre/actualiza un ADR en `decisiones.md`. Si revierte otra, se crea un ADR **nuevo** que la reemplaza; nunca se borra el anterior.
4. Se actualizan **en el mismo turno** todos los documentos afectados.
5. Se añade la entrada al `historial-cambios.md` con el commit o PR correspondiente.
6. El PM aprueba y el agente verifica la DoD documental antes de dar el cambio por cerrado.

## Control de versiones

- El repositorio local está inicializado: rama `main` y commit inicial `5099f6a`. El remoto está pendiente de crear; `gh` ya está autenticado en github.com.
- Convención de ramas: `main` + una rama por cambio (`cambio/CAM-0001-<tema>`) o por issue.
- Un cambio = un commit lógico o una PR. Mensaje sugerido: `docs(CAM-0001): <resumen>`.
- Toda PR lleva checklist: documentos afectados marcados, sin contradicciones, enlaces relativos válidos y ADR si aplica.
- La revisión de código se delega en el subagente `revisor-pr` y su informe se pega con `gh pr comment`.
- No se hace push ni merge sin confirmación explícita del PM.

## DoD documental

Un cambio documental solo se cierra si:

- [ ] Se leyeron primero los documentos existentes.
- [ ] Se actualizaron todos los afectados en el mismo turno.
- [ ] No hay duplicados ni contradicciones (y, si los había, se corrigieron y se dijo).
- [ ] Hay ADR si es una decisión, e ID `CAM-0001…` en `historial-cambios.md`.
- [ ] Los datos sin confirmar están marcados como *Pendiente de confirmar*.
- [ ] Los enlaces relativos funcionan.
- [ ] El PM fue informado o aprobó el cambio.
