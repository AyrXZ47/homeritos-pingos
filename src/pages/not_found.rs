//! Página no encontrada.

use dioxus::prelude::*;

use crate::Route;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let ruta = segments.join("/");
    rsx! {
        document::Title { "Página no encontrada · Homerito's Pingos" }
        div { class: "pagina-404",
            div { class: "wrap estado-vacio estado-vacio--pagina",
                div { class: "estado-arco", aria_hidden: "true" }
                h1 { class: "estado-titulo", "No encontramos esta página" }
                p { class: "estado-texto",
                    if ruta.is_empty() {
                        "Puede que el enlace haya cambiado. Vuelve al inicio o revisa el catálogo."
                    } else {
                        "La dirección /{ruta} no existe o cambió de lugar. Vuelve al inicio o revisa el catálogo."
                    }
                }
                div { class: "estado-acciones",
                    Link { to: Route::Home {}, class: "btn btn-primary", "Ir al inicio" }
                    Link { to: Route::Catalog {}, class: "btn btn-linea-oscura", "Ver el catálogo" }
                }
            }
        }
    }
}
