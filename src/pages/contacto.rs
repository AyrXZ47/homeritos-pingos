//! Contacto: canales directos del taller y ubicación.

use dioxus::prelude::*;

use crate::api;
use crate::assets;
use crate::Route;

#[component]
pub fn Contacto() -> Element {
    let store = api::use_store();
    let whatsapp = store.whatsapp_url(Some(
        "Hola, me gustaría información sobre los ropones de bautizo.",
    ));
    let correo = store.correo();
    let telefono = store.telefono();

    rsx! {
        document::Title { "Contacto · Homerito's Pingos" }

        div { class: "pagina-contacto",
            header { class: "wrap contacto-cabeza",
                h1 { class: "contacto-titulo", "Hablemos de tu ceremonia." }
                p { class: "contacto-intro",
                    "La atención es personal: te responde el taller. Escríbenos por WhatsApp o Facebook y cuéntanos qué pieza buscas, para cuándo la necesitas y la talla."
                }
            }

            div { class: "wrap contacto-grid",
                section { class: "contacto-canales", aria_label: "Canales de contacto",
                    a {
                        class: "contacto-canal contacto-canal--wa",
                        href: "{whatsapp}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        span { class: "contacto-canal-etiqueta", "WhatsApp" }
                        span { class: "contacto-canal-valor", "Escribir al taller" }
                        span { class: "contacto-canal-nota", "La forma más rápida de cotar una pieza o resolver dudas." }
                    }
                    a {
                        class: "contacto-canal",
                        href: store.facebook_url(),
                        target: "_blank",
                        rel: "noopener noreferrer",
                        span { class: "contacto-canal-etiqueta", "Facebook" }
                        span { class: "contacto-canal-valor", "Homerito's Pingos" }
                        span { class: "contacto-canal-nota", "Puedes ver publicaciones y escribirnos por mensaje." }
                    }
                    if let Some(ref correo_tienda) = correo {
                        a {
                            class: "contacto-canal",
                            href: "mailto:{correo_tienda}",
                            span { class: "contacto-canal-etiqueta", "Correo" }
                            span { class: "contacto-canal-valor", "{correo_tienda}" }
                            span { class: "contacto-canal-nota", "Para pedidos, facturas o dudas de un pedido existente." }
                        }
                    }
                    if let Some(ref tel) = telefono {
                        a {
                            class: "contacto-canal",
                            href: "tel:{tel}",
                            span { class: "contacto-canal-etiqueta", "Teléfono" }
                            span { class: "contacto-canal-valor", "{tel}" }
                        }
                    }
                    div { class: "contacto-canal contacto-canal--direccion",
                        span { class: "contacto-canal-etiqueta", "Dirección" }
                        span { class: "contacto-canal-valor", "{store.direccion()}" }
                        span { class: "contacto-canal-nota",
                            "Escríbenos por WhatsApp antes de visitarnos para coordinar tu atención."
                        }
                    }
                }

                figure { class: "contacto-figura",
                    div { class: "hornacina hornacina--contacto",
                        img {
                            src: assets::CLIENTE_2,
                            alt: "Mamá y papá cargando a su bebé con ropón blanco de encaje frente a la iglesia",
                            loading: "lazy",
                        }
                    }
                    figcaption { class: "contacto-pie",
                        "Cada pieza se conversa con calma: talla, tela, encaje y fecha de la ceremonia."
                    }
                }
            }

            div { class: "wrap contacto-extra",
                hr { class: "filete" }
                div { class: "contacto-extra-fila",
                    div {
                        h2 { class: "contacto-extra-titulo", "¿Ya hiciste un pedido?" }
                        p { class: "contacto-extra-texto",
                            "Consulta el estado del pago, la preparación y la guía de envío con tu número de pedido y correo."
                        }
                    }
                    Link { to: Route::Seguimiento {}, class: "btn btn-linea-oscura", "Ir a seguimiento" }
                }
            }
        }
    }
}
