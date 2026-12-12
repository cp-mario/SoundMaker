use sound_maker::engine;
use sound_maker::sound::{presets, SoundSettings};

fn main() {
    let mut ok = true;
    for p in presets() {
        let s = engine::render(&p.settings);
        let peak = engine::check_peak(&s);
        let dur = s.len() as f32 / 2.0 / engine::SAMPLE_RATE as f32;
        let nan = s.iter().any(|v| !v.is_finite());
        let good = !s.is_empty() && peak <= 1.0 && !nan && peak > 0.001;
        println!("{:12} dur={:.2}s peak={:.3} nan={} {}", p.name, dur, peak, nan, if good { "OK" } else { "FAIL" });
        ok = ok && good;
    }
    // Aleatorio: varias semillas, todos deben ser válidos.
    for seed in [1u64, 42, 0xC0FFEE, 999_999] {
        let mut rng = sound_maker::rng::Rng::new(seed);
        let st = SoundSettings::random(&mut rng, Default::default(), &SoundSettings::default());
        let s = engine::render(&st);
        let peak = engine::check_peak(&s);
        let nan = s.iter().any(|v| !v.is_finite());
        let good = !s.is_empty() && peak <= 1.0 && !nan;
        println!("random seed={seed:<10} peak={peak:.3} nan={nan} wave={:?} {}", st.wave, if good { "OK" } else { "FAIL" });
        ok = ok && good;
        // Ida y vuelta del código para compartir.
        let code = st.to_share_string();
        match SoundSettings::from_share_string(&code) {
            Some(back) if back.wave == st.wave && (back.freq_start - st.freq_start).abs() < 0.01 => {}
            _ => { println!("  share round-trip FAIL: {code}"); ok = false; }
        }
    }

    // Aleatorio en preset (como Mutate de BFXR): debe quedarse PEGADO al preset.
    // Medimos 200 mutaciones: sin cambios grandes de frecuencia, onda o duración.
    let mut worst_f = 0.0f32; let mut worst_d = 0.0f32; let mut waves_changed = 0;
    for seed in 1..=200u64 {
        let mut rng = sound_maker::rng::Rng::new(seed * 7919 + 13);
        let mut st = presets()[0].settings; // coin
        let before = st.clone();
        st.randomize_around(&mut rng, Default::default());
        worst_f = worst_f.max((st.freq_start / before.freq_start).ln().abs());
        worst_d = worst_d.max((st.duration / before.duration).ln().abs());
        if st.wave != before.wave { waves_changed += 1; }
    }
    println!("mutate coin: peor cambio freq = {:.3} log, peor dur = {:.3} log, onda cambiada {} de 200", worst_f, worst_d, waves_changed);
    if worst_f > 0.35 || worst_d > 0.5 { println!("  MUTATE se aleja demasiado"); ok = false; } else { println!("  MUTATE cerca del preset: OK"); }

    if !ok {
        std::process::exit(1);
    }
    println!("ALL OK");
}
