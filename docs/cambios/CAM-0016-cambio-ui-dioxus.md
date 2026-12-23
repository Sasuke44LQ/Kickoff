# CAM-0016 — Cambio de framework de UI: Slint → Dioxus (ADR-010)

- **Fecha:** 2026-12-23
- **Tipo:** decisión
- **Autor:** project-manager (decisión del PM)
- **Estado:** Aceptado
- **ADR relacionado:** ADR-010 (reemplaza ADR-004)
- **Issue / PR / commit:** Issue #2 · PR #11 — mergeada en `main` (`726ccf4`, 2026-12-23)
- **Archivos afectados:** `docs/decisiones.md`, `docs/plan-de-proyecto.md`, `docs/riesgos.md`, `docs/equipo.md`, `docs/historial-cambios.md`, `docs/reunion-inicial.md`, `src/main.rs`, `Cargo.toml`, `Cargo.lock`, `.github/ISSUE_TEMPLATE/h4-ui-dioxus.md`, `.github/ISSUE_TEMPLATE/s0-validar-dioxus.md` (antes `*-slint.md`), `.opencode/agents/project-manager.md`, `.opencode/skills/rust-desarrollo/SKILL.md`

## Motivación

Tras validar que Slint compila, abre ventana y funciona sin red (prueba con `unshare -n`), el PM pidió conocer cómo trabaja Slint y manifestó preferencia por **Dioxus**. Evaluación con datos de crates.io (2026-12-23): Dioxus 0.7.10 estable, renderer de escritorio basado en WebView (WRY); renderer nativo (Blitz) aún en 0.8-alpha. El PM decidió **cambiar ahora** (el cambio más barato es antes de H4) y confirmó que la app debe correr en **Windows y Linux**.

## Cambio

- Nuevo **ADR-010** en `docs/decisiones.md` que reemplaza a ADR-004 (que se conserva marcado como *Reemplazada*).
- `plan-de-proyecto.md`: UI → Dioxus 0.7 en stack, épica E5, tarea de Sprint 0, H4 y rol de Alain; nuevo requisito de despliegue (WebView2 en Windows, WebKitGTK en Linux).
- `riesgos.md`: R4 renovado (validación completada en Linux sin red, issue #2) y **R9 nuevo** (dependencia de WebView del sistema).
- `equipo.md`: rol de Alain → Frontend / UI (Dioxus).
- `src/main.rs`: la interfaz Dioxus pasa a ser el **código base del proyecto** (decisión del PM 2026-12-23): modelo de 4 pantallas (Dashboard, Registrar venta, Inventario, Sincronización) con indicador offline persistente. La carpeta `prototipo-ui/` se elimina del disco (**nunca fue versionada**); `Cargo.toml`/`Cargo.lock` raíz incorporan `dioxus 0.7.10` (desktop).

## Impacto

- **Documentos:** decisiones, plan, riesgos, equipo, historial.
- **Alcance / plan:** no cambian épicas ni número de historias; H4 conserva 5 puntos *provisionalmente* (revisar si la curva de `rsx!` la alarga).
- **Riesgos:** R4 mitigado (validado en Linux sin red, issue #2); se abre R9 (WebView del sistema).
- **Offline:** la app debe seguir arrancando sin red (el webview es local, no usa red); la prueba `unshare -n` se repite en el prototipo Dioxus. En Linux, WebKitGTK pasa a ser requisito de instalación.
- **Requisitos de entorno descubiertos al validar (Linux, 2026-12-23):** `libxdo` (paquete AUR `libxdo3` + symlink `libxdo.so`) para linkear wry/tao; `webkit2gtk-4.1` y `gtk3` en runtime (ya instalados). En Windows: WebView2 (integrado en Win10/11). Sin `libxdo`, el binario no enlaza: es bloqueo de build documentado en la issue #2.

## Sincronía de documentación

- [x] `decisiones.md` (ADR-010)
- [x] `plan-de-proyecto.md`
- [x] `equipo.md`
- [x] `riesgos.md`
- [x] `historial-cambios.md`
- [x] Otros: prototipo de la issue #2

## Aprobación

- **PM:** Jose Roberto Rosell Cabrera — Aceptado — Fecha: 2026-12-23

## Historial del cambio

| Versión | Fecha | Qué cambió | Commit / PR |
|---|---|---|---|
| 1 | 2026-12-23 | Creación del cambio | Pendiente |
| 2 | 2026-12-23 | Integración de la interfaz Dioxus en `src/` como base del proyecto; eliminación de `prototipo-ui/` (nunca versionada) | `e6952ff` |
| 3 | 2026-12-23 | Correcciones de la revisión de la PR #11: skill/agentes a Dioxus (M1), plantillas h4/s0 renombradas (m1), listas de archivos reales (m2), estado R4 (m3), frase ADR-010 (m5), requisitos en plan (m6), H4 provisional (m7), nota en acta | `1f7b41d` |
