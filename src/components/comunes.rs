//! Piezas pequeñas reutilizables: selector de cantidad y esqueletos de carga.

use dioxus::prelude::*;

/// Selector de cantidad accesible con botones de menos y más.
#[component]
pub fn Cantidad(
    valor: i64,
    #[props(default = 1)] minimo: i64,
    maximo: i64,
    etiqueta: String,
    on_cambio: EventHandler<i64>,
) -> Element {
    let tope = if maximo > 0 { maximo } else { minimo };
    let puede_bajar = valor > minimo;
    let puede_subir = valor < tope;
    rsx! {
        div { class: "cantidad", role: "group", aria_label: "{etiqueta}",
            button {
                r#type: "button",
                class: "cantidad-btn",
                aria_label: "Disminuir cantidad",
                disabled: !puede_bajar,
                onclick: move |_| {
                    if puede_bajar {
                        on_cambio.call((valor - 1).max(minimo));
                    }
                },
                "−"
            }
            span { class: "cantidad-valor", aria_live: "polite", "{valor}" }
            button {
                r#type: "button",
                class: "cantidad-btn",
                aria_label: "Aumentar cantidad",
                disabled: !puede_subir,
                onclick: move |_| {
                    if puede_subir {
                        on_cambio.call((valor + 1).min(tope));
                    }
                },
                "+"
            }
        }
    }
}

/// Esqueleto de una tarjeta de producto en 4:5.
#[component]
pub fn SkeletonPieza() -> Element {
    rsx! {
        div { class: "pieza pieza--esqueleto", aria_hidden: "true",
            div { class: "hornacina hornacina--pieza esqueleto" }
            div { class: "esqueleto esqueleto--linea", style: "width: 34%" }
            div { class: "esqueleto esqueleto--linea esqueleto--alta", style: "width: 78%" }
            div { class: "esqueleto esqueleto--linea", style: "width: 42%" }
        }
    }
}

#[component]
pub fn SkeletonPiezas(cantidad: usize) -> Element {
    rsx! {
        for i in 0..cantidad {
            SkeletonPieza { key: "{i}" }
        }
    }
}
