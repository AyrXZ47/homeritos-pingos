//! Resumen de un pedido ya creado: se reutiliza en éxito y en seguimiento.

use dioxus::prelude::*;

use crate::api;

#[component]
pub fn ChipEstado(status: String) -> Element {
    let (etiqueta, clase) = api::estado_legible(&status);
    rsx! {
        span { class: "chip-estado {clase}",
            span { class: "chip-punto", aria_hidden: "true" }
            "{etiqueta}"
        }
    }
}

/// Detalle completo de un pedido público (`PedidoPublico`).
#[component]
pub fn ResumenPedido(pedido: api::PedidoPublico) -> Element {
    let direccion = pedido.direccion_en_una_linea();
    let metodo = pedido.shipping_method.name.clone();
    let tiene_descuento = pedido.discount_cents > 0;
    let etiqueta_descuento = match pedido.discount_code.as_ref().filter(|c| !c.trim().is_empty()) {
        Some(codigo) => format!("Descuento ({codigo})"),
        None => "Descuento".to_string(),
    };
    let envio = if pedido.shipping_cents <= 0 {
        "Gratis".to_string()
    } else {
        api::precio(pedido.shipping_cents)
    };
    let fecha = api::fecha_legible(&pedido.created_at);
    let cumplimiento = &pedido.fulfillment;
    let tiene_guia = cumplimiento.carrier.is_some()
        || cumplimiento.tracking_number.is_some()
        || cumplimiento.tracking_url.is_some();
    let referencias = pedido
        .shipping_address
        .references
        .clone()
        .filter(|r| !r.trim().is_empty());

    rsx! {
        article { class: "pedido", aria_label: "Resumen del pedido {pedido.order_number}",
            header { class: "pedido-cabeza",
                div {
                    p { class: "pedido-etiqueta", "Pedido" }
                    h2 { class: "pedido-numero", "{pedido.order_number}" }
                    if !fecha.is_empty() {
                        p { class: "pedido-fecha", "Realizado el {fecha}" }
                    }
                }
                ChipEstado { status: pedido.status.clone() }
            }

            ul { class: "pedido-articulos",
                for (indice, articulo) in pedido.items.iter().enumerate() {
                    li { class: "pedido-articulo", key: "{indice}",
                        div { class: "hornacina hornacina--mini",
                            img {
                                src: "{articulo.image.as_deref().map(api::media_url).unwrap_or_default()}",
                                alt: "{articulo.name}",
                                loading: "lazy",
                            }
                        }
                        div { class: "pedido-articulo-datos",
                            p { class: "pedido-articulo-nombre", "{articulo.name}" }
                            if let Some(variante) = articulo.variant_name.as_ref().filter(|v| !v.trim().is_empty()) {
                                p { class: "pedido-articulo-meta", "{variante}" }
                            }
                            p { class: "pedido-articulo-meta",
                                "{articulo.quantity} × {api::precio(articulo.unit_price_cents)}"
                            }
                        }
                        p { class: "pedido-articulo-total", "{api::precio(articulo.line_total_cents)}" }
                    }
                }
            }

            div { class: "pedido-totales",
                div { class: "pedido-fila",
                    span { "Subtotal" }
                    span { "{api::precio(pedido.subtotal_cents)}" }
                }
                if tiene_descuento {
                    div { class: "pedido-fila pedido-fila--descuento",
                        span { "{etiqueta_descuento}" }
                        span { "−{api::precio(pedido.discount_cents)}" }
                    }
                }
                div { class: "pedido-fila",
                    span { "Envío" }
                    span { "{envio}" }
                }
                div { class: "pedido-fila pedido-fila--total",
                    span { "Total" }
                    span { "{api::precio(pedido.total_cents)}" }
                }
            }

            div { class: "pedido-info",
                div { class: "pedido-info-bloque",
                    h3 { class: "pedido-info-titulo", "Entrega" }
                    p { class: "pedido-info-texto", "{metodo}" }
                    if !direccion.is_empty() {
                        p { class: "pedido-info-texto", "{direccion}" }
                    }
                    if let Some(refs) = referencias {
                        p { class: "pedido-info-meta", "Referencias: {refs}" }
                    }
                    if !pedido.customer.name.trim().is_empty() {
                        p { class: "pedido-info-meta", "A nombre de {pedido.customer.name}" }
                    }
                }
                div { class: "pedido-info-bloque",
                    h3 { class: "pedido-info-titulo", "Seguimiento" }
                    if tiene_guia {
                        if let Some(paqueteria) = cumplimiento.carrier.as_ref().filter(|c| !c.trim().is_empty()) {
                            p { class: "pedido-info-texto", "Paquetería: {paqueteria}" }
                        }
                        if let Some(guia) = cumplimiento.tracking_number.as_ref().filter(|g| !g.trim().is_empty()) {
                            p { class: "pedido-info-texto", "Guía: {guia}" }
                        }
                        if let Some(url) = cumplimiento.tracking_url.as_ref().filter(|u| !u.trim().is_empty()) {
                            a {
                                class: "enlace",
                                href: "{url}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "Rastrear con la paquetería"
                            }
                        }
                        if let Some(nota) = cumplimiento.tracking_note.as_ref().filter(|n| !n.trim().is_empty()) {
                            p { class: "pedido-info-meta", "{nota}" }
                        }
                    } else if pedido.esta_pagado() {
                        p { class: "pedido-info-meta",
                            "Ya estamos preparando tu pieza. Cuando salga el envío te compartiremos la guía por correo."
                        }
                    } else if pedido.status == "cancelled" {
                        p { class: "pedido-info-meta",
                            "Este pedido fue cancelado. Si tienes dudas, escríbenos por WhatsApp."
                        }
                    } else {
                        p { class: "pedido-info-meta",
                            "En cuanto se confirme el pago empezamos a preparar tu pedido."
                        }
                    }
                    if let Some(pagado) = pedido.paid_at.as_ref().filter(|p| !p.is_empty()) {
                        p { class: "pedido-info-meta", "Pago confirmado el {api::fecha_legible(pagado)}." }
                    }
                }
            }
        }
    }
}
