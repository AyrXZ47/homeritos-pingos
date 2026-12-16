//! Políticas de la tienda: envíos, devoluciones, privacidad y términos.

use dioxus::prelude::*;

use crate::api;

#[component]
fn SeccionPolitica(
    id: String,
    titulo: String,
    contenido: Option<String>,
    whatsapp: String,
) -> Element {
    let parrafos: Vec<String> = contenido
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    rsx! {
        section { class: "politica-seccion", id: "{id}",
            h2 { class: "politica-titulo", "{titulo}" }
            if parrafos.is_empty() {
                p { class: "politica-parrafo",
                    "Aún no hemos publicado esta política en el sitio. Escríbenos por WhatsApp y te compartimos los detalles por escrito."
                }
                a {
                    class: "enlace",
                    href: "{whatsapp}",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "Preguntar por WhatsApp"
                }
            } else {
                for (i, parrafo) in parrafos.into_iter().enumerate() {
                    p { class: "politica-parrafo", key: "{i}", "{parrafo}" }
                }
            }
        }
    }
}

#[component]
pub fn Politicas() -> Element {
    let store = api::use_store();
    let whatsapp = store.whatsapp_url(Some("Hola, tengo una duda sobre las políticas de la tienda."));
    let politicas = store.policies.clone();

    rsx! {
        document::Title { "Políticas · Homerito's Pingos" }

        div { class: "pagina-politicas",
            header { class: "wrap politicas-cabeza",
                h1 { class: "politicas-titulo", "Políticas de la tienda" }
                p { class: "politicas-intro",
                    "Aquí explicamos cómo enviamos, qué pasa con cambios y devoluciones, y cómo cuidamos tus datos. Si tienes una duda que no está resuelta, escríbenos por WhatsApp."
                }
                nav { class: "politicas-indice", aria_label: "Secciones de políticas",
                    a { href: "#envios", "Envíos" }
                    a { href: "#devoluciones", "Devoluciones y cambios" }
                    a { href: "#privacidad", "Aviso de privacidad" }
                    a { href: "#terminos", "Términos y condiciones" }
                }
            }

            div { class: "wrap politicas-cuerpo",
                SeccionPolitica {
                    id: "envios".to_string(),
                    titulo: "Envíos".to_string(),
                    contenido: politicas.shipping.clone(),
                    whatsapp: whatsapp.clone(),
                }
                SeccionPolitica {
                    id: "devoluciones".to_string(),
                    titulo: "Devoluciones y cambios".to_string(),
                    contenido: politicas.returns.clone(),
                    whatsapp: whatsapp.clone(),
                }
                SeccionPolitica {
                    id: "privacidad".to_string(),
                    titulo: "Aviso de privacidad".to_string(),
                    contenido: politicas.privacy.clone(),
                    whatsapp: whatsapp.clone(),
                }
                SeccionPolitica {
                    id: "terminos".to_string(),
                    titulo: "Términos y condiciones".to_string(),
                    contenido: politicas.terms.clone(),
                    whatsapp: whatsapp.clone(),
                }

                div { class: "politicas-ayuda",
                    p { class: "politica-parrafo",
                        "¿Tienes dudas sobre tu pedido o sobre estas políticas? Escríbenos y te respondemos personalmente."
                    }
                    a {
                        class: "btn btn-linea-oscura",
                        href: "{whatsapp}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "Escribir por WhatsApp"
                    }
                }
            }
        }
    }
}
