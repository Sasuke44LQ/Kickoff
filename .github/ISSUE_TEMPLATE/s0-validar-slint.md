---
name: Sprint 0 - Validar Slint sin conexión
about: Validar el framework de UI en el entorno objetivo offline
title: "[Sprint 0] Validar Slint sin conexión en el entorno objetivo"
labels: enhancement
assignees: ""
---

## Objetivo
Validar que Slint compila y arranca en el entorno objetivo sin acceso a red.

## Criterios de aceptación
- [ ] Prototipo mínimo compilable con Cargo.
- [ ] La aplicación arranca con la red desconectada y no depende de recursos remotos.
- [ ] Se documentan requisitos del entorno y cualquier bloqueo.
- [ ] iced se conserva como alternativa si la validación falla; no se cambia el framework sin un ADR nuevo.

## Responsable sugerido
Alain Daniel Beltran Sanchez (Frontend/UI), con apoyo de Frank Alejandro Torres Perez (Backend).

## Referencias
ADR-004; riesgo R4.
