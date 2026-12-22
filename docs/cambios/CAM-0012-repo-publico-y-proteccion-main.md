# CAM-0012 — Repo público, CODEOWNERS y protección de `main`

- **Fecha:** 2026-12-21
- **Tipo:** herramienta
- **Autor:** `project-manager`
- **Estado:** Aceptado
- **ADR relacionado:** ADR-009
- **Issue / PR / commit:** `7f5ecfc` (CODEOWNERS); visibilidad y branch protection aplicadas en GitHub (configuración sin commit)
- **Archivos afectados:** `.github/CODEOWNERS`, `docs/decisiones.md`, `docs/plan-de-proyecto.md`, `docs/historial-cambios.md`, `docs/cambios/CAM-0012-repo-publico-y-proteccion-main.md`

## Motivación

El PM pidió que solo pudieran entrar en `main` cambios aprobados por él a través de PRs. La protección de ramas no está disponible en repos privados con plan Free (HTTP 403), por lo que había que elegir entre hacer el repo público, pagar GitHub Pro o conformarse con una detección imperfecta.

## Cambio

- Repositorio `Sasuke44LQ/Kickoff` pasado de **privado a público**.
- Creado `.github/CODEOWNERS` con `* @Sasuke44LQ` (solo el PM aprueba PRs).
- `main` protegida: 1 aprobación de code owner obligatoria, `dismiss_stale_reviews`, sin force push, sin borrado, `enforce_admins` desactivado (el PM no se auto-bloquea), `required_status_checks` pendiente hasta H1.
- Registrado como ADR-009 y corregida una frase obsoleta de ADR-008 (decía que no había remoto).

## Impacto

- **Documentos:** ADR-009 nuevo, ADR-008 corregido, nota en `plan-de-proyecto.md`, esta entrada y el historial.
- **Alcance / plan:** no cambia; es la formalización del flujo "rama por issue + PR" previsto en Sprint 0/H1.
- **Riesgos:** no se abren ni cierran riesgos; el código público es una consecuencia aceptada por el PM (ADR-009).
- **Offline:** no aplica (configuración de GitHub).

## Sincronía de documentación

- [x] `decisiones.md` (ADR-009 + corrección ADR-008)
- [x] `plan-de-proyecto.md`
- [ ] `equipo.md` (no aplica)
- [ ] `riesgos.md` (no aplica)
- [x] `historial-cambios.md`
- [ ] `arquitectura-documentacion.md` (no aplica)

## Aprobación

- **PM:** Jose Roberto Rosell Cabrera — Aceptado — Fecha: 2026-12-21

## Historial del cambio

| Versión | Fecha | Qué cambió | Commit / PR |
|---|---|---|---|
| 1 | 2026-12-21 | Repo público, CODEOWNERS y protección de `main` | `7f5ecfc` + configuración GitHub |
