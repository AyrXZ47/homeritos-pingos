//! Componentes compartidos: cascarón, cabecera, menú móvil y pie.

use dioxus::prelude::*;

use crate::api;
use crate::assets;
use crate::cart;
use crate::Route;

/// Cascarón de todas las páginas: cabecera fija, contenido y pie.
#[component]
pub fn SiteLayout() -> Element {
    let ruta = use_route::<Route>();
    use_effect(move || {
        let _ = ruta.clone();
        let _ = document::eval("window.scrollTo({ top: 0, left: 0, behavior: 'instant' });");
    });
    rsx! {
        a { class: "saltar", href: "#contenido", "Saltar al contenido" }
        Header {}
        main { id: "contenido", Outlet::<Route> {} }
        Footer {}
    }
}

fn icono_menu() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "22",
            height: "22",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.7",
            stroke_linecap: "round",
            line { x1: "4", y1: "7", x2: "20", y2: "7" }
            line { x1: "4", y1: "12", x2: "20", y2: "12" }
            line { x1: "4", y1: "17", x2: "20", y2: "17" }
        }
    }
}

fn icono_cerrar() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "22",
            height: "22",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.7",
            stroke_linecap: "round",
            line { x1: "6", y1: "6", x2: "18", y2: "18" }
            line { x1: "18", y1: "6", x2: "6", y2: "18" }
        }
    }
}

fn icono_buscar() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "21",
            height: "21",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.7",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "11", cy: "11", r: "6.5" }
            line { x1: "16", y1: "16", x2: "20.5", y2: "20.5" }
        }
    }
}

fn icono_carrito() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "21",
            height: "21",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.7",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M5.5 8.5h13l-1.1 10.2a1.5 1.5 0 0 1-1.5 1.3H8.1a1.5 1.5 0 0 1-1.5-1.3Z" }
            path { d: "M9 8.5V7a3 3 0 0 1 6 0v1.5" }
        }
    }
}

#[component]
fn Header() -> Element {
    let store = api::use_store();
    let cart = cart::use_cart();
    let mut busqueda = api::use_busqueda();
    let ruta_actual = use_route::<Route>();
    let ruta_efecto = ruta_actual.clone();
    let nav = navigator();
    let mut menu_abierto = use_signal(|| false);
    let mut buscador_abierto = use_signal(|| false);
    let mut termino = use_signal(String::new);

    let en_catalogo = matches!(
        &ruta_actual,
        Route::Catalog {} | Route::CatalogCategory { .. } | Route::Product { .. }
    );
    let en_historia = matches!(&ruta_actual, Route::Historia {});
    let en_contacto = matches!(&ruta_actual, Route::Contacto {});
    let en_cuenta = matches!(&ruta_actual, Route::Cuenta {});

    // Bloquea el scroll del documento mientras el menú móvil está abierto.
    use_effect(move || {
        let abierto = menu_abierto();
        let _ = document::eval(&format!(
            "document.documentElement.classList.toggle('sin-scroll', {abierto});"
        ));
    });

    // Al cambiar de página, cierra menú y buscador.
    use_effect(move || {
        let _ = ruta_efecto.clone();
        menu_abierto.set(false);
        buscador_abierto.set(false);
    });

    let cerrar_menu = move |_| menu_abierto.set(false);
    let cerrar_menu_2 = move |_| menu_abierto.set(false);
    let cerrar_menu_3 = move |_| menu_abierto.set(false);
    let cerrar_menu_4 = move |_| menu_abierto.set(false);
    let cerrar_menu_5 = move |_| menu_abierto.set(false);
    let cerrar_menu_6 = move |_| menu_abierto.set(false);
    let cerrar_menu_7 = move |_| menu_abierto.set(false);

    rsx! {
        div { class: "anuncio", role: "note", aria_label: "Aviso de la tienda",
            "{store.anuncio()}"
        }
        header { class: "cabecera",
            div { class: "wrap cabecera-fila",
                Link { to: Route::Home {}, class: "marca", aria_label: "Homerito's Pingos, ir al inicio",
                    img {
                        class: "marca-sello",
                        src: assets::MARK,
                        alt: "",
                        width: "46",
                        height: "46",
                    }
                    span { class: "marca-texto",
                        span { class: "marca-nombre", "Homerito's Pingos" }
                        span { class: "marca-lugar", "Loreto, Zacatecas" }
                    }
                }

                nav { class: "nav-escritorio", aria_label: "Principal",
                    Link {
                        to: Route::Catalog {},
                        class: if en_catalogo { "nav-enlace nav-enlace--activo" } else { "nav-enlace" },
                        aria_current: if en_catalogo { "page" } else { "false" },
                        onclick: move |_| busqueda.set(String::new()),
                        "Catálogo"
                    }
                    Link {
                        to: Route::Historia {},
                        class: if en_historia { "nav-enlace nav-enlace--activo" } else { "nav-enlace" },
                        aria_current: if en_historia { "page" } else { "false" },
                        "Historia"
                    }
                    Link {
                        to: Route::Contacto {},
                        class: if en_contacto { "nav-enlace nav-enlace--activo" } else { "nav-enlace" },
                        aria_current: if en_contacto { "page" } else { "false" },
                        "Contacto"
                    }
                    Link {
                        to: Route::Cuenta {},
                        class: if en_cuenta { "nav-enlace nav-enlace--activo" } else { "nav-enlace" },
                        aria_current: if en_cuenta { "page" } else { "false" },
                        "Cuenta"
                    }
                }

                div { class: "cabecera-acciones",
                    button {
                        r#type: "button",
                        class: "icono-btn",
                        aria_label: if buscador_abierto() { "Cerrar búsqueda" } else { "Buscar piezas" },
                        aria_expanded: if buscador_abierto() { "true" } else { "false" },
                        onclick: move |_| buscador_abierto.set(!buscador_abierto()),
                        {icono_buscar()}
                    }
                    Link {
                        to: Route::Cart {},
                        class: "icono-btn icono-btn--carrito",
                        aria_label: if cart.cantidad_total() == 1 {
                            "Carrito, 1 pieza".to_string()
                        } else {
                            format!("Carrito, {} piezas", cart.cantidad_total())
                        },
                        {icono_carrito()}
                        span { class: "carrito-texto", "Carrito" }
                        if cart.cantidad_total() > 0 {
                            span { class: "carrito-contador", aria_hidden: "true", "{cart.cantidad_total()}" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "icono-btn solo-movil",
                        aria_label: if menu_abierto() { "Cerrar menú" } else { "Abrir menú" },
                        aria_expanded: if menu_abierto() { "true" } else { "false" },
                        onclick: move |_| menu_abierto.set(!menu_abierto()),
                        {icono_menu()}
                    }
                }
            }

            if buscador_abierto() {
                div { class: "buscador-panel",
                    form {
                        class: "wrap buscador-form",
                        role: "search",
                        onsubmit: move |e| {
                            e.prevent_default();
                            let texto = termino().trim().to_string();
                            busqueda.set(texto);
                            buscador_abierto.set(false);
                            nav.push(Route::Catalog {});
                        },
                        label { class: "buscador-campo-envoltura",
                            span { class: "sr-only", "Buscar piezas en el catálogo" }
                            span { class: "buscador-lupa", aria_hidden: "true", {icono_buscar()} }
                            input {
                                class: "campo buscador-campo",
                                r#type: "search",
                                name: "q",
                                placeholder: "Buscar ropones, encaje, Niño Dios…",
                                value: "{termino()}",
                                autocomplete: "off",
                                autofocus: true,
                                oninput: move |e| termino.set(e.value()),
                            }
                        }
                        button { r#type: "submit", class: "btn btn-primary btn--pequeno", "Buscar" }
                    }
                }
            }
        }

        if menu_abierto() {
            div { class: "menu-movil", role: "dialog", aria_modal: "true", aria_label: "Menú de navegación",
                div { class: "wrap menu-movil-cabeza",
                    Link { to: Route::Home {}, class: "marca marca--clara", onclick: cerrar_menu,
                        img { class: "marca-sello", src: assets::MARK, alt: "", width: "46", height: "46" }
                        span { class: "marca-texto",
                            span { class: "marca-nombre", "Homerito's Pingos" }
                            span { class: "marca-lugar", "Loreto, Zacatecas" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "icono-btn icono-btn--claro",
                        aria_label: "Cerrar menú de navegación",
                        autofocus: true,
                        onclick: move |_| menu_abierto.set(false),
                        {icono_cerrar()}
                    }
                }
                nav { class: "wrap menu-movil-nav", aria_label: "Menú móvil",
                    Link { to: Route::Home {}, class: "menu-enlace", onclick: cerrar_menu_2, "Inicio" }
                    Link {
                        to: Route::Catalog {},
                        class: "menu-enlace",
                        onclick: move |_| {
                            busqueda.set(String::new());
                            menu_abierto.set(false);
                        },
                        "Catálogo"
                    }
                    Link { to: Route::Historia {}, class: "menu-enlace", onclick: cerrar_menu_3, "Historia" }
                    Link { to: Route::Contacto {}, class: "menu-enlace", onclick: cerrar_menu_4, "Contacto" }
                    Link { to: Route::Seguimiento {}, class: "menu-enlace", onclick: cerrar_menu_5, "Seguimiento de pedido" }
                    Link { to: Route::Cuenta {}, class: "menu-enlace", onclick: cerrar_menu_7, "Cuenta PIGNUS ID" }
                    Link { to: Route::Politicas {}, class: "menu-enlace", onclick: cerrar_menu_6, "Políticas" }
                }
                div { class: "wrap menu-movil-pie",
                    a {
                        class: "btn btn-oro btn--bloque",
                        href: store.whatsapp_url(Some("Hola, quiero información sobre ropones de bautizo.")),
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "Escribir por WhatsApp"
                    }
                    div { class: "menu-movil-contacto",
                        a { href: store.facebook_url(), target: "_blank", rel: "noopener noreferrer", "Facebook" }
                        if let Some(correo) = store.correo() {
                            a { href: "mailto:{correo}", "{correo}" }
                        }
                    }
                    p { class: "menu-movil-dir", "{store.direccion()}" }
                }
            }
        }
    }
}

#[component]
fn Footer() -> Element {
    let store = api::use_store();
    let mut busqueda = api::use_busqueda();
    let anio = 2026;

    let mut correo = use_signal(String::new);
    // 0 = en espera, 1 = enviando, 2 = listo, 3 = error
    let mut boletin_estado = use_signal(|| 0u8);
    let mut boletin_mensaje = use_signal(String::new);

    let anio_texto = format!("© {anio} {}", store.nombre());

    rsx! {
        footer { class: "pie capilla",
            div { class: "wrap",
                section { class: "boletin", aria_label: "Cartas del taller",
                    div { class: "boletin-texto",
                        h2 { class: "boletin-titulo", "Cartas del taller" }
                        p { class: "boletin-intro",
                            "Una nota ocasional cuando haya piezas nuevas o fechas de ceremonia. Tu correo se queda con nosotros."
                        }
                    }
                    form {
                        class: "boletin-form",
                        onsubmit: move |e| {
                            e.prevent_default();
                            let valor = correo().trim().to_string();
                            let valido = valor.len() >= 5
                                && valor.contains('@')
                                && valor.split('@').nth(1).map(|d| d.contains('.') && !d.starts_with('.') && !d.ends_with('.')).unwrap_or(false)
                                && !valor.contains(char::is_whitespace);
                            if !valido {
                                boletin_estado.set(3);
                                boletin_mensaje.set("Escribe un correo válido, por ejemplo nombre@dominio.mx.".to_string());
                                return;
                            }
                            if boletin_estado() == 1 {
                                return;
                            }
                            boletin_estado.set(1);
                            boletin_mensaje.set(String::new());
                            let para_enviar = valor.clone();
                            spawn(async move {
                                match api::suscribir_boletin(&para_enviar).await {
                                    Ok(_) => {
                                        boletin_estado.set(2);
                                        boletin_mensaje.set("Listo, te escribiremos cuando haya novedades en el taller.".to_string());
                                        correo.set(String::new());
                                    }
                                    Err(falla) => {
                                        boletin_estado.set(3);
                                        boletin_mensaje.set(falla.message);
                                    }
                                }
                            });
                        },
                        label { class: "boletin-campo-envoltura",
                            span { class: "sr-only", "Tu correo electrónico" }
                            input {
                                class: "campo campo--oscuro",
                                r#type: "email",
                                name: "email",
                                placeholder: "tu@correo.mx",
                                autocomplete: "email",
                                value: "{correo()}",
                                oninput: move |e| correo.set(e.value()),
                            }
                        }
                        button {
                            r#type: "submit",
                            class: "btn btn-oro",
                            disabled: boletin_estado() == 1,
                            if boletin_estado() == 1 { "Enviando…" } else { "Recibir cartas" }
                        }
                    }
                    if !boletin_mensaje().is_empty() {
                        p {
                            class: if boletin_estado() == 3 { "boletin-mensaje boletin-mensaje--error" } else { "boletin-mensaje boletin-mensaje--ok" },
                            role: if boletin_estado() == 3 { "alert" } else { "status" },
                            "{boletin_mensaje()}"
                        }
                    }
                }

                div { class: "pie-columnas",
                    div { class: "pie-marca",
                        img {
                            class: "pie-logo",
                            src: assets::LOGO,
                            alt: "Homerito's Pingos",
                            width: "220",
                            height: "220",
                        }
                        p { class: "pie-lema",
                            "Ropones de bautizo, ropa de ceremonia y Niño Dios hechos a mano en Loreto, Zacatecas."
                        }
                    }

                    nav { class: "pie-col", aria_label: "Tienda",
                        h3 { class: "pie-col-titulo", "Tienda" }
                        ul { class: "pie-lista",
                            li {
                                Link {
                                    to: Route::Catalog {},
                                    onclick: move |_| busqueda.set(String::new()),
                                    "Catálogo"
                                }
                            }
                            li { Link { to: Route::Historia {}, "Historia" } }
                            li { Link { to: Route::Seguimiento {}, "Seguimiento de pedido" } }
                            li { Link { to: Route::Contacto {}, "Contacto" } }
                            li { Link { to: Route::Cuenta {}, "Mi cuenta PIGNUS ID" } }
                            li { Link { to: Route::Politicas {}, "Políticas y envíos" } }
                        }
                    }

                    div { class: "pie-col", aria_label: "Atelier",
                        h3 { class: "pie-col-titulo", "El taller" }
                        ul { class: "pie-lista pie-lista--texto",
                            li { "Atención personal por WhatsApp y Facebook." }
                            li { "Envíos a todo México." }
                            li { "Piezas hechas a mano, una por una." }
                        }
                    }

                    div { class: "pie-col pie-col--contacto", aria_label: "Contacto",
                        h3 { class: "pie-col-titulo", "Contacto" }
                        ul { class: "pie-lista",
                            li {
                                a {
                                    href: store.whatsapp_url(None),
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "WhatsApp"
                                }
                            }
                            li {
                                a {
                                    href: store.facebook_url(),
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "Facebook"
                                }
                            }
                            if let Some(correo_tienda) = store.correo() {
                                li { a { href: "mailto:{correo_tienda}", "{correo_tienda}" } }
                            }
                            if let Some(tel) = store.telefono() {
                                li {
                                    a {
                                        href: "tel:{tel}",
                                        "{tel}"
                                    }
                                }
                            }
                            li { class: "pie-dir", "{store.direccion()}" }
                        }
                    }
                }

                div { class: "pie-legal",
                    p { "{anio_texto}. Hecho a mano en Loreto, Zacatecas." }
                    p { "Las fotografías de producto son de referencia. Las fotos de familias son reales." }
                }
            }
        }
    }
}
