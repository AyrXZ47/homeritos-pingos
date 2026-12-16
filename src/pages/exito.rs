//! Confirmación del pedido: consulta el resumen público y muestra el estado.

use dioxus::prelude::*;

use crate::api;
use crate::cart;
use crate::components::ResumenPedido;
use crate::Route;

#[component]
pub fn Exito(order: Option<String>, token: Option<String>) -> Element {
    let cart = cart::use_cart();
    let store = api::use_store();
    let numero = order.unwrap_or_default();
    let clave = token.unwrap_or_default();

    let mut reintento = use_signal(|| 0u32);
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
                    message: "Falta el número de pedido o la clave de consulta. Si acabas de pagar, revisa tu correo o consulta tu pedido desde Seguimiento.".to_string(),
                });
            }
            api::obtener_pedido(&n, &t).await
        }
    });

    // Vacía el carrito en cuanto el pedido existe y no está cancelado.
    let valor_pedido = pedido.value();
    let mut limpiado = use_signal(|| false);
    use_effect(move || {
        let pagado = {
            let lectura = valor_pedido.read();
            matches!(&*lectura, Some(Ok(p)) if p.status != "cancelled")
        };
        if pagado && !limpiado() {
            cart.vaciar();
            limpiado.set(true);
        }
    });

    let estado = (*pedido.read_unchecked()).clone();
    let numero_para_pago = numero.clone();
    let clave_para_pago = clave.clone();
    let enlace_whatsapp = store.whatsapp_url(Some(
        "Hola, acabo de hacer un pedido y quiero confirmar un detalle.",
    ));
    let tienda_whatsapp = store.whatsapp_url(None);

    rsx! {
        document::Title { "Tu pedido · Homerito's Pingos" }

        div { class: "pagina-exito",
            div { class: "wrap exito-estrecho",
                {match estado {
                    None => rsx! {
                        div { class: "exito-cargando", aria_busy: "true", aria_label: "Consultando tu pedido",
                            div { class: "esqueleto esqueleto--linea esqueleto--alta", style: "width: 60%" }
                            div { class: "esqueleto esqueleto--linea", style: "width: 85%" }
                            div { class: "esqueleto esqueleto--panel" }
                        }
                    },
                    Some(Err(falla)) => rsx! {
                        div { class: "estado-vacio estado-vacio--pagina",
                            div { class: "estado-arco", aria_hidden: "true" }
                            h1 { class: "estado-titulo", "No pudimos consultar tu pedido" }
                            p { class: "estado-texto", "{falla.message}" }
                            div { class: "estado-acciones",
                                Link { to: Route::Seguimiento {}, class: "btn btn-primary", "Ir a seguimiento" }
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
                    Some(Ok(p)) if p.status == "cancelled" => rsx! {
                        header { class: "exito-cabeza",
                            p { class: "exito-sello exito-sello--neutro", aria_hidden: "true", "×" }
                            h1 { class: "exito-titulo", "Este pedido fue cancelado" }
                            p { class: "exito-texto",
                                "El pedido {p.order_number} fue cancelado. Si tienes dudas o quieres retomarlo, escríbenos por WhatsApp y lo revisamos contigo."
                            }
                        }
                        ResumenPedido { pedido: p.clone() }
                        div { class: "exito-acciones",
                            Link { to: Route::Catalog {}, class: "btn btn-primary", "Ver el catálogo" }
                            a {
                                class: "btn btn-linea-oscura",
                                href: "{enlace_whatsapp}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "Escribir por WhatsApp"
                            }
                        }
                    },
                    Some(Ok(p)) if p.esta_pagado() => {
                        let primer_nombre = p
                            .customer
                            .name
                            .split_whitespace()
                            .next()
                            .unwrap_or("")
                            .to_string();
                        let titulo = if primer_nombre.is_empty() {
                            "Gracias por tu pedido.".to_string()
                        } else {
                            format!("Gracias, {primer_nombre}.")
                        };
                        let correo = p.customer.email.clone();
                        rsx! {
                            header { class: "exito-cabeza",
                                div { class: "exito-sello", aria_hidden: "true",
                                    svg {
                                        view_box: "0 0 24 24",
                                        width: "26",
                                        height: "26",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "1.8",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        path { d: "M5 12.5l4.2 4.2L19 7" }
                                    }
                                }
                                h1 { class: "exito-titulo", "{titulo}" }
                                p { class: "exito-texto",
                                    "Tu pedido {p.order_number} quedó confirmado. "
                                    if !correo.trim().is_empty() {
                                        "Te escribiremos a {correo} cuando haya novedades del taller."
                                    } else {
                                        "Te escribiremos cuando haya novedades del taller."
                                    }
                                }
                            }
                            ResumenPedido { pedido: p.clone() }
                            div { class: "exito-acciones",
                                Link { to: Route::Seguimiento {}, class: "btn btn-primary", "Consultar seguimiento" }
                                Link { to: Route::Catalog {}, class: "btn btn-linea-oscura", "Seguir viendo el catálogo" }
                            }
                            p { class: "exito-nota",
                                "Guarda tu número de pedido y tu correo: con ellos puedes consultar el estado en cualquier momento desde "
                                Link { to: Route::Seguimiento {}, class: "enlace", "Seguimiento de pedido" }
                                "."
                            }
                        }
                    },
                    Some(Ok(p)) => {
                        let titulo = if p.pago_pendiente() {
                            "Tu pedido está reservado".to_string()
                        } else {
                            "Estamos revisando tu pedido".to_string()
                        };
                        rsx! {
                            header { class: "exito-cabeza",
                                div { class: "exito-sello exito-sello--espera", aria_hidden: "true",
                                    svg {
                                        view_box: "0 0 24 24",
                                        width: "26",
                                        height: "26",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "1.8",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        circle { cx: "12", cy: "12", r: "8.2" }
                                        path { d: "M12 7.5V12l3 1.8" }
                                    }
                                }
                                h1 { class: "exito-titulo", "{titulo}" }
                                p { class: "exito-texto",
                                    if p.pago_pendiente() {
                                        "Todavía no recibimos el pago del pedido {p.order_number}. Si ya pagaste, actualiza el estado en unos segundos."
                                    } else {
                                        "El pedido {p.order_number} está registrado y en proceso de confirmación."
                                    }
                                }
                            }
                            div { class: "exito-acciones exito-acciones--arriba",
                                button {
                                    r#type: "button",
                                    class: "btn btn-primary",
                                    onclick: move |_| reintento += 1,
                                    "Actualizar estado"
                                }
                                Link {
                                    to: Route::Simulado {
                                        order: Some(numero_para_pago.clone()),
                                        token: Some(clave_para_pago.clone()),
                                    },
                                    class: "btn btn-linea-oscura",
                                    "Ir a la página de pago"
                                }
                            }
                            ResumenPedido { pedido: p.clone() }
                            div { class: "exito-acciones",
                                Link { to: Route::Seguimiento {}, class: "btn btn-linea-oscura", "Consultar seguimiento" }
                                a {
                                    class: "btn btn-linea-oscura",
                                    href: "{tienda_whatsapp}",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "Escribir por WhatsApp"
                                }
                            }
                        }
                    }
                }}
            }
        }
    }
}
