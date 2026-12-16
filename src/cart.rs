//! Carrito de compras compartido entre páginas y persistido en localStorage.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

const CLAVE_CARRITO: &str = "homeritos_carrito_v1";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CartItem {
    pub product_id: String,
    pub variant_id: String,
    pub slug: String,
    pub name: String,
    pub variant_name: String,
    pub price_cents: i64,
    pub image: String,
    pub quantity: i64,
    pub stock: i64,
}

impl CartItem {
    pub fn subtotal_cents(&self) -> i64 {
        self.price_cents * self.quantity
    }
}

#[derive(Clone, Copy)]
pub struct CartState {
    pub items: Signal<Vec<CartItem>>,
    /// Código de descuento validado que viajará al checkout.
    pub codigo_sig: Signal<String>,
    pub descuento_sig: Signal<i64>,
}

impl CartState {
    pub fn agregar(&self, nuevo: CartItem) {
        let mut items_sig = self.items;
        let mut items = items_sig.write();
        if let Some(actual) = items
            .iter_mut()
            .find(|i| i.product_id == nuevo.product_id && i.variant_id == nuevo.variant_id)
        {
            actual.quantity += nuevo.quantity;
            if nuevo.stock > 0 {
                actual.quantity = actual.quantity.min(nuevo.stock);
            }
            actual.price_cents = nuevo.price_cents;
            actual.stock = nuevo.stock;
            actual.image = nuevo.image;
            actual.name = nuevo.name;
            actual.variant_name = nuevo.variant_name;
            actual.slug = nuevo.slug;
        } else {
            items.push(nuevo);
        }
    }

    pub fn cambiar_cantidad(&self, product_id: &str, variant_id: &str, cantidad: i64) {
        let mut items_sig = self.items;
        let mut items = items_sig.write();
        if let Some(item) = items
            .iter_mut()
            .find(|i| i.product_id == product_id && i.variant_id == variant_id)
        {
            let maximo = if item.stock > 0 { item.stock } else { 99 };
            item.quantity = cantidad.clamp(1, maximo);
        }
    }

    pub fn quitar(&self, product_id: &str, variant_id: &str) {
        let mut items_sig = self.items;
        {
            let mut items = items_sig.write();
            items.retain(|i| !(i.product_id == product_id && i.variant_id == variant_id));
        }
        if items_sig.read().is_empty() {
            let mut codigo = self.codigo_sig;
            codigo.set(String::new());
            let mut descuento = self.descuento_sig;
            descuento.set(0);
        }
    }

    pub fn vaciar(&self) {
        let mut items = self.items;
        items.write().clear();
        let mut codigo = self.codigo_sig;
        codigo.set(String::new());
        let mut descuento = self.descuento_sig;
        descuento.set(0);
    }

    pub fn codigo(&self) -> String {
        self.codigo_sig.read().clone()
    }

    pub fn descuento_cents(&self) -> i64 {
        *self.descuento_sig.read()
    }

    pub fn cantidad_total(&self) -> i64 {
        self.items.read().iter().map(|i| i.quantity).sum()
    }

    pub fn subtotal_cents(&self) -> i64 {
        self.items.read().iter().map(|i| i.subtotal_cents()).sum()
    }

    /// Descuento aplicado, nunca mayor al subtotal actual.
    pub fn descuento_aplicado(&self) -> i64 {
        self.descuento_cents().clamp(0, self.subtotal_cents().max(0))
    }

    pub fn total_estimado_cents(&self) -> i64 {
        (self.subtotal_cents() - self.descuento_aplicado()).max(0)
    }
}

/// Crea el carrito en la raíz de la app, lo persiste y lo comparte por contexto.
pub fn use_cart_provider() -> CartState {
    let items = use_signal(|| leer_carrito().unwrap_or_default());
    let codigo = use_signal(String::new);
    let descuento_cents = use_signal(|| 0i64);
    let estado = CartState {
        items,
        codigo_sig: codigo,
        descuento_sig: descuento_cents,
    };
    use_context_provider(|| estado);
    use_effect(move || {
        let copia = estado.items.read().clone();
        guardar_carrito(&copia);
    });
    estado
}

pub fn use_cart() -> CartState {
    use_context::<CartState>()
}

#[cfg(target_arch = "wasm32")]
fn leer_carrito() -> Option<Vec<CartItem>> {
    let storage = web_sys::window()?.local_storage().ok()??;
    let crudo = storage.get_item(CLAVE_CARRITO).ok()??;
    serde_json::from_str::<Vec<CartItem>>(&crudo)
        .ok()
        .map(|items| items.into_iter().filter(|i| i.quantity > 0).collect())
}

#[cfg(not(target_arch = "wasm32"))]
fn leer_carrito() -> Option<Vec<CartItem>> {
    None
}

#[cfg(target_arch = "wasm32")]
fn guardar_carrito(items: &[CartItem]) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        if items.is_empty() {
            let _ = storage.remove_item(CLAVE_CARRITO);
        } else if let Ok(json) = serde_json::to_string(items) {
            let _ = storage.set_item(CLAVE_CARRITO, &json);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn guardar_carrito(_items: &[CartItem]) {}
