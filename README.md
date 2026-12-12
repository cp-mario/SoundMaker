# SoundMaker

Generador de efectos de sonido estilo **BFXR**, hecho en **Rust + egui**.
Funciona en escritorio y en el navegador (WASM). Licencia **MIT**.

> **Los sonidos que generas son 100% tuyos.** Todo se sintetiza desde los
> parámetros: no hay samples ni material de terceros. Sin royalties:
> úsalos en tus juegos y proyectos.

## Qué trae

- **Ondas** sine, square, saw, triangle y noise, con duty cycle ajustable.
- **Tono**: frecuencia inicial/final, empuje de tono y vibrato.
- **Volumen y envolvente ADSR** (attack, decay, sustain, release).
- **Efectos**: filtro paso-bajo, distorsión suave, eco con repetición y pan estéreo.
- **100 presets** de un clic: Moneda, Salto, Láser, Explosión, Subida de poder,
  Daño, Clic, Seleccionar, Error, Victoria y muchos más.
- **🎲 Aleatorio** y **✨ Variar** (mutación). Candados 🔒 por parámetro para
  fijar lo que no quieres que cambie.
- **Copiar/pegar código** del sonido (`SM1;…`) para compartirlo y recuperarlo.
- **Exportar a WAV** (WAV 16/8 bits o FLAC, 44.1 kHz, estéreo).
- Vista previa de la forma de onda con la envolvente, en vivo.

## Uso

### Escritorio

```bash
cargo run --release
```

### Navegador (WASM)

Necesitas [Trunk](https://trunkrs.dev/):

```bash
trunk serve
```

Abre http://127.0.0.1:8080 y pulsa **▶ Escuchar** (el navegador pide un clic
antes de sonar; es normal).

## Dependencias

Pocas, a propósito: `eframe`/`egui` (UI), `cpal` (audio de escritorio) y
`wasm-bindgen` + `web-sys` (audio en navegador). El aleatorio, la síntesis y
el WAV están escritos en este proyecto, sin crates extra.

## Licencia

MIT — ver `LICENSE`. Los sonidos generados con la app son tuyos.
