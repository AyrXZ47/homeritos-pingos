//! Pago simulado (modo pruebas): muestra el pedido y ofrece pagar sin cargo.

use dioxus::prelude::*;

use crate::api;
use crate::Route;

#[component]
pub fn Simulado(order: Option<String>, token: Option<String>) -> Element {
    let nav = navigator();
    let store = api::use_store();
    let numero = order.unwrap_or_default();
    let clave = token.unwrap_or_default();

    let mut reintento = use_signal(|| 0u32);
    let mut pagando = use_signal(|| false);
    let mut error_pago = use_signal(String::new);

    let numero_busqueda = numero.clone();
    let clave_busqueda = clave.clone();
    let pedido = use_resource(move || {
        let _ = reintento();
        let n = numero_busqueda.clone();
        let t = clave_busqueda.clone();
        async move {
            if n.trim().is_empty() || t.trim().is_empty() {
                return Err(api::ApiError {
                    status: Some(400),
                    message:
                        "El enlace de pago está incompleto. Vuelve al carrito e inténtalo de nuevo."
                            .to_string(),
                });
            }
            api::obtener_pedido(&n, &t).await
        }
    });

    let estado = (*pedido.read_unchecked()).clone();
    let numero_para_pagar = numero.clone();
    let clave_para_pagar = clave.clone();
    let numero_para_exito = numero.clone();
    let clave_para_exito = clave.clone();
    let pagando_actual = pagando();
    let error_pago_actual = error_pago();
    let enlace_whatsapp = store.whatsapp_url(Some(
        "Hola, tengo una duda con el pago de mi pedido en la tienda.",
    ));

    rsx! {
        document::Title { "Pago en modo de pruebas · Homerito's Pingos" }

        div { class: "pagina-pago",
            div { class: "wrap pago-estrecho",
                {match estado {
                    None => rsx! {
                        div { class: "pago-panel", aria_busy: "true", aria_label: "Cargando pedido",
                            p { class: "pago-etiqueta", "Modo de pruebas" }
                            h1 { class: "pago-titulo", "Revisando tu pedido…" }
                            div { class: "esqueleto esqueleto--linea", style: "width: 55%" }
                            div { class: "esqueleto esqueleto--linea", style: "width: 80%" }
                            div { class: "esqueleto esqueleto--linea esqueleto--precio", style: "width: 38%" }
                        }
                    },
                    Some(Err(falla)) => rsx! {
                        div { class: "estado-vacio estado-vacio--pagina",
                            div { class: "estado-arco", aria_hidden: "true" }
                            h1 { class: "estado-titulo", "No pudimos abrir esta página de pago" }
                            p { class: "estado-texto", "{falla.message}" }
                            div { class: "estado-acciones",
                                Link { to: Route::Cart {}, class: "btn btn-primary", "Volver al carrito" }
                                a {
                                    class: "btn btn-linea-oscura",
                                    href: "{enlace_whatsapp}",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "Escribir por WhatsApp"
                                }
                            }
                        }
                    },
                    Some(Ok(p)) if p.esta_pagado() => rsx! {
                        div { class: "pago-panel",
                            p { class: "pago-etiqueta", "Pedido {p.order_number}" }
                            h1 { class: "pago-titulo", "Este pedido ya está pagado" }
                            p { class: "pago-texto",
                                "No hace falta pagar de nuevo. Puedes ver el resumen y el seguimiento de tu pedido."
                            }
                            div { class: "pago-acciones",
                                Link {
                                    to: Route::Exito {
                                        order: Some(numero_para_exito.clone()),
                                        token: Some(clave_para_exito.clone()),
                                    },
                                    class: "btn btn-primary",
                                    "Ver la confirmación"
                                }
                                Link { to: Route::Catalog {}, class: "btn btn-linea-oscura", "Volver al catálogo" }
                            }
                        }
                    },
                    Some(Ok(p)) if p.status == "cancelled" => rsx! {
                        div { class: "pago-panel",
                            p { class: "pago-etiqueta", "Pedido {p.order_number}" }
                            h1 { class: "pago-titulo", "Este pedido fue cancelado" }
                            p { class: "pago-texto",
                                "Si quieres retomarlo, escríbenos por WhatsApp o vuelve a armar tu pedido desde el catálogo."
                            }
                            div { class: "pago-acciones",
                                Link { to: Route::Catalog {}, class: "btn btn-primary", "Ver el catálogo" }
                                a {
                                    class: "btn btn-linea-oscura",
                                    href: "{enlace_whatsapp}",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "Escribir por WhatsApp"
                                }
                            }
                        }
                    },
                    Some(Ok(p)) => {
                        let total_txt = api::precio(p.total_cents);
                        let items = p.items.clone();
                        let order_number = p.order_number.clone();
                        rsx! {
                            div { class: "pago-panel",
                                p { class: "pago-sello", "Modo de pruebas" }
                                h1 { class: "pago-titulo", "Pago de tu pedido" }
                                p { class: "pago-texto",
                                    "Esta página simula el pago. No se hará ningún cargo real ni te pediremos datos de tarjeta."
                                }

                                div { class: "pago-pedido",
                                    p { class: "pago-pedido-numero", "Pedido {order_number}" }
                                    ul { class: "pago-articulos",
                                        for (i, articulo) in items.iter().enumerate() {
                                            li { class: "pago-articulo", key: "{i}",
                                                span { class: "pago-articulo-datos",
                                                    span { class: "pago-articulo-nombre", "{articulo.name}" }
                                                    span { class: "pago-articulo-meta",
                                                        if let Some(v) = articulo.variant_name.clone().filter(|v| !v.trim().is_empty()) {
                                                            "{v} · "
                                                        }
                                                        "{articulo.quantity} × {api::precio(articulo.unit_price_cents)}"
                                                    }
                                                }
                                                span { class: "pago-articulo-total", "{api::precio(articulo.line_total_cents)}" }
                                            }
                                        }
                                    }
                                    div { class: "pago-total",
                                        span { "Total a pagar" }
                                        strong { "{total_txt}" }
                                    }
                                }

                                if !error_pago_actual.is_empty() {
                                    div { class: "alerta-error", role: "alert",
                                        p { class: "alerta-error-texto", "{error_pago_actual}" }
                                    }
                                }

                                button {
                                    r#type: "button",
                                    class: "btn btn-primary btn--bloque pago-boton",
                                    disabled: pagando_actual,
                                    onclick: move |_| {
                                        if pagando() {
                                            return;
                                        }
                                        pagando.set(true);
                                        error_pago.set(String::new());
                                        let n = numero_para_pagar.clone();
                                        let t = clave_para_pagar.clone();
                                        spawn(async move {
                                            match api::pagar_sandbox(&n, &t).await {
                                                Ok(_) => {
                                                    nav.push(Route::Exito {
                                                        order: Some(n.clone()),
                                                        token: Some(t.clone()),
                                                    });
                                                }
                                                Err(falla) => {
                                                    error_pago.set(falla.message);
                                                    pagando.set(false);
                                                }
                                            }
                                        });
                                    },
                                    if pagando_actual { "Procesando pago de prueba…" } else { "Pagar ahora (modo pruebas)" }
                                }
                                p { class: "pago-nota",
                                    "En una tienda con Stripe activo, este paso sería la pasarela real de pago."
                                }

                                div { class: "pago-acciones pago-acciones--secundarias",
                                    Link { to: Route::Cart {}, class: "enlace", "Volver al carrito" }
                                    button {
                                        r#type: "button",
                                        class: "enlace enlace--boton",
                                        onclick: move |_| reintento += 1,
                                        "Actualizar estado del pedido"
                                    }
                                }
                                p { class: "pago-aviso",
                                    "Si recargas esta página y el pago ya se registró, verás el aviso correspondiente. También puedes consultar tu pedido con tu número y correo en Seguimiento."
                                }
                            }
                        }
                    }
                }}
            }
        }
    }
}
