//! Assets locales de la tienda: fotos, logo y respaldos visuales.

use dioxus::prelude::*;

pub const HERO: Asset = asset!("/assets/img/hero-baby.webp");
pub const LOGO: Asset = asset!("/assets/img/logo.webp");
pub const MARK: Asset = asset!("/assets/img/mark.webp");
pub const PRODUCT_PAZ: Asset = asset!("/assets/img/product-paz.webp");
pub const PRODUCT_ROSA: Asset = asset!("/assets/img/product-rosa.webp");
pub const PRODUCT_ENCAJE: Asset = asset!("/assets/img/product-encaje.webp");
pub const CLIENTE_1: Asset = asset!("/assets/img/cliente-1.webp");
pub const CLIENTE_2: Asset = asset!("/assets/img/cliente-2.webp");
pub const CLIENTE_3: Asset = asset!("/assets/img/cliente-3.webp");
pub const CLIENTE_4: Asset = asset!("/assets/img/cliente-4.webp");
pub const CEREMONIA_1: Asset = asset!("/assets/img/ceremonia-1.webp");
pub const CEREMONIA_2: Asset = asset!("/assets/img/ceremonia-2.webp");
pub const CEREMONIA_3: Asset = asset!("/assets/img/ceremonia-3.webp");

/// URL de un asset como texto (para construir respaldos en modelos).
pub fn texto(asset: Asset) -> String {
    format!("{asset}")
}

/// Imagen de apoyo para categorías del catálogo demo.
pub fn imagen_categoria(slug: &str) -> String {
    let s = slug.to_lowercase();
    if s.contains("nino") || s.contains("niño") {
        texto(PRODUCT_ENCAJE)
    } else if s.contains("accesorio") {
        texto(PRODUCT_ROSA)
    } else {
        texto(PRODUCT_PAZ)
    }
}

/// Respaldo local cuando un producto aún no tiene imágenes propias.
pub fn respaldo_producto(categoria_slug: Option<&str>) -> String {
    imagen_categoria(categoria_slug.unwrap_or(""))
}
