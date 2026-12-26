#![allow(non_snake_case)]
use dioxus::prelude::*;

/// Modelo de interfaz gráfica Kickoff en Dioxus (ADR-010).
/// Pantallas simuladas con datos de ejemplo — base para la H4.

#[derive(Clone, PartialEq)]
enum Vista {
    Dashboard,
    RegistrarVenta,
    Inventario,
    Sincronizacion,
}

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    let vista = use_signal(|| Vista::Dashboard);
    let pendientes = 3;

    rsx! {
        style {
            {CSS}
        }
        div { class: "app",
            // ---------- Barra lateral ----------
            aside { class: "sidebar",
                div { class: "logo", "⚡ Kickoff" }
                div { class: "comercio", "Mi Bodega La Esquina" }

                nav { class: "nav",
                    NavBtn { vista, icon: "📊", label: "Dashboard", activo: Vista::Dashboard }
                    NavBtn { vista, icon: "🛒", label: "Registrar venta", activo: Vista::RegistrarVenta }
                    NavBtn { vista, icon: "📦", label: "Inventario", activo: Vista::Inventario }
                    NavBtn { vista, icon: "🔄", label: "Sincronización", activo: Vista::Sincronizacion }
                }

                // Estado offline (ADR-003) — siempre visible
                div { class: "estado-offline",
                    span { class: "punto" }
                    " Sin conexión — {pendientes} ventas en cola"
                }
            }

            // ---------- Contenido ----------
            main { class: "content",
                match vista.read().clone() {
                    Vista::Dashboard => rsx! { Dashboard {} },
                    Vista::RegistrarVenta => rsx! { FormularioVenta {} },
                    Vista::Inventario => rsx! { Inventario {} },
                    Vista::Sincronizacion => rsx! { Sincronizacion { pendientes } },
                }
            }
        }
    }
}

#[component]
fn NavBtn(vista: Signal<Vista>, icon: &'static str, label: &'static str, activo: Vista) -> Element {
    let seleccionado = *vista.read() == activo;
    rsx! {
        button {
            class: if seleccionado { "nav-btn activo" } else { "nav-btn" },
            onclick: move |_| vista.set(activo.clone()),
            "{icon} {label}"
        }
    }
}

// ---------------- Dashboard ----------------

fn Dashboard() -> Element {
    rsx! {
        h2 { "Dashboard" }
        div { class: "cards",
            Card { titulo: "Ventas de hoy", valor: "$ 48.500", nota: "12 transacciones", color: "verde" }
            Card { titulo: "Stock bajo", valor: "3 productos", nota: "Reponer pronto", color: "amarillo" }
            Card { titulo: "Por sincronizar", valor: "3 ventas", nota: "Esperando conexión", color: "azul" }
        }

        h3 { "Últimas ventas" }
        table { class: "tabla",
            thead {
                tr { th { "Hora" } th { "Producto" } th { "Importe" } th { "Estado" } }
            }
            tbody {
                tr { td { "10:42" } td { "Pan x3, Leche x1" } td { "$ 12.500" }
                     td { span { class: "chip chip-verde", "Guardada" } } }
                tr { td { "10:15" } td { "Arroz x2" } td { "$ 9.800" }
                     td { span { class: "chip chip-verde", "Guardada" } } }
                tr { td { "09:58" } td { "Café x1, Azúcar x2" } td { "$ 26.200" }
                     td { span { class: "chip chip-azul", "En cola" } } }
            }
        }
    }
}

#[component]
fn Card(
    titulo: &'static str,
    valor: &'static str,
    nota: &'static str,
    color: &'static str,
) -> Element {
    rsx! {
        div { class: "card",
            div { class: "card-titulo", "{titulo}" }
            div { class: format!("card-valor color-{color}"), "{valor}" }
            div { class: "card-nota", "{nota}" }
        }
    }
}

// ---------------- Registrar venta ----------------

fn FormularioVenta() -> Element {
    rsx! {
        h2 { "Registrar venta" }
        p { class: "ayuda", "Funciona sin conexión: la venta se guarda en el dispositivo y se encola." }

        div { class: "formulario",
            label { "Producto" }
            input { class: "campo", placeholder: "Ej. Pan x3, Leche x1" }

            label { "Importe ($)" }
            input { class: "campo", placeholder: "0", inputmode: "decimal" }

            label { "Notas (opcional)" }
            textarea { class: "campo", rows: "2", placeholder: "Cliente, método de pago…" }

            div { class: "acciones",
                button { class: "btn-primario", "💾 Guardar venta" }
                button { class: "btn-secundario", "Cancelar" }
            }
        }

        div { class: "aviso-offline",
            "⚡ Sin conexión: al guardar, la venta quedará marcada como \"En cola\" hasta que vuelva la red."
        }
    }
}

// ---------------- Inventario ----------------

fn Inventario() -> Element {
    let productos = [
        ("Pan", "35", "$ 1.500"),
        ("Leche", "8", "$ 3.200"),
        ("Arroz", "2", "$ 4.900"),
        ("Café", "12", "$ 8.700"),
        ("Azúcar", "1", "$ 2.100"),
    ];
    rsx! {
        h2 { "Inventario" }
        div { class: "barra",
            input { class: "campo buscador", placeholder: "🔍 Buscar producto…" }
            button { class: "btn-primario", "+ Nuevo producto" }
        }
        table { class: "tabla",
            thead { tr { th { "Producto" } th { "Stock" } th { "Precio" } th { "Estado" } } }
            tbody {
                for (nombre, stock, precio) in productos {
                    tr {
                        td { "{nombre}" }
                        td { "{stock}" }
                        td { "{precio}" }
                        td {
                            if stock == "1" || stock == "2" {
                                span { class: "chip chip-amarillo", "Stock bajo" }
                            } else {
                                span { class: "chip chip-verde", "OK" }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------------- Sincronización ----------------

#[component]
fn Sincronizacion(pendientes: i32) -> Element {
    rsx! {
        h2 { "Sincronización" }
        div { class: "estado-sync",
            div { class: "sync-titulo", "🔄 Cola de sincronización" }
            div { class: "sync-numero", "{pendientes}" }
            div { class: "sync-texto", "ventas pendientes de enviar al servidor" }

            button { class: "btn-primario", disabled: true, "Sincronizar (requiere conexión)" }
            p { class: "ayuda",
                "La sincronización es automática al detectar red. Los conflictos de stock se resuelven con la regla documentada (ADR pendiente)."
            }
        }
    }
}

// ---------------- Estilos ----------------

const CSS: &str = r#"
* { box-sizing: border-box; margin: 0; }
body { font-family: 'Segoe UI', sans-serif; }
.app { display: flex; min-height: 100vh; background: #1e1e2e; color: #cdd6f4; }

.sidebar { width: 230px; background: #181825; padding: 20px 14px;
           display: flex; flex-direction: column; gap: 6px; border-right: 1px solid #313244; }
.logo { font-size: 24px; font-weight: 700; }
.comercio { font-size: 12px; color: #a6adc8; margin-bottom: 18px; }
.nav { display: flex; flex-direction: column; gap: 4px; flex: 1; }
.nav-btn { text-align: left; background: none; border: none; color: #bac2de;
           padding: 11px 12px; border-radius: 8px; font-size: 14px; cursor: pointer; }
.nav-btn:hover { background: #313244; }
.nav-btn.activo { background: #45475a; color: #f5e0dc; font-weight: 600; }
.estado-offline { font-size: 12px; color: #f9e2af; background: #313244;
                  padding: 10px; border-radius: 8px; }
.punto { display: inline-block; width: 8px; height: 8px; border-radius: 50%;
         background: #f9e2af; margin-right: 4px; }

.content { flex: 1; padding: 28px 34px; }
h2 { margin-bottom: 16px; font-size: 22px; }
h3 { margin: 24px 0 10px; font-size: 15px; color: #a6adc8; }
.ayuda { font-size: 13px; color: #a6adc8; margin-bottom: 16px; }

.cards { display: flex; gap: 14px; }
.card { flex: 1; background: #313244; border-radius: 10px; padding: 16px; }
.card-titulo { font-size: 12px; color: #a6adc8; }
.card-valor { font-size: 26px; font-weight: 700; margin-top: 6px; }
.card-nota { font-size: 12px; color: #a6adc8; margin-top: 4px; }
.color-verde { color: #a6e3a1; } .color-amarillo { color: #f9e2af; } .color-azul { color: #89b4fa; }

.tabla { width: 100%; border-collapse: collapse; background: #313244;
         border-radius: 10px; overflow: hidden; font-size: 14px; }
.tabla th { text-align: left; padding: 10px 14px; background: #45475a;
            font-size: 12px; color: #a6adc8; }
.tabla td { padding: 10px 14px; border-top: 1px solid #45475a; }

.chip { font-size: 11px; padding: 3px 9px; border-radius: 999px; font-weight: 600; }
.chip-verde { background: #a6e3a122; color: #a6e3a1; }
.chip-amarillo { background: #f9e2af22; color: #f9e2af; }
.chip-azul { background: #89b4fa22; color: #89b4fa; }

.formulario { background: #313244; border-radius: 10px; padding: 20px;
              display: flex; flex-direction: column; gap: 8px; max-width: 520px; }
.formulario label { font-size: 13px; color: #a6adc8; margin-top: 6px; }
.campo { background: #1e1e2e; border: 1px solid #45475a; color: #cdd6f4;
         border-radius: 8px; padding: 10px; font-size: 14px; }
.campo:focus { outline: none; border-color: #89b4fa; }
.acciones { display: flex; gap: 10px; margin-top: 14px; }
.btn-primario { background: #89b4fa; color: #1e1e2e; border: none; padding: 10px 18px;
                border-radius: 8px; font-weight: 600; font-size: 14px; cursor: pointer; }
.btn-primario:disabled { opacity: .5; cursor: not-allowed; }
.btn-secundario { background: #45475a; color: #cdd6f4; border: none; padding: 10px 18px;
                  border-radius: 8px; font-size: 14px; cursor: pointer; }
.aviso-offline { margin-top: 16px; font-size: 13px; color: #f9e2af;
                 background: #f9e2af11; border: 1px solid #f9e2af44;
                 padding: 12px; border-radius: 8px; max-width: 520px; }

.barra { display: flex; gap: 10px; margin-bottom: 14px; }
.buscador { flex: 1; }

.estado-sync { background: #313244; border-radius: 10px; padding: 26px;
               max-width: 480px; text-align: center; }
.sync-titulo { font-size: 15px; color: #a6adc8; }
.sync-numero { font-size: 54px; font-weight: 700; color: #f9e2af; margin: 8px 0 0; }
.sync-texto { font-size: 13px; color: #a6adc8; margin-bottom: 18px; }
"#;
mod db;
