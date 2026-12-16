# homeritos-pingos

Contexto específico: ver `README.md` (stack, comandos, gotchas).

Reglas globales (ponytail, commits, flujo OpenCode): `~/.config/opencode/AGENTS.md`.
Este archivo solo debe crecer con lo que sea distinto de este repo.

- Cliente: **Homerito's Pingos** (Loreto, Zacatecas). Repo **público** (portafolio).
- Backlog: dotpm, proyecto `💻 Netrun`, tarea `fq9tb7tmmxbj177s` (HomeritosP: Iniciar e-commerce). No hay `TODO.md`.
- Stack: frontend **Dioxus 0.7 SPA (Rust/WASM)** con router; consume la API de
  `../ecommerce-core` (Rust/Axum/MongoDB) con cabecera `X-Store: homeritos-pingos`.
  El contrato HTTP es `../ecommerce-core/docs/API.md`.
- `API_BASE` se fija al compilar (`option_env!`), default `http://127.0.0.1:3000`.
- CSS propio en `assets/main.css` (sin Tailwind); fuentes locales en `assets/fonts/`.
  `index.html` incluye `darkreader-lock` para no perder la paleta marfil/verde.
- Fotos `cliente-*`/`ceremonia-*` son reales del Facebook del cliente; las fotos
  de producto de `seed-assets` de ecommerce-core son de referencia (Unsplash).
  Logo procesado desde el JPEG del cliente (fondo negro eliminado).
- Teléfono/WhatsApp/correo de la tienda son placeholders editables en Ajustes.
- Build/check: `cargo check --target wasm32-unknown-unknown`; `dx build --platform web`.
  En NixOS usar el PATH con `lld` y toolchain de Nix documentado en README.
- El deploy estático necesita fallback SPA a `index.html`.
