//! Homerito's Pingos — tienda Dioxus 0.7 (SPA WASM) para un atelier de
//! ropones de bautizo en Loreto, Zacatecas.
//!
//! El backend es PIGNUS V2 Comercio (ver `docs/COMERCIO.md` en PIGNUS); la base se configura en
//! build con `API_BASE` y por defecto es `http://127.0.0.1:3000`.

mod api;
mod assets;
mod cart;
mod components;
mod pages;

use dioxus::prelude::*;

use api::{BusquedaCtx, StoreCtx};
use components::SiteLayout;
use pages::{
    Cart, Catalog, CatalogCategory, Checkout, Contacto, Cuenta, Exito, Historia, Home, NotFound,
    Politicas, Product, Seguimiento, Simulado,
};

const CSS: Asset = asset!("/assets/main.css");
const FAVICON: Asset = asset!("/assets/img/mark.webp");
const FUENTE_FRAUNCES: Asset = asset!("/assets/fonts/fraunces-latin.woff2");
const FUENTE_FRAUNCES_ITALICA: Asset = asset!("/assets/fonts/fraunces-italic-latin.woff2");
const FUENTE_HANKEN: Asset = asset!("/assets/fonts/hanken-grotesk-latin.woff2");

/// Rutas de la tienda. El layout vive en `SiteLayout` (cabecera + pie) y las
/// páginas de pago/confirmación conservan la misma navegación.
#[derive(Clone, Routable, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[rustfmt::skip]
pub enum Route {
    #[layout(SiteLayout)]
        #[route("/")]
        Home {},
        #[route("/catalogo")]
        Catalog {},
        #[route("/catalogo/:category")]
        CatalogCategory { category: String },
        #[route("/producto/:slug")]
        Product { slug: String },
        #[route("/carrito")]
        Cart {},
        #[route("/checkout")]
        Checkout {},
        #[route("/checkout/simulado?:order&:token")]
        Simulado { order: Option<String>, token: Option<String> },
        #[route("/checkout/exito?:order&:token")]
        Exito { order: Option<String>, token: Option<String> },
        #[route("/seguimiento")]
        Seguimiento {},
        #[route("/historia")]
        Historia {},
        #[route("/contacto")]
        Contacto {},
        #[route("/cuenta")]
        Cuenta {},
        #[route("/politicas")]
        Politicas {},
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

/// `@font-face` con las URLs hasheadas que resuelve `asset!`. Fraunces
/// (display, variable) y Hanken Grotesk (texto), subconjunto latino.
fn estilos_fuentes() -> String {
    format!(
        "@font-face{{font-family:'Fraunces';font-style:normal;font-weight:300 700;font-display:swap;src:url({FUENTE_FRAUNCES}) format('woff2');}}\
@font-face{{font-family:'Fraunces';font-style:italic;font-weight:300 700;font-display:swap;src:url({FUENTE_FRAUNCES_ITALICA}) format('woff2');}}\
@font-face{{font-family:'Hanken Grotesk';font-style:normal;font-weight:300 700;font-display:swap;src:url({FUENTE_HANKEN}) format('woff2');}}"
    )
}

/// Revelado sutil al hacer scroll para `.revelar`: un solo observador,
/// escalonado por orden entre hermanos. Si el usuario pide menos movimiento o
/// no hay IntersectionObserver, no se agrega la clase `con-motion` y todo el
/// contenido queda visible sin animación.
const GUION_MOVIMIENTO: &str = r#"
(() => {
  try {
    const raiz = document.documentElement;
    const reducir = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reducir || !('IntersectionObserver' in window)) return;
    raiz.classList.add('con-motion');
    const observador = new IntersectionObserver((entradas) => {
      for (const entrada of entradas) {
        if (entrada.isIntersecting) {
          entrada.target.classList.add('revelado');
          observador.unobserve(entrada.target);
        }
      }
    }, { threshold: 0.08, rootMargin: '0px 0px -4% 0px' });
    let programado = 0;
    const preparar = () => {
      cancelAnimationFrame(programado);
      programado = requestAnimationFrame(() => {
        document.querySelectorAll('.revelar:not(.revelado)').forEach((el) => {
          const padre = el.parentElement;
          const hermanos = padre
            ? Array.from(padre.children).filter((h) => h.classList && h.classList.contains('revelar'))
            : [];
          el.style.setProperty('--i', String(Math.min(Math.max(0, hermanos.indexOf(el)), 5)));
          observador.observe(el);
        });
      });
    };
    preparar();
    new MutationObserver(preparar).observe(document.body, { childList: true, subtree: true });
  } catch (_) {}
})();
"#;

fn main() {
    dioxus::launch(App);
}

#[component]
pub fn App() -> Element {
    let mut tienda = use_signal(|| None::<api::Store>);
    use_context_provider(|| StoreCtx(tienda));

    let busqueda = use_signal(String::new);
    use_context_provider(|| BusquedaCtx(busqueda));

    let _carrito = cart::use_cart_provider();

    use_future(move || async move {
        if let Ok(datos) = api::obtener_tienda().await {
            tienda.set(Some(datos));
        }
    });

    use_effect(move || {
        let _ = document::eval("document.documentElement.lang = 'es-MX';");
        spawn(async move {
            let _ = document::eval(GUION_MOVIMIENTO).await;
        });
    });

    rsx! {
        document::Link { rel: "stylesheet", href: CSS }
        document::Link { rel: "icon", href: FAVICON, r#type: "image/webp" }
        document::Link { rel: "preload", href: FUENTE_FRAUNCES, r#as: "font", crossorigin: "anonymous" }
        document::Link { rel: "preload", href: FUENTE_HANKEN, r#as: "font", crossorigin: "anonymous" }
        document::Style { {estilos_fuentes()} }
        document::Meta {
            name: "description",
            content: "Ropones de bautizo y ropa de ceremonia para bebés y niños, hechos a mano en Loreto, Zacatecas. Piezas para heredar, atención personal por WhatsApp y envíos a todo México.",
        }
        document::Meta { name: "theme-color", content: "#14251F" }
        Router::<Route> {}
    }
}
