//! Portada editorial: hero en capilla verde, oficio, piezas destacadas,
//! historia, categorías, familias reales, proceso y preguntas frecuentes.

use dioxus::prelude::*;

use crate::api;
use crate::assets;
use crate::components::{ProductCard, SkeletonPiezas};
use crate::Route;

#[component]
pub fn Home() -> Element {
    let store = api::use_store();
    let mut busqueda = api::use_busqueda();

    let mut reintento_destacados = use_signal(|| 0u32);
    let destacados = use_resource(move || {
        let _ = reintento_destacados();
        async move { api::listar_productos(None, "", "featured", false, 4, 0).await }
    });

    let mut reintento_categorias = use_signal(|| 0u32);
    let categorias = use_resource(move || {
        let _ = reintento_categorias();
        async move { api::obtener_categorias().await }
    });

    let umbral = store.umbral_envio_gratis();
    let valor_envios = match umbral {
        Some(monto) => format!("Enviamos a todo México. Envío gratis desde {}.", api::precio(monto)),
        None => "Enviamos a todo México, con entrega coordinada por WhatsApp.".to_string(),
    };

    let texto_envios = api::resumen_envios(&store);

    let estado_destacados = (*destacados.read_unchecked()).clone();
    let estado_categorias = (*categorias.read_unchecked()).clone();

    rsx! {
        document::Title { "Homerito's Pingos — Ropones de bautizo hechos a mano en Loreto, Zacatecas" }

        section { class: "hero capilla",
            div { class: "wrap hero-grid",
                div { class: "hero-copia",
                    p { class: "hero-antetitulo",
                        "Ropones de bautizo y ropa de ceremonia hechos a mano en Loreto, Zacatecas"
                    }
                    h1 { class: "hero-titulo", "Para el día que se recuerda toda la vida." }
                    p { class: "hero-texto",
                        "Cada ropón se corta y se cose a mano en nuestro taller de familia. Piezas para bautizos, presentaciones y ceremonias de bebés y niños, pensadas para usarse y después guardarse."
                    }
                    div { class: "hero-acciones",
                        Link {
                            to: Route::Catalog {},
                            class: "btn btn-oro",
                            onclick: move |_| busqueda.set(String::new()),
                            "Ver ropones"
                        }
                        a {
                            class: "btn btn-linea",
                            href: store.whatsapp_url(Some("Hola, quiero diseñar un ropón a medida.")),
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "Diseñar a medida"
                        }
                    }
                    p { class: "hero-nota",
                        "Atención personal por WhatsApp. Envíos a todo México."
                    }
                }
                div { class: "hero-arte",
                    figure { class: "hornacina hornacina--hero",
                        img {
                            src: assets::HERO,
                            alt: "Mamá sosteniendo a su bebé con ropón blanco de encaje durante el bautizo",
                            width: "900",
                            height: "1125",
                        }
                    }
                    p { class: "hero-pie", "Ropón de encaje blanco, cosido a mano." }
                }
            }
        }

        section { class: "valores", aria_label: "Lo que cuidamos en cada pieza",
            div { class: "wrap valores-grid",
                div { class: "valor",
                    h2 { class: "valor-titulo", "Hecho a mano" }
                    p { class: "valor-texto",
                        "Cada pieza se corta y se cose en el taller, sin producción en serie."
                    }
                }
                div { class: "valor",
                    h2 { class: "valor-titulo", "Telas y encajes" }
                    p { class: "valor-texto",
                        "Elegimos encajes y telas suaves para la piel del bebé y para que la pieza dure."
                    }
                }
                div { class: "valor",
                    h2 { class: "valor-titulo", "Atención personal" }
                    p { class: "valor-texto",
                        "Te acompañamos por WhatsApp para elegir talla, tela y detalles."
                    }
                }
                div { class: "valor",
                    h2 { class: "valor-titulo", "Envíos a México" }
                    p { class: "valor-texto", "{valor_envios}" }
                }
            }
        }

        section { class: "seccion seccion--destacados",
            div { class: "wrap",
                header { class: "seccion-cabeza revelar",
                    div {
                        h2 { class: "seccion-titulo", "Piezas que salen del taller" }
                        p { class: "seccion-intro",
                            "Una selección de ropones y piezas de ceremonia. Todo se puede preguntar y ajustar por WhatsApp."
                        }
                    }
                    Link {
                        to: Route::Catalog {},
                        class: "enlace",
                        onclick: move |_| busqueda.set(String::new()),
                        "Ver todo el catálogo"
                    }
                }

                {match estado_destacados {
                    None => rsx! {
                        div { class: "piezas piezas--carrusel", aria_busy: "true", aria_label: "Cargando piezas destacadas",
                            SkeletonPiezas { cantidad: 4 }
                        }
                    },
                    Some(Ok(pagina)) if !pagina.items.is_empty() => rsx! {
                        div { class: "piezas piezas--carrusel",
                            for producto in pagina.items.into_iter() {
                                div { class: "pieza-celda", key: "{producto.id}",
                                    ProductCard { product: producto }
                                }
                            }
                        }
                    },
                    Some(Ok(_)) => rsx! {
                        div { class: "estado-vacio",
                            div { class: "estado-arco", aria_hidden: "true" }
                            h3 { class: "estado-titulo", "Estamos acomodando las primeras piezas" }
                            p { class: "estado-texto",
                                "Muy pronto verás aquí los ropones del taller. Mientras tanto, escríbenos por WhatsApp y te compartimos lo que tenemos disponible."
                            }
                            a {
                                class: "btn btn-primary",
                                href: store.whatsapp_url(Some("Hola, quiero ver las piezas disponibles.")),
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "Preguntar por WhatsApp"
                            }
                        }
                    },
                    Some(Err(falla)) => rsx! {
                        div { class: "estado-error",
                            p { class: "estado-error-texto", "{falla.message}" }
                            button {
                                r#type: "button",
                                class: "btn btn-linea-oscura",
                                onclick: move |_| reintento_destacados += 1,
                                "Reintentar"
                            }
                        }
                    },
                }}
            }
        }

        section { class: "seccion historia-banda capilla",
            div { class: "wrap historia-grid",
                div { class: "historia-fotos revelar",
                    figure { class: "historia-foto historia-foto--principal hornacina",
                        img {
                            src: assets::CLIENTE_1,
                            alt: "Familia con su bebé vestido con ropón de encaje frente al altar",
                            loading: "lazy",
                        }
                    }
                    figure { class: "historia-foto historia-foto--secundaria hornacina",
                        img {
                            src: assets::CLIENTE_3,
                            alt: "Mamá cargando a su bebé con ropón blanco en la iglesia",
                            loading: "lazy",
                        }
                    }
                }
                div { class: "historia-copia revelar",
                    h2 { class: "seccion-titulo seccion-titulo--claro", "Ceremonias que se heredan" }
                    p { class: "historia-texto",
                        "Un ropón de bautizo no se usa una sola tarde. Se guarda, se cuida y se vuelve a vestir. Por eso cosemos con puntadas firmes y remates que aguantan el paso de los años."
                    }
                    p { class: "historia-texto",
                        "Trabajamos de cerca con cada familia: nos cuentan la fecha, la talla y lo que imaginan, y desde el taller les compartimos opciones por WhatsApp."
                    }
                    Link { to: Route::Historia {}, class: "btn btn-linea", "Conocer nuestra historia" }
                }
            }
        }

        section { class: "seccion seccion--categorias",
            div { class: "wrap",
                header { class: "seccion-cabeza revelar",
                    div {
                        h2 { class: "seccion-titulo", "Elige por ocasión" }
                        p { class: "seccion-intro",
                            "Ropones de bautizo, piezas de Niño Dios y accesorios para completar el atuendo."
                        }
                    }
                }

                {match estado_categorias {
                    None => rsx! {
                        div { class: "categorias", aria_busy: "true", aria_label: "Cargando categorías",
                            for i in 0..3 {
                                div { class: "categoria categoria--esqueleto", key: "{i}",
                                    div { class: "hornacina hornacina--categoria esqueleto" }
                                    div { class: "esqueleto esqueleto--linea esqueleto--alta", style: "width: 55%" }
                                    div { class: "esqueleto esqueleto--linea", style: "width: 80%" }
                                }
                            }
                        }
                    },
                    Some(Ok(respuesta)) if !respuesta.items.is_empty() => rsx! {
                        div { class: "categorias",
                            for categoria in respuesta.items.into_iter() {
                                Link {
                                    key: "{categoria.id}",
                                    to: Route::CatalogCategory { category: categoria.slug.clone() },
                                    class: "categoria revelar",
                                    onclick: move |_| busqueda.set(String::new()),
                                    div { class: "hornacina hornacina--categoria",
                                        img {
                                            src: "{assets::imagen_categoria(&categoria.slug)}",
                                            alt: "Piezas de {categoria.name}",
                                            loading: "lazy",
                                            width: "700",
                                            height: "875",
                                        }
                                    }
                                    h3 { class: "categoria-nombre", "{categoria.name}" }
                                    if let Some(descripcion) = categoria.description.clone().filter(|d| !d.trim().is_empty()) {
                                        p { class: "categoria-texto", "{descripcion}" }
                                    }
                                    span { class: "categoria-enlace", "Ver piezas" }
                                }
                            }
                        }
                    },
                    Some(Ok(_)) => rsx! {
                        p { class: "seccion-intro",
                            "Estamos ordenando las categorías. Puedes ver todas las piezas disponibles en el catálogo."
                        }
                    },
                    Some(Err(_)) => rsx! {
                        div { class: "estado-error",
                            p { class: "estado-error-texto",
                                "No pudimos cargar las categorías en este momento."
                            }
                            button {
                                r#type: "button",
                                class: "btn btn-linea-oscura",
                                onclick: move |_| reintento_categorias += 1,
                                "Reintentar"
                            }
                        }
                    },
                }}
            }
        }

        section { class: "seccion seccion--galeria",
            div { class: "wrap",
                header { class: "seccion-cabeza revelar",
                    div {
                        h2 { class: "seccion-titulo", "Familias reales" }
                        p { class: "seccion-intro",
                            "Bautizos y ceremonias de familias que vistieron su ropón hecho en el taller."
                        }
                    }
                }
                div { class: "galeria",
                    figure { class: "galeria-item galeria-item--1 revelar",
                        div { class: "hornacina hornacina--galeria",
                            img {
                                src: assets::CLIENTE_1,
                                alt: "Familia con su bebé vestido con ropón de encaje frente al altar",
                                loading: "lazy",
                            }
                        }
                        figcaption { class: "galeria-pie", "Bautizo en la parroquia" }
                    }
                    figure { class: "galeria-item galeria-item--2 revelar",
                        div { class: "hornacina hornacina--galeria",
                            img {
                                src: assets::CLIENTE_2,
                                alt: "Mamá y papá cargando a su bebé con ropón blanco de encaje frente a la iglesia",
                                loading: "lazy",
                            }
                        }
                        figcaption { class: "galeria-pie", "Ropón de encaje en la ceremonia" }
                    }
                    figure { class: "galeria-item galeria-item--3 revelar",
                        div { class: "hornacina hornacina--galeria",
                            img {
                                src: assets::CLIENTE_3,
                                alt: "Mamá cargando a su bebé con ropón blanco dentro de la iglesia",
                                loading: "lazy",
                            }
                        }
                        figcaption { class: "galeria-pie", "Mamá y bebé después del bautizo" }
                    }
                    figure { class: "galeria-item galeria-item--4 revelar",
                        div { class: "hornacina hornacina--galeria",
                            img {
                                src: assets::CLIENTE_4,
                                alt: "Papá cargando a su bebé con ropón blanco de encaje en la iglesia",
                                loading: "lazy",
                            }
                        }
                        figcaption { class: "galeria-pie", "El ropón puesto en la iglesia" }
                    }
                }
                p { class: "nota-fotos",
                    "Fotos compartidas por familias clientes. Las imágenes de producto del catálogo son de referencia."
                }
            }
        }

        section { class: "seccion seccion--proceso",
            div { class: "wrap",
                header { class: "seccion-cabeza revelar",
                    div {
                        h2 { class: "seccion-titulo", "Hecho a mano, en tres tiempos" }
                        p { class: "seccion-intro",
                            "Así se trabaja cada pieza en el taller, de principio a fin."
                        }
                    }
                }
                ol { class: "proceso",
                    li { class: "paso revelar",
                        span { class: "paso-num", "01" }
                        h3 { class: "paso-titulo", "Elige y cuéntanos" }
                        p { class: "paso-texto",
                            "Revisa el catálogo o escríbenos por WhatsApp. Te ayudamos a elegir talla, tela y encaje según la fecha de tu ceremonia."
                        }
                    }
                    li { class: "paso revelar",
                        span { class: "paso-num", "02" }
                        h3 { class: "paso-titulo", "Cortamos y cosemos" }
                        p { class: "paso-texto",
                            "Preparamos tu pieza a mano en el taller. Cuidamos cada costura y remate para que aguante la ceremonia y las que vengan."
                        }
                    }
                    li { class: "paso revelar",
                        span { class: "paso-num", "03" }
                        h3 { class: "paso-titulo", "Revisamos y enviamos" }
                        p { class: "paso-texto",
                            "Antes de empacar revisamos la pieza. La enviamos a tu domicilio en cualquier parte de México o la entregamos en Loreto."
                        }
                    }
                }
            }
        }

        section { class: "seccion seccion--faq",
            div { class: "wrap faq-grid",
                div { class: "faq-intro revelar",
                    h2 { class: "seccion-titulo", "Preguntas frecuentes" }
                    p { class: "seccion-intro",
                        "Si algo no está aquí, escríbenos por WhatsApp y te respondemos personalmente."
                    }
                    a {
                        class: "enlace",
                        href: store.whatsapp_url(Some("Hola, tengo una pregunta sobre los ropones.")),
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "Preguntar por WhatsApp"
                    }
                }
                div { class: "faq revelar",
                    details { class: "faq-item",
                        summary { "¿Cómo elijo la talla correcta?" }
                        p {
                            "Cada pieza publica sus tallas disponibles con su existencia. Si tu bebé está entre dos tallas o la ceremonia es pronto, escríbenos por WhatsApp con sus medidas y te ayudamos a decidir."
                        }
                    }
                    details { class: "faq-item",
                        summary { "¿Hacen piezas a medida?" }
                        p {
                            "Sí. Además de lo que ves en el catálogo, podemos diseñar a medida por WhatsApp: nos compartes la idea, la fecha y la talla, y te decimos con claridad qué se puede hacer y en cuánto tiempo."
                        }
                    }
                    details { class: "faq-item",
                        summary { "¿Cuánto tarda y cuánto cuesta el envío?" }
                        p { "{texto_envios}" }
                    }
                    details { class: "faq-item",
                        summary { "¿Cómo pago mi pedido?" }
                        p {
                            "Al finalizar tu compra te llevamos a la página de pago. Los precios se muestran en pesos mexicanos. Si la tienda está en modo de pruebas, verás una página para simular el pago sin cargo real."
                        }
                    }
                    details { class: "faq-item",
                        summary { "¿Puedo preguntar antes de comprar?" }
                        p {
                            "Claro. La atención es personal por WhatsApp o Facebook: te respondemos nosotros mismos, no un bot. También puedes escribirnos desde la página de contacto."
                        }
                    }
                    details { class: "faq-item",
                        summary { "¿Las fotos del catálogo son de las piezas exactas?" }
                        p {
                            "Las fotos de producto son de referencia mientras el taller comparte las definitivas de cada pieza. Las fotos de familias clientes son reales. Si quieres ver detalles de una pieza antes de comprar, pídelos por WhatsApp."
                        }
                    }
                }
            }
        }
    }
}
