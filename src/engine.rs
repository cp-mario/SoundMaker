use crate::rng::Rng;
use crate::sound::{SoundSettings, WaveType};

pub const SAMPLE_RATE: u32 = 44100;

/// Genera muestras estéreo interleaved [L, R, L, R...] normalizadas a <= 0.99.
pub fn render(s: &SoundSettings) -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let dur = s.duration;
    let echo_tail = if s.echo_time > 0.01 {
        (s.echo_time * 3.0).min(1.2)
    } else {
        0.0
    };
    let reverb_tail = if s.reverb_mix > 0.01 { s.reverb_decay.clamp(0.05, 1.5) } else { 0.0 };
    let total_dur = dur + echo_tail.max(reverb_tail);
    let n = (total_dur * sr) as usize;
    if n == 0 {
        return Vec::new();
    }

    let mut rng = Rng::new(s.seed ^ 0x51AB_Cdef);
    let mut noise_state = 0.0f32;
    let mut lp_state = 0.0f32;
    let mut phase: f32 = 0.0;

    // Eco: buffer circular de retardo (mono, antes del pan).
    let echo_len = if s.echo_time > 0.0 {
        ((s.echo_time * sr) as usize).max(1)
    } else {
        0
    };
    let mut echo_buf = vec![0.0f32; echo_len.max(1)];
    let mut echo_idx = 0usize;

    let mut out = Vec::with_capacity(n * 2);
    let mut peak = 0.0f32;

    let pan0 = s.pan.clamp(-1.0, 1.0);
    let pan1 = s.pan_end.clamp(-1.0, 1.0);
    // Cuantización del bitcrush: niveles y retención de muestra.
    let crush_levels = 2.0f32.powf(8.0 - 6.0 * s.bitcrush.clamp(0.0, 1.0));
    let crush_hold = (s.bitcrush * 24.0) as u32;
    let mut held = 0.0f32;
    let mut hold_i = 0u32;
    // Sub-oscilador: seno una octava por debajo, mismo envolvente.
    let mut sub_phase: f32 = 0.0;
    // Coro: línea de retardo con tiempo modulado por un LFO.
    let chorus_max = 2048usize;
    let mut chorus_buf = vec![0.0f32; chorus_max];
    let mut chorus_w = 0usize;
    // Reverb: 4 filtros peine en paralelo (cola = reverb_decay).
    let comb_delays = [1116usize, 1188, 1277, 1356];
    let mut combs: [Vec<f32>; 4] = [vec![0.0; 1116], vec![0.0; 1188], vec![0.0; 1277], vec![0.0; 1356]];
    let mut comb_idx = [0usize; 4];
    let comb_fb = (-3.0 * 1200.0 / (s.reverb_decay.clamp(0.05, 1.5) * sr)).exp().clamp(0.0, 0.94);

    for i in 0..n {
        let t = i as f32 / sr;
        let prog = if dur > 0.0 { (t / dur).clamp(0.0, 1.0) } else { 1.0 };

        // Frecuencia con slide exponencial (con curva) + envolvente de tono.
        // -1 = baja rápido y luego se mantiene; +1 = sube tarde.
        let curved = if s.slide_curve < -0.001 {
            1.0 - (1.0 - prog).powf(2.0f32.powf(-s.slide_curve * 2.0))
        } else if s.slide_curve > 0.001 {
            prog.powf(2.0f32.powf(s.slide_curve * 2.0))
        } else { prog };
        let mut freq = if s.freq_start > 0.0 && s.freq_end > 0.0 {
            (s.freq_start.ln() + (s.freq_end.ln() - s.freq_start.ln()) * curved).exp()
        } else {
            s.freq_start
        };
        // Salto alternante de tono (como las luces de una alarma).
        if s.pitch_jump_amount.abs() > 0.001 && s.pitch_jump_interval > 0.001 {
            let step = (t / s.pitch_jump_interval).floor() as i32;
            if step % 2 != 0 {
                freq *= 2.0f32.powf(s.pitch_jump_amount);
            }
        }
        if s.pitch_env_amount.abs() > 0.001 && s.pitch_env_time > 0.0 {
            let k = (-t / s.pitch_env_time).exp();
            freq *= (1.0 + s.pitch_env_amount * k).max(0.05);
        }
        // Vibrato.
        if s.vibrato_depth > 0.0 {
            freq *= 1.0 + s.vibrato_depth * (2.0 * std::f32::consts::PI * s.vibrato_freq * t).sin();
        }
        freq = freq.clamp(20.0, 12000.0);

        phase += freq / sr;
        if phase >= 1.0 {
            phase -= phase.floor();
        }

        let duty = s.duty + (s.duty_end - s.duty) * prog;
        let raw = wave_sample(s.wave, phase, duty, freq, sr);

        // Ruido con paso-bajo simple.
        let white = rng.f32() * 2.0 - 1.0;
        let nc = (2.0 * std::f32::consts::PI * s.noise_cutoff / sr).min(1.0);
        noise_state += nc * (white - noise_state);
        let noise = noise_state;

        // Onda Noise: el ruido manda aunque "Noise mix" esté a cero (antes
        // sonaba en silencio). En el resto de ondas manda Noise mix.
        let noise_gain = if matches!(s.wave, WaveType::Noise) {
            1.0
        } else {
            s.noise_level
        };
        let mut sample = raw * (1.0 - noise_gain) + noise * noise_gain * 1.4;
        // Sub-oscilador una octava abajo (sin fase en onda Noise pura).
        if s.sub_mix > 0.001 {
            sub_phase += (freq * 0.5) / sr;
            if sub_phase >= 1.0 { sub_phase -= sub_phase.floor(); }
            sample += (2.0 * std::f32::consts::PI * sub_phase).sin() * s.sub_mix * 0.7;
        }

        // Envoltura ADSR + trémolo (el volumen oscila).
        let env = envelope(t, s);
        let trem = if s.tremolo_depth > 0.0 {
            1.0 - s.tremolo_depth.clamp(0.0, 1.0)
                * (0.5 + 0.5 * (2.0 * std::f32::consts::PI * s.tremolo_freq * t).sin())
        } else { 1.0 };
        sample *= env * trem;

        // Distorsión suave (tanh aprox).
        if s.distortion > 0.0 {
            let drive = 1.0 + s.distortion * 8.0;
            sample = (sample * drive).tanh() / drive.max(1.0).min(3.0);
            sample = sample * (1.0 - s.distortion * 0.35);
        }

        // Filtro paso-bajo de un polo, con barrido opcional.
        let fc_hz = if s.filter_sweep.abs() > 0.001 {
            let mul = (s.filter_sweep * prog * 3.0).exp();
            (s.filter_cutoff * mul).clamp(60.0, 20000.0)
        } else { s.filter_cutoff };
        let fc = (2.0 * std::f32::consts::PI * fc_hz / sr).min(1.0);
        lp_state += fc * (sample - lp_state);
        sample = lp_state;
        // Coro: mezcla una copia con retardo variable.
        if s.chorus_depth > 0.001 {
            let lfo = (2.0 * std::f32::consts::PI * s.chorus_rate * t).sin();
            let base = 0.015 + s.chorus_depth * 0.012 * (1.0 + lfo);
            let d = (base * sr) as usize;
            let r = (chorus_w + chorus_max - d.min(chorus_max - 1)) % chorus_max;
            let wet = chorus_buf[r];
            chorus_buf[chorus_w] = sample;
            chorus_w = (chorus_w + 1) % chorus_max;
            sample += wet * s.chorus_depth * 0.6;
        }

        // Eco (feedback simple).
        if echo_len > 0 && t < total_dur {
            let delayed = echo_buf[echo_idx];
            echo_buf[echo_idx] = sample + delayed * s.echo_feedback;
            echo_idx = (echo_idx + 1) % echo_len;
            sample += delayed * 0.55;
        }

        // Reverb: suma los peines y mezcla la cola.
        if s.reverb_mix > 0.001 {
            let mut wet = 0.0f32;
            for c in 0..4 {
                let d = combs[c][comb_idx[c]];
                combs[c][comb_idx[c]] = sample + d * comb_fb;
                comb_idx[c] += 1;
                if comb_idx[c] >= comb_delays[c] { comb_idx[c] = 0; }
                wet += d;
            }
            sample += (wet * 0.25) * s.reverb_mix * 0.8;
        }
        // Bitcrush: cuantiza la amplitud y retiene muestras (sonido retro).
        if s.bitcrush > 0.001 {
            if hold_i == 0 {
                let q = (sample * crush_levels).round() / crush_levels;
                held = q.clamp(-1.0, 1.0);
            }
            hold_i += 1;
            if hold_i > crush_hold { hold_i = 0; }
            sample = held;
        }
        // Paneo que se mueve de pan a pan_end durante el sonido.
        // Ley de potencia constante: en el centro las dos vías van a 1.0 y en
        // un extremo la vía opuesta llega a 0 (antes nunca se cerraba).
        let pan_t = pan0 + (pan1 - pan0) * prog;
        let left_g = (1.0 - pan_t).max(0.0).sqrt();
        let right_g = (1.0 + pan_t).max(0.0).sqrt();
        let vol = s.volume;
        let l = sample * vol * left_g;
        let r = sample * vol * right_g;
        peak = peak.max(l.abs()).max(r.abs());
        out.push(l);
        out.push(r);
    }

    if peak > 0.99 {
        let g = 0.99 / peak;
        for v in out.iter_mut() {
            *v *= g;
        }
    }
    out
}

fn wave_sample(wave: WaveType, phase: f32, duty: f32, freq: f32, sr: f32) -> f32 {
    match wave {
        WaveType::Sine => (2.0 * std::f32::consts::PI * phase).sin(),
        WaveType::Square => {
            // polyBLEP: suaviza la discontinuidad y quita el aliasing áspero.
            let naive = if phase < duty { 1.0 } else { -1.0 };
            let wrap = (|p: f32| p - p.floor())(phase - duty);
            naive + poly_blep(phase, freq, sr) - poly_blep(wrap, freq, sr)
        }
        WaveType::Saw => (phase * 2.0 - 1.0) - poly_blep(phase, freq, sr),
        WaveType::Triangle => {
            if phase < 0.5 {
                phase * 4.0 - 1.0
            } else {
                3.0 - phase * 4.0
            }
        }
        WaveType::Noise => 0.0, // el ruido va aparte
    }
}

/// Corrección de discontinuidad (polyBLEP) para square/saw. Sin esto, los
/// armónicos por encima de Nyquist se pliegan y suenan ásperos.
fn poly_blep(phase: f32, freq: f32, sr: f32) -> f32 {
    let dt = (freq / sr).max(1e-6);
    if phase < dt {
        let t = phase / dt;
        t + t - t * t - 1.0
    } else if phase > 1.0 - dt {
        let t = (phase - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

fn envelope(t: f32, s: &SoundSettings) -> f32 {
    let a = s.attack.max(0.0);
    let d = s.decay.max(0.0);
    let r = s.release.max(0.0);
    let dur = s.duration;
    let sustain_level = s.sustain.clamp(0.0, 1.0);

    if t < a {
        if a <= 0.0 { 1.0 } else { t / a }
    } else if t < a + d {
        if d <= 0.0 { sustain_level } else { 1.0 - (1.0 - sustain_level) * ((t - a) / d) }
    } else if t < dur - r {
        sustain_level
    } else if t < dur {
        if r <= 0.0 { sustain_level } else { sustain_level * (1.0 - (t - (dur - r)) / r) }
    } else {
        0.0
    }
}

/// Frase de validación rápida para tests / consola.
pub fn check_peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0f32, |m, &v| m.max(v.abs()))
}
