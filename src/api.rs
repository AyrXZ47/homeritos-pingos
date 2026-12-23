//! Cliente HTTP y modelos del contrato público de PIGNUS Comercio.
//!
//! Todas las llamadas públicas llevan `X-Store: homeritos-pingos`. La base se
//! inyecta en build con `API_BASE`; por defecto apunta al backend PIGNUS local.

use std::sync::OnceLock;

use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub const STORE_SLUG: &str = "homeritos-pingos";

const FACEBOOK_RESPALDO: &str = "https://www.facebook.com/profile.php?id=100087053073873";
const WHATSAPP_RESPALDO: &str = "https://wa.me/521234567890";
const ANUNCIO_RESPALDO: &str = "Envío gratis a todo México en compras desde $1,500";
const DIRECCION_RESPALDO: &str =
    "Avenida Independencia esq. Francisco García Salinas, Loreto, Zacatecas, 98800";

/// URL del backend. Se puede cambiar al compilar con `API_BASE=... dx build`.
pub fn api_base() -> &'static str {
    match option_env!("API_BASE") {
        Some(url) if !url.trim().is_empty() => url.trim_end_matches('/'),
        _ => "http://127.0.0.1:3000",
    }
}

/// Convierte la ruta relativa que devuelve el backend (`/media/...`) en URL
/// absoluta; respeta URLs completas y data URIs.
pub fn media_url(ruta: &str) -> String {
    let r = ruta.trim();
    if r.is_empty() {
        return String::new();
    }
    if r.starts_with("http://") || r.starts_with("https://") || r.starts_with("data:") {
        r.to_string()
    } else if let Some(resto) = r.strip_prefix('/') {
        format!("{}/{}", api_base(), resto)
    } else {
        format!("{}/{}", api_base(), r)
    }
}

/// Codifica un texto para query strings y enlaces de WhatsApp.
pub fn url_encode(texto: &str) -> String {
    let mut salida = String::new();
    for byte in texto.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                salida.push(byte as char)
            }
            _ => salida.push_str(&format!("%{byte:02X}")),
        }
    }
    salida
}

/// Formatea centavos de MXN como `$1,899.00`.
pub fn precio(cents: i64) -> String {
    let negativo = cents < 0;
    let abs = cents.abs();
    let entero = (abs / 100).to_string();
    let decimales = abs % 100;
    let mut con_comas = String::with_capacity(entero.len() + entero.len() / 3);
    for (i, c) in entero.chars().enumerate() {
        if i > 0 && (entero.len() - i) % 3 == 0 {
            con_comas.push(',');
        }
        con_comas.push(c);
    }
    format!(
        "{}{}.{:02}",
        if negativo { "-$" } else { "$" },
        con_comas,
        decimales
    )
}

/// Etiqueta legible y clase visual para el estado de un pedido.
pub fn estado_legible(status: &str) -> (&'static str, &'static str) {
    match status {
        "pending_payment" => ("Pago pendiente", "chip-espera"),
        "paid" => ("Pagado", "chip-ok"),
        "processing" => ("En preparación", "chip-ok"),
        "shipped" => ("Enviado", "chip-ok"),
        "delivered" => ("Entregado", "chip-ok"),
        "cancelled" => ("Cancelado", "chip-baja"),
        "pending" => ("Pendiente", "chip-espera"),
        _ => ("En proceso", "chip-neutro"),
    }
}

/// `2026-12-16T18:30:00Z` -> `16 de diciembre de 2026`.
pub fn fecha_legible(iso: &str) -> String {
    let Some(fecha) = iso.get(0..10) else {
        return iso.to_string();
    };
    let partes: Vec<&str> = fecha.split('-').collect();
    if partes.len() != 3 {
        return fecha.to_string();
    }
    let (Ok(anio), Ok(mes), Ok(dia)) = (
        partes[0].parse::<i32>(),
        partes[1].parse::<u32>(),
        partes[2].parse::<u32>(),
    ) else {
        return fecha.to_string();
    };
    const MESES: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    match MESES.get(mes.saturating_sub(1) as usize) {
        Some(nombre) => format!("{dia} de {nombre} de {anio}"),
        None => fecha.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Errores
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct ApiError {
    pub status: Option<u16>,
    pub message: String,
}

impl ApiError {
    fn red() -> Self {
        Self {
            status: None,
            message: "No pudimos conectar con la tienda. Revisa tu conexión e inténtalo de nuevo."
                .to_string(),
        }
    }

    pub fn es_no_encontrado(&self) -> bool {
        self.status == Some(404)
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

#[derive(Deserialize, Default)]
struct CuerpoError {
    #[serde(default)]
    error: Option<String>,
}

fn mensaje_por_status(status: u16) -> &'static str {
    match status {
        400 | 422 => "Revisa los datos e inténtalo de nuevo.",
        401 | 403 => "No pudimos autorizar esta acción.",
        404 => "No encontramos lo que buscabas.",
        409 => "Ya no hay existencias suficientes para esa cantidad.",
        429 => "Demasiados intentos seguidos. Espera un momento e inténtalo otra vez.",
        _ => "Tuvimos un problema en la tienda. Inténtalo de nuevo en unos minutos.",
    }
}

// ---------------------------------------------------------------------------
// Transporte
// ---------------------------------------------------------------------------

fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(reqwest::Client::new)
}

fn peticion(metodo: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
    client()
        .request(metodo, format!("{}{}", api_base(), path))
        .header("X-Store", STORE_SLUG)
        .header("Accept", "application/json")
}

async fn enviar(rb: reqwest::RequestBuilder) -> Result<reqwest::Response, ApiError> {
    rb.send().await.map_err(|_| ApiError::red())
}

async fn respuesta_json<T: DeserializeOwned>(res: reqwest::Response) -> Result<T, ApiError> {
    let status = res.status();
    let texto = res.text().await.unwrap_or_default();
    if status.is_success() {
        serde_json::from_str::<T>(&texto).map_err(|_| ApiError {
            status: Some(status.as_u16() as u16),
            message: "Recibimos una respuesta inesperada de la tienda. Inténtalo de nuevo."
                .to_string(),
        })
    } else {
        let codigo = status.as_u16() as u16;
        let mensaje = serde_json::from_str::<CuerpoError>(&texto)
            .ok()
            .and_then(|c| c.error)
            .filter(|m| !m.trim().is_empty())
            .unwrap_or_else(|| mensaje_por_status(codigo).to_string());
        Err(ApiError {
            status: Some(codigo),
            message: mensaje,
        })
    }
}

async fn obtener<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    let res = enviar(peticion(reqwest::Method::GET, path)).await?;
    respuesta_json(res).await
}

async fn post_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, ApiError> {
    let res = enviar(peticion(reqwest::Method::POST, path).json(body)).await?;
    respuesta_json(res).await
}

// ---------------------------------------------------------------------------
// Modelos
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SocialLinks {
    #[serde(default)]
    pub facebook: Option<String>,
    #[serde(default)]
    pub instagram: Option<String>,
    #[serde(default)]
    pub whatsapp: Option<String>,
    #[serde(default)]
    pub tiktok: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Policies {
    #[serde(default)]
    pub shipping: Option<String>,
    #[serde(default)]
    pub returns: Option<String>,
    #[serde(default)]
    pub privacy: Option<String>,
    #[serde(default)]
    pub terms: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ShippingMethod {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub price_cents: i64,
    #[serde(default)]
    pub free_threshold_cents: Option<i64>,
    #[serde(default)]
    pub estimated_days: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Store {
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tagline: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub logo_url: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub whatsapp: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub tax_included: bool,
    #[serde(default)]
    pub tax_rate: Option<f64>,
    #[serde(default)]
    pub announcement: Option<String>,
    #[serde(default)]
    pub shipping_methods: Vec<ShippingMethod>,
    #[serde(default)]
    pub social_links: SocialLinks,
    #[serde(default)]
    pub policies: Policies,
}

impl Store {
    /// Datos de respaldo para que la tienda nunca se vea vacía si la API tarda
    /// o no está disponible (los valores reales llegan de `GET /api/store`).
    pub fn respaldo() -> Self {
        Self {
            slug: STORE_SLUG.to_string(),
            name: "Homerito's Pingos".to_string(),
            tagline: Some("Ropones de bautizo hechos a mano".to_string()),
            description: Some(
                "Atelier familiar en Loreto, Zacatecas. Ropones de bautizo y ropa de ceremonia para bebés y niños, hechos a mano."
                    .to_string(),
            ),
            logo_url: None,
            email: None,
            phone: None,
            whatsapp: Some("+521234567890".to_string()),
            address: Some(DIRECCION_RESPALDO.to_string()),
            currency: "MXN".to_string(),
            tax_included: true,
            tax_rate: Some(0.16),
            announcement: Some(ANUNCIO_RESPALDO.to_string()),
            shipping_methods: vec![
                ShippingMethod {
                    id: "estandar".to_string(),
                    name: "Envío estándar".to_string(),
                    description: Some("Paquetería nacional".to_string()),
                    price_cents: 18000,
                    free_threshold_cents: Some(150000),
                    estimated_days: Some("3 a 6 días hábiles".to_string()),
                },
                ShippingMethod {
                    id: "local".to_string(),
                    name: "Entrega en Loreto".to_string(),
                    description: Some("Coordinamos por WhatsApp".to_string()),
                    price_cents: 0,
                    free_threshold_cents: None,
                    estimated_days: Some("1 a 2 días".to_string()),
                },
            ],
            social_links: SocialLinks {
                facebook: Some(FACEBOOK_RESPALDO.to_string()),
                instagram: None,
                whatsapp: Some(WHATSAPP_RESPALDO.to_string()),
                tiktok: None,
            },
            policies: Policies::default(),
        }
    }

    pub fn nombre(&self) -> String {
        if self.name.trim().is_empty() {
            "Homerito's Pingos".to_string()
        } else {
            self.name.clone()
        }
    }

    pub fn anuncio(&self) -> String {
        self.announcement
            .clone()
            .filter(|a| !a.trim().is_empty())
            .unwrap_or_else(|| ANUNCIO_RESPALDO.to_string())
    }

    pub fn direccion(&self) -> String {
        self.address
            .clone()
            .filter(|a| !a.trim().is_empty())
            .unwrap_or_else(|| DIRECCION_RESPALDO.to_string())
    }

    pub fn correo(&self) -> Option<String> {
        self.email.clone().filter(|e| !e.trim().is_empty())
    }

    pub fn telefono(&self) -> Option<String> {
        self.phone.clone().filter(|p| !p.trim().is_empty())
    }

    pub fn facebook_url(&self) -> String {
        self.social_links
            .facebook
            .clone()
            .filter(|u| !u.trim().is_empty())
            .unwrap_or_else(|| FACEBOOK_RESPALDO.to_string())
    }

    /// Enlace de WhatsApp; si se pasa texto, lo agrega como mensaje precargado.
    pub fn whatsapp_url(&self, texto: Option<&str>) -> String {
        let base = self
            .social_links
            .whatsapp
            .clone()
            .filter(|u| !u.trim().is_empty())
            .unwrap_or_else(|| {
                let digitos: String = self
                    .whatsapp
                    .as_deref()
                    .unwrap_or("")
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect();
                if digitos.is_empty() {
                    WHATSAPP_RESPALDO.to_string()
                } else {
                    format!("https://wa.me/{digitos}")
                }
            });
        match texto.filter(|t| !t.trim().is_empty()) {
            Some(t) => {
                let sep = if base.contains('?') { '&' } else { '?' };
                format!("{base}{sep}text={}", url_encode(t))
            }
            None => base,
        }
    }

    /// Umbral de envío gratis más bajo entre los métodos configurados.
    pub fn umbral_envio_gratis(&self) -> Option<i64> {
        self.shipping_methods
            .iter()
            .filter_map(|m| m.free_threshold_cents)
            .filter(|c| *c > 0)
            .min()
    }

    pub fn metodo_envio(&self, id: &str) -> Option<ShippingMethod> {
        self.shipping_methods.iter().find(|m| m.id == id).cloned()
    }

    /// Costo del envío para un método y subtotal dados.
    pub fn costo_envio(&self, metodo: &ShippingMethod, subtotal_cents: i64) -> i64 {
        if metodo.price_cents <= 0 {
            return 0;
        }
        match metodo.free_threshold_cents {
            Some(umbral) if umbral > 0 && subtotal_cents >= umbral => 0,
            _ => metodo.price_cents,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Category {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub position: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct CategoriesRespuesta {
    #[serde(default)]
    pub items: Vec<Category>,
    #[serde(default)]
    pub total: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Variante {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub price_cents: Option<i64>,
    #[serde(default)]
    pub stock: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Product {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub story: Option<String>,
    #[serde(default)]
    pub price_cents: i64,
    #[serde(default)]
    pub compare_at_price_cents: Option<i64>,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub stock: i64,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub category_name: Option<String>,
    #[serde(default)]
    pub category_slug: Option<String>,
    #[serde(default)]
    pub images: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub variants: Vec<Variante>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PaginaProductos {
    #[serde(default)]
    pub items: Vec<Product>,
    #[serde(default)]
    pub total: i64,
}

impl Product {
    /// Precio más bajo publicado (base o variantes con precio propio).
    pub fn precio_desde(&self) -> i64 {
        if self.variants.is_empty() {
            return self.price_cents;
        }
        let mut precio = if self.variants.iter().any(|v| v.price_cents.is_none()) {
            Some(self.price_cents)
        } else {
            None
        };
        for v in &self.variants {
            if let Some(p) = v.price_cents {
                precio = Some(precio.map_or(p, |actual| actual.min(p)));
            }
        }
        precio.unwrap_or(self.price_cents)
    }

    /// URL de la imagen principal (o respaldo local por categoría).
    pub fn img_principal(&self) -> String {
        match self.images.first() {
            Some(ruta) if !ruta.trim().is_empty() => media_url(ruta),
            _ => crate::assets::respaldo_producto(self.category_slug.as_deref()),
        }
    }

    /// URLs absolutas de la galería; nunca vacía.
    pub fn imagenes(&self) -> Vec<String> {
        let lista: Vec<String> = self
            .images
            .iter()
            .filter(|r| !r.trim().is_empty())
            .map(|r| media_url(r))
            .collect();
        if lista.is_empty() {
            vec![self.img_principal()]
        } else {
            lista
        }
    }

    /// Hay existencia en al menos una variante (o en el stock base).
    pub fn disponible(&self) -> bool {
        if self.variants.is_empty() {
            self.stock > 0
        } else {
            self.variants.iter().any(|v| v.stock > 0)
        }
    }

    /// Descuento porcentual si hay precio comparativo mayor.
    pub fn descuento_porcentaje(&self) -> Option<i64> {
        let comparativo = self.compare_at_price_cents?;
        let base = self.precio_desde();
        if comparativo > base && base > 0 {
            Some(((comparativo - base) * 100 + comparativo / 2) / comparativo)
        } else {
            None
        }
    }
}

/// Resumen en prosa de los métodos de envío configurados en la tienda.
pub fn resumen_envios(store: &Store) -> String {
    let mut frases: Vec<String> = Vec::new();
    for metodo in &store.shipping_methods {
        let costo = if metodo.price_cents <= 0 {
            "sin costo".to_string()
        } else {
            precio(metodo.price_cents)
        };
        let dias = metodo
            .estimated_days
            .as_deref()
            .filter(|d| !d.trim().is_empty())
            .map(|d| format!(" en {d}"))
            .unwrap_or_default();
        frases.push(format!("{}: {}{}.", metodo.name, costo, dias));
    }
    if frases.is_empty() {
        return "Coordinamos cada envío por WhatsApp.".to_string();
    }
    let mut texto = frases.join(" ");
    if let Some(monto) = store.umbral_envio_gratis() {
        texto.push_str(&format!(
            " El envío gratis aplica en compras desde {}.",
            precio(monto)
        ));
    }
    texto.push_str(" Hacemos envíos a todo México.");
    texto
}

// ---------------------------------------------------------------------------
// Descuentos, checkout y pedidos
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct DescuentoValidacion {
    #[serde(default)]
    pub valid: bool,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub discount_cents: i64,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct ClienteCheckout {
    pub name: String,
    pub email: String,
    pub phone: String,
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct DireccionCheckout {
    pub line1: String,
    pub line2: Option<String>,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,
    pub references: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct ItemCheckout {
    pub product_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
    pub quantity: i64,
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct CheckoutPayload {
    pub customer: ClienteCheckout,
    pub shipping_address: DireccionCheckout,
    pub items: Vec<ItemCheckout>,
    pub shipping_method_id: String,
    pub discount_code: Option<String>,
    pub customer_note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct CheckoutRespuesta {
    #[serde(default)]
    pub order_number: String,
    #[serde(default)]
    pub order_token: String,
    #[serde(default)]
    pub subtotal_cents: i64,
    #[serde(default)]
    pub discount_cents: i64,
    #[serde(default)]
    pub shipping_cents: i64,
    #[serde(default)]
    pub tax_cents: i64,
    #[serde(default)]
    pub total_cents: i64,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub payment_provider: String,
    #[serde(default)]
    pub redirect_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PagoSandboxRespuesta {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub order_number: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ClientePedido {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct DireccionPedido {
    #[serde(default)]
    pub line1: String,
    #[serde(default)]
    pub line2: Option<String>,
    #[serde(default)]
    pub city: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub postal_code: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub references: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct MetodoPedido {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ArticuloPedido {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub variant_name: Option<String>,
    #[serde(default)]
    pub unit_price_cents: i64,
    #[serde(default)]
    pub quantity: i64,
    #[serde(default)]
    pub line_total_cents: i64,
    #[serde(default)]
    pub image: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Cumplimiento {
    #[serde(default)]
    pub carrier: Option<String>,
    #[serde(default)]
    pub tracking_number: Option<String>,
    #[serde(default)]
    pub tracking_url: Option<String>,
    #[serde(default)]
    pub tracking_note: Option<String>,
    #[serde(default)]
    pub shipped_at: Option<String>,
    #[serde(default)]
    pub delivered_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PedidoPublico {
    #[serde(default)]
    pub order_number: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub payment_status: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub paid_at: Option<String>,
    #[serde(default)]
    pub subtotal_cents: i64,
    #[serde(default)]
    pub discount_cents: i64,
    #[serde(default)]
    pub shipping_cents: i64,
    #[serde(default)]
    pub tax_cents: i64,
    #[serde(default)]
    pub total_cents: i64,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub discount_code: Option<String>,
    #[serde(default)]
    pub customer: ClientePedido,
    #[serde(default)]
    pub shipping_address: DireccionPedido,
    #[serde(default)]
    pub shipping_method: MetodoPedido,
    #[serde(default)]
    pub items: Vec<ArticuloPedido>,
    #[serde(default)]
    pub fulfillment: Cumplimiento,
}

impl PedidoPublico {
    /// Un pedido cancelado ya no debe mostrar mensajes de pago pendiente.
    pub fn esta_pagado(&self) -> bool {
        matches!(
            self.status.as_str(),
            "paid" | "processing" | "shipped" | "delivered"
        ) || self.payment_status == "paid"
    }

    pub fn pago_pendiente(&self) -> bool {
        self.status == "pending_payment" || self.payment_status == "pending_payment"
    }

    pub fn direccion_en_una_linea(&self) -> String {
        let d = &self.shipping_address;
        let mut partes: Vec<String> = Vec::new();
        if !d.line1.trim().is_empty() {
            partes.push(d.line1.clone());
        }
        if let Some(l2) = d.line2.as_ref().filter(|l| !l.trim().is_empty()) {
            partes.push(l2.clone());
        }
        if !d.city.trim().is_empty() {
            partes.push(d.city.clone());
        }
        if !d.state.trim().is_empty() {
            partes.push(d.state.clone());
        }
        if !d.postal_code.trim().is_empty() {
            partes.push(format!("C.P. {}", d.postal_code));
        }
        partes.join(", ")
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct OkRespuesta {
    #[serde(default)]
    pub ok: bool,
}

// ---------------------------------------------------------------------------
// Endpoints públicos
// ---------------------------------------------------------------------------

pub async fn obtener_tienda() -> Result<Store, ApiError> {
    obtener("/api/store").await
}

pub async fn obtener_categorias() -> Result<CategoriesRespuesta, ApiError> {
    obtener("/api/categories").await
}

#[allow(clippy::too_many_arguments)]
pub async fn listar_productos(
    categoria: Option<&str>,
    q: &str,
    orden: &str,
    destacados: bool,
    limite: u32,
    offset: u32,
) -> Result<PaginaProductos, ApiError> {
    let mut params = vec![format!("limit={limite}"), format!("offset={offset}")];
    if !orden.trim().is_empty() {
        params.push(format!("sort={}", url_encode(orden)));
    }
    if destacados {
        params.push("featured=true".to_string());
    }
    if let Some(cat) = categoria.filter(|c| !c.trim().is_empty()) {
        params.push(format!("category={}", url_encode(cat)));
    }
    let termino = q.trim();
    if !termino.is_empty() {
        params.push(format!("q={}", url_encode(termino)));
    }
    obtener(&format!("/api/products?{}", params.join("&"))).await
}

pub async fn obtener_producto(slug: &str) -> Result<Product, ApiError> {
    obtener(&format!("/api/products/{}", url_encode(slug))).await
}

pub async fn validar_descuento(
    codigo: &str,
    subtotal_cents: i64,
) -> Result<DescuentoValidacion, ApiError> {
    post_json(
        "/api/discounts/validate",
        &serde_json::json!({ "code": codigo, "subtotal_cents": subtotal_cents }),
    )
    .await
}

pub async fn crear_checkout(payload: &CheckoutPayload) -> Result<CheckoutRespuesta, ApiError> {
    let mut rb = peticion(reqwest::Method::POST, "/api/checkout").json(payload);
    if let Some(token) = token_id_leer() {
        rb = rb.bearer_auth(token);
    }
    let res = enviar(rb).await?;
    respuesta_json(res).await
}

pub async fn pagar_sandbox(
    order_number: &str,
    token: &str,
) -> Result<PagoSandboxRespuesta, ApiError> {
    post_json(
        &format!("/api/orders/{}/pay-sandbox", url_encode(order_number)),
        &serde_json::json!({ "token": token }),
    )
    .await
}

pub async fn obtener_pedido(order_number: &str, token: &str) -> Result<PedidoPublico, ApiError> {
    obtener(&format!(
        "/api/orders/{}?token={}",
        url_encode(order_number),
        url_encode(token)
    ))
    .await
}

pub async fn rastrear_pedido(order_number: &str, email: &str) -> Result<PedidoPublico, ApiError> {
    post_json(
        "/api/orders/track",
        &serde_json::json!({ "order_number": order_number, "email": email }),
    )
    .await
}

pub async fn suscribir_boletin(email: &str) -> Result<OkRespuesta, ApiError> {
    post_json("/api/newsletter", &serde_json::json!({ "email": email })).await
}

// ---------------------------------------------------------------------------
// PIGNUS ID (identidad de comprador de la red PIGNUS)
// ---------------------------------------------------------------------------

const CLAVE_ID_TOKEN: &str = "pignus_id_token";

/// Lee el token de PIGNUS ID guardado en `localStorage`.
pub fn token_id_leer() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let storage = web_sys::window()?.local_storage().ok()??;
        storage
            .get_item(CLAVE_ID_TOKEN)
            .ok()
            .flatten()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Guarda el token de PIGNUS ID en `localStorage`.
pub fn token_id_guardar(token: &str) {
    let token = token.trim();
    if token.is_empty() {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(CLAVE_ID_TOKEN, token);
    }
}

/// Borra el token de PIGNUS ID de `localStorage`.
pub fn token_id_borrar() {
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.remove_item(CLAVE_ID_TOKEN);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PerfilId {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub nombre: String,
    #[serde(default)]
    pub correo: String,
    #[serde(default)]
    pub telefono: Option<String>,
    #[serde(default)]
    pub correo_verificado: bool,
    #[serde(default)]
    pub telefono_verificado: bool,
    #[serde(default)]
    pub curp: Option<String>,
    #[serde(default)]
    pub curp_verificada: bool,
    #[serde(default)]
    pub ine_verificada: bool,
    #[serde(default)]
    pub identidad_verificada: bool,
    #[serde(default)]
    pub nivel: String,
    #[serde(default)]
    pub consentimiento_red: bool,
}

impl PerfilId {
    pub fn es_verificado(&self) -> bool {
        self.nivel == "verificado" || self.identidad_verificada
    }

    pub fn telefono_txt(&self) -> String {
        self.telefono
            .clone()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| "Sin teléfono".to_string())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct RegistroIdRespuesta {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub persona_id: Option<String>,
    #[serde(default)]
    pub correo: Option<String>,
    #[serde(default)]
    pub correo_enmascarado: Option<String>,
    #[serde(default)]
    pub requiere: Option<String>,
    #[serde(default)]
    pub mensaje: Option<String>,
    #[serde(default)]
    pub codigo_dev: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SesionIdRespuesta {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub perfil: Option<PerfilId>,
    #[serde(default)]
    pub telefono_otp_enviado: Option<bool>,
    #[serde(default)]
    pub codigo_telefono_dev: Option<String>,
    #[serde(default)]
    pub mensaje: Option<String>,
    #[serde(default)]
    pub correo_enmascarado: Option<String>,
    #[serde(default)]
    pub codigo_dev: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SolicitudLoginIdRespuesta {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub mensaje: Option<String>,
    #[serde(default)]
    pub correo_enmascarado: Option<String>,
    #[serde(default)]
    pub codigo_dev: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PerfilIdRespuesta {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub perfil: Option<PerfilId>,
    #[serde(default)]
    pub mensaje: Option<String>,
}

fn token_id_requerido() -> Result<String, ApiError> {
    token_id_leer().ok_or_else(|| ApiError {
        status: Some(401),
        message: "Inicia sesión con tu PIGNUS ID para continuar.".to_string(),
    })
}

async fn obtener_id(path: &str) -> Result<PerfilIdRespuesta, ApiError> {
    let token = token_id_requerido()?;
    let res = enviar(peticion(reqwest::Method::GET, path).bearer_auth(token)).await?;
    respuesta_json(res).await
}

async fn post_id_autenticado<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, ApiError> {
    let token = token_id_requerido()?;
    let res = enviar(
        peticion(reqwest::Method::POST, path)
            .bearer_auth(token)
            .json(body),
    )
    .await?;
    respuesta_json(res).await
}

pub async fn registrar_id(
    nombre: &str,
    correo: &str,
    telefono: &str,
    acepta_privacidad: bool,
    acepta_red: bool,
) -> Result<RegistroIdRespuesta, ApiError> {
    post_json(
        "/api/id/registro",
        &serde_json::json!({
            "nombre": nombre.trim(),
            "correo": correo.trim(),
            "telefono": telefono.trim(),
            "acepta_privacidad": acepta_privacidad,
            "acepta_red": acepta_red,
            "tienda": STORE_SLUG,
        }),
    )
    .await
}

pub async fn verificar_correo_id(
    correo: &str,
    codigo: &str,
) -> Result<SesionIdRespuesta, ApiError> {
    post_json(
        "/api/id/verificar-correo",
        &serde_json::json!({
            "correo": correo.trim(),
            "codigo": codigo.trim(),
        }),
    )
    .await
}

pub async fn verificar_telefono_id(codigo: &str) -> Result<PerfilIdRespuesta, ApiError> {
    post_id_autenticado(
        "/api/id/verificar-telefono",
        &serde_json::json!({ "codigo": codigo.trim() }),
    )
    .await
}

pub async fn solicitar_login_id(correo: &str) -> Result<SolicitudLoginIdRespuesta, ApiError> {
    post_json(
        "/api/id/login/solicitar",
        &serde_json::json!({ "correo": correo.trim() }),
    )
    .await
}

pub async fn verificar_login_id(
    correo: &str,
    codigo: &str,
) -> Result<SesionIdRespuesta, ApiError> {
    post_json(
        "/api/id/login/verificar",
        &serde_json::json!({
            "correo": correo.trim(),
            "codigo": codigo.trim(),
        }),
    )
    .await
}

pub async fn obtener_perfil_id() -> Result<PerfilIdRespuesta, ApiError> {
    obtener_id("/api/id/perfil").await
}

pub async fn verificar_identidad_id(curp: &str) -> Result<PerfilIdRespuesta, ApiError> {
    post_id_autenticado(
        "/api/id/verificar-identidad",
        &serde_json::json!({
            "curp": curp.trim().to_uppercase(),
            "acepta_verificacion": true,
        }),
    )
    .await
}

pub async fn verificar_ine_id(
    archivo_b64: &str,
    mime: &str,
    archivo_b64_reverso: &str,
    mime_reverso: &str,
) -> Result<PerfilIdRespuesta, ApiError> {
    post_id_autenticado(
        "/api/id/verificar-ine",
        &serde_json::json!({
            "archivo_b64": archivo_b64,
            "mime": mime,
            "archivo_b64_reverso": archivo_b64_reverso,
            "mime_reverso": mime_reverso,
            "consentimiento": true,
        }),
    )
    .await
}

pub async fn cerrar_sesion_id() -> Result<OkRespuesta, ApiError> {
    let token = token_id_requerido()?;
    let res = enviar(
        peticion(reqwest::Method::POST, "/api/id/logout").bearer_auth(token),
    )
    .await?;
    respuesta_json(res).await
}

// ---------------------------------------------------------------------------
// Contexto de tienda
// ---------------------------------------------------------------------------

/// Señal global con la tienda cargada desde `GET /api/store`.
#[derive(Clone, Copy)]
pub struct StoreCtx(pub Signal<Option<Store>>);

/// Texto de búsqueda compartido entre la cabecera y el catálogo.
#[derive(Clone, Copy)]
pub struct BusquedaCtx(pub Signal<String>);

/// Tienda actual (respaldo local mientras carga o si la API no responde).
pub fn use_store() -> Store {
    let ctx = use_context::<StoreCtx>();
    let tienda = ctx.0.read().clone().unwrap_or_else(Store::respaldo);
    tienda
}

/// Señal de búsqueda del catálogo.
pub fn use_busqueda() -> Signal<String> {
    use_context::<BusquedaCtx>().0
}
