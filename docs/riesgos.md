# Riesgos del proyecto

| ID | Riesgo | Impacto | Mitigación | Responsable sugerido | Estado |
|---|---|---|---|---|---|
| R1 | Elegir un problema que no resuelva una necesidad real de la comunidad | Alto | Validar el problema con al menos un comercio antes de implementar (ADR-001) | Jose (PM/PO) | Mitigado — decisión tomada |
| R2 | Pérdida de ventas por no sincronizar la cola | Alto | Cola outbox persistente, indicador visible en UI y política de respaldo por decidir | Frank + Luis Miguel (Backend) y Alain (Frontend) | Abierto |
| R3 | Conflictos de stock entre dispositivos | Medio | Regla de resolución documentada y probada antes de habilitar multidispositivo | Frank + Luis Miguel (Backend) | Abierto |
| R4 | Dioxus no cubre las necesidades de UI del comercio | Medio | ADR-010 decide Dioxus; validar build y arranque sin red en el Sprint 0 (prototipo); Slint/iced como respaldo | Alain (Frontend) + Frank | Mitigado — validado en Linux sin red (issue #2); usabilidad pendiente con Alain; Windows vía R9. **Phase 1:** Documentación actualizada con estructura nueva; validación UI en Phase 2. |
| R5 | Capacidad real inferior a 26 puntos (6 personas, disponibilidad pendiente) | Medio | Confirmar disponibilidad antes del primer sprint; reducir H4 a MVP si hace falta | Jose (PM) | Abierto |
| R6 | Usernames de GitHub y disponibilidad pendientes | Medio | Completar `docs/equipo.md` antes de crear issues con `--assignee` | Jose (PM/PO) | Abierto |
| R7 | La sincronización depende de red (riesgo inherente) | Alto | La app debe ser totalmente usable sin red; la red solo se usa para sincronizar | Frank + Luis Miguel (Backend) y William (QA) | Aceptado y mitigado por diseño |
| R8 | PM acumula Product Owner y Scrum Master | Medio | Impedimentos en el tablero; William guardián de la DoD; Roymar guardián del flujo; facilitación de retrospectiva rotada | Jose (PM) | Aceptado con mitigación (ADR-007) |
| R9 | Dependencia de WebView del sistema (WebKitGTK en Linux, WebView2 en Windows) para Dioxus | Medio | Documentar requisitos de instalación por SO; verificar arranque en ambos en Sprint 0; Slint/iced como respaldo sin dependencias de sistema (ADR-010) | Alain (Frontend) + Roymar (DevOps) | Abierto. **Phase 1:** Documentación actualizada con estructura nueva; validación Windows en Phase 2. |

## Notas de seguimiento

- Revisar esta tabla en cada retrospectiva.
- Todo riesgo que se convierta en incidente debe quedar vinculado a una issue.
- Se añaden riesgos nuevos cuando aparecen decisiones pendientes (por ejemplo, privacidad de datos o respaldos).

## Estado Phase 1 (2026-12-30)

- **Fase 1 iniciada:** Issues #16-#19 creadas y asignadas.
- **Milestone:** "Phase 1: Fundamento de datos" creado.
- **Usernales:** Alain confirmado como colaborador; William pendiente de aceptar; Luis Miguel no disponible (se prescinde de su trabajo).
- **Riesgos R4/R9:** Documentación actualizada con estructura nueva; validación UI/Windows en Phase 2.
- **Próximos pasos:** Frank trabaja en tareas #16-#18; PM trabaja en tarea #19 (documentación).
