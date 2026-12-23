//! Mi cuenta PIGNUS ID: registro, verificación de correo y teléfono, login con
//! código y perfil con verificaciones progresivas de identidad.

use dioxus::prelude::*;

use crate::api::{self, PerfilId};

#[derive(Clone, Debug, PartialEq)]
struct ArchivoBase64 {
    mime: String,
    b64: String,
}

#[derive(Clone, Debug, PartialEq)]
enum Paso {
    Registro,
    VerificarCorreo {
        correo: String,
        enmascarado: String,
        mensaje: String,
        codigo_dev: Option<String>,
    },
    VerificarTelefono {
        telefono: String,
        perfil: PerfilId,
        codigo_dev: Option<String>,
    },
    Login,
    VerificarLogin {
        correo: String,
        enmascarado: Option<String>,
        mensaje: String,
        codigo_dev: Option<String>,
    },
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

fn enmascarar_correo(correo: &str) -> String {
    let correo = correo.trim();
    match correo.split_once('@') {
        Some((usuario, dominio)) if !usuario.is_empty() && !dominio.is_empty() => {
            let inicial: String = usuario.chars().take(1).collect();
            format!("{inicial}***@{dominio}")
        }
        _ => correo.to_string(),
    }
}

#[cfg(target_arch = "wasm32")]
fn leer_imagen(id: &str, mut destino: Signal<Option<ArchivoBase64>>, mut error: Signal<String>) {
    use wasm_bindgen::JsCast;

    let Some(ventana) = web_sys::window() else {
        return;
    };
    let Some(documento) = ventana.document() else {
        return;
    };
    let Some(elemento) = documento.get_element_by_id(id) else {
        return;
    };
    let Some(input) = elemento.dyn_ref::<web_sys::HtmlInputElement>() else {
        return;
    };
    let Some(archivo) = input.files().and_then(|f| f.get(0)) else {
        destino.set(None);
        return;
    };
    if archivo.size() > 4.0 * 1024.0 * 1024.0 {
        error.set("La imagen supera 4 MB. Elige una foto más ligera.".to_string());
        input.set_value("");
        return;
    }
    let lector = match web_sys::FileReader::new() {
        Ok(l) => l,
        Err(_) => {
            error.set("No pudimos leer la imagen. Inténtalo de nuevo.".to_string());
            return;
        }
    };
    error.set(String::new());
    let lector_cb = lector.clone();
    let onload = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        if let Ok(resultado) = lector_cb.result() {
            if let Some(texto) = resultado.as_string() {
                if let Some((encabezado, b64)) = texto.split_once(";base64,") {
                    let mime = encabezado.trim_start_matches("data:").to_string();
                    if !b64.is_empty() {
                        destino.set(Some(ArchivoBase64 {
                            mime,
                            b64: b64.to_string(),
                        }));
                        return;
                    }
                }
                error.set("No pudimos procesar la imagen. Prueba con otra.".to_string());
            }
        }
    });
    lector.set_onloadend(Some(onload.as_ref().unchecked_ref()));
    onload.forget();
    if lector.read_as_data_url(&archivo).is_err() {
        error.set("No pudimos leer la imagen. Inténtalo de nuevo.".to_string());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn leer_imagen(
    _id: &str,
    _destino: Signal<Option<ArchivoBase64>>,
    _error: Signal<String>,
) {
}

#[component]
fn Campo(
    id: String,
    etiqueta: String,
    tipo: String,
    autocomplete: String,
    placeholder: String,
    valor: Signal<String>,
    #[props(default)] ayuda: String,
) -> Element {
    let mut valor = valor;
    let con_ayuda = !ayuda.is_empty();
    let ayuda_id = format!("ayuda-{id}");
    rsx! {
        label { class: "campo-grupo",
            span { class: "campo-etiqueta", "{etiqueta}" }
            input {
                id: "{id}",
                class: "campo",
                r#type: "{tipo}",
                name: "{id}",
                autocomplete: "{autocomplete}",
                placeholder: "{placeholder}",
                value: "{valor()}",
                aria_describedby: if con_ayuda { "{ayuda_id}" } else { "" },
                oninput: move |e| valor.set(e.value()),
            }
            if con_ayuda {
                p { id: "{ayuda_id}", class: "cuenta-ayuda", "{ayuda}" }
            }
        }
    }
}

#[component]
fn Check(
    id: String,
    checked: bool,
    etiqueta: String,
    #[props(default)] ayuda: String,
    on_cambio: EventHandler<bool>,
) -> Element {
    rsx! {
        label { class: "cuenta-check",
            input {
                id: "{id}",
                r#type: "checkbox",
                checked: checked,
                onchange: move |e| on_cambio.call(e.checked()),
            }
            span { class: "cuenta-check-texto",
                span { class: "cuenta-check-titulo", "{etiqueta}" }
                if !ayuda.is_empty() {
                    span { class: "cuenta-ayuda", "{ayuda}" }
                }
            }
        }
    }
}

#[component]
pub fn Cuenta() -> Element {
    let mut cargando = use_signal(|| true);
    let mut perfil = use_signal(|| None::<PerfilId>);
    let mut paso = use_signal(|| Paso::Registro);

    let nombre = use_signal(String::new);
    let correo = use_signal(String::new);
    let telefono = use_signal(String::new);
    let mut acepta_privacidad = use_signal(|| false);
    let mut acepta_red = use_signal(|| false);
    let mut codigo = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut enviando = use_signal(|| false);

    let curp = use_signal(String::new);
    let mut acepta_verificacion = use_signal(|| false);
    let mut enviando_identidad = use_signal(|| false);
    let mut error_identidad = use_signal(String::new);
    let mut mensaje_identidad = use_signal(String::new);

    let mut ine_frente = use_signal(|| None::<ArchivoBase64>);
    let mut ine_reverso = use_signal(|| None::<ArchivoBase64>);
    let mut acepta_ine = use_signal(|| false);
    let mut enviando_ine = use_signal(|| false);
    let mut error_ine = use_signal(String::new);
    let mut mensaje_ine = use_signal(String::new);
    let mut saliendo = use_signal(|| false);

    // Carga inicial: si hay token guardado, recupera el perfil de PIGNUS ID.
    use_effect(move || {
        spawn(async move {
            if api::token_id_leer().is_some() {
                match api::obtener_perfil_id().await {
                    Ok(respuesta) => {
                        if let Some(datos) = respuesta.perfil {
                            perfil.set(Some(datos));
                        } else {
                            api::token_id_borrar();
                        }
                    }
                    Err(falla) => {
                        if matches!(falla.status, Some(401) | Some(403)) {
                            api::token_id_borrar();
                        } else {
                            error.set(falla.message);
                        }
                    }
                }
            }
            cargando.set(false);
        });
    });

    // Enter para verificar identidad usa el mismo manejador que el botón.
    let mut verificar_identidad = move || {
        let curp_val = curp().trim().to_uppercase();
        if curp_val.chars().count() != 18 {
            error_identidad.set("Escribe tu CURP completa de 18 caracteres.".to_string());
            return;
        }
        if !acepta_verificacion() {
            error_identidad
                .set("Marca la autorización para validar tu CURP.".to_string());
            return;
        }
        if enviando_identidad() {
            return;
        }
        error_identidad.set(String::new());
        mensaje_identidad.set(String::new());
        enviando_identidad.set(true);
        let curp_envio = curp_val;
        spawn(async move {
            match api::verificar_identidad_id(&curp_envio).await {
                Ok(respuesta) => {
                    if let Some(datos) = respuesta.perfil {
                        perfil.set(Some(datos));
                    }
                    mensaje_identidad.set(respuesta.mensaje.unwrap_or_else(|| {
                        "Revisamos tu identidad. El resultado ya está en tu perfil.".to_string()
                    }));
                    acepta_verificacion.set(false);
                }
                Err(falla) => {
                    error_identidad.set(falla.message);
                }
            }
            enviando_identidad.set(false);
        });
    };

    let mut verificar_ine = move || {
        if enviando_ine() {
            return;
        }
        let (Some(frente), Some(reverso)) = (ine_frente(), ine_reverso()) else {
            error_ine.set("Sube las dos imágenes de tu INE, frente y reverso.".to_string());
            return;
        };
        if !acepta_ine() {
            error_ine.set("Marca la autorización para leer tu INE.".to_string());
            return;
        }
        error_ine.set(String::new());
        mensaje_ine.set(String::new());
        enviando_ine.set(true);
        spawn(async move {
            match api::verificar_ine_id(&frente.b64, &frente.mime, &reverso.b64, &reverso.mime)
                .await
            {
                Ok(respuesta) => {
                    if let Some(datos) = respuesta.perfil {
                        perfil.set(Some(datos));
                    }
                    mensaje_ine.set(
                        "Recibimos tu INE y actualizamos tu verificación.".to_string(),
                    );
                    error_ine.set(String::new());
                    ine_frente.set(None);
                    ine_reverso.set(None);
                    acepta_ine.set(false);
                }
                Err(falla) => {
                    error_ine.set(falla.message);
                }
            }
            enviando_ine.set(false);
        });
    };

    let mut cerrar_sesion = move || {
        if saliendo() {
            return;
        }
        saliendo.set(true);
        spawn(async move {
            let _ = api::cerrar_sesion_id().await;
            api::token_id_borrar();
            perfil.set(None);
            paso.set(Paso::Login);
            codigo.set(String::new());
            error.set(String::new());
            error_identidad.set(String::new());
            mensaje_identidad.set(String::new());
            error_ine.set(String::new());
            mensaje_ine.set(String::new());
            saliendo.set(false);
        });
    };

    let perfil_actual = perfil();
    let cargando_actual = cargando();
    let paso_actual = paso();
    let error_actual = error();
    let enviando_actual = enviando();
    let en_registro = matches!(&paso_actual, Paso::Registro);
    let en_login = matches!(&paso_actual, Paso::Login);

    rsx! {
        document::Title { "Mi cuenta · Homerito's Pingos" }

        div { class: "pagina-cuenta",
            header { class: "wrap cuenta-cabeza",
                p { class: "cuenta-sobretitulo", "PIGNUS ID" }
                h1 { class: "cuenta-titulo",
                    if perfil_actual.is_some() {
                        "Tu cuenta PIGNUS ID"
                    } else {
                        "Una sola identidad para tus compras."
                    }
                }
                p { class: "cuenta-intro",
                    "Con tu PIGNUS ID confirmas tu correo y teléfono una vez y tus pedidos quedan ligados a tu perfil. También puedes comprar como invitado cuando quieras."
                }
            }

            div { class: "wrap cuenta-cuerpo",
                if cargando_actual {
                    div { class: "cuenta-panel cuenta-cargando", role: "status", aria_live: "polite",
                        p { "Cargando tu cuenta…" }
                    }
                }

                if let Some(ref p) = perfil_actual {
                    section { class: "cuenta-panel", aria_label: "Perfil PIGNUS ID",
                        div { class: "cuenta-perfil-cabeza",
                            div {
                                h2 { class: "cuenta-nombre", "{p.nombre}" }
                                p { class: "cuenta-correo", "{p.correo}" }
                            }
                            span {
                                class: if p.es_verificado() { "cuenta-chip cuenta-chip--ok" } else { "cuenta-chip cuenta-chip--pendiente" },
                                if p.es_verificado() { "Nivel verificado" } else { "Nivel básico" }
                            }
                        }

                        if p.es_verificado() && p.consentimiento_red {
                            p { class: "cuenta-nota-red",
                                "Tu perfil verificado se comparte con la red PIGNUS para que otros negocios puedan confirmar tu identidad."
                            }
                        } else if p.es_verificado() {
                            p { class: "cuenta-nota-red",
                                "Tu perfil está verificado, pero elegiste no compartirlo en la red PIGNUS."
                            }
                        }

                        dl { class: "cuenta-datos",
                            div { class: "cuenta-dato",
                                dt { "Correo electrónico" }
                                dd {
                                    span { "{p.correo}" }
                                    span {
                                        class: if p.correo_verificado { "cuenta-chip cuenta-chip--ok" } else { "cuenta-chip cuenta-chip--pendiente" },
                                        if p.correo_verificado { "Verificado" } else { "Pendiente" }
                                    }
                                }
                            }
                            div { class: "cuenta-dato",
                                dt { "Teléfono" }
                                dd {
                                    span { "{p.telefono_txt()}" }
                                    span {
                                        class: if p.telefono_verificado { "cuenta-chip cuenta-chip--ok" } else { "cuenta-chip cuenta-chip--pendiente" },
                                        if p.telefono_verificado { "Verificado" } else { "Pendiente" }
                                    }
                                }
                            }
                            div { class: "cuenta-dato",
                                dt { "Identidad (CURP)" }
                                dd {
                                    if let Some(ref curp_perfil) = p.curp {
                                        span { "{curp_perfil}" }
                                    }
                                    span {
                                        class: if p.identidad_verificada { "cuenta-chip cuenta-chip--ok" } else { "cuenta-chip cuenta-chip--pendiente" },
                                        if p.identidad_verificada {
                                            "Identidad verificada"
                                        } else if p.curp_verificada {
                                            "CURP validada"
                                        } else {
                                            "Pendiente"
                                        }
                                    }
                                }
                            }
                            div { class: "cuenta-dato",
                                dt { "INE" }
                                dd {
                                    span { "Lista Nominal" }
                                    span {
                                        class: if p.ine_verificada { "cuenta-chip cuenta-chip--ok" } else { "cuenta-chip cuenta-chip--pendiente" },
                                        if p.ine_verificada { "Verificada" } else { "Pendiente" }
                                    }
                                }
                            }
                        }

                        if !p.identidad_verificada {
                            section { class: "cuenta-seccion", aria_label: "Verificar identidad",
                                h2 { class: "cuenta-seccion-titulo", "Verifica tu identidad" }
                                p { class: "cuenta-seccion-texto",
                                    "La verificación es opcional y progresiva. Con tu CURP consultamos la autoridad; si además subes tu INE, validamos que aparezca vigente en la Lista Nominal."
                                }

                                if !mensaje_identidad().is_empty() {
                                    p { class: "cuenta-alerta cuenta-alerta--ok", role: "status", "{mensaje_identidad()}" }
                                }
                                if !error_identidad().is_empty() {
                                    div { class: "alerta-error", role: "alert",
                                        p { class: "alerta-error-texto", "{error_identidad()}" }
                                    }
                                }

                                form {
                                    class: "cuenta-form",
                                    onsubmit: move |e: FormEvent| {
                                        e.prevent_default();
                                        verificar_identidad();
                                    },
                                    Campo {
                                        id: "curp".to_string(),
                                        etiqueta: "CURP".to_string(),
                                        tipo: "text".to_string(),
                                        autocomplete: "off".to_string(),
                                        placeholder: "GOPM850101HDFRRN09".to_string(),
                                        valor: curp,
                                        ayuda: "18 caracteres, como aparece en tu INE o acta.".to_string(),
                                    }
                                    Check {
                                        id: "acepta-verificacion".to_string(),
                                        checked: acepta_verificacion(),
                                        etiqueta: "Autorizo validar mi CURP para verificar mi identidad.".to_string(),
                                        on_cambio: move |v| acepta_verificacion.set(v),
                                    }
                                    button {
                                        r#type: "submit",
                                        class: "btn btn-primary",
                                        disabled: enviando_identidad(),
                                        if enviando_identidad() { "Validando…" } else { "Verificar identidad" }
                                    }
                                }

                                div { class: "cuenta-ine",
                                    h3 { class: "cuenta-subtitulo", "Sube tu INE (opcional)" }
                                    p { class: "cuenta-seccion-texto",
                                        "Necesitamos una foto del frente y otra del reverso. Tus imágenes solo se usan para esta verificación."
                                    }
                                    if !mensaje_ine().is_empty() {
                                        p { class: "cuenta-alerta cuenta-alerta--ok", role: "status", "{mensaje_ine()}" }
                                    }
                                    if !error_ine().is_empty() {
                                        p { class: "campo-error", role: "alert", "{error_ine()}" }
                                    }
                                    div { class: "campos campos--2",
                                        label { class: "campo-grupo",
                                            span { class: "campo-etiqueta", "INE por el frente" }
                                            input {
                                                id: "ine-frente",
                                                class: "campo cuenta-archivo",
                                                r#type: "file",
                                                accept: "image/*",
                                                onchange: move |_| leer_imagen("ine-frente", ine_frente, error_ine),
                                            }
                                            if let Some(ref img) = ine_frente() {
                                                span { class: "cuenta-ayuda", "Imagen lista · {img.mime}" }
                                            }
                                        }
                                        label { class: "campo-grupo",
                                            span { class: "campo-etiqueta", "INE por el reverso" }
                                            input {
                                                id: "ine-reverso",
                                                class: "campo cuenta-archivo",
                                                r#type: "file",
                                                accept: "image/*",
                                                onchange: move |_| leer_imagen("ine-reverso", ine_reverso, error_ine),
                                            }
                                            if let Some(ref img) = ine_reverso() {
                                                span { class: "cuenta-ayuda", "Imagen lista · {img.mime}" }
                                            }
                                        }
                                    }
                                    Check {
                                        id: "acepta-ine".to_string(),
                                        checked: acepta_ine(),
                                        etiqueta: "Autorizo leer mi INE para verificar mi identidad.".to_string(),
                                        on_cambio: move |v| acepta_ine.set(v),
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn btn-linea-oscura",
                                        disabled: enviando_ine() || ine_frente().is_none() || ine_reverso().is_none() || !acepta_ine(),
                                        onclick: move |_| verificar_ine(),
                                        if enviando_ine() { "Enviando INE…" } else { "Enviar INE" }
                                    }
                                }
                            }
                        } else {
                            div { class: "cuenta-seccion",
                                h2 { class: "cuenta-seccion-titulo", "Identidad verificada" }
                                p { class: "cuenta-seccion-texto",
                                    "Tu CURP quedó validada. Ya puedes comprar con tu PIGNUS ID en la red PIGNUS."
                                }
                            }
                        }

                        div { class: "cuenta-acciones",
                            Link { to: crate::Route::Catalog {}, class: "btn btn-linea-oscura", "Seguir comprando" }
                            button {
                                r#type: "button",
                                class: "btn btn-linea-oscura",
                                disabled: saliendo(),
                                onclick: move |_| cerrar_sesion(),
                                if saliendo() { "Cerrando sesión…" } else { "Cerrar sesión" }
                            }
                        }
                    }
                }

                if perfil_actual.is_none() && !cargando_actual {
                    div { class: "cuenta-panel",
                        if en_registro || en_login {
                            div { class: "cuenta-pestanas", role: "tablist", aria_label: "Acceso a PIGNUS ID",
                                button {
                                    r#type: "button",
                                    role: "tab",
                                    aria_selected: if en_registro { "true" } else { "false" },
                                    class: if en_registro { "cuenta-pestana cuenta-pestana--activa" } else { "cuenta-pestana" },
                                    onclick: move |_| {
                                        error.set(String::new());
                                        codigo.set(String::new());
                                        paso.set(Paso::Registro);
                                    },
                                    "Crear cuenta"
                                }
                                button {
                                    r#type: "button",
                                    role: "tab",
                                    aria_selected: if en_login { "true" } else { "false" },
                                    class: if en_login { "cuenta-pestana cuenta-pestana--activa" } else { "cuenta-pestana" },
                                    onclick: move |_| {
                                        error.set(String::new());
                                        codigo.set(String::new());
                                        paso.set(Paso::Login);
                                    },
                                    "Ya tengo cuenta"
                                }
                            }
                        }

                        if !error_actual.is_empty() {
                            div { class: "alerta-error", role: "alert",
                                p { class: "alerta-error-texto", "{error_actual}" }
                            }
                        }

                        {match paso_actual {
                            Paso::Registro => {
                                rsx! {
                                    form {
                                        class: "cuenta-form",
                                        onsubmit: move |e: FormEvent| {
                                            e.prevent_default();
                                            if enviando() {
                                                return;
                                            }
                                            let nombre_val = nombre().trim().to_string();
                                            let correo_val = correo().trim().to_string();
                                            let telefono_val = telefono().trim().to_string();
                                            if nombre_val.chars().count() < 2 {
                                                error.set("Escribe tu nombre completo.".to_string());
                                                return;
                                            }
                                            if !correo_valido(&correo_val) {
                                                error.set("Escribe un correo válido, por ejemplo nombre@dominio.mx.".to_string());
                                                return;
                                            }
                                            let digitos = telefono_val.chars().filter(|c| c.is_ascii_digit()).count();
                                            if digitos < 10 {
                                                error.set("Escribe un teléfono de 10 dígitos con lada.".to_string());
                                                return;
                                            }
                                            if !acepta_privacidad() {
                                                error.set("Para crear tu PIGNUS ID necesitas aceptar el aviso de privacidad.".to_string());
                                                return;
                                            }
                                            error.set(String::new());
                                            enviando.set(true);
                                            let red = acepta_red();
                                            spawn(async move {
                                                match api::registrar_id(
                                                    &nombre_val,
                                                    &correo_val,
                                                    &telefono_val,
                                                    true,
                                                    red,
                                                )
                                                .await
                                                {
                                                    Ok(respuesta) if respuesta.status == "success" => {
                                                        let enmascarado = respuesta
                                                            .correo_enmascarado
                                                            .clone()
                                                            .filter(|c| !c.trim().is_empty())
                                                            .unwrap_or_else(|| enmascarar_correo(&correo_val));
                                                        let mensaje = respuesta
                                                            .mensaje
                                                            .clone()
                                                            .filter(|m| !m.trim().is_empty())
                                                            .unwrap_or_else(|| {
                                                                format!("Te enviamos un código de 6 dígitos a {enmascarado}.")
                                                            });
                                                        codigo.set(String::new());
                                                        error.set(String::new());
                                                        paso.set(Paso::VerificarCorreo {
                                                            correo: correo_val.clone(),
                                                            enmascarado,
                                                            mensaje,
                                                            codigo_dev: respuesta.codigo_dev.clone(),
                                                        });
                                                    }
                                                    Ok(respuesta) => {
                                                        error.set(respuesta.mensaje.unwrap_or_else(|| {
                                                            "No pudimos crear tu cuenta. Revisa los datos e inténtalo de nuevo.".to_string()
                                                        }));
                                                    }
                                                    Err(falla) => error.set(falla.message),
                                                }
                                                enviando.set(false);
                                            });
                                        },
                                        Campo {
                                            id: "nombre".to_string(),
                                            etiqueta: "Nombre completo".to_string(),
                                            tipo: "text".to_string(),
                                            autocomplete: "name".to_string(),
                                            placeholder: "María Pérez".to_string(),
                                            valor: nombre,
                                        }
                                        Campo {
                                            id: "correo".to_string(),
                                            etiqueta: "Correo electrónico".to_string(),
                                            tipo: "email".to_string(),
                                            autocomplete: "email".to_string(),
                                            placeholder: "maria@correo.mx".to_string(),
                                            valor: correo,
                                        }
                                        Campo {
                                            id: "telefono".to_string(),
                                            etiqueta: "Teléfono o WhatsApp".to_string(),
                                            tipo: "tel".to_string(),
                                            autocomplete: "tel".to_string(),
                                            placeholder: "492 123 4567".to_string(),
                                            valor: telefono,
                                        }
                                        Check {
                                            id: "acepta-privacidad".to_string(),
                                            checked: acepta_privacidad(),
                                            etiqueta: "Acepto el aviso de privacidad y el tratamiento de mis datos.".to_string(),
                                            on_cambio: move |v| acepta_privacidad.set(v),
                                        }
                                        Check {
                                            id: "acepta-red".to_string(),
                                            checked: acepta_red(),
                                            etiqueta: "Acepto compartir mi perfil verificado en la red PIGNUS.".to_string(),
                                            ayuda: "Opcional. Ayuda a otros negocios de la red a confirmar tu identidad; puedes cambiarlo después.".to_string(),
                                            on_cambio: move |v| acepta_red.set(v),
                                        }
                                        button {
                                            r#type: "submit",
                                            class: "btn btn-primary btn--bloque",
                                            disabled: enviando_actual,
                                            if enviando_actual { "Creando tu cuenta…" } else { "Crear mi PIGNUS ID" }
                                        }
                                        p { class: "cuenta-ayuda",
                                            "Te pediremos un código por correo y otro por teléfono para confirmar que son tuyos."
                                        }
                                    }
                                }
                            }
                            Paso::VerificarCorreo { correo: correo_verif, enmascarado, mensaje, codigo_dev } => {
                                let correo_form = correo_verif.clone();
                                let dev_boton = codigo_dev.clone();
                                rsx! {
                                    form {
                                        class: "cuenta-form",
                                        onsubmit: move |e: FormEvent| {
                                            e.prevent_default();
                                            if enviando() {
                                                return;
                                            }
                                            let codigo_val = codigo().trim().to_string();
                                            if codigo_val.len() < 4 {
                                                error.set("Escribe el código que llegó a tu correo.".to_string());
                                                return;
                                            }
                                            error.set(String::new());
                                            enviando.set(true);
                                            let correo_envio = correo_form.clone();
                                            spawn(async move {
                                                match api::verificar_correo_id(&correo_envio, &codigo_val).await {
                                                    Ok(respuesta) if respuesta.status == "success" && !respuesta.token.trim().is_empty() => {
                                                        api::token_id_guardar(&respuesta.token);
                                                        let datos = respuesta.perfil.clone().unwrap_or_default();
                                                        let pendiente_telefono = respuesta
                                                            .telefono_otp_enviado
                                                            .unwrap_or(!datos.telefono_verificado);
                                                        codigo.set(String::new());
                                                        error.set(String::new());
                                                        if pendiente_telefono {
                                                            let tel = datos.telefono_txt();
                                                            paso.set(Paso::VerificarTelefono {
                                                                telefono: if tel == "Sin teléfono" { String::new() } else { tel },
                                                                perfil: datos,
                                                                codigo_dev: respuesta.codigo_telefono_dev.clone(),
                                                            });
                                                        } else {
                                                            perfil.set(Some(datos));
                                                            paso.set(Paso::Registro);
                                                        }
                                                    }
                                                    Ok(respuesta) => {
                                                        error.set(respuesta.mensaje.unwrap_or_else(|| {
                                                            "No pudimos verificar el código. Revísalo e inténtalo de nuevo.".to_string()
                                                        }));
                                                    }
                                                    Err(falla) => error.set(falla.message),
                                                }
                                                enviando.set(false);
                                            });
                                        },
                                        h2 { class: "cuenta-seccion-titulo", "Revisa tu correo" }
                                        p { class: "cuenta-seccion-texto", "{mensaje}" }
                                        if !enmascarado.is_empty() {
                                            p { class: "cuenta-ayuda", "Correo: {enmascarado}" }
                                        }
                                        Campo {
                                            id: "codigo-correo".to_string(),
                                            etiqueta: "Código de verificación".to_string(),
                                            tipo: "text".to_string(),
                                            autocomplete: "one-time-code".to_string(),
                                            placeholder: "000000".to_string(),
                                            valor: codigo,
                                        }
                                        if let Some(ref dev) = codigo_dev {
                                            div { class: "cuenta-dev", role: "note",
                                                span { "Código de desarrollo (entorno de pruebas): " }
                                                code { "{dev}" }
                                                if !dev.trim().is_empty() {
                                                    button {
                                                        r#type: "button",
                                                        class: "enlace enlace--boton",
                                                        onclick: move |_| {
                                                            if let Some(ref valor) = dev_boton {
                                                                codigo.set(valor.clone());
                                                            }
                                                        },
                                                        "Usar este código"
                                                    }
                                                }
                                            }
                                        }
                                        button {
                                            r#type: "submit",
                                            class: "btn btn-primary btn--bloque",
                                            disabled: enviando_actual,
                                            if enviando_actual { "Verificando…" } else { "Verificar correo" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "enlace enlace--boton",
                                            onclick: move |_| {
                                                error.set(String::new());
                                                codigo.set(String::new());
                                                paso.set(Paso::Registro);
                                            },
                                            "Cambiar correo"
                                        }
                                    }
                                }
                            }
                            Paso::VerificarTelefono { telefono: telefono_verif, perfil: perfil_pendiente, codigo_dev } => {
                                let dev_boton = codigo_dev.clone();
                                let perfil_al_omitir = perfil_pendiente.clone();
                                let perfil_respaldo = perfil_pendiente.clone();
                                rsx! {
                                    form {
                                        class: "cuenta-form",
                                        onsubmit: move |e: FormEvent| {
                                            e.prevent_default();
                                            if enviando() {
                                                return;
                                            }
                                            let codigo_val = codigo().trim().to_string();
                                            if codigo_val.len() < 4 {
                                                error.set("Escribe el código que llegó a tu teléfono.".to_string());
                                                return;
                                            }
                                            error.set(String::new());
                                            enviando.set(true);
                                            let perfil_respaldo = perfil_respaldo.clone();
                                            spawn(async move {
                                                match api::verificar_telefono_id(&codigo_val).await {
                                                    Ok(respuesta) => {
                                                        if let Some(datos) = respuesta.perfil {
                                                            perfil.set(Some(datos));
                                                        } else {
                                                            perfil.set(Some(perfil_respaldo));
                                                        }
                                                        codigo.set(String::new());
                                                        error.set(String::new());
                                                        paso.set(Paso::Registro);
                                                    }
                                                    Err(falla) => error.set(falla.message),
                                                }
                                                enviando.set(false);
                                            });
                                        },
                                        h2 { class: "cuenta-seccion-titulo", "Verifica tu teléfono" }
                                        p { class: "cuenta-seccion-texto",
                                            "Enviamos un código por SMS al {telefono_verif}. Confírmalo para completar tu PIGNUS ID."
                                        }
                                        Campo {
                                            id: "codigo-telefono".to_string(),
                                            etiqueta: "Código por SMS".to_string(),
                                            tipo: "text".to_string(),
                                            autocomplete: "one-time-code".to_string(),
                                            placeholder: "000000".to_string(),
                                            valor: codigo,
                                        }
                                        if let Some(ref dev) = codigo_dev {
                                            div { class: "cuenta-dev", role: "note",
                                                span { "Código de desarrollo (entorno de pruebas): " }
                                                code { "{dev}" }
                                                if !dev.trim().is_empty() {
                                                    button {
                                                        r#type: "button",
                                                        class: "enlace enlace--boton",
                                                        onclick: move |_| {
                                                            if let Some(ref valor) = dev_boton {
                                                                codigo.set(valor.clone());
                                                            }
                                                        },
                                                        "Usar este código"
                                                    }
                                                }
                                            }
                                        }
                                        button {
                                            r#type: "submit",
                                            class: "btn btn-primary btn--bloque",
                                            disabled: enviando_actual,
                                            if enviando_actual { "Verificando…" } else { "Verificar teléfono" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "enlace enlace--boton",
                                            onclick: move |_| {
                                                error.set(String::new());
                                                codigo.set(String::new());
                                                perfil.set(Some(perfil_al_omitir.clone()));
                                                paso.set(Paso::Registro);
                                            },
                                            "Verificarlo después"
                                        }
                                    }
                                }
                            }
                            Paso::Login => {
                                rsx! {
                                    form {
                                        class: "cuenta-form",
                                        onsubmit: move |e: FormEvent| {
                                            e.prevent_default();
                                            if enviando() {
                                                return;
                                            }
                                            let correo_val = correo().trim().to_string();
                                            if !correo_valido(&correo_val) {
                                                error.set("Escribe el correo con el que compraste antes.".to_string());
                                                return;
                                            }
                                            error.set(String::new());
                                            enviando.set(true);
                                            spawn(async move {
                                                match api::solicitar_login_id(&correo_val).await {
                                                    Ok(respuesta) if respuesta.status == "success" => {
                                                        let mensaje = respuesta
                                                            .mensaje
                                                            .clone()
                                                            .filter(|m| !m.trim().is_empty())
                                                            .unwrap_or_else(|| {
                                                                "Si el correo está registrado, te enviamos un código para entrar.".to_string()
                                                            });
                                                        codigo.set(String::new());
                                                        error.set(String::new());
                                                        paso.set(Paso::VerificarLogin {
                                                            correo: correo_val.clone(),
                                                            enmascarado: respuesta.correo_enmascarado.clone(),
                                                            mensaje,
                                                            codigo_dev: respuesta.codigo_dev.clone(),
                                                        });
                                                    }
                                                    Ok(respuesta) => {
                                                        error.set(respuesta.mensaje.unwrap_or_else(|| {
                                                            "No pudimos enviar el código. Inténtalo de nuevo.".to_string()
                                                        }));
                                                    }
                                                    Err(falla) => error.set(falla.message),
                                                }
                                                enviando.set(false);
                                            });
                                        },
                                        h2 { class: "cuenta-seccion-titulo", "Entra con tu correo" }
                                        p { class: "cuenta-seccion-texto",
                                            "Te mandamos un código de un solo uso. No necesitas contraseña."
                                        }
                                        Campo {
                                            id: "correo-login".to_string(),
                                            etiqueta: "Correo electrónico".to_string(),
                                            tipo: "email".to_string(),
                                            autocomplete: "email".to_string(),
                                            placeholder: "maria@correo.mx".to_string(),
                                            valor: correo,
                                        }
                                        button {
                                            r#type: "submit",
                                            class: "btn btn-primary btn--bloque",
                                            disabled: enviando_actual,
                                            if enviando_actual { "Enviando código…" } else { "Enviar código" }
                                        }
                                    }
                                }
                            }
                            Paso::VerificarLogin { correo: correo_login, enmascarado, mensaje, codigo_dev } => {
                                let correo_form = correo_login.clone();
                                let dev_boton = codigo_dev.clone();
                                rsx! {
                                    form {
                                        class: "cuenta-form",
                                        onsubmit: move |e: FormEvent| {
                                            e.prevent_default();
                                            if enviando() {
                                                return;
                                            }
                                            let codigo_val = codigo().trim().to_string();
                                            if codigo_val.len() < 4 {
                                                error.set("Escribe el código que llegó a tu correo.".to_string());
                                                return;
                                            }
                                            error.set(String::new());
                                            enviando.set(true);
                                            let correo_envio = correo_form.clone();
                                            spawn(async move {
                                                match api::verificar_login_id(&correo_envio, &codigo_val).await {
                                                    Ok(respuesta) if respuesta.status == "success" && !respuesta.token.trim().is_empty() => {
                                                        api::token_id_guardar(&respuesta.token);
                                                        let datos = respuesta.perfil.clone().unwrap_or_default();
                                                        let pendiente_telefono = respuesta.telefono_otp_enviado == Some(true);
                                                        codigo.set(String::new());
                                                        error.set(String::new());
                                                        if pendiente_telefono {
                                                            let tel = datos.telefono_txt();
                                                            paso.set(Paso::VerificarTelefono {
                                                                telefono: if tel == "Sin teléfono" { String::new() } else { tel },
                                                                perfil: datos,
                                                                codigo_dev: respuesta.codigo_telefono_dev.clone(),
                                                            });
                                                        } else {
                                                            perfil.set(Some(datos));
                                                            paso.set(Paso::Registro);
                                                        }
                                                    }
                                                    Ok(respuesta) => {
                                                        error.set(respuesta.mensaje.unwrap_or_else(|| {
                                                            "El código no es correcto o ya expiró. Solicita otro.".to_string()
                                                        }));
                                                    }
                                                    Err(falla) => error.set(falla.message),
                                                }
                                                enviando.set(false);
                                            });
                                        },
                                        h2 { class: "cuenta-seccion-titulo", "Revisa tu correo" }
                                        p { class: "cuenta-seccion-texto",
                                            "{mensaje}"
                                            if let Some(ref correo_mask) = enmascarado {
                                                " ({correo_mask})"
                                            }
                                        }
                                        Campo {
                                            id: "codigo-login".to_string(),
                                            etiqueta: "Código de acceso".to_string(),
                                            tipo: "text".to_string(),
                                            autocomplete: "one-time-code".to_string(),
                                            placeholder: "000000".to_string(),
                                            valor: codigo,
                                        }
                                        if let Some(ref dev) = codigo_dev {
                                            div { class: "cuenta-dev", role: "note",
                                                span { "Código de desarrollo (entorno de pruebas): " }
                                                code { "{dev}" }
                                                if !dev.trim().is_empty() {
                                                    button {
                                                        r#type: "button",
                                                        class: "enlace enlace--boton",
                                                        onclick: move |_| {
                                                            if let Some(ref valor) = dev_boton {
                                                                codigo.set(valor.clone());
                                                            }
                                                        },
                                                        "Usar este código"
                                                    }
                                                }
                                            }
                                        }
                                        button {
                                            r#type: "submit",
                                            class: "btn btn-primary btn--bloque",
                                            disabled: enviando_actual,
                                            if enviando_actual { "Verificando…" } else { "Entrar a mi cuenta" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "enlace enlace--boton",
                                            onclick: move |_| {
                                                error.set(String::new());
                                                codigo.set(String::new());
                                                paso.set(Paso::Login);
                                            },
                                            "Usar otro correo"
                                        }
                                    }
                                }
                            }
                        }}
                    }
                }
            }
        }
    }
}
