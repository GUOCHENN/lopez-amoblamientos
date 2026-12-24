# Lopez Amoblamientos

La web de una carpintería a medida de Las Flores, Buenos Aires. Está hecha entera en Rust: un programa genera las páginas y un módulo WebAssembly las mueve en el navegador.

![Inicio](docs/inicio.jpg)
![Medí tu mueble](docs/medidas.jpg)

## Cambiar la web

| Qué | Dónde |
|---|---|
| Teléfono, WhatsApp, correo, servicios, pasos | `content/sitio.toml` |
| Trabajos | `content/trabajos.toml` |
| Fotos propias | `content/fotos/`: se enderezan, se achican a varios tamaños y se les borra la ubicación y demás datos |
| Colores y tamaños | `static/style.css` |

**Pendiente antes de publicar en serio:** el número de WhatsApp es de muestra y los cuatro trabajos usan fotos de archivo. `cargo run -- check` lo recuerda.

## Verla y publicarla

```
rustup target add wasm32-unknown-unknown   # una sola vez
cargo run -- serve                         # http://localhost:4321, se actualiza sola con cada cambio
cargo run -- check                         # enlaces, imágenes y datos pendientes
cargo run -- build                         # deja todo en dist/
cargo test
```

Cada push a `master` la publica en GitHub Pages.

## Cómo está armada

- `site/`: lee `content/`, escribe una página HTML completa por dirección, mapa del sitio y datos para buscadores.
- `motion/`: menú, comparador, visor de fotos y escenas de desplazamiento. Sin él, la web se lee y se navega igual.
- `planner/`: el cálculo y el dibujo de «Medí tu mueble»; el mismo código dibuja el primer plano al generar la página y los siguientes en el navegador.

La tipografía es [Archivo](https://github.com/Omnibus-Type/Archivo) (licencia OFL, en `static/archivo-OFL.txt`).

---

中文:这是一家定制家具店的网站,原版为 React,现在全部用 Rust 重写。改内容只需编辑 `content/` 里的两个文件;上线前请换掉示例电话和示例照片。
