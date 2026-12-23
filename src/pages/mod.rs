//! Páginas de la tienda.

pub mod cart;
pub mod catalog;
pub mod checkout;
pub mod contacto;
pub mod cuenta;
pub mod exito;
pub mod historia;
pub mod home;
pub mod not_found;
pub mod politicas;
pub mod product;
pub mod seguimiento;
pub mod simulado;

pub use cart::Cart;
pub use catalog::{Catalog, CatalogCategory};
pub use checkout::Checkout;
pub use contacto::Contacto;
pub use cuenta::Cuenta;
pub use exito::Exito;
pub use historia::Historia;
pub use home::Home;
pub use not_found::NotFound;
pub use politicas::Politicas;
pub use product::Product;
pub use seguimiento::Seguimiento;
pub use simulado::Simulado;
