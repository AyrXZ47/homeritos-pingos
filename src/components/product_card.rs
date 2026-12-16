//! Tarjeta editorial de producto: hornacina en arco, nombre y precio.

use dioxus::prelude::*;

use crate::api::{self, Product};
use crate::Route;

#[component]
pub fn ProductCard(product: Product) -> Element {
    let precio = product.precio_desde();
    let variacion_precios = if product.variants.is_empty() {
        None
    } else {
        let valores: Vec<i64> = product
            .variants
            .iter()
            .map(|v| v.price_cents.unwrap_or(product.price_cents))
            .collect();
        let minimo = valores.iter().min().copied();
        let maximo = valores.iter().max().copied();
        Some(minimo != maximo)
    };
    let desde = matches!(variacion_precios, Some(true));
    let comparativo = product
        .compare_at_price_cents
        .filter(|c| *c > precio);
    let imagen = product.img_principal();
    let nombre = product.name.clone();
    let categoria = product.category_name.clone().unwrap_or_default();
    let disponible = product.disponible();
    let etiqueta_precio = if desde {
        format!("Desde {}", api::precio(precio))
    } else {
        api::precio(precio)
    };

    rsx! {
        Link {
            to: Route::Product { slug: product.slug.clone() },
            class: "pieza",
            figure { class: "pieza-figura",
                div { class: "hornacina hornacina--pieza",
                    img {
                        src: "{imagen}",
                        alt: "{nombre}",
                        loading: "lazy",
                        width: "600",
                        height: "750",
                    }
                    if !disponible {
                        span { class: "pieza-agotada", "Agotada por ahora" }
                    }
                }
            }
            div { class: "pieza-datos",
                if !categoria.is_empty() {
                    span { class: "pieza-cat", "{categoria}" }
                }
                h3 { class: "pieza-nombre", "{nombre}" }
                p { class: "pieza-precio",
                    span { class: "pieza-precio-actual", "{etiqueta_precio}" }
                    if let Some(antes) = comparativo {
                        span { class: "precio-tachado", "{api::precio(antes)}" }
                    }
                }
            }
        }
    }
}
