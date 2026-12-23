# homeritos-pingos

Contexto específico: ver `README.md` (stack, comandos, gotchas).

Reglas globales (ponytail, commits, flujo OpenCode): `~/.config/opencode/AGENTS.md`.
Este archivo solo debe crecer con lo que sea distinto de este repo.

- Cliente: **Homerito's Pingos** (Loreto, Zacatecas). Repo **público** (portafolio).
- Backlog: dotpm, proyecto `💻 Netrun`, tarea `fq9tb7tmmxbj177s` (HomeritosP: Iniciar e-commerce). No hay `TODO.md`.
- Stack: frontend **Dioxus 0.7 SPA (Rust/WASM)** con router; consume la API pública
  de **PIGNUS V2 Comercio** (`../PIGNUS/PIGNUS/backend`) con cabecera `X-Store: homeritos-pingos`.
  La tienda está montada sobre la infraestructura multi-tenant de PIGNUS.
- El contrato HTTP y el panel de administración viven en PIGNUS (`docs/COMERCIO.md` y
  `docs/API.md`); este repo es solo el storefront a medida.
- `API_BASE` se fija al compilar (`option_env!`), default `http://127.0.0.1:3000`.
- CSS propio en `assets/main.css` (sin Tailwind); fuentes locales en `assets/fonts/`.
  `index.html` incluye `darkreader-lock` para no perder la paleta marfil/verde.
- Fotos `cliente-*`/`ceremonia-*` son reales del Facebook del cliente; las fotos
  de producto de `seed-assets` de PIGNUS son de referencia (Unsplash).
  Logo procesado desde el JPEG del cliente (fondo negro eliminado).
- Teléfono/WhatsApp/correo de la tienda son placeholders editables desde el panel
  Comercio de PIGNUS (Ajustes de tienda).
- Cuenta PIGNUS ID en `/cuenta` (`src/pages/cuenta.rs`): registro/login con
  códigos por correo y teléfono, perfil con nivel/verificaciones (CURP e INE
  opcional) y logout. Cliente y modelos en `src/api.rs`; token en
  `localStorage` (`pignus_id_token`, helpers `token_id_*`). `crear_checkout`
  agrega `Authorization: Bearer` si hay sesión (invitado sigue funcionando).
  Backend en modo dev: `PIGNUS_ID_MOCK=1` devuelve `codigo_dev` /
  `codigo_telefono_dev`; la UI solo los muestra como ayuda discreta de pruebas.
- Build/check: `cargo check --target wasm32-unknown-unknown`; `dx build --platform web`.
  En NixOS usar el PATH con `lld` y toolchain de Nix documentado en README.
- El deploy estático necesita fallback SPA a `index.html`.
- Licencia: Apache 2.0 para todo el contenido del repo.
