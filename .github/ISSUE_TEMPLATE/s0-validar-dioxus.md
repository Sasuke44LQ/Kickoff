---
name: Sprint 0 - Validar Dioxus sin conexión
about: Validar el framework de UI en el entorno objetivo offline
title: "[Sprint 0] Validar Dioxus sin conexión en el entorno objetivo"
labels: enhancement
assignees: ""
---

## Objetivo
Validar que Dioxus compila y arranca en el entorno objetivo sin acceso a red. *Completado en Linux el 2026-12-23 (issue #2); queda pendiente la re-validación en Windows.*

## Criterios de aceptación
- [ ] Prototipo mínimo compilable con Cargo.
- [ ] La aplicación arranca con la red desconectada y no depende de recursos remotos.
- [ ] Se documentan requisitos del entorno y cualquier bloqueo.
- [ ] Slint/iced se conservan como alternativa si la validación falla; no se cambia el framework sin un ADR nuevo.
- [ ] Requisitos del SO documentados (Linux: `libxdo`, `webkit2gtk-4.1`, `gtk3`; Windows: WebView2).

## Responsable sugerido
Alain Daniel Beltran Sanchez (Frontend/UI), con apoyo de Frank Alejandro Torres Perez (Backend).

## Referencias
ADR-010 (ADR-004 reemplazado); riesgos R4 y R9.
