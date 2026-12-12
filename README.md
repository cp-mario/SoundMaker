# SoundMaker

A sound effect generator, made in **Rust + egui**.
Works on desktop and in the browser (WASM). **MIT** license.

> **The sounds you generate are 100% yours.** Everything is synthesized
> from the parameters: there are no samples and no third-party material.
> No royalties: use them in your games and projects.

## What's inside

- **Waves**: sine, square, saw, triangle and noise, with adjustable duty cycle.
- **Pitch**: start/end frequency, pitch push and vibrato.
- **Volume and ADSR envelope** (attack, decay, sustain, release).
- **Effects**: low-pass filter, soft distortion, echo with repeat and stereo pan.
- **100 presets** in one click: Coin, Jump, Laser, Explosion, Power-up,
  Hurt, Click, Select, Error, Victory and many more.
- **🎲 Random** and **✨ Vary** (mutation). Locks 🔒 per parameter to keep
  what you don't want changed.
- **Copy/paste sound code** (`SM1;…`) to share it and get it back.
- **Export to WAV** (WAV 16/8-bit or FLAC, 44.1 kHz, stereo).
- Live waveform preview with the envelope.

## Use

### Desktop

```bash
cargo run --release
```

### Browser (WASM)

You need [Trunk](https://trunk-rs.github.io/trunk/):

```bash
trunk serve
```

Open http://127.0.0.1:8081 and press **▶ Play** (the browser asks for a click
before playing sound; that is normal).

## Dependencies

Few, on purpose: `eframe`/`egui` (UI), `cpal` (desktop audio) and
`wasm-bindgen` + `web-sys` (browser audio). The random generator, the
synthesis and the WAV writing are written in this project, with no extra crates.

## License

MIT — see `LICENSE`. The sounds generated with the app are yours.
