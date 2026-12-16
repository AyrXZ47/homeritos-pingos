//! Historia del atelier: oficio familiar, ceremonias y piezas para heredar.

use dioxus::prelude::*;

use crate::api;
use crate::assets;
use crate::Route;

#[component]
pub fn Historia() -> Element {
    let store = api::use_store();
    let mut busqueda = api::use_busqueda();
    let whatsapp = store.whatsapp_url(Some(
        "Hola, quiero platicar sobre una pieza para mi ceremonia.",
    ));

    rsx! {
        document::Title { "Historia · Homerito's Pingos" }

        article { class: "pagina-historia",
            header { class: "wrap historia-cabeza",
                div { class: "historia-cabeza-texto",
                    h1 { class: "historia-titulo", "Un taller de familia en Loreto, Zacatecas." }
                    p { class: "historia-entrada",
                        "Homerito's Pingos es un atelier familiar dedicado a ropones de bautizo, ropa para ceremonias de bebés y niños, y piezas de Niño Dios. Todo se hace a mano, una pieza a la vez."
                    }
                }
                p { class: "historia-firma",
                    "Hecho a mano en Loreto, Zacatecas."
                }
            }

            section { class: "wrap historia-relato",
                div { class: "historia-relato-texto",
                    p { class: "historia-parrafo",
                        "Empezamos cosiendo para nuestras propias familias. Con el tiempo, otras mamás, papás y abuelos empezaron a encargarnos el ropón del bautizo, el atuendo de la presentación o el Niño Dios que se coloca en casa cada diciembre."
                    }
                    p { class: "historia-parrafo",
                        "Hoy seguimos trabajando de la misma manera: sin prisa y con atención personal. Cada pieza se corta, se cose y se remata en el taller. Elegimos encajes y telas suaves, y revisamos cada costura antes de que salga."
                    }
                    p { class: "historia-parrafo",
                        "No producimos en serie. Por eso cada ropón tiene pequeños detalles que lo hacen único, y por eso nos gusta conversar primero contigo: la fecha de la ceremonia, la talla, el estilo y lo que imaginas para ese día."
                    }
                    div { class: "historia-relato-acciones",
                        Link {
                            to: Route::Catalog {},
                            class: "btn btn-primary",
                            onclick: move |_| busqueda.set(String::new()),
                            "Ver las piezas"
                        }
                        a {
                            class: "btn btn-linea-oscura",
                            href: "{whatsapp}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "Platicar por WhatsApp"
                        }
                    }
                }
                div { class: "historia-relato-fotos",
                    figure { class: "historia-relato-figura hornacina hornacina--relato revelar",
                        img {
                            src: assets::CEREMONIA_2,
                            alt: "Manos sosteniendo a un bebé con ropón blanco de encaje durante una ceremonia",
                            loading: "lazy",
                        }
                        figcaption { class: "galeria-pie", "El ropón en la ceremonia." }
                    }
                    figure { class: "historia-relato-figura hornacina hornacina--relato-secundaria revelar",
                        img {
                            src: assets::CLIENTE_4,
                            alt: "Papá cargando a su bebé con ropón blanco de encaje en la iglesia",
                            loading: "lazy",
                        }
                        figcaption { class: "galeria-pie", "Familias reales del taller." }
                    }
                }
            }

            section { class: "seccion historia-valores capilla",
                div { class: "wrap",
                    h2 { class: "seccion-titulo seccion-titulo--claro", "Lo que nos importa" }
                    div { class: "historia-valores-grid",
                        div { class: "historia-valor revelar",
                            h3 { class: "historia-valor-titulo", "El oficio a la vista" }
                            p { class: "historia-valor-texto",
                                "Cortamos, cosemos y rematamos a mano. Si una pieza no queda como nos gusta, no sale del taller."
                            }
                        }
                        div { class: "historia-valor revelar",
                            h3 { class: "historia-valor-titulo", "Trato de familia" }
                            p { class: "historia-valor-texto",
                                "Contestamos nosotros mismos por WhatsApp y Facebook. Nos cuentas la fecha y lo que imaginas, y te acompañamos en la elección."
                            }
                        }
                        div { class: "historia-valor revelar",
                            h3 { class: "historia-valor-titulo", "Piezas para heredar" }
                            p { class: "historia-valor-texto",
                                "Pensamos cada ropón para usarse en la ceremonia y guardarse después como recuerdo de la familia."
                            }
                        }
                    }
                }
            }

            section { class: "seccion historia-ceremonias",
                div { class: "wrap",
                    header { class: "seccion-cabeza revelar",
                        div {
                            h2 { class: "seccion-titulo", "Ceremonias que se heredan" }
                            p { class: "seccion-intro",
                                "Momentos reales de familias que vistieron su ropón hecho en el taller."
                            }
                        }
                    }
                    div { class: "historia-galeria",
                        figure { class: "galeria-item revelar",
                            div { class: "hornacina hornacina--galeria",
                                img {
                                    src: assets::CEREMONIA_1,
                                    alt: "Familia acompañando a un bebé durante su bautizo",
                                    loading: "lazy",
                                }
                            }
                            figcaption { class: "galeria-pie", "Acompañamiento en la ceremonia" }
                        }
                        figure { class: "galeria-item revelar",
                            div { class: "hornacina hornacina--galeria",
                                img {
                                    src: assets::CLIENTE_2,
                                    alt: "Mamá y papá con su bebé vestido con ropón blanco de encaje",
                                    loading: "lazy",
                                }
                            }
                            figcaption { class: "galeria-pie", "Bautizo en familia" }
                        }
                        figure { class: "galeria-item revelar",
                            div { class: "hornacina hornacina--galeria",
                                img {
                                    src: assets::CEREMONIA_3,
                                    alt: "Bebé dormido en brazos con ropón blanco durante la ceremonia",
                                    loading: "lazy",
                                }
                            }
                            figcaption { class: "galeria-pie", "El ropón en la ceremonia" }
                        }
                    }
                    p { class: "nota-fotos",
                        "Fotos compartidas por familias clientes. Las imágenes de producto del catálogo son de referencia."
                    }
                }
            }

            section { class: "seccion historia-cta",
                div { class: "wrap historia-cta-caja",
                    div {
                        h2 { class: "seccion-titulo", "¿Te gustaría una pieza para tu familia?" }
                        p { class: "seccion-intro",
                            "Cuéntanos la fecha de tu ceremonia, la talla y lo que tienes en mente. Te decimos con claridad qué podemos hacer."
                        }
                    }
                    div { class: "historia-cta-acciones",
                        a {
                            class: "btn btn-primary",
                            href: "{whatsapp}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "Escribir por WhatsApp"
                        }
                        Link {
                            to: Route::Catalog {},
                            class: "btn btn-linea-oscura",
                            onclick: move |_| busqueda.set(String::new()),
                            "Ver el catálogo"
                        }
                    }
                }
            }
        }
    }
}
