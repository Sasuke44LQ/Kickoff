# Plan Consolidado: Kickoff — App de Gestión de Negocios Offline-First

**Fecha:** 2026-12-30  
**Responsable:** PM (Jose Roberto Rosell Cabrera)  
**Estado:** Aceptado — Fase 1 en progreso  

---

## Resumen Ejecutivo

Este plan consolida todas las funcionalidades solicitadas por el PM para transformar la app "super cruda" actual en una **aplicación completa de gestión de negocios offline-first**. La Fase 1 construye TODOS los módulos básicos; las Fases 2-4 pulen, prueban y sincronizan.

**Stack:** Rust 2024, Dioxus 0.7.10 (desktop/WebView), SQLite local, cola outbox, CI GitHub Actions.

**Principios:**
- Offline-first: Todo funciona sin red (ADR-003).
- Documentación sincronizada: Cada cambio registra CAM (ADR-008).
- Equipo de 6 personas (ADR-007): Jose (PM/PO+SM), Frank (Backend), Alain (Frontend), William (QA), Roymar (DevOps), Luis Miguel (apoyo, no disponible).

---

## Fase 1: Fundamento completo de la app (Sprint 1, 3 semanas)

**Objetivo:** Construir TODOS los módulos básicos con interfaz funcional, datos reales en SQLite, importación/exportación, backups y configuración.

**Alcance:**
1. Dashboard con estadísticas y gráficos
2. Módulo de ventas
3. Módulo de compras (precio costo + precio venta)
4. Importación de ventas/compras desde Excel
5. Exportación de IPV (IVA)
6. Backups locales y en la nube (gratuito)
7. Registro de usuarios
8. Gastos del negocio (transporte, salarios, etc.)
9. Guía de usuario con tutoriales
10. Configuración (idioma, moneda, tasas de cambio, tema claro/oscuro/VS Code)
11. Configuración de cuenta (datos para facturas/IPV)

### Tareas y Responsables:

| # | Tarea | Responsable | Est. | Prioridad |
|---|-------|-------------|------|-----------|
| 1 | Extender modelo SQLite (tablas completas) | Frank (Backend) | 3 días | P0 |
| 2 | Modelo de dominio (structs + reglas) | Frank + William | 3 días | P0 |
| 3 | Capa de persistencia (refactorizar db.rs) | Frank | 3 días | P0 |
| 4 | Dashboard con estadísticas y gráficos | Alain (Frontend) | 3 días | P1 |
| 5 | Módulo de ventas | Alain | 3 días | P1 |
| 6 | Módulo de compras | Alain | 3 días | P1 |
| 7 | Importación de Excel | Frank + Alain | 3 días | P1 |
| 8 | Exportación de IPV | Frank | 2 días | P1 |
| 9 | Backups locales y nube | Frank + Roymar | 4 días | P1 |
| 10 | Registro de usuarios | Frank + Alain | 2 días | P1 |
| 11 | Módulo de gastos | Alain | 2 días | P1 |
| 12 | Guía de usuario | PM + Alain | 3 días | P2 |
| 13 | Configuración (idioma/moneda/tema) | Alain | 3 días | P1 |
| 14 | Configuración de cuenta (facturas/IPV) | Alain + Frank | 2 días | P1 |
| 15 | Documentación técnica | PM | 1 día | P1 |

**Total estimado:** 28 días-hombre (3 semanas con 2-3 personas paralelas)

**Dependencias críticas:**
- Tareas 1-3 son base para todas las demás (Backend primero).
- Tareas 4-14 dependen de 1-3 (Frontend después).
- Tarea 15 (docs) puede ir en paralelo.

**Criterios de aceptación globales:**
- [ ] `cargo test --locked` verdes offline (`unshare -rn`)
- [ ] `cargo fmt --check` y `cargo clippy -- -D warnings` sin errores
- [ ] UI navegable con datos reales de SQLite
- [ ] Importación Excel funciona (ventas/compras)
- [ ] Exportación IPV correcta
- [ ] Backup local y nube funcionan
- [ ] Configuración persiste tras reinicio
- [ ] Documentación sincronizada (CAM registrado)

---

## Fase 2: Pulido de módulos y testing exhaustivo (Sprint 2, 2 semanas)

**Objetivo:** Pulir cada módulo, implementar pruebas contundentes, mejorar interfaz.

**Tareas principales:**
1. Pulido Dashboard (gráficos interactivos, filtros, exportación)
2. Pulido Ventas (búsqueda, autocompletado, descuentos)
3. Pulido Compras (importación masiva, margen ganancia)
4. Pulido Gastos (categorías predefinidas, presupuesto)
5. Pulido Usuarios (autenticación robusta, permisos, log)
6. Pulido Configuración (previsualización temas, export/import config)
7. Testing exhaustivo (unit + integración + UI + offline)
8. Mejora interfaz (consistencia, responsividad, accesibilidad)
9. Validación Windows completa
10. Documentación de pulido

**Total estimado:** 24 días-hombre (2 semanas)

---

## Fase 3: Sincronización offline→online (Sprint 3, 2 semanas)

**Objetivo:** Implementar sync completo: ventas offline → servidor → conflictos → estado actualizado.

**Tareas principales:**
1. Motor de sync (backend simulado)
2. Resolución de conflictos (último-writer-wins)
3. UI de sync (botón "Sincronizar", cola visible)
4. Testing de red (unshare -rn)

**Total estimado:** 8 días-hombre (2 semanas)

---

## Fase 4: Modularización y pulido final (Sprint 4, 3 semanas)

**Objetivo:** Modularización completa, limpieza, documentación final, preparación futuro.

**Tareas principales:**
1. Modularización completa (m8)
2. Limpieza de hardcodeados (m4)
3. Documentación final
4. Validación Windows final
5. Preparación para futuro (reportes, multi-usuario, plugins)

**Total estimado:** 13 días-hombre (3 semanas)

---

## Cronograma General

| Sprint | Duración | Objetivo | Responsables clave |
|--------|----------|----------|-------------------|
| **Sprint 1** | 3 semanas | Fundamento completo (15 tareas) | Frank (Backend), Alain (Frontend), PM (docs) |
| **Sprint 2** | 2 semanas | Pulido + testing exhaustivo | Alain (UI), William (QA), Frank (tests) |
| **Sprint 3** | 2 semanas | Sincronización offline→online | Frank + Roymar (sync), Alain (UI) |
| **Sprint 4** | 3 semanas | Modularización + pulido final | Frank + Roymar (modular), PM (docs) |

**Total estimado:** 10 semanas (73 días-hombre)

---

## Riesgos y Mitigación

| Riesgo | Impacto | Mitigación |
|--------|---------|------------|
| R4 (WebView) | Medio | Validado en Linux; Windows en Sprint 2/4 |
| R9 (Windows) | Medio | Validación completa en Sprint 2/4 |
| m4 (hardcodeados) | Medio | Limpieza en Sprint 4 |
| m8 (modularización) | Medio | Refactorizar db.rs en Sprint 1, modular completo en Sprint 4 |
| William (QA) no acepta invitación | Bajo | Frank puede asumir tests; William opcional |
| Luis Miguel no disponible | Bajo | Frank asume todas las tareas backend |

---

## Definition of Done (DoD)

Cada tarea/issue se considera completada cuando:
- [ ] Código implementado y funcionando
- [ ] Tests unitarios verdes (`cargo test --locked`)
- [ ] Tests offline verdes (`unshare -rn cargo test --locked`)
- [ ] `cargo fmt --check` sin errores
- [ ] `cargo clippy --all-targets --locked -- -D warnings` sin errores
- [ ] `cargo build --locked` compila sin errores
- [ ] PR mergeada en `main` con 1 aprobación
- [ ] Documentación actualizada si aplica
- [ ] CAM registrado en `docs/historial-cambios.md`
- [ ] Issue cerrada con referencia a PR

---

## Próximos Pasos Inmediatos (Sprint 1)

1. **Frank:** Empezar tarea 1 (extender modelo SQLite) + tarea 2 (modelo dominio)
2. **Alain:** Esperar a Frank para tareas 4-14 (Frontend), puede preparar wireframes
3. **PM:** Actualizar documentación (tarea 15), crear issues detalladas si es necesario
4. **Roymar:** Preparar entorno para backups nube (tarea 9)

**Nota:** William aún no ha aceptado invitación de GitHub; Frank puede asumir QA inicial.

---

**Referencias:**
- `docs/plan-desarrollo-app.md`: Plan detallado con tareas específicas
- `docs/decisiones.md`: ADR-001 a ADR-010
- `docs/riesgos.md`: R1 a R9
- `docs/equipo.md`: Roles y responsabilidades
- `docs/historial-cambios.md`: Registro CAM-0001 a CAM-0020
