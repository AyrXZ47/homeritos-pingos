# Homerito's Pingos

Tienda en línea para **Homerito's Pingos**, atelier familiar de ropones de
bautizo, ropa de ceremonia y Niño Dios hecho a mano en Loreto, Zacatecas.

El frontend es una SPA en **Dioxus 0.7 (Rust → WASM)** mobile-first. Toda la
operación (catálogo, carrito, pedidos, Stripe, correos, panel admin) vive en
**PIGNUS V2**, el backend unificado de PIGNUS (`PIGNUS/backend`): la tienda se
monta sobre la infraestructura multi-tenant de PIGNUS como PIGNUS Comercio, y
la empresa administra sus pedidos y productos desde el panel de PIGNUS. Este
repo conserva el diseño a medida de Homerito's Pingos y consume la API pública
de PIGNUS.

## Vistas

| Portada móvil | Portada escritorio |
| --- | --- |
| ![Portada móvil](docs/screenshots/mobile-home.webp) | ![Portada escritorio](docs/screenshots/desktop-home.webp) |

| Catálogo | Producto |
| --- | --- |
| ![Catálogo](docs/screenshots/mobile-catalogo.webp) | ![Producto](docs/screenshots/mobile-producto.webp) |

## Qué incluye

- Portada editorial con hornacina en arco, tipografía propia (Fraunces +
  Hanken Grotesk, licencias SIL OFL en `assets/fonts/`), colores de tinta de
  misal/marfil/oro viejo y movimiento sutil respetando `prefers-reduced-motion`.
- Catálogo con búsqueda, filtro por categoría y orden; detalle de producto con
  galería, variantes con stock, cantidad, historia, cuidados y relacionados.
- Carrito persistido en `localStorage` con envío gratis, código de descuento
  revalidado contra la API y checkout en pasos (contacto, envío, pago).
- Pago con **Stripe Checkout** en producción o **modo sandbox** para demos;
  confirmación de pedido y seguimiento público con número + correo.
- Cuenta **PIGNUS ID** (`/cuenta`): registro con correo y teléfono, verificación
  por códigos, login sin contraseña, perfil con verificaciones progresivas
  (CURP e INE opcional) y checkout asociado al comprador cuando hay sesión.
- Páginas de Historia, Contacto, Políticas (envíos, devoluciones, privacidad,
  términos) y 404; boletín en el pie.
- Estados de carga, error con reintento y vacíos; accesibilidad (skip link,
  foco visible, labels, roles ARIA, contraste).

## PIGNUS ID (cuenta de comprador)

`/cuenta` implementa el flujo de identidad de PIGNUS sobre la API pública de
la tienda (`/api/id/...`, siempre con `X-Store: homeritos-pingos`):

- Registro (`POST /api/id/registro`), verificación de correo
  (`/api/id/verificar-correo`) y teléfono (`/api/id/verificar-telefono`).
- Login sin contraseña por código (`/api/id/login/solicitar` y
  `/api/id/login/verificar`) y cierre de sesión (`/api/id/logout`).
- Perfil (`GET /api/id/perfil`) con verificación de identidad por CURP
  (`/api/id/verificar-identidad`) y subida opcional de INE frente/reverso en
  base64 (`/api/id/verificar-ine`).
- El token de sesión se guarda en `localStorage` como `pignus_id_token`; los
  helpers viven en `src/api.rs` (`token_id_leer`, `token_id_guardar`,
  `token_id_borrar`).
- Si hay sesión, `POST /api/checkout` se envía con `Authorization: Bearer` para
  asociar el pedido al comprador y el checkout prellena nombre/correo/teléfono
  sin pisar datos ya escritos. Sin sesión, el checkout invitado sigue igual.
- **Modo desarrollo del backend:** con `PIGNUS_ID_MOCK=1` el backend puede
  devolver `codigo_dev` / `codigo_telefono_dev` en las respuestas. La UI los
  muestra como ayuda discreta («Código de desarrollo», con botón para usarlo)
  solo cuando vienen en la respuesta; en producción no existen y nunca se
  muestran como si fueran códigos reales.

## Cómo correrlo en local

Requisitos: **PIGNUS backend** (en `~/workspaces/PIGNUS/PIGNUS/backend`, en
`:3000` con MongoDB y la tienda `homeritos-pingos` sembrada), Rust estable con
target `wasm32-unknown-unknown`, `dx` 0.7.10 y `lld`.

```sh
# 1. Backend PIGNUS V2 (ver README de PIGNUS)
cd ~/workspaces/PIGNUS/PIGNUS/backend
# Sembrar la tienda homeritos-pingos en la base pymza (ver docs/COMERCIO.md)
MONGODB_DB=pymza cargo run --bin seed 2>/dev/null || true
cargo run

# 2. Frontend en :8080 (consume la API pública de PIGNUS)
cd ~/workspaces/Business/homeritos-pingos
API_BASE=http://127.0.0.1:3000 dx serve --platform web --addr 127.0.0.1 --port 8080
```

`API_BASE` se fija al compilar (`option_env!("API_BASE")`, default
`http://127.0.0.1:3000`). Todas las llamadas públicas mandan
`X-Store: homeritos-pingos` y siguen el contrato de la API pública de PIGNUS
(`PIGNUS/docs/COMERCIO.md` / `PIGNUS/docs/API.md`).

En NixOS sin toolchain de rustup en el PATH, el prefijo usado para compilar fue:

```sh
export PATH=/nix/store/f6w1m5xpz4xci9q3mm2ngbfqmqkkpkb6-lld-21.1.8/bin:/nix/store/c5md4pi40zp1zclh9rr9dhdj99sagpk4-wasm-bindgen-cli-0.2.127/bin:/nix/store/r5l3waivsxg5blb9dbns0r134iiyrf01-cargo-1.99.1/bin:/nix/store/ha0saq7jii2jnvfl38w79v0qy21chwgh-rustc-1.99.1/bin:$PATH
```

## Pruebas y build

```sh
cargo check --target wasm32-unknown-unknown
dx build --platform web   # debug en target/dx/homeritos-pingos/debug/web/public
```

El servidor que publique el bundle debe hacer **fallback a `index.html`** para
rutas del SPA (`/catalogo`, `/producto/:slug`, `/checkout/exito?...`). En
producción usa `dx build --platform web --release` con `wasm-opt` (binaryen) y
`API_BASE=https://api.tu-dominio.mx`; agrega el dominio del frontend a
`ALLOWED_ORIGINS` del backend.

## Contenido y placeholders

- **Fotos reales del cliente:** `assets/img/cliente-*.webp` y `ceremonia-*`
  provienen del Facebook de Homerito's Pingos (recortes de publicaciones suyas).
- **Fotos de producto de referencia:** las que sirve `/media/...` en la demo
  son fotos de stock (Unsplash) y una foto del cliente; se marcan como
  «Fotografía de referencia» en la ficha. La dueña las reemplazará desde el
  panel admin cuando entregue su catálogo definitivo.
- **Logo:** `assets/img/logo.webp` y `mark.webp` salen del logo del cliente
  (`~/Downloads/logo_homeritos.jpeg`), con fondo negro eliminado y
  optimizado a WebP.
- **Contacto:** el teléfono `+52 492 000 0000`, el WhatsApp `wa.me/5214920000000`
  y el correo `hola@homeritospingos.mx` son **placeholders**; se editan en
  Ajustes del panel admin. El Facebook real ya está enlazado.
- **Textos legales:** políticas de envíos, devoluciones, privacidad y términos
  son borradores editables desde el panel; deben revisarse con abogado/contador.

## Backlog y decisiones

El estado vivo y pendientes viven en **dotpm** (proyecto `💻 Netrun`, tarea
`fq9tb7tmmxbj177s`), no en un `TODO.md`. Las decisiones durables y notas de
negocio están en el vault de Obsidian.

## AI tooling

Repositorio trabajado con **OpenCode** (ODD, subagentes para explorar/revisar).
Commits convencionales en español, sin atribución de IA.

## 📜 Project Licenses

Todo el contenido de este repositorio (código fuente, documentación, medios y
diseños) se distribuye bajo **Apache License 2.0** — ver [`LICENSE-SOFTWARE`](LICENSE-SOFTWARE)
y [`LICENSE`](LICENSE).
