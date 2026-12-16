//! Carrito: piezas con cantidad editable, envío gratis, descuento y resumen.

use dioxus::prelude::*;

use crate::api;
use crate::cart;
use crate::components::Cantidad;
use crate::Route;

#[component]
pub fn Cart() -> Element {
    let store = api::use_store();
    let mut cart = cart::use_cart();

    let mut codigo_input = use_signal(String::new);
    let mut aplicando = use_signal(|| false);
    let mut msg_descuento = use_signal(String::new);
    let mut msg_error = use_signal(|| false);

    let items = cart.items.read().clone();
    let subtotal = cart.subtotal_cents();
    let umbral = store.umbral_envio_gratis();

    // Si cambia el subtotal (o se aplica un código), se vuelve a validar contra
    // el backend para que el descuento mostrado siempre corresponda al carrito.
    use_effect(move || {
        let sub = cart.subtotal_cents();
        let codigo = cart.codigo();
        if codigo.is_empty() || sub <= 0 {
            return;
        }
        spawn(async move {
            match api::validar_descuento(&codigo, sub).await {
                Ok(respuesta) if respuesta.valid => {
                    cart.descuento_sig.set(respuesta.discount_cents);
                }
                Ok(respuesta) => {
                    cart.codigo_sig.set(String::new());
                    cart.descuento_sig.set(0);
                    msg_error.set(true);
                    msg_descuento.set(respuesta.message.unwrap_or_else(|| {
                        "El código ya no aplica para el contenido de tu carrito.".to_string()
                    }));
                }
                Err(falla) => {
                    msg_error.set(true);
                    msg_descuento.set(falla.message);
                }
            }
        });
    });

    if items.is_empty() {
        return rsx! {
            document::Title { "Tu carrito · Homerito's Pingos" }
            div { class: "pagina-carrito pagina-carrito--vacio",
                div { class: "wrap estado-vacio estado-vacio--pagina",
                    div { class: "estado-arco", aria_hidden: "true" }
                    h1 { class: "estado-titulo", "Tu carrito está vacío" }
                    p { class: "estado-texto",
                        "Cuando encuentres la pieza para tu ceremonia, aparecerá aquí. Puedes empezar por los ropones y piezas del taller."
                    }
                    div { class: "estado-acciones",
                        Link { to: Route::Catalog {}, class: "btn btn-primary", "Ver el catálogo" }
                        a {
                            class: "btn btn-linea-oscura",
                            href: store.whatsapp_url(Some("Hola, quiero ayuda para elegir un ropón.")),
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "Preguntar por WhatsApp"
                        }
                    }
                }
            }
        };
    }

    let (texto_envio, porcentaje) = match umbral {
        Some(monto) if monto > 0 => {
            if subtotal >= monto {
                ("Tu pedido ya tiene envío estándar gratis.".to_string(), 100i64)
            } else {
                (
                    format!("Te faltan {} para el envío gratis.", api::precio(monto - subtotal)),
                    (((subtotal as f64 / monto as f64) * 100.0).round() as i64).clamp(0, 100),
                )
            }
        }
        _ => ("El costo del envío se elige en el checkout.".to_string(), 0i64),
    };

    let filas: Vec<Element> = items
        .iter()
        .map(|item| {
            let item = item.clone();
            let item_cantidad = item.clone();
            let item_quitar = item.clone();
            let aria_quitar = format!("Quitar {} del carrito", item.name);
            let subtotal_linea = api::precio(item.subtotal_cents());
            let unitario = api::precio(item.price_cents);
            rsx! {
                article { key: "{item.product_id}-{item.variant_id}", class: "item-carrito",
                    Link {
                        to: Route::Product { slug: item.slug.clone() },
                        class: "item-imagen hornacina",
                        aria_label: "Ver {item.name}",
                        img { src: "{item.image}", alt: "{item.name}", loading: "lazy" }
                    }
                    div { class: "item-cuerpo",
                        div { class: "item-fila",
                            div { class: "item-datos",
                                Link {
                                    to: Route::Product { slug: item.slug.clone() },
                                    class: "item-nombre",
                                    "{item.name}"
                                }
                                p { class: "item-variante", "Talla: {item.variant_name}" }
                                p { class: "item-unitario", "{unitario} por pieza" }
                            }
                            p { class: "item-total", "{subtotal_linea}" }
                        }
                        div { class: "item-acciones",
                            Cantidad {
                                valor: item.quantity,
                                minimo: 1,
                                maximo: item.stock.max(1),
                                etiqueta: format!("Cantidad de {} en talla {}", item_cantidad.name, item_cantidad.variant_name),
                                on_cambio: move |n| {
                                    cart.cambiar_cantidad(&item_cantidad.product_id, &item_cantidad.variant_id, n);
                                },
                            }
                            button {
                                r#type: "button",
                                class: "quitar",
                                aria_label: "{aria_quitar}",
                                onclick: move |_| {
                                    cart.quitar(&item_quitar.product_id, &item_quitar.variant_id);
                                },
                                "Quitar"
                            }
                        }
                    }
                }
            }
        })
        .collect();

    let cantidad_total = cart.cantidad_total();
    let piezas_txt = if cantidad_total == 1 { "pieza" } else { "piezas" };
    let intro_carrito = if cantidad_total == 1 {
        "1 pieza lista para tu ceremonia.".to_string()
    } else {
        format!("{cantidad_total} piezas listas para tu ceremonia.")
    };
    let codigo_actual = cart.codigo();
    let descuento = cart.descuento_aplicado();
    let total = cart.total_estimado_cents();
    let descuento_texto = api::precio(descuento);
    let total_texto = api::precio(total);
    let subtotal_texto = api::precio(subtotal);
    let umbral_texto = umbral
        .filter(|m| *m > 0)
        .map(|m| format!(" Envío gratis desde {}.", api::precio(m)))
        .unwrap_or_default();
    let titulo_pestana = format!("Tu carrito ({cantidad_total}) · Homerito's Pingos");

    rsx! {
        document::Title { "{titulo_pestana}" }

        div { class: "pagina-carrito",
            header { class: "wrap carrito-cabeza",
                h1 { class: "carrito-titulo", "Tu carrito" }
                p { class: "carrito-intro", "{intro_carrito}" }
            }

            div { class: "wrap carrito-grid",
                section { class: "carrito-lista", aria_label: "Piezas en tu carrito",
                    {filas.into_iter()}
                }

                aside { class: "resumen-carrito", aria_label: "Resumen de tu compra",
                    h2 { class: "resumen-titulo", "Resumen" }

                    if umbral.is_some() {
                        div { class: "envio-gratis",
                            p {
                                class: if porcentaje >= 100 { "envio-gratis-texto envio-gratis-texto--listo" } else { "envio-gratis-texto" },
                                "{texto_envio}"
                            }
                            div {
                                class: "progreso",
                                role: "progressbar",
                                aria_valuemin: "0",
                                aria_valuemax: "100",
                                aria_valuenow: "{porcentaje}",
                                aria_label: "Progreso para envío gratis",
                                span { style: "width: {porcentaje}%" }
                            }
                        }
                    }

                    div { class: "resumen-fila",
                        span { "Subtotal ({cantidad_total} {piezas_txt})" }
                        span { "{subtotal_texto}" }
                    }

                    if descuento > 0 {
                        div { class: "resumen-fila resumen-fila--descuento",
                            span { "Descuento ({codigo_actual})" }
                            button {
                                r#type: "button",
                                class: "resumen-quitar",
                                aria_label: "Quitar código de descuento",
                                onclick: move |_| {
                                    cart.codigo_sig.set(String::new());
                                    cart.descuento_sig.set(0);
                                    msg_descuento.set(String::new());
                                    msg_error.set(false);
                                },
                                "Quitar"
                            }
                            span { "−{descuento_texto}" }
                        }
                    }

                    if codigo_actual.is_empty() {
                        form {
                            class: "descuento-form",
                            onsubmit: move |e| {
                                e.prevent_default();
                                if aplicando() {
                                    return;
                                }
                                let codigo = codigo_input().trim().to_uppercase();
                                if codigo.is_empty() {
                                    return;
                                }
                                aplicando.set(true);
                                msg_descuento.set(String::new());
                                msg_error.set(false);
                                let subtotal_actual = subtotal;
                                spawn(async move {
                                    match api::validar_descuento(&codigo, subtotal_actual).await {
                                        Ok(respuesta) if respuesta.valid => {
                                            cart.codigo_sig.set(respuesta.code.clone());
                                            cart.descuento_sig.set(respuesta.discount_cents);
                                            msg_error.set(false);
                                            msg_descuento.set(format!(
                                                "Código aplicado. Ahorras {}.",
                                                api::precio(respuesta.discount_cents)
                                            ));
                                            codigo_input.set(String::new());
                                        }
                                        Ok(respuesta) => {
                                            msg_error.set(true);
                                            msg_descuento.set(respuesta.message.unwrap_or_else(|| {
                                                "Ese código no es válido o ya expiró.".to_string()
                                            }));
                                        }
                                        Err(falla) => {
                                            msg_error.set(true);
                                            msg_descuento.set(falla.message);
                                        }
                                    }
                                    aplicando.set(false);
                                });
                            },
                            label { class: "descuento-campo",
                                span { class: "descuento-etiqueta", "Código de descuento" }
                                input {
                                    class: "campo",
                                    r#type: "text",
                                    name: "discount",
                                    placeholder: "Ej. BAUTIZO10",
                                    value: "{codigo_input()}",
                                    autocomplete: "off",
                                    oninput: move |e| codigo_input.set(e.value()),
                                }
                            }
                            button {
                                r#type: "submit",
                                class: "btn btn-linea-oscura descuento-btn",
                                disabled: aplicando(),
                                if aplicando() { "Aplicando…" } else { "Aplicar" }
                            }
                        }
                    }

                    if !msg_descuento().is_empty() {
                        p {
                            class: if msg_error() { "descuento-msg descuento-msg--error" } else { "descuento-msg descuento-msg--ok" },
                            role: if msg_error() { "alert" } else { "status" },
                            "{msg_descuento()}"
                        }
                    }

                    div { class: "resumen-fila resumen-fila--total",
                        span { "Total estimado" }
                        span { "{total_texto}" }
                    }
                    p { class: "resumen-nota",
                        "El costo de envío se elige en el checkout. Precios en pesos mexicanos.{umbral_texto}"
                    }

                    Link { to: Route::Checkout {}, class: "btn btn-primary btn--bloque", "Ir al checkout" }
                    Link { to: Route::Catalog {}, class: "enlace resumen-seguir", "Seguir viendo piezas" }
                }
            }
        }
    }
}
