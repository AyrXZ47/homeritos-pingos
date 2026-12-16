//! Catálogo: búsqueda, filtros por categoría, orden y grid responsive.

use dioxus::prelude::*;

use crate::api;
use crate::components::{ProductCard, SkeletonPiezas};
use crate::Route;

#[component]
pub fn Catalog() -> Element {
    rsx! { CatalogVista { categoria: None } }
}

#[component]
pub fn CatalogCategory(category: String) -> Element {
    rsx! { CatalogVista { key: "{category}", categoria: Some(category) } }
}

#[component]
fn CatalogVista(categoria: Option<String>) -> Element {
    let store = api::use_store();
    let mut busqueda = api::use_busqueda();
    let mut orden = use_signal(|| "featured".to_string());
    let mut reintento = use_signal(|| 0u32);

    let categorias = use_resource(|| async move { api::obtener_categorias().await });

    let categoria_busqueda = categoria.clone();
    let productos = use_resource(move || {
        let _ = reintento();
        let termino = busqueda();
        let orden_actual = orden();
        let categoria_actual = categoria_busqueda.clone();
        async move {
            api::listar_productos(
                categoria_actual.as_deref(),
                &termino,
                &orden_actual,
                false,
                48,
                0,
            )
            .await
        }
    });

    let estado_categorias = (*categorias.read_unchecked()).clone();
    let estado_productos = (*productos.read_unchecked()).clone();
    let categoria_actual = categoria.clone().unwrap_or_default();

    let lista_categorias = estado_categorias
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .map(|r| r.items.clone())
        .unwrap_or_default();
    let categoria_nombre = lista_categorias
        .iter()
        .find(|c| c.slug == categoria_actual)
        .map(|c| c.name.clone());
    let categoria_descripcion = lista_categorias
        .iter()
        .find(|c| c.slug == categoria_actual)
        .and_then(|c| c.description.clone())
        .filter(|d| !d.trim().is_empty());

    let titulo = categoria_nombre.clone().unwrap_or_else(|| "Catálogo".to_string());
    let titulo_pestana = format!("{titulo} · Homerito's Pingos");
    let intro = categoria_descripcion.unwrap_or_else(|| {
        "Ropones de bautizo, piezas de Niño Dios y accesorios hechos a mano en Loreto, Zacatecas."
            .to_string()
    });

    let termino_actual = busqueda();
    let termino_limpio = termino_actual.trim().to_string();
    let hay_filtro = !termino_limpio.is_empty() || !categoria_actual.is_empty();

    rsx! {
        document::Title { "{titulo_pestana}" }

        div { class: "pagina-catalogo",
            header { class: "wrap catalogo-cabeza",
                h1 { class: "catalogo-titulo", "{titulo}" }
                p { class: "catalogo-intro", "{intro}" }
            }

            div { class: "wrap",
                div { class: "catalogo-controles",
                    div { class: "chips", role: "navigation", aria_label: "Categorías del catálogo",
                        Link {
                            to: Route::Catalog {},
                            class: if categoria_actual.is_empty() { "chip chip--activo" } else { "chip" },
                            aria_current: if categoria_actual.is_empty() { "page" } else { "false" },
                            onclick: move |_| busqueda.set(String::new()),
                            "Todas"
                        }
                        for cat in lista_categorias.iter() {
                            Link {
                                key: "{cat.id}",
                                to: Route::CatalogCategory { category: cat.slug.clone() },
                                class: if cat.slug == categoria_actual { "chip chip--activo" } else { "chip" },
                                aria_current: if cat.slug == categoria_actual { "page" } else { "false" },
                                onclick: move |_| busqueda.set(String::new()),
                                "{cat.name}"
                            }
                        }
                    }

                    div { class: "catalogo-barra",
                        label { class: "buscador-catalogo",
                            span { class: "sr-only", "Buscar piezas" }
                            span { class: "buscador-lupa", aria_hidden: "true",
                                svg {
                                    view_box: "0 0 24 24",
                                    width: "20",
                                    height: "20",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "1.7",
                                    stroke_linecap: "round",
                                    circle { cx: "11", cy: "11", r: "6.5" }
                                    line { x1: "16", y1: "16", x2: "20.5", y2: "20.5" }
                                }
                            }
                            input {
                                class: "campo buscador-campo",
                                r#type: "search",
                                name: "q",
                                placeholder: "Buscar por nombre o detalle…",
                                value: "{termino_actual}",
                                autocomplete: "off",
                                oninput: move |e| busqueda.set(e.value()),
                            }
                            if !termino_actual.is_empty() {
                                button {
                                    r#type: "button",
                                    class: "buscador-limpiar",
                                    aria_label: "Limpiar búsqueda",
                                    onclick: move |_| busqueda.set(String::new()),
                                    "Limpiar"
                                }
                            }
                        }

                        label { class: "orden",
                            span { class: "orden-etiqueta", "Ordenar" }
                            select {
                                class: "campo campo--select",
                                value: "{orden()}",
                                onchange: move |e| orden.set(e.value()),
                                option { value: "featured", selected: orden() == "featured", "Destacados" }
                                option { value: "newest", selected: orden() == "newest", "Novedades" }
                                option { value: "price_asc", selected: orden() == "price_asc", "Precio: menor a mayor" }
                                option { value: "price_desc", selected: orden() == "price_desc", "Precio: mayor a menor" }
                                option { value: "name", selected: orden() == "name", "Nombre" }
                            }
                        }
                    }
                }

                div { class: "catalogo-conteo", aria_live: "polite",
                    {match &estado_productos {
                        None => rsx! { "Buscando piezas…" },
                        Some(Ok(pagina)) => {
                            let total = pagina.total.max(pagina.items.len() as i64);
                            let piezas = if total == 1 { "pieza" } else { "piezas" };
                            let sufijo = if termino_limpio.is_empty() {
                                String::new()
                            } else {
                                format!(" para “{termino_limpio}”")
                            };
                            rsx! { "{total} {piezas}{sufijo}" }
                        }
                        Some(Err(_)) => rsx! { "No se pudo cargar el catálogo" },
                    }}
                }

                {match estado_productos {
                    None => rsx! {
                        div { class: "piezas catalogo-grid", aria_busy: "true", aria_label: "Cargando catálogo",
                            SkeletonPiezas { cantidad: 6 }
                        }
                    },
                    Some(Ok(pagina)) if pagina.items.is_empty() => rsx! {
                        div { class: "estado-vacio estado-vacio--pagina",
                            div { class: "estado-arco", aria_hidden: "true" }
                            h2 { class: "estado-titulo",
                                if hay_filtro { "No encontramos piezas con ese filtro" } else { "El catálogo está tomando forma" }
                            }
                            p { class: "estado-texto",
                                if hay_filtro {
                                    "Prueba con otra palabra o revisa todas las piezas. Si buscas algo especial, pregúntanos por WhatsApp: quizá tengamos algo parecido en el taller."
                                } else {
                                    "Muy pronto publicaremos los ropones y piezas disponibles. Escríbenos por WhatsApp y te compartimos lo que tenemos."
                                }
                            }
                            div { class: "estado-acciones",
                                Link {
                                    to: Route::Catalog {},
                                    class: "btn btn-primary",
                                    onclick: move |_| busqueda.set(String::new()),
                                    "Ver todo el catálogo"
                                }
                                a {
                                    class: "btn btn-linea-oscura",
                                    href: store.whatsapp_url(Some("Hola, busco una pieza en particular.")),
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "Preguntar por WhatsApp"
                                }
                            }
                        }
                    },
                    Some(Ok(pagina)) => rsx! {
                        div { class: "piezas catalogo-grid",
                            for producto in pagina.items.into_iter() {
                                div { class: "pieza-celda", key: "{producto.id}",
                                    ProductCard { product: producto }
                                }
                            }
                        }
                    },
                    Some(Err(falla)) => rsx! {
                        div { class: "estado-error estado-error--pagina",
                            p { class: "estado-error-texto", "{falla.message}" }
                            button {
                                r#type: "button",
                                class: "btn btn-linea-oscura",
                                onclick: move |_| reintento += 1,
                                "Reintentar"
                            }
                        }
                    },
                }}
            }
        }
    }
}
