---
name: H5 - Pruebas offline y persistencia
about: Verificar arranque y persistencia tras corte de red y reinicio
title: "[H5] Verificar arranque y persistencia sin red"
labels: enhancement
assignees: ""
---

## Objetivo
Verificar que el flujo crítico y los datos sobreviven a un corte de red y al reinicio.

## Criterios de aceptación
- [ ] Se ejecuta el flujo de registro de venta con la red desconectada.
- [ ] Tras reiniciar, la venta y su estado local siguen disponibles.
- [ ] Los fallos encontrados son reproducibles y quedan registrados.
- [ ] Ninguna pantalla crítica impide el uso offline.

## Estimación
3 puntos.

## Dependencias
H2.

## Prioridad
P1.

## Responsable sugerido
William Rafael Melian Quintana (QA/Pruebas).

## Definition of Done
Prueba offline y post-reinicio documentadas; checks del proyecto en verde; PR revisada.

## Referencias
ADR-003; riesgos R2/R7.
