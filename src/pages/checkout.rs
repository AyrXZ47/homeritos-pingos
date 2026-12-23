//! Checkout: contacto, envío, método de entrega y pago en una sola página.

use dioxus::prelude::*;

use crate::api::{self, ClienteCheckout, DireccionCheckout, ItemCheckout};
use crate::cart;
use crate::Route;

#[derive(Clone, Debug, Default, PartialEq)]
struct Errores {
    nombre: String,
    correo: String,
    telefono: String,
    calle: String,
    ciudad: String,
    estado: String,
    cp: String,
    metodo: String,
}

impl Errores {
    fn hay(&self) -> bool {
        !self.nombre.is_empty()
            || !self.correo.is_empty()
            || !self.telefono.is_empty()
            || !self.calle.is_empty()
            || !self.ciudad.is_empty()
            || !self.estado.is_empty()
            || !self.cp.is_empty()
            || !self.metodo.is_empty()
    }
}

fn correo_valido(correo: &str) -> bool {
    let correo = correo.trim();
    if correo.is_empty() || correo.chars().any(|c| c.is_whitespace()) {
        return false;
    }
    let mut partes = correo.split('@');
    let Some(usuario) = partes.next() else {
        return false;
    };
    let Some(dominio) = partes.next() else {
        return false;
    };
    if partes.next().is_some() || usuario.is_empty() || dominio.len() < 3 {
        return false;
    }
    let Some(punto) = dominio.rfind('.') else {
        return false;
    };
    punto > 0 && punto < dominio.len() - 1 && !dominio.ends_with('.')
}

fn opcional(texto: &str) -> Option<String> {
    let t = texto.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

#[component]
pub fn Checkout() -> Element {
    let store = api::use_store();
    let cart = cart::use_cart();
    let nav = navigator();

    let mut nombre = use_signal(String::new);
    let mut correo = use_signal(String::new);
    let mut telefono = use_signal(String::new);
    let calle = use_signal(String::new);
    let interior = use_signal(String::new);
    let ciudad = use_signal(String::new);
    let estado_dir = use_signal(String::new);
    let cp = use_signal(String::new);
    let mut referencias = use_signal(String::new);
    let mut nota = use_signal(String::new);
    let mut metodo = use_signal(String::new);
    let mut errores = use_signal(Errores::default);
    let mut enviando = use_signal(|| false);
    let mut error_servidor = use_signal(String::new);
    let mut perfil_id = use_signal(|| None::<api::PerfilId>);

    // Si hay sesión PIGNUS ID, prellena contacto sin pisar lo que el usuario ya escribió.
    use_effect(move || {
        spawn(async move {
            if api::token_id_leer().is_none() {
                return;
            }
            if let Ok(respuesta) = api::obtener_perfil_id().await {
                if let Some(datos) = respuesta.perfil {
                    if nombre.peek().trim().is_empty() && !datos.nombre.trim().is_empty() {
                        nombre.set(datos.nombre.clone());
                    }
                    if correo.peek().trim().is_empty() && !datos.correo.trim().is_empty() {
                        correo.set(datos.correo.clone());
                    }
                    let tel = datos.telefono_txt();
                    if telefono.peek().trim().is_empty() && tel != "Sin teléfono" {
                        telefono.set(tel);
                    }
                    perfil_id.set(Some(datos));
                }
            }
        });
    });

    let items = cart.items.read().clone();

    if items.is_empty() {
        return rsx! {
            document::Title { "Checkout · Homerito's Pingos" }
            div { class: "pagina-checkout",
                div { class: "wrap estado-vacio estado-vacio--pagina",
                    div { class: "estado-arco", aria_hidden: "true" }
                    h1 { class: "estado-titulo", "Tu carrito está vacío" }
                    p { class: "estado-texto",
                        "Agrega al menos una pieza antes de pasar al checkout."
                    }
                    div { class: "estado-acciones",
                        Link { to: Route::Catalog {}, class: "btn btn-primary", "Ver el catálogo" }
                    }
                }
            }
        };
    }

    let subtotal = cart.subtotal_cents();
    let descuento = cart.descuento_aplicado();
    let codigo = cart.codigo();

    let metodo_actual = if !metodo().is_empty()
        && store.shipping_methods.iter().any(|m| m.id == metodo())
    {
        metodo()
    } else {
        store
            .shipping_methods
            .first()
            .map(|m| m.id.clone())
            .unwrap_or_default()
    };
    let metodo_obj = store.metodo_envio(&metodo_actual);
    let envio_cents = metodo_obj
        .as_ref()
        .map(|m| store.costo_envio(m, subtotal))
        .unwrap_or(0);
    let total = (subtotal - descuento + envio_cents).max(0);

    let errores_actuales = errores();
    let hay_metodos = !store.shipping_methods.is_empty();
    let enviando_actual = enviando();
    let items_resumen = items.clone();
    let error_servidor_actual = error_servidor();
    let perfil_id_actual = perfil_id();
    let envio_txt = if !hay_metodos {
        "Por definir".to_string()
    } else if let Some(ref m) = metodo_obj {
        if envio_cents == 0 && m.price_cents > 0 {
            "Gratis".to_string()
        } else if envio_cents == 0 {
            "Sin costo".to_string()
        } else {
            api::precio(envio_cents)
        }
    } else {
        "Por definir".to_string()
    };
    let total_txt = api::precio(total);
    let subtotal_txt = api::precio(subtotal);
    let descuento_txt = api::precio(descuento);
    let metodos = store.shipping_methods.clone();
    let metodo_actual_para_radios = metodo_actual.clone();
    let tienda = store.clone();

    rsx! {
        document::Title { "Checkout · Homerito's Pingos" }

        div { class: "pagina-checkout",
            header { class: "wrap checkout-cabeza",
                h1 { class: "checkout-titulo", "Finalizar pedido" }
                p { class: "checkout-intro",
                    "Completa tus datos y elige cómo quieres recibir tu pieza. Al confirmar te llevamos a la página de pago."
                }
            }

            form {
                class: "wrap checkout-grid",
                novalidate: true,
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    if enviando() {
                        return;
                    }
                    let nombre_val = nombre().trim().to_string();
                    let correo_val = correo().trim().to_string();
                    let telefono_val = telefono().trim().to_string();
                    let calle_val = calle().trim().to_string();
                    let ciudad_val = ciudad().trim().to_string();
                    let estado_val = estado_dir().trim().to_string();
                    let cp_val = cp().trim().to_string();

                    let mut nuevos = Errores::default();
                    if nombre_val.chars().count() < 2 {
                        nuevos.nombre = "Escribe tu nombre completo.".to_string();
                    }
                    if !correo_valido(&correo_val) {
                        nuevos.correo = "Escribe un correo válido, por ejemplo nombre@dominio.mx.".to_string();
                    }
                    let digitos_telefono = telefono_val.chars().filter(|c| c.is_ascii_digit()).count();
                    if digitos_telefono < 10 {
                        nuevos.telefono = "Escribe un teléfono de 10 dígitos con lada.".to_string();
                    }
                    if calle_val.chars().count() < 4 {
                        nuevos.calle = "Escribe tu calle y número.".to_string();
                    }
                    if ciudad_val.chars().count() < 2 {
                        nuevos.ciudad = "Escribe tu ciudad o municipio.".to_string();
                    }
                    if estado_val.chars().count() < 2 {
                        nuevos.estado = "Escribe tu estado.".to_string();
                    }
                    if cp_val.len() != 5 || !cp_val.chars().all(|c| c.is_ascii_digit()) {
                        nuevos.cp = "Escribe tu código postal de 5 dígitos.".to_string();
                    }
                    if !hay_metodos || metodo_actual.is_empty() {
                        nuevos.metodo = "No hay un método de envío disponible. Escríbenos por WhatsApp.".to_string();
                    }
                    if nuevos.hay() {
                        errores.set(nuevos);
                        return;
                    }
                    errores.set(Errores::default());
                    error_servidor.set(String::new());
                    enviando.set(true);

                    let payload = api::CheckoutPayload {
                        customer: ClienteCheckout {
                            name: nombre_val,
                            email: correo_val,
                            phone: telefono_val,
                        },
                        shipping_address: DireccionCheckout {
                            line1: calle_val,
                            line2: opcional(&interior()),
                            city: ciudad_val,
                            state: estado_val,
                            postal_code: cp_val,
                            country: "MX".to_string(),
                            references: opcional(&referencias()),
                        },
                        items: items
                            .iter()
                            .map(|i| ItemCheckout {
                                product_id: i.product_id.clone(),
                                variant_id: if i.variant_id.is_empty() {
                                    None
                                } else {
                                    Some(i.variant_id.clone())
                                },
                                quantity: i.quantity,
                            })
                            .collect(),
                        shipping_method_id: metodo_actual.clone(),
                        discount_code: if codigo.trim().is_empty() {
                            None
                        } else {
                            Some(codigo.trim().to_string())
                        },
                        customer_note: opcional(&nota()),
                    };

                    spawn(async move {
                        match api::crear_checkout(&payload).await {
                            Ok(respuesta) => {
                                if respuesta.payment_provider == "stripe" {
                                    if let Some(url) = respuesta
                                        .redirect_url
                                        .clone()
                                        .filter(|u| !u.trim().is_empty())
                                    {
                                        #[cfg(target_arch = "wasm32")]
                                        {
                                            if let Some(ventana) = web_sys::window() {
                                                let _ = ventana.location().set_href(&url);
                                            }
                                        }
                                        #[cfg(not(target_arch = "wasm32"))]
                                        {
                                            let _ = url;
                                        }
                                    } else {
                                        error_servidor.set(
                                            "No recibimos la dirección de pago. Inténtalo de nuevo."
                                                .to_string(),
                                        );
                                        enviando.set(false);
                                    }
                                } else if !respuesta.order_number.is_empty() {
                                    nav.push(Route::Simulado {
                                        order: Some(respuesta.order_number.clone()),
                                        token: Some(respuesta.order_token.clone()),
                                    });
                                } else if let Some(url) = respuesta.redirect_url.clone() {
                                    #[cfg(target_arch = "wasm32")]
                                    {
                                        if let Some(ventana) = web_sys::window() {
                                            let _ = ventana.location().set_href(&url);
                                        }
                                    }
                                    #[cfg(not(target_arch = "wasm32"))]
                                    {
                                        let _ = url;
                                    }
                                } else {
                                    error_servidor.set(
                                        "No pudimos iniciar el pago. Inténtalo de nuevo."
                                            .to_string(),
                                    );
                                    enviando.set(false);
                                }
                            }
                            Err(falla) => {
                                error_servidor.set(falla.message);
                                enviando.set(false);
                            }
                        }
                    });
                },

                div { class: "checkout-form",
                    if let Some(ref pid) = perfil_id_actual {
                        div { class: "checkout-cuenta-nota", role: "status",
                            span { "Estás comprando con tu PIGNUS ID de " }
                            strong { "{pid.nombre}" }
                            span { ". " }
                            Link { to: Route::Cuenta {}, class: "enlace", "Ver mi cuenta" }
                        }
                    }
                    if !error_servidor_actual.is_empty() {
                        div { class: "alerta-error", role: "alert",
                            p { class: "alerta-error-titulo", "No pudimos crear tu pedido" }
                            p { class: "alerta-error-texto", "{error_servidor_actual}" }
                        }
                    }

                    fieldset { class: "paso-checkout",
                        legend { class: "paso-leyenda",
                            span { class: "paso-leyenda-num", "01" }
                            "Contacto"
                        }
                        div { class: "campos campos--2",
                            CampoTexto {
                                id: "nombre",
                                etiqueta: "Nombre completo".to_string(),
                                nombre: "name".to_string(),
                                tipo: "text".to_string(),
                                autocomplete: "name".to_string(),
                                placeholder: "María Pérez".to_string(),
                                error: errores_actuales.nombre.clone(),
                                valor: nombre,
                                on_limpiar: move |_| {
                                    let mut e = errores;
                                    e.write().nombre.clear();
                                },
                            }
                            CampoTexto {
                                id: "correo",
                                etiqueta: "Correo electrónico".to_string(),
                                nombre: "email".to_string(),
                                tipo: "email".to_string(),
                                autocomplete: "email".to_string(),
                                placeholder: "maria@correo.mx".to_string(),
                                error: errores_actuales.correo.clone(),
                                valor: correo,
                                on_limpiar: move |_| {
                                    let mut e = errores;
                                    e.write().correo.clear();
                                },
                            }
                            CampoTexto {
                                id: "telefono",
                                etiqueta: "Teléfono o WhatsApp".to_string(),
                                nombre: "phone".to_string(),
                                tipo: "tel".to_string(),
                                autocomplete: "tel".to_string(),
                                placeholder: "492 123 4567".to_string(),
                                error: errores_actuales.telefono.clone(),
                                valor: telefono,
                                on_limpiar: move |_| {
                                    let mut e = errores;
                                    e.write().telefono.clear();
                                },
                            }
                        }
                        p { class: "paso-nota",
                            "Usamos estos datos solo para confirmar tu pedido y avisarte del envío."
                        }
                    }

                    fieldset { class: "paso-checkout",
                        legend { class: "paso-leyenda",
                            span { class: "paso-leyenda-num", "02" }
                            "Dirección de envío"
                        }
                        div { class: "campos campos--2",
                            CampoTexto {
                                id: "calle",
                                etiqueta: "Calle y número".to_string(),
                                nombre: "address-line1".to_string(),
                                tipo: "text".to_string(),
                                autocomplete: "address-line1".to_string(),
                                placeholder: "Av. Independencia 120".to_string(),
                                error: errores_actuales.calle.clone(),
                                valor: calle,
                                ancho: true,
                                on_limpiar: move |_| {
                                    let mut e = errores;
                                    e.write().calle.clear();
                                },
                            }
                            CampoTexto {
                                id: "interior",
                                etiqueta: "Interior, depto. o referencia corta (opcional)".to_string(),
                                nombre: "address-line2".to_string(),
                                tipo: "text".to_string(),
                                autocomplete: "address-line2".to_string(),
                                placeholder: "Casa blanca, portón azul".to_string(),
                                error: String::new(),
                                valor: interior,
                                ancho: true,
                            }
                            CampoTexto {
                                id: "ciudad",
                                etiqueta: "Ciudad o municipio".to_string(),
                                nombre: "city".to_string(),
                                tipo: "text".to_string(),
                                autocomplete: "address-level2".to_string(),
                                placeholder: "Loreto".to_string(),
                                error: errores_actuales.ciudad.clone(),
                                valor: ciudad,
                                on_limpiar: move |_| {
                                    let mut e = errores;
                                    e.write().ciudad.clear();
                                },
                            }
                            CampoTexto {
                                id: "estado",
                                etiqueta: "Estado".to_string(),
                                nombre: "state".to_string(),
                                tipo: "text".to_string(),
                                autocomplete: "address-level1".to_string(),
                                placeholder: "Zacatecas".to_string(),
                                error: errores_actuales.estado.clone(),
                                valor: estado_dir,
                                on_limpiar: move |_| {
                                    let mut e = errores;
                                    e.write().estado.clear();
                                },
                            }
                            CampoTexto {
                                id: "cp",
                                etiqueta: "Código postal".to_string(),
                                nombre: "postal-code".to_string(),
                                tipo: "text".to_string(),
                                autocomplete: "postal-code".to_string(),
                                placeholder: "98800".to_string(),
                                error: errores_actuales.cp.clone(),
                                valor: cp,
                                on_limpiar: move |_| {
                                    let mut e = errores;
                                    e.write().cp.clear();
                                },
                            }
                            label { class: "campo-grupo",
                                span { class: "campo-etiqueta", "País" }
                                input {
                                    class: "campo campo--fijo",
                                    r#type: "text",
                                    name: "country",
                                    value: "México",
                                    readonly: true,
                                }
                            }
                            label { class: "campo-grupo campo-grupo--ancho",
                                span { class: "campo-etiqueta", "Referencias para la entrega (opcional)" }
                                textarea {
                                    class: "campo campo--area",
                                    name: "references",
                                    rows: "3",
                                    placeholder: "Entre qué calles está, color de fachada, a quién preguntar…",
                                    value: "{referencias()}",
                                    oninput: move |e| referencias.set(e.value()),
                                }
                            }
                        }
                    }

                    fieldset { class: "paso-checkout",
                        legend { class: "paso-leyenda",
                            span { class: "paso-leyenda-num", "03" }
                            "Método de envío"
                        }
                        if hay_metodos {
                            div { class: "metodos", role: "radiogroup", aria_label: "Método de envío",
                                for m in metodos.into_iter() {
                                    {{
                                        let seleccionado = m.id == metodo_actual_para_radios;
                                        let costo = tienda.costo_envio(&m, subtotal);
                                        let etiqueta_precio = if costo == 0 && m.price_cents > 0 {
                                            "Gratis".to_string()
                                        } else if costo == 0 {
                                            "Sin costo".to_string()
                                        } else {
                                            api::precio(costo)
                                        };
                                        let nota_umbral = m
                                            .free_threshold_cents
                                            .filter(|t| *t > 0 && subtotal < *t && m.price_cents > 0)
                                            .map(|t| format!("Gratis en compras desde {}", api::precio(t)));
                                        let id_input = format!("envio-{}", m.id);
                                        let id_m = m.id.clone();
                                        rsx! {
                                            label { key: "{m.id}", class: if seleccionado { "metodo metodo--activo" } else { "metodo" },
                                                input {
                                                    class: "metodo-radio",
                                                    r#type: "radio",
                                                    name: "shipping-method",
                                                    id: "{id_input}",
                                                    value: "{m.id}",
                                                    checked: seleccionado,
                                                    onchange: move |_| metodo.set(id_m.clone()),
                                                }
                                                span { class: "metodo-cuerpo",
                                                    span { class: "metodo-fila",
                                                        span { class: "metodo-nombre", "{m.name}" }
                                                        span { class: "metodo-precio", "{etiqueta_precio}" }
                                                    }
                                                    if let Some(desc) = m.description.clone().filter(|d| !d.trim().is_empty()) {
                                                        span { class: "metodo-desc", "{desc}" }
                                                    }
                                                    if let Some(dias) = m.estimated_days.clone().filter(|d| !d.trim().is_empty()) {
                                                        span { class: "metodo-dias", "Tiempo estimado: {dias}" }
                                                    }
                                                    if let Some(nota_umbral) = nota_umbral {
                                                        span { class: "metodo-nota", "{nota_umbral}" }
                                                    }
                                                }
                                            }
                                        }
                                    }}
                                }
                            }
                            if !errores_actuales.metodo.is_empty() {
                                p { class: "campo-error", role: "alert", "{errores_actuales.metodo}" }
                            }
                        } else {
                            p { class: "campo-error",
                                "No hay métodos de envío configurados en este momento. Escríbenos por WhatsApp para coordinar tu entrega."
                            }
                        }
                    }

                    fieldset { class: "paso-checkout",
                        legend { class: "paso-leyenda",
                            span { class: "paso-leyenda-num", "04" }
                            "Nota y pago"
                        }
                        label { class: "campo-grupo",
                            span { class: "campo-etiqueta", "Nota para el taller (opcional)" }
                            textarea {
                                class: "campo campo--area",
                                name: "customer-note",
                                rows: "3",
                                placeholder: "Fecha de la ceremonia, algún detalle especial, indicaciones de entrega…",
                                value: "{nota()}",
                                oninput: move |e| nota.set(e.value()),
                            }
                        }
                        p { class: "paso-nota",
                            "Al confirmar tu pedido te llevamos a la página de pago. Si la tienda está en modo de pruebas, verás una página para simular el pago sin ningún cargo real. Los precios y existencias se confirman en el servidor."
                        }
                    }
                }

                aside { class: "resumen-checkout", aria_label: "Resumen del pedido",
                    h2 { class: "resumen-titulo", "Tu pedido" }
                    ul { class: "checkout-articulos",
                        for item in items_resumen.into_iter() {
                            li { class: "checkout-articulo", key: "{item.product_id}-{item.variant_id}",
                                span { class: "checkout-articulo-img hornacina",
                                    img { src: "{item.image}", alt: "", loading: "lazy" }
                                }
                                span { class: "checkout-articulo-datos",
                                    span { class: "checkout-articulo-nombre", "{item.name}" }
                                    span { class: "checkout-articulo-meta",
                                        "{item.variant_name} · {item.quantity} × {api::precio(item.price_cents)}"
                                    }
                                }
                                span { class: "checkout-articulo-total", "{api::precio(item.subtotal_cents())}" }
                            }
                        }
                    }

                    div { class: "resumen-fila",
                        span { "Subtotal" }
                        span { "{subtotal_txt}" }
                    }
                    if descuento > 0 {
                        div { class: "resumen-fila resumen-fila--descuento",
                            span { "Descuento ({codigo})" }
                            span { "−{descuento_txt}" }
                        }
                    }
                    div { class: "resumen-fila",
                        span { "Envío" }
                        span { "{envio_txt}" }
                    }
                    div { class: "resumen-fila resumen-fila--total",
                        span { "Total" }
                        span { "{total_txt}" }
                    }
                    if tienda.tax_included {
                        p { class: "resumen-nota", "IVA incluido en los precios." }
                    }
                    p { class: "checkout-pago-nota",
                        "Al confirmar te llevamos a la página de pago. Si la tienda está en modo de pruebas, podrás simular el pago sin cargo real."
                    }
                    button {
                        r#type: "submit",
                        class: "btn btn-primary btn--bloque",
                        disabled: enviando_actual,
                        if enviando_actual { "Preparando tu pedido…" } else { "Continuar al pago" }
                    }
                    Link { to: Route::Cart {}, class: "enlace resumen-seguir", "Volver al carrito" }
                }
            }
        }
    }
}

#[component]
fn CampoTexto(
    id: String,
    etiqueta: String,
    nombre: String,
    tipo: String,
    autocomplete: String,
    placeholder: String,
    error: String,
    valor: Signal<String>,
    #[props(default = false)] ancho: bool,
    #[props(default)] on_limpiar: EventHandler<()>,
) -> Element {
    let mut valor = valor;
    let con_error = !error.is_empty();
    let error_id = format!("error-{id}");
    rsx! {
        label { class: if ancho { "campo-grupo campo-grupo--ancho" } else { "campo-grupo" },
            span { class: "campo-etiqueta", "{etiqueta}" }
            input {
                id: "{id}",
                class: if con_error { "campo campo--error" } else { "campo" },
                r#type: "{tipo}",
                name: "{nombre}",
                autocomplete: "{autocomplete}",
                placeholder: "{placeholder}",
                value: "{valor()}",
                aria_invalid: if con_error { "true" } else { "false" },
                aria_describedby: if con_error { "{error_id}" } else { "" },
                oninput: move |e| {
                    valor.set(e.value());
                    on_limpiar.call(());
                },
            }
            if con_error {
                p { id: "{error_id}", class: "campo-error", "{error}" }
            }
        }
    }
}
