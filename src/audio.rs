//! Reproducción multiplataforma.
//! - Escritorio: `cpal` (WASAPI en Windows). Se acepta cualquier formato de
//!   salida (convertimos cada muestra), porque al pedir siempre f32 el
//!   dispositivo lo rechazaba en silencio cuando usaba otro formato.
//! - WASM: Web Audio. `start(when, offset)` permite empezar a mitad del
//!   sonido: eso hace posible mover la barra de progreso (seek).

/// Remuestrea `src` (estéreo entrelazado a `src_sr`) hasta `dst_sr` y lo
/// pasa al número de canales de salida. Lineal, sin dependencias.
#[cfg(not(target_arch = "wasm32"))]
fn resample_to(samples: &[f32], dst_sr: f32, dst_ch: usize) -> Vec<f32> {
    let src_sr = crate::engine::SAMPLE_RATE as f32;
    let frames = samples.len() / 2;
    if frames == 0 || dst_ch == 0 {
        return Vec::new();
    }
    let out_frames = ((frames as f32 * dst_sr / src_sr) as usize).max(1);
    let mut data = Vec::with_capacity(out_frames * dst_ch);
    for i in 0..out_frames {
        let pos = i as f32 * src_sr / dst_sr;
        let idx = pos as usize;
        let frac = pos - idx as f32;
        let mut l = 0.0f32;
        let mut r = 0.0f32;
        if idx < frames {
            for ch in 0..2 {
                let a = samples[idx * 2 + ch];
                let b = samples.get((idx + 1) * 2 + ch).copied().unwrap_or(a);
                let v = a + (b - a) * frac;
                if ch == 0 {
                    l = v;
                } else {
                    r = v;
                }
            }
        }
        match dst_ch {
            1 => data.push((l + r) * 0.5),
            2 => {
                data.push(l);
                data.push(r);
            }
            n => {
                for ch in 0..n {
                    data.push(if ch % 2 == 0 { l } else { r });
                }
            }
        }
    }
    data
}

#[cfg(not(target_arch = "wasm32"))]
pub struct Player {
    stream: Option<cpal::Stream>,
    state: Option<std::sync::Arc<std::sync::Mutex<(Vec<f32>, usize, usize)>>>,
    start: Option<std::time::Instant>,
    duration: f32,
    offset_sec: f32,
    last_error: String,
    err_slot: Option<std::sync::Arc<std::sync::Mutex<String>>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for Player {
    fn default() -> Self {
        Self {
            stream: None,
            state: None,
            start: None,
            duration: 0.0,
            offset_sec: 0.0,
            last_error: String::new(),
            err_slot: None,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Player {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn unlock(&mut self) {}

    pub fn play_at(&mut self, samples: &[f32], offset_sec: f32) -> Result<(), String> {
        use cpal::traits::{DeviceTrait, HostTrait};
        use cpal::{FromSample, SampleFormat, SizedSample};

        self.stop();
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("No audio output device")?;
        let supported = device
            .default_output_config()
            .map_err(|e| format!("No audio output: {e}"))?;
        let fmt = supported.sample_format();
        let sr = supported.sample_rate().0 as f32;
        let channels = supported.channels() as usize;
        let config: cpal::StreamConfig = supported.into();

        let frames_total = (samples.len() / 2) as f32;
        let src_sr = crate::engine::SAMPLE_RATE as f32;
        self.duration = frames_total / src_sr;
        let offset_sec = offset_sec.clamp(0.0, self.duration.max(0.0));
        self.offset_sec = offset_sec;

        // A partir del punto pedido: trozo estéreo que queda por sonar.
        let start_frame = (offset_sec * src_sr) as usize;
        let tail: Vec<f32> = if start_frame * 2 < samples.len() {
            samples[start_frame * 2..].to_vec()
        } else {
            Vec::new()
        };
        let data = resample_to(&tail, sr, channels);

        // Estado compartido con el hilo de audio. La tercera posición es la
        // muestra (del buffer ya remuestreado) siguiente a escribir.
        let state = std::sync::Arc::new(std::sync::Mutex::new((data, 0usize, channels)));
        let st = state.clone();
        let err_slot = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let st2 = err_slot.clone();
        self.err_slot = Some(err_slot);
        self.state = Some(state);

        fn run<T>(device: &cpal::Device, config: &cpal::StreamConfig, st: std::sync::Arc<std::sync::Mutex<(Vec<f32>, usize, usize)>>, st2: std::sync::Arc<std::sync::Mutex<String>>) -> Result<cpal::Stream, String>
        where
            T: SizedSample + FromSample<f32> + Send + 'static,
        {
            use cpal::traits::StreamTrait;
            let stream = device
                .build_output_stream(
                    config,
                    move |out: &mut [T], _| {
                        let mut guard = st.lock().unwrap();
                        let (data, pos, _ch) = &mut *guard;
                        for slot in out.iter_mut() {
                            if *pos < data.len() {
                                *slot = T::from_sample_(data[*pos]);
                                *pos += 1;
                            } else {
                                *slot = T::from_sample_(0.0);
                            }
                        }
                    },
                    move |err| {
                        if let Ok(mut slot) = st2.lock() {
                            *slot = format!("audio error: {err}");
                        }
                        eprintln!("audio: {err}");
                    },
                    None,
                )
                .map_err(|e| e.to_string())?;
            stream.play().map_err(|e| e.to_string())?;
            Ok(stream)
        }

        let stream = match fmt {
            SampleFormat::F32 => run::<f32>(&device, &config, st, st2.clone())?,
            SampleFormat::I16 => run::<i16>(&device, &config, st, st2.clone())?,
            SampleFormat::U16 => run::<u16>(&device, &config, st, st2.clone())?,
            SampleFormat::I8 => run::<i8>(&device, &config, st, st2.clone())?,
            SampleFormat::U8 => run::<u8>(&device, &config, st, st2.clone())?,
            SampleFormat::I32 => run::<i32>(&device, &config, st, st2.clone())?,
            SampleFormat::U32 => run::<u32>(&device, &config, st, st2.clone())?,
            SampleFormat::I64 => run::<i64>(&device, &config, st, st2.clone())?,
            SampleFormat::U64 => run::<u64>(&device, &config, st, st2.clone())?,
            SampleFormat::F64 => run::<f64>(&device, &config, st, st2.clone())?,
            other => return Err(format!("Unsupported audio format: {other}")),
        };
        self.stream = Some(stream);
        self.start = Some(std::time::Instant::now());
        Ok(())
    }

    pub fn play(&mut self, samples: &[f32]) -> Result<(), String> {
        self.play_at(samples, 0.0)
    }

    /// Segundos sonados desde el inicio de la reproducción actual.
    pub fn position(&self) -> f32 {
        if self.stream.is_none() {
            return self.offset_sec;
        }
        match self.start {
            Some(t) => (self.offset_sec + t.elapsed().as_secs_f32()).min(self.duration),
            None => self.offset_sec,
        }
    }

    pub fn is_playing(&self) -> bool {
        if self.stream.is_none() {
            return false;
        }
        self.position() < self.duration
    }

    /// Último error recibido del hilo de audio (vacío si no hay ninguno).
    pub fn last_error(&mut self) -> &str {
        if let Some(slot) = &self.err_slot {
            if let Ok(s) = slot.lock() {
                if !s.is_empty() && *s != self.last_error {
                    self.last_error = s.clone();
                }
            }
        }
        &self.last_error
    }

    pub fn stop(&mut self) {
        self.stream = None;
        self.state = None;
        self.start = None;
    }
}

#[cfg(target_arch = "wasm32")]
pub struct Player {
    ctx: Option<web_sys::AudioContext>,
    current: Option<web_sys::AudioBufferSourceNode>,
    gain: Option<web_sys::GainNode>,
    started_at: f64,
    offset_sec: f32,
    duration: f32,
    last_error: String,
}

#[cfg(target_arch = "wasm32")]
impl Default for Player {
    fn default() -> Self {
        Self {
            ctx: None,
            current: None,
            gain: None,
            started_at: 0.0,
            offset_sec: 0.0,
            duration: 0.0,
            last_error: String::new(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Player {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creación/reanudación durante el gesto (clic/tecla) del usuario.
    fn ensure_ctx(&mut self) -> Option<web_sys::AudioContext> {
        if let Some(c) = &self.ctx {
            if c.state() == web_sys::AudioContextState::Suspended {
                let _ = c.resume();
            }
            return Some(c.clone());
        }
        let c = web_sys::AudioContext::new().ok()?;
        let _ = c.resume();
        self.ctx = Some(c.clone());
        Some(c)
    }

    pub fn unlock(&mut self) {
        let _ = self.ensure_ctx();
    }

    pub fn play_at(&mut self, samples: &[f32], offset_sec: f32) -> Result<(), String> {
        self.stop();
        let ctx = self
            .ensure_ctx()
            .ok_or_else(|| "Could not create the browser audio".to_string())?;
        let sr = crate::engine::SAMPLE_RATE as f32;
        let frames = samples.len() / 2;
        if frames == 0 {
            return Err("Empty sound".to_string());
        }
        self.duration = frames as f32 / sr;
        let offset_sec = offset_sec.clamp(0.0, self.duration);
        self.offset_sec = offset_sec;

        let buffer = ctx
            .create_buffer(2, frames as u32, sr)
            .map_err(|_| "invalid buffer".to_string())?;
        // copyToChannel escribe de verdad en el buffer. (getChannelData en
        // web-sys devuelve una copia: escribir ahí no cambiaba nada y el
        // sonido quedaba a cero.)
        for ch in 0..2usize {
            let mono: Vec<f32> = (0..frames).map(|i| samples[i * 2 + ch]).collect();
            buffer
                .copy_to_channel(&mono, ch as i32)
                .map_err(|_| "invalid channel".to_string())?;
        }
        let source = ctx.create_buffer_source().map_err(|_| "sin fuente".to_string())?;
        source.set_buffer(Some(&buffer));
        let gain = ctx.create_gain().map_err(|_| "sin ganancia".to_string())?;
        gain.gain().set_value(1.0_f32);
        source
            .connect_with_audio_node(&gain)
            .map_err(|_| "no connection".to_string())?;
        gain.connect_with_audio_node(&ctx.destination())
            .map_err(|_| "sin salida".to_string())?;

        if ctx.state() == web_sys::AudioContextState::Suspended {
            let _ = ctx.resume();
        }
        // Empieza a sonar en `offset_sec`, no siempre por el principio.
        let when = ctx.current_time();
        source
            .start_with_when_and_grain_offset(when, offset_sec as f64)
            .map_err(|_| "no se pudo reproducir".to_string())?;
        self.started_at = when;
        self.current = Some(source);
        self.gain = Some(gain);
        Ok(())
    }

    pub fn play(&mut self, samples: &[f32]) -> Result<(), String> {
        self.play_at(samples, 0.0)
    }

    pub fn position(&self) -> f32 {
        let Some(ctx) = &self.ctx else {
            return self.offset_sec;
        };
        if self.current.is_none() {
            return self.offset_sec;
        }
        let now = (ctx.current_time() - self.started_at) as f32;
        (self.offset_sec + now).clamp(0.0, self.duration)
    }

    pub fn is_playing(&self) -> bool {
        if self.current.is_none() {
            return false;
        }
        match &self.ctx {
            Some(c) => c.state() == web_sys::AudioContextState::Running && self.position() < self.duration,
            None => false,
        }
    }

    pub fn last_error(&self) -> &str {
        &self.last_error
    }

    pub fn stop(&mut self) {
        if let Some(s) = self.current.take() {
            // web-sys 0.3.107 marca stop() y stop_with_when() como obsoletos.
            #[allow(deprecated)]
            let _ = s.stop();
            let _ = s.disconnect();
        }
        if let Some(g) = self.gain.take() {
            let _ = g.disconnect();
        }
    }
}
