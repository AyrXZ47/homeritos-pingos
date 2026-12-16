//! Seguimiento público de un pedido con número y correo.

use dioxus::prelude::*;

use crate::api;
use crate::components::{ChipEstado, ResumenPedido};
use crate::Route;

fn correo_valido(correo: &str) -> bool {
    let correo = correo.trim();
    if correo.is_empty() || correo.chars().any(|c| c.is_whitespace()) {
        return false;
    }
    let mut partes = correo.split('@');
    let Some(usuario) = partes.next() else {
        return false;
    };
    let Some(dominio) = partes.next() else {
        return false;
    };
    partes.next().is_none() && !usuario.is_empty() && dominio.contains('.') && dominio.len() >= 3
}

#[component]
pub fn Seguimiento() -> Element {
    let store = api::use_store();
    let mut numero = use_signal(String::new);
    let mut correo = use_signal(String::new);
    let mut buscando = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut resultado = use_signal(|| None::<api::PedidoPublico>);

    let enviando = buscando();
    let mensaje_error = error();

    let enlace_whatsapp = store.whatsapp_url(Some(
        "Hola, quiero consultar el estado de mi pedido.",
    ));
    let whatsapp_none = store.whatsapp_url(None);

    let formulario = rsx! {
        header { class: "wrap seguimiento-cabeza",
            h1 { class: "seguimiento-titulo", "Seguimiento de tu pedido" }
            p { class: "seguimiento-intro",
                "Escribe tu número de pedido y el correo con el que compraste. Te mostramos el estado del pago, la preparación y la guía de envío si ya salió del taller."
            }
        }
        div { class: "wrap seguimiento-estrecho",
            form {
                class: "seguimiento-form",
                novalidate: true,
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    if buscando() {
                        return;
                    }
                    let num = numero().trim().to_string();
                    let mail = correo().trim().to_string();
                    if num.is_empty() {
                        error.set("Escribe tu número de pedido, por ejemplo HP-2026-0001.".to_string());
                        return;
                    }
                    if !correo_valido(&mail) {
                        error.set("Escribe el correo con el que hiciste tu compra.".to_string());
                        return;
                    }
                    error.set(String::new());
                    buscando.set(true);
                    spawn(async move {
                        match api::rastrear_pedido(&num, &mail).await {
                            Ok(pedido) => {
                                resultado.set(Some(pedido));
                            }
                            Err(falla) => {
                                resultado.set(None);
                                if falla.es_no_encontrado() {
                                    error.set(
                                        "No encontramos un pedido con esos datos. Revisa el número de pedido y que el correo sea el mismo del checkout.".to_string()
                                    );
                                } else {
                                    error.set(falla.message);
                                }
                            }
                        }
                        buscando.set(false);
                    });
                },
                div { class: "campos campos--2",
                    label { class: "campo-grupo",
                        span { class: "campo-etiqueta", "Número de pedido" }
                        input {
                            class: "campo",
                            r#type: "text",
                            name: "order_number",
                            placeholder: "HP-2026-0001",
                            autocomplete: "off",
                            value: "{numero()}",
                            oninput: move |e| numero.set(e.value()),
                        }
                    }
                    label { class: "campo-grupo",
                        span { class: "campo-etiqueta", "Correo electrónico" }
                        input {
                            class: "campo",
                            r#type: "email",
                            name: "email",
                            placeholder: "tu@correo.mx",
                            autocomplete: "email",
                            value: "{correo()}",
                            oninput: move |e| correo.set(e.value()),
                        }
                    }
                }
                if !mensaje_error.is_empty() {
                    div { class: "alerta-error", role: "alert",
                        p { class: "alerta-error-texto", "{mensaje_error}" }
                    }
                }
                div { class: "seguimiento-acciones",
                    button {
                        r#type: "submit",
                        class: "btn btn-primary",
                        disabled: enviando,
                        if enviando { "Buscando pedido…" } else { "Buscar mi pedido" }
                    }
                    a {
                        class: "btn btn-linea-oscura",
                        href: "{enlace_whatsapp}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "Preguntar por WhatsApp"
                    }
                }
            }
            p { class: "seguimiento-nota",
                "¿Aún no tienes pedido? "
                Link { to: Route::Catalog {}, class: "enlace", "Mira el catálogo" }
                "."
            }
        }
    };

    let titulo = "Seguimiento de pedido · Homerito's Pingos";

    if let Some(pedido) = resultado() {
        let numero_pedido = pedido.order_number.clone();
        return rsx! {
            document::Title { "{titulo}" }
            div { class: "pagina-seguimiento",
                header { class: "wrap seguimiento-cabeza",
                    h1 { class: "seguimiento-titulo", "Pedido {numero_pedido}" }
                    p { class: "seguimiento-intro",
                        "Este es el estado más reciente de tu pedido."
                    }
                }
                div { class: "wrap seguimiento-estrecho",
                    div { class: "seguimiento-barra",
                        ChipEstado { status: pedido.status.clone() }
                        button {
                            r#type: "button",
                            class: "enlace enlace--boton",
                            onclick: move |_| {
                                resultado.set(None);
                                error.set(String::new());
                            },
                            "Buscar otro pedido"
                        }
                    }
                    ResumenPedido { pedido: pedido.clone() }
                    div { class: "seguimiento-ayuda",
                        p { class: "seguimiento-nota",
                            "¿Algo no coincide o tienes dudas de tu entrega? Escríbenos por WhatsApp con tu número de pedido."
                        }
                        a {
                            class: "btn btn-linea-oscura",
                            href: "{whatsapp_none}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "Escribir al taller por WhatsApp"
                        }
                    }
                }
            }
        };
    }

    rsx! {
        document::Title { "{titulo}" }
        div { class: "pagina-seguimiento", {formulario} }
    }
}
