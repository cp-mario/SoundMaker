use crate::rng::Rng;
use crate::sound::{SoundSettings, WaveType};

pub const SAMPLE_RATE: u32 = 44100;

/// Renders interleaved stereo samples [L, R, L, R...], peak-normalized to <= 0.99.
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

    // Echo: circular delay buffer (mono, before pan).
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
    // Bitcrush quantization: levels and sample hold.
    let crush_levels = 2.0f32.powf(8.0 - 6.0 * s.bitcrush.clamp(0.0, 1.0));
    let crush_hold = (s.bitcrush * 24.0) as u32;
    let mut held = 0.0f32;
    let mut hold_i = 0u32;
    // Sub-oscillator: sine one octave down, same envelope.
    let mut sub_phase: f32 = 0.0;
    // Chorus: delay line with LFO-modulated time.
    let chorus_max = 2048usize;
    let mut chorus_buf = vec![0.0f32; chorus_max];
    let mut chorus_w = 0usize;
    // Reverb: 4 parallel comb filters (tail = reverb_decay).
    let comb_delays = [1116usize, 1188, 1277, 1356];
    let mut combs: [Vec<f32>; 4] = [vec![0.0; 1116], vec![0.0; 1188], vec![0.0; 1277], vec![0.0; 1356]];
    let mut comb_idx = [0usize; 4];
    let comb_fb = (-3.0 * 1200.0 / (s.reverb_decay.clamp(0.05, 1.5) * sr)).exp().clamp(0.0, 0.94);

    for i in 0..n {
        let t = i as f32 / sr;
        let prog = if dur > 0.0 { (t / dur).clamp(0.0, 1.0) } else { 1.0 };

        // Exponential pitch slide (curved) + pitch envelope.
        // -1 drops fast then holds; +1 rises late.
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
        // Alternating pitch jump (like alarm lights).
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

        // Noise through a simple low-pass.
        let white = rng.f32() * 2.0 - 1.0;
        let nc = (2.0 * std::f32::consts::PI * s.noise_cutoff / sr).min(1.0);
        noise_state += nc * (white - noise_state);
        let noise = noise_state;

        // Noise wave: noise rules even at zero "Noise mix" (it was silent before).
        // Other waves follow Noise mix.
        let noise_gain = if matches!(s.wave, WaveType::Noise) {
            1.0
        } else {
            s.noise_level
        };
        let mut sample = raw * (1.0 - noise_gain) + noise * noise_gain * 1.4;
        // Sub-oscillator one octave down (no phase advance for pure Noise).
        if s.sub_mix > 0.001 {
            sub_phase += (freq * 0.5) / sr;
            if sub_phase >= 1.0 { sub_phase -= sub_phase.floor(); }
            sample += (2.0 * std::f32::consts::PI * sub_phase).sin() * s.sub_mix * 0.7;
        }

        // ADSR envelope + tremolo (volume wobbles).
        let env = envelope(t, s);
        let trem = if s.tremolo_depth > 0.0 {
            1.0 - s.tremolo_depth.clamp(0.0, 1.0)
                * (0.5 + 0.5 * (2.0 * std::f32::consts::PI * s.tremolo_freq * t).sin())
        } else { 1.0 };
        sample *= env * trem;

        // Soft distortion (tanh approx).
        if s.distortion > 0.0 {
            let drive = 1.0 + s.distortion * 8.0;
            sample = (sample * drive).tanh() / drive.max(1.0).min(3.0);
            sample = sample * (1.0 - s.distortion * 0.35);
        }

        // One-pole low-pass filter, optional sweep.
        let fc_hz = if s.filter_sweep.abs() > 0.001 {
            let mul = (s.filter_sweep * prog * 3.0).exp();
            (s.filter_cutoff * mul).clamp(60.0, 20000.0)
        } else { s.filter_cutoff };
        let fc = (2.0 * std::f32::consts::PI * fc_hz / sr).min(1.0);
        lp_state += fc * (sample - lp_state);
        sample = lp_state;
        // Chorus: mix a variably delayed copy.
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

        // Echo (simple feedback).
        if echo_len > 0 && t < total_dur {
            let delayed = echo_buf[echo_idx];
            echo_buf[echo_idx] = sample + delayed * s.echo_feedback;
            echo_idx = (echo_idx + 1) % echo_len;
            sample += delayed * 0.55;
        }

        // Reverb: sum the combs and mix the tail.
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
        // Bitcrush: quantize amplitude and hold samples (retro sound).
        if s.bitcrush > 0.001 {
            if hold_i == 0 {
                let q = (sample * crush_levels).round() / crush_levels;
                held = q.clamp(-1.0, 1.0);
            }
            hold_i += 1;
            if hold_i > crush_hold { hold_i = 0; }
            sample = held;
        }
        // Pan moves from pan to pan_end.
        // Constant power: center = 1.0 on both sides, far side reaches 0.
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
            // polyBLEP: smooth the discontinuity, remove harsh aliasing.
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
        WaveType::Noise => 0.0, // noise is added separately
    }
}

/// polyBLEP discontinuity correction for square/saw. Without it, harmonics
/// above Nyquist fold back and sound harsh.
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

/// Quick peak check for tests / console.
pub fn check_peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0f32, |m, &v| m.max(v.abs()))
}
