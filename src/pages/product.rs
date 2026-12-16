//! Detalle de producto: galería en hornacina, variantes con stock, compra,
//! acordeones, consulta por WhatsApp y piezas relacionadas.

use dioxus::prelude::*;

use crate::api::{self, Product as Producto};
use crate::cart::{self, CartItem};
use crate::components::{Cantidad, ProductCard};
use crate::Route;

#[component]
pub fn Product(slug: String) -> Element {
    let mut reintento = use_signal(|| 0u32);
    let producto = use_resource(move || {
        let _ = reintento();
        let slug_actual = slug.clone();
        async move { api::obtener_producto(&slug_actual).await }
    });

    let estado = (*producto.read_unchecked()).clone();

    rsx! {
        {match estado {
            None => rsx! { DetalleEsqueleto {} },
            Some(Ok(detalle)) => rsx! { DetalleProducto { key: "{detalle.id}", product: detalle } },
            Some(Err(falla)) if falla.es_no_encontrado() => rsx! { PiezaNoEncontrada {} },
            Some(Err(falla)) => rsx! {
                document::Title { "Catálogo · Homerito's Pingos" }
                div { class: "wrap estado-error estado-error--pagina",
                    p { class: "estado-error-texto", "{falla.message}" }
                    div { class: "estado-acciones",
                        button {
                            r#type: "button",
                            class: "btn btn-primary",
                            onclick: move |_| reintento += 1,
                            "Reintentar"
                        }
                        Link { to: Route::Catalog {}, class: "btn btn-linea-oscura", "Volver al catálogo" }
                    }
                }
            },
        }}
    }
}

#[component]
fn DetalleEsqueleto() -> Element {
    rsx! {
        div { class: "wrap producto-grid producto-grid--esqueleto", aria_busy: "true", aria_label: "Cargando pieza",
            div { class: "hornacina hornacina--producto esqueleto" }
            div { class: "producto-esqueleto-info",
                div { class: "esqueleto esqueleto--linea", style: "width: 30%" }
                div { class: "esqueleto esqueleto--linea esqueleto--alta", style: "width: 80%" }
                div { class: "esqueleto esqueleto--linea", style: "width: 65%" }
                div { class: "esqueleto esqueleto--linea", style: "width: 55%" }
                div { class: "esqueleto esqueleto--linea esqueleto--precio", style: "width: 38%" }
                div { class: "esqueleto esqueleto--boton" }
            }
        }
    }
}

#[component]
fn PiezaNoEncontrada() -> Element {
    let store = api::use_store();
    rsx! {
        document::Title { "Pieza no encontrada · Homerito's Pingos" }
        div { class: "wrap estado-vacio estado-vacio--pagina",
            div { class: "estado-arco", aria_hidden: "true" }
            h1 { class: "estado-titulo", "No encontramos esta pieza" }
            p { class: "estado-texto",
                "Puede que ya no esté publicada o que el enlace haya cambiado. Revisa el catálogo o pregúntanos por WhatsApp: con gusto te decimos si la tenemos o si podemos hacerla."
            }
            div { class: "estado-acciones",
                Link { to: Route::Catalog {}, class: "btn btn-primary", "Ver el catálogo" }
                a {
                    class: "btn btn-linea-oscura",
                    href: store.whatsapp_url(Some("Hola, busco una pieza que no encontré en el catálogo.")),
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "Preguntar por WhatsApp"
                }
            }
        }
    }
}

#[component]
fn DetalleProducto(product: Producto) -> Element {
    let store = api::use_store();
    let cart = cart::use_cart();

    let mut seleccion = use_signal(|| {
        product
            .variants
            .iter()
            .position(|v| v.stock > 0)
            .unwrap_or(0)
    });
    let mut cantidad = use_signal(|| 1i64);
    let mut imagen_actual = use_signal(|| 0usize);
    let mut agregado = use_signal(|| false);

    let imagenes = product.imagenes();
    let indice_imagen = imagen_actual().min(imagenes.len().saturating_sub(1));
    let imagen_principal = imagenes
        .get(indice_imagen)
        .cloned()
        .unwrap_or_else(|| product.img_principal());

    let indice_variante = seleccion()
        .min(product.variants.len().saturating_sub(1));
    let variante_sel = product.variants.get(indice_variante).cloned();
    let (variant_id, variant_name, precio_unidad, stock_sel) = match &variante_sel {
        Some(v) => (
            v.id.clone(),
            v.name.clone(),
            v.price_cents.unwrap_or(product.price_cents),
            v.stock,
        ),
        None => (
            String::new(),
            "Talla única".to_string(),
            product.price_cents,
            product.stock,
        ),
    };
    let comparativo = if variante_sel
        .as_ref()
        .map(|v| v.price_cents.is_none())
        .unwrap_or(true)
    {
        product.compare_at_price_cents.filter(|c| *c > precio_unidad)
    } else {
        None
    };
    let agotado = stock_sel <= 0;
    let cantidad_max = stock_sel.max(1);
    let cantidad_actual = cantidad().clamp(1, cantidad_max);

    let disponibilidad = if stock_sel <= 0 {
        "Agotada por ahora".to_string()
    } else if stock_sel == 1 {
        "Última pieza disponible".to_string()
    } else if stock_sel <= 3 {
        format!("Últimas {stock_sel} piezas")
    } else {
        format!("En existencia: {stock_sel} piezas")
    };

    let item_carrito = CartItem {
        product_id: product.id.clone(),
        variant_id: variant_id.clone(),
        slug: product.slug.clone(),
        name: product.name.clone(),
        variant_name: variant_name.clone(),
        price_cents: precio_unidad,
        image: imagenes.first().cloned().unwrap_or_default(),
        quantity: cantidad_actual,
        stock: stock_sel,
    };
    let item_principal = item_carrito.clone();
    let item_barra = item_carrito.clone();

    let texto_whatsapp = format!(
        "Hola, me interesa {} ({}). ¿Me pueden ayudar con mi pedido?",
        product.name, variant_name
    );
    let enlace_whatsapp = store.whatsapp_url(Some(&texto_whatsapp));
    let texto_envios = api::resumen_envios(&store);

    let titulo_pestana = format!("{} · Homerito's Pingos", product.name);
    let descripcion = product
        .description
        .clone()
        .filter(|d| !d.trim().is_empty());
    let historia = product.story.clone().filter(|s| !s.trim().is_empty());
    let categoria_nombre = product
        .category_name
        .clone()
        .filter(|c| !c.trim().is_empty());
    let categoria_slug = product.category_slug.clone();
    let descuento = product.descuento_porcentaje();
    let mostrar_iva = store.tax_included;
    let sin_variantes = product.variants.is_empty();
    let variantes = product.variants.clone();
    let agotado_base = agotado;

    rsx! {
        document::Title { "{titulo_pestana}" }

        div { class: "pagina-producto",
            div { class: "wrap",
                nav { class: "migas", aria_label: "Ruta de navegación",
                    Link { to: Route::Catalog {}, class: "miga-enlace", "Catálogo" }
                    span { class: "miga-sep", aria_hidden: "true", "/" }
                    if let Some(ref nombre_cat) = categoria_nombre {
                        Link {
                            to: Route::CatalogCategory { category: categoria_slug.clone().unwrap_or_default() },
                            class: "miga-enlace",
                            "{nombre_cat}"
                        }
                        span { class: "miga-sep", aria_hidden: "true", "/" }
                    }
                    span { class: "miga-actual", aria_current: "page", "{product.name}" }
                }
            }

            div { class: "wrap producto-grid",
                section { class: "producto-galeria", aria_label: "Fotos de la pieza",
                    figure { class: "hornacina hornacina--producto",
                        img {
                            src: "{imagen_principal}",
                            alt: "{product.name}",
                            width: "900",
                            height: "1125",
                        }
                        if let Some(pct) = descuento {
                            span { class: "sello-descuento", "−{pct}%" }
                        }
                    }
                    if imagenes.len() > 1 {
                        div { class: "miniaturas", role: "group", aria_label: "Más fotos de la pieza",
                            for (i, url) in imagenes.iter().enumerate() {
                                button {
                                    key: "{i}",
                                    r#type: "button",
                                    class: if i == indice_imagen { "miniatura miniatura--activa" } else { "miniatura" },
                                    aria_label: "Ver foto {i + 1}",
                                    aria_pressed: if i == indice_imagen { "true" } else { "false" },
                                    onclick: move |_| imagen_actual.set(i),
                                    img { src: "{url}", alt: "", loading: "lazy" }
                                }
                            }
                        }
                    }
                    p { class: "nota-fotos", "Fotografía de referencia de la pieza." }
                }

                section { class: "producto-info",
                    if let Some(ref nombre_cat) = categoria_nombre {
                        Link {
                            to: Route::CatalogCategory { category: categoria_slug.clone().unwrap_or_default() },
                            class: "producto-categoria",
                            "{nombre_cat}"
                        }
                    }
                    h1 { class: "producto-nombre", "{product.name}" }
                    if let Some(ref desc) = descripcion {
                        p { class: "producto-descripcion", "{desc}" }
                    }

                    div { class: "producto-precio",
                        span { class: "producto-precio-actual", "{api::precio(precio_unidad)}" }
                        if let Some(antes) = comparativo {
                            span { class: "precio-tachado producto-precio-antes", "{api::precio(antes)}" }
                        }
                        if mostrar_iva {
                            span { class: "producto-iva", "IVA incluido" }
                        }
                    }

                    if !sin_variantes {
                        div { class: "producto-variantes",
                            div { class: "producto-etiqueta-fila",
                                span { class: "producto-etiqueta", id: "etiqueta-talla", "Talla" }
                                span {
                                    class: if agotado { "producto-disponibilidad producto-disponibilidad--agotada" } else { "producto-disponibilidad" },
                                    aria_live: "polite",
                                    "{disponibilidad}"
                                }
                            }
                            div { class: "variantes", role: "group", aria_labelledby: "etiqueta-talla",
                                for (i, variante) in variantes.iter().enumerate() {
                                    button {
                                        key: "{variante.id}",
                                        r#type: "button",
                                        class: if i == indice_variante { "variante variante--activa" } else { "variante" },
                                        aria_pressed: if i == indice_variante { "true" } else { "false" },
                                        disabled: variante.stock <= 0,
                                        onclick: move |_| {
                                            seleccion.set(i);
                                            cantidad.set(1);
                                            agregado.set(false);
                                        },
                                        "{variante.name}"
                                        if variante.stock <= 0 {
                                            span { class: "variante-extra", "agotada" }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        div { class: "producto-variantes",
                            div { class: "producto-etiqueta-fila",
                                span { class: "producto-etiqueta", "Disponibilidad" }
                                span {
                                    class: if agotado { "producto-disponibilidad producto-disponibilidad--agotada" } else { "producto-disponibilidad" },
                                    aria_live: "polite",
                                    "{disponibilidad}"
                                }
                            }
                        }
                    }

                    if !agotado {
                        div { class: "producto-compra",
                            div { class: "producto-cantidad",
                                span { class: "producto-etiqueta", "Cantidad" }
                                Cantidad {
                                    valor: cantidad_actual,
                                    minimo: 1,
                                    maximo: cantidad_max,
                                    etiqueta: format!("Cantidad de {} en talla {}", product.name, variant_name),
                                    on_cambio: move |n| {
                                        cantidad.set(n);
                                        agregado.set(false);
                                    },
                                }
                            }
                            button {
                                r#type: "button",
                                class: "btn btn-primary btn--comprar",
                                onclick: move |_| {
                                    cart.agregar(item_principal.clone());
                                    agregado.set(true);
                                },
                                "Agregar al carrito"
                            }
                        }
                    }

                    if agregado() {
                        p { class: "aviso-ok", role: "status",
                            "Se agregó a tu carrito. "
                            Link { to: Route::Cart {}, class: "enlace", "Ver carrito" }
                        }
                    }

                    if agotado_base {
                        a {
                            class: "btn btn-oro btn--bloque producto-wa",
                            href: "{enlace_whatsapp}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "Preguntar por esta pieza por WhatsApp"
                        }
                        p { class: "producto-gotado-texto",
                            "Esta talla está agotada por ahora. Escríbenos por WhatsApp para saber si podemos hacerla a medida o avisarte cuando vuelva."
                        }
                    } else {
                        a {
                            class: "btn btn-linea-oscura btn--bloque producto-wa",
                            href: "{enlace_whatsapp}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "Preguntar por esta pieza por WhatsApp"
                        }
                    }

                    if let Some(ref texto_historia) = historia {
                        div { class: "producto-historia",
                            h2 { class: "producto-subtitulo", "Detrás de esta pieza" }
                            p { "{texto_historia}" }
                        }
                    }

                    div { class: "acordeones",
                        details { class: "faq-item",
                            summary { "Cuidados de la pieza" }
                            p {
                                "Lavar a mano con agua fría y jabón neutro, sin exprimir. Secar a la sombra y planchar del revés con temperatura baja. Guardar doblada en una bolsa de tela, lejos de la humedad."
                            }
                        }
                        details { class: "faq-item",
                            summary { "Envíos y entrega" }
                            p { "{texto_envios}" }
                            p { class: "acordeon-meta",
                                Link { to: Route::Politicas {}, class: "enlace", "Ver políticas de envío y devoluciones" }
                            }
                        }
                        details { class: "faq-item",
                            summary { "Hecho a mano" }
                            p {
                                "Cada pieza se corta y se cose a mano en nuestro taller de Loreto, Zacatecas. Por eso puede haber ligeras variaciones de encaje o tono entre una pieza y otra. Si buscas un detalle específico, escríbenos antes de comprar."
                            }
                        }
                    }
                }
            }

            Relacionados {
                categoria_slug: product.category_slug.clone(),
                producto_id: product.id.clone(),
            }

            if !agotado_base {
                div { class: "barra-compra", aria_label: "Compra rápida",
                    div { class: "barra-compra-precio",
                        span { class: "barra-compra-nombre", "{product.name}" }
                        strong { "{api::precio(precio_unidad)}" }
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-primary",
                        onclick: move |_| {
                            cart.agregar(item_barra.clone());
                            agregado.set(true);
                        },
                        "Agregar"
                    }
                }
            }
        }
    }
}

#[component]
fn Relacionados(categoria_slug: Option<String>, producto_id: String) -> Element {
    let mut busqueda = api::use_busqueda();
    let relacionados = use_resource(move || {
        let categoria = categoria_slug.clone();
        let actual = producto_id.clone();
        async move {
            let mut pagina =
                api::listar_productos(categoria.as_deref(), "", "featured", false, 6, 0).await?;
            pagina.items.retain(|p| p.id != actual);
            pagina.items.truncate(4);
            Ok::<_, api::ApiError>(pagina)
        }
    });

    let estado = (*relacionados.read_unchecked()).clone();
    match estado {
        Some(Ok(pagina)) if !pagina.items.is_empty() => rsx! {
            section { class: "seccion relacionados", aria_label: "También del taller",
                div { class: "wrap",
                    header { class: "seccion-cabeza revelar",
                        div {
                            h2 { class: "seccion-titulo", "También del taller" }
                            p { class: "seccion-intro",
                                "Otras piezas hechas a mano que combinan con esta ceremonia."
                            }
                        }
                        Link {
                            to: Route::Catalog {},
                            class: "enlace",
                            onclick: move |_| busqueda.set(String::new()),
                            "Ver todo el catálogo"
                        }
                    }
                    div { class: "piezas relacionados-grid",
                        for producto in pagina.items.into_iter() {
                            div { class: "pieza-celda revelar", key: "{producto.id}",
                                ProductCard { product: producto }
                            }
                        }
                    }
                }
            }
        },
        _ => rsx! {},
    }
}
