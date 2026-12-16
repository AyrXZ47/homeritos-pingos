//! Componentes visuales compartidos de la tienda.

pub mod comunes;
pub mod layout;
pub mod order;
pub mod product_card;

pub use comunes::{Cantidad, SkeletonPiezas};
pub use layout::SiteLayout;
pub use order::{ChipEstado, ResumenPedido};
pub use product_card::ProductCard;
