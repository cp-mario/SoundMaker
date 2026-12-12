use crate::rng::Rng;
use egui::epaint::Color32;
use egui::{CornerRadius, Response, Slider, Stroke, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WaveType {
    Sine,
    Square,
    Saw,
    Triangle,
    Noise,
}

impl WaveType {
    pub fn all() -> &'static [WaveType] {
        &[Self::Sine, Self::Square, Self::Saw, Self::Triangle, Self::Noise]
    }
    pub fn label(&self) -> &'static str {
        match self {
            WaveType::Sine => "Sine",
            WaveType::Square => "Square",
            WaveType::Saw => "Saw",
            WaveType::Triangle => "Triangle",
            WaveType::Noise => "Noise",
        }
    }
    pub fn short(&self) -> &'static str {
        match self {
            WaveType::Sine => "Sine",
            WaveType::Square => "Square",
            WaveType::Saw => "Saw",
            WaveType::Triangle => "Triangle",
            WaveType::Noise => "Noise",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundSettings {
    pub wave: WaveType,
    pub freq_start: f32,   // Hz
    pub freq_end: f32,     // Hz
    pub duration: f32,     // s
    pub volume: f32,       // 0..1
    pub attack: f32,       // s
    pub decay: f32,        // s
    pub sustain: f32,      // 0..1
    pub release: f32,      // s
    pub duty: f32,         // 0..1
    pub duty_end: f32,     // 0..1
    pub vibrato_freq: f32, // Hz
    pub vibrato_depth: f32, // 0..1
    pub pitch_env_amount: f32, // -1..1
    pub pitch_env_time: f32,   // s
    pub noise_level: f32,  // 0..1
    pub noise_cutoff: f32, // Hz
    pub filter_cutoff: f32, // Hz (0 = closed)
    pub distortion: f32,   // 0..1
    pub echo_time: f32,    // s (0 = no echo)
    pub echo_feedback: f32, // 0..1
    pub pan: f32,          // -1..1 (start)
    pub pan_end: f32,      // -1..1 (end; = pan if untouched)
    pub slide_curve: f32,  // -1..1 pitch slide curve (0 = straight)
    pub filter_sweep: f32, // -1..1 filter sweep during the sound
    pub tremolo_depth: f32, // 0..1 tremolo depth (volume)
    pub tremolo_freq: f32, // Hz tremolo speed
    pub pitch_jump_amount: f32, // -1..1 alternating pitch jump (octaves)
    pub pitch_jump_interval: f32, // s how often it alternates (0 = no jump)
    pub bitcrush: f32,     // 0..1 retro digital crush
    pub sub_mix: f32,       // 0..1 sub-oscillator one octave down
    pub chorus_depth: f32,  // 0..1 chorus depth
    pub chorus_rate: f32,   // Hz chorus speed
    pub reverb_mix: f32,    // 0..1 reverb mix
    pub reverb_decay: f32,  // s reverb tail
    pub seed: u64,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            wave: WaveType::Square,
            freq_start: 880.0,
            freq_end: 1320.0,
            duration: 0.35,
            volume: 0.7,
            attack: 0.005,
            decay: 0.08,
            sustain: 0.6,
            release: 0.05,
            duty: 0.5,
            duty_end: 0.5,
            vibrato_freq: 6.0,
            vibrato_depth: 0.0,
            pitch_env_amount: 0.0,
            pitch_env_time: 0.05,
            noise_level: 0.0,
            noise_cutoff: 4000.0,
            filter_cutoff: 18000.0,
            distortion: 0.0,
            echo_time: 0.0,
            echo_feedback: 0.3,
            pan: 0.0,
            pan_end: 0.0,
            slide_curve: 0.0,
            filter_sweep: 0.0,
            tremolo_depth: 0.0,
            tremolo_freq: 6.0,
            pitch_jump_amount: 0.0,
            pitch_jump_interval: 0.0,
            bitcrush: 0.0,
            sub_mix: 0.0,
            chorus_depth: 0.0,
            chorus_rate: 1.5,
            reverb_mix: 0.0,
            reverb_decay: 0.4,
            seed: 0xC0FFEE,
        }
    }
}

/// Per-parameter lock. `false` = free to randomize; each control locks on its own.
#[derive(Clone, Copy, Debug, Default)]
pub struct Locks {
    pub wave: bool,
    pub freq_start: bool,
    pub freq_end: bool,
    pub slide_curve: bool,
    pub sub_mix: bool,
    pub duty: bool,
    pub duty_end: bool,
    pub duration: bool,
    pub volume: bool,
    pub attack: bool,
    pub decay: bool,
    pub sustain: bool,
    pub release: bool,
    pub vibrato_depth: bool,
    pub vibrato_freq: bool,
    pub pitch_env_amount: bool,
    pub pitch_env_time: bool,
    pub pitch_jump_amount: bool,
    pub pitch_jump_interval: bool,
    pub tremolo_depth: bool,
    pub tremolo_freq: bool,
    pub noise_level: bool,
    pub noise_cutoff: bool,
    pub filter_cutoff: bool,
    pub filter_sweep: bool,
    pub distortion: bool,
    pub echo_time: bool,
    pub echo_feedback: bool,
    pub reverb_mix: bool,
    pub reverb_decay: bool,
    pub chorus_depth: bool,
    pub chorus_rate: bool,
    pub bitcrush: bool,
    pub pan: bool,
    pub pan_end: bool,
}

impl Locks {
    // A group is skipped whole only if ALL its params are locked.
    // If just one is locked, `keep_locked` restores it after generation.
    fn freq(&self) -> bool { self.freq_start && self.freq_end && self.slide_curve }
    fn envelope(&self) -> bool { self.attack && self.decay && self.sustain && self.release }
    fn duty(&self) -> bool { self.duty && self.duty_end }
    fn vibrato(&self) -> bool { self.vibrato_depth && self.vibrato_freq }
    fn pitch_env(&self) -> bool { self.pitch_env_amount && self.pitch_env_time }
    fn noise(&self) -> bool { self.noise_level && self.noise_cutoff }
    fn filter(&self) -> bool { self.filter_cutoff && self.filter_sweep }
    fn echo(&self) -> bool { self.echo_time && self.echo_feedback }
    fn pan(&self) -> bool { self.pan && self.pan_end }
    fn tremolo(&self) -> bool { self.tremolo_depth && self.tremolo_freq }
    fn pitch_jump(&self) -> bool { self.pitch_jump_amount && self.pitch_jump_interval }
    fn chorus(&self) -> bool { self.chorus_depth && self.chorus_rate }
    fn reverb(&self) -> bool { self.reverb_mix && self.reverb_decay }
}

impl SoundSettings {
    pub fn random(rng: &mut Rng, locks: Locks, current: &SoundSettings) -> Self {
        let mut s = Self::default();
        s.seed = rng.seed;

        if !locks.wave {
            s.wave = *rng.pick(WaveType::all());
        }
        if !locks.freq() {
            let base = rng.log_range(60.0, 1800.0);
            s.freq_start = base;
            // slide: sometimes up, sometimes down, sometimes flat
            let r = rng.f32();
            if r < 0.35 {
                s.freq_end = base * rng.log_range(0.15, 0.6);
            } else if r < 0.7 {
                s.freq_end = base * rng.log_range(1.4, 4.0);
            } else {
                s.freq_end = base * rng.log_range(0.85, 1.25);
            }
        }
        if !locks.duration {
            s.duration = rng.log_range(0.08, 1.4);
        }
        if !locks.volume {
            s.volume = rng.range(0.3, 0.95);
        }
        if !locks.envelope() {
            s.attack = rng.log_range(0.001, 0.08);
            s.decay = rng.log_range(0.02, 0.35);
            s.sustain = rng.range(0.0, 0.9);
            s.release = rng.log_range(0.02, 0.4);
        }
        if !locks.duty() {
            s.duty = rng.range(0.08, 0.92);
            if rng.chance(0.5) {
                s.duty_end = rng.range(0.08, 0.92);
            } else {
                s.duty_end = s.duty;
            }
        }
        if !locks.vibrato() {
            if rng.chance(0.45) {
                s.vibrato_freq = rng.range(3.0, 16.0);
                s.vibrato_depth = rng.range(0.03, 0.35);
            } else {
                s.vibrato_depth = 0.0;
            }
        }
        if !locks.pitch_env() {
            if rng.chance(0.5) {
                s.pitch_env_amount = rng.range(-0.7, 0.7);
                s.pitch_env_time = rng.log_range(0.02, 0.25);
            } else {
                s.pitch_env_amount = 0.0;
            }
        }
        if !locks.noise() {
            if rng.chance(0.45) {
                s.noise_level = rng.range(0.1, 0.9);
                s.noise_cutoff = rng.log_range(300.0, 9000.0);
            } else {
                s.noise_level = 0.0;
            }
        }
        if !locks.filter() {
            s.filter_cutoff = rng.log_range(400.0, 18000.0);
        }
        if !locks.distortion {
            s.distortion = if rng.chance(0.35) { rng.range(0.05, 0.7) } else { 0.0 };
        }
        if !locks.echo() {
            if rng.chance(0.35) {
                s.echo_time = rng.range(0.12, 0.45);
                s.echo_feedback = rng.range(0.1, 0.6);
            } else {
                s.echo_time = 0.0;
            }
        }
        if !locks.pan() {
            s.pan = rng.range(-0.7, 0.7);
            s.pan_end = if rng.chance(0.4) { rng.range(-0.7, 0.7) } else { s.pan };
        }
        if !locks.freq() && rng.chance(0.4) {
            s.slide_curve = rng.range(-0.8, 0.8);
        }
        if !locks.filter() && rng.chance(0.35) {
            s.filter_sweep = rng.range(-0.8, 0.8);
        }
        if !locks.tremolo() {
            if rng.chance(0.3) {
                s.tremolo_depth = rng.range(0.1, 0.7);
                s.tremolo_freq = rng.range(3.0, 18.0);
            } else { s.tremolo_depth = 0.0; }
        }
        if !locks.pitch_jump() {
            if rng.chance(0.25) {
                s.pitch_jump_amount = rng.range(-1.0, 1.0);
                s.pitch_jump_interval = rng.log_range(0.04, 0.3);
            } else { s.pitch_jump_amount = 0.0; }
        }
        if !locks.bitcrush {
            s.bitcrush = if rng.chance(0.2) { rng.range(0.1, 0.8) } else { 0.0 };
        }
        if !locks.sub_mix {
            s.sub_mix = if rng.chance(0.3) { rng.range(0.1, 0.6) } else { 0.0 };
        }
        if !locks.chorus() {
            if rng.chance(0.3) {
                s.chorus_depth = rng.range(0.1, 0.7);
                s.chorus_rate = rng.range(0.3, 4.0);
            } else { s.chorus_depth = 0.0; }
        }
        if !locks.reverb() {
            if rng.chance(0.3) {
                s.reverb_mix = rng.range(0.1, 0.6);
                s.reverb_decay = rng.log_range(0.15, 1.2);
            } else { s.reverb_mix = 0.0; }
        }
        // Locked params keep their current value, not the factory default.
        s.keep_locked(current, &locks);
        s.clamp();
        s
    }

    /// Small random variation INSIDE the current preset (BFXR/sfxr "Mutate"):
    /// each free param may move a little (at most ±5% of its full range).
    /// Does not reinvent the sound. Respects locks.
    pub fn randomize_around(&mut self, rng: &mut Rng, locks: Locks) {
        let before = *self;
        // As in sfxr: 50% chance each param moves by [-0.05, +0.05] of its full range.
        // Frequencies and times move on a log scale.
        let j = |rng: &mut Rng| rng.range(-0.05, 0.05); // base normalized step
        let jit = |v: f32, lo: f32, hi: f32, rng: &mut Rng| -> f32 {
            // v in [lo,hi], linear -> move and return
            let n = (v - lo) / (hi - lo);
            (n + j(rng)).clamp(0.0, 1.0) * (hi - lo) + lo
        };
        let jit_log = |v: f32, lo: f32, hi: f32, rng: &mut Rng| -> f32 {
            let l = lo.ln();
            let h = hi.ln();
            let n = (v.ln() - l) / (h - l);
            ((n + j(rng)).clamp(0.0, 1.0) * (h - l) + l).exp()
        };

        if !locks.wave && rng.chance(0.05) {
            // At most a neighbouring wave: almost never changes.
            self.wave = *rng.pick(WaveType::all());
        }
        if !locks.freq() {
            if rng.chance(0.5) { self.freq_start = jit_log(self.freq_start, 20.0, 4000.0, rng); }
            if rng.chance(0.5) { self.freq_end = jit_log(self.freq_end, 20.0, 4000.0, rng); }
        }
        if !locks.duration && rng.chance(0.5) {
            self.duration = jit_log(self.duration, 0.03, 2.5, rng);
        }
        if !locks.volume && rng.chance(0.5) {
            self.volume = jit(self.volume, 0.0, 1.0, rng);
        }
        if !locks.envelope() {
            if rng.chance(0.5) { self.attack = jit_log(self.attack.max(0.001), 0.001, 0.5, rng); }
            if rng.chance(0.5) { self.decay = jit_log(self.decay.max(0.001), 0.001, 1.0, rng); }
            if rng.chance(0.5) { self.sustain = jit(self.sustain, 0.0, 1.0, rng); }
            if rng.chance(0.5) { self.release = jit_log(self.release.max(0.001), 0.001, 1.0, rng); }
        }
        if !locks.duty() {
            if rng.chance(0.5) { self.duty = jit(self.duty, 0.02, 0.98, rng); }
            if rng.chance(0.5) { self.duty_end = jit(self.duty_end, 0.02, 0.98, rng); }
        }
        if !locks.vibrato() {
            if rng.chance(0.5) { self.vibrato_depth = jit(self.vibrato_depth, 0.0, 1.0, rng); }
            if rng.chance(0.5) { self.vibrato_freq = jit(self.vibrato_freq, 0.0, 30.0, rng); }
        }
        if !locks.pitch_env() {
            if rng.chance(0.5) { self.pitch_env_amount = jit(self.pitch_env_amount, -1.0, 1.0, rng); }
            if rng.chance(0.5) { self.pitch_env_time = jit_log(self.pitch_env_time.max(0.001), 0.001, 0.5, rng); }
        }
        if !locks.noise() {
            if rng.chance(0.5) { self.noise_level = jit(self.noise_level, 0.0, 1.0, rng); }
            if rng.chance(0.5) { self.noise_cutoff = jit_log(self.noise_cutoff, 50.0, 16000.0, rng); }
        }
        if !locks.filter() && rng.chance(0.5) {
            self.filter_cutoff = jit_log(self.filter_cutoff, 80.0, 20000.0, rng);
        }
        if !locks.distortion && rng.chance(0.5) {
            self.distortion = jit(self.distortion, 0.0, 1.0, rng);
        }
        if !locks.echo() {
            if rng.chance(0.5) { self.echo_time = jit(self.echo_time, 0.0, 1.0, rng); }
            if rng.chance(0.5) { self.echo_feedback = jit(self.echo_feedback, 0.0, 0.9, rng); }
        }
        if !locks.pan() && rng.chance(0.5) {
            self.pan = jit(self.pan, -1.0, 1.0, rng);
            if rng.chance(0.5) { self.pan_end = jit(self.pan_end, -1.0, 1.0, rng); }
        }
        if !locks.freq() && rng.chance(0.5) {
            self.slide_curve = jit(self.slide_curve, -1.0, 1.0, rng);
        }
        if !locks.filter() && rng.chance(0.5) {
            self.filter_sweep = jit(self.filter_sweep, -1.0, 1.0, rng);
        }
        if !locks.tremolo() {
            if rng.chance(0.5) { self.tremolo_depth = jit(self.tremolo_depth, 0.0, 1.0, rng); }
            if rng.chance(0.5) { self.tremolo_freq = jit(self.tremolo_freq, 0.0, 30.0, rng); }
        }
        if !locks.pitch_jump() {
            if rng.chance(0.5) { self.pitch_jump_amount = jit(self.pitch_jump_amount, -1.0, 1.0, rng); }
            if rng.chance(0.5) { self.pitch_jump_interval = jit_log(self.pitch_jump_interval.max(0.01), 0.01, 0.5, rng); }
        }
        if !locks.bitcrush && rng.chance(0.5) {
            self.bitcrush = jit(self.bitcrush, 0.0, 1.0, rng);
        }
        if !locks.sub_mix && rng.chance(0.5) {
            self.sub_mix = jit(self.sub_mix, 0.0, 1.0, rng);
        }
        if !locks.chorus() {
            if rng.chance(0.5) { self.chorus_depth = jit(self.chorus_depth, 0.0, 1.0, rng); }
            if rng.chance(0.5) { self.chorus_rate = jit(self.chorus_rate, 0.1, 10.0, rng); }
        }
        if !locks.reverb() {
            if rng.chance(0.5) { self.reverb_mix = jit(self.reverb_mix, 0.0, 1.0, rng); }
            if rng.chance(0.5) { self.reverb_decay = jit_log(self.reverb_decay.max(0.05), 0.05, 1.5, rng); }
        }
        // Restore locked params one by one.
        self.keep_locked(&before, &locks);
        self.clamp();
    }

    pub fn clamp(&mut self) {
        let c = |v: f32, lo: f32, hi: f32| v.clamp(lo, hi);
        self.freq_start = c(self.freq_start, 20.0, 12000.0);
        self.freq_end = c(self.freq_end, 20.0, 12000.0);
        self.duration = c(self.duration, 0.03, 2.5);
        self.volume = c(self.volume, 0.0, 1.0);
        self.attack = c(self.attack, 0.0, 0.5);
        self.decay = c(self.decay, 0.0, 1.0);
        self.sustain = c(self.sustain, 0.0, 1.0);
        self.release = c(self.release, 0.0, 1.0);
        self.duty = c(self.duty, 0.02, 0.98);
        self.duty_end = c(self.duty_end, 0.02, 0.98);
        self.vibrato_freq = c(self.vibrato_freq, 0.0, 30.0);
        self.vibrato_depth = c(self.vibrato_depth, 0.0, 1.0);
        self.pitch_env_amount = c(self.pitch_env_amount, -1.0, 1.0);
        self.pitch_env_time = c(self.pitch_env_time, 0.0, 0.5);
        self.noise_level = c(self.noise_level, 0.0, 1.0);
        self.noise_cutoff = c(self.noise_cutoff, 50.0, 16000.0);
        self.filter_cutoff = c(self.filter_cutoff, 80.0, 20000.0);
        self.distortion = c(self.distortion, 0.0, 1.0);
        self.echo_time = c(self.echo_time, 0.0, 1.0);
        self.echo_feedback = c(self.echo_feedback, 0.0, 0.9);
        self.pan = c(self.pan, -1.0, 1.0);
        self.pan_end = c(self.pan_end, -1.0, 1.0);
        self.slide_curve = c(self.slide_curve, -1.0, 1.0);
        self.filter_sweep = c(self.filter_sweep, -1.0, 1.0);
        self.tremolo_depth = c(self.tremolo_depth, 0.0, 1.0);
        self.tremolo_freq = c(self.tremolo_freq, 0.0, 30.0);
        self.pitch_jump_amount = c(self.pitch_jump_amount, -1.0, 1.0);
        self.pitch_jump_interval = c(self.pitch_jump_interval, 0.0, 0.5);
        self.bitcrush = c(self.bitcrush, 0.0, 1.0);
        self.sub_mix = c(self.sub_mix, 0.0, 1.0);
        self.chorus_depth = c(self.chorus_depth, 0.0, 1.0);
        self.chorus_rate = c(self.chorus_rate, 0.1, 10.0);
        self.reverb_mix = c(self.reverb_mix, 0.0, 1.0);
        self.reverb_decay = c(self.reverb_decay, 0.05, 1.5);
    }

    /// Copy the locked values from `from` (the current sound).
    /// Each param can be pinned on its own.
    pub fn keep_locked(&mut self, from: &SoundSettings, locks: &Locks) {
        if locks.wave { self.wave = from.wave; }
        if locks.freq_start { self.freq_start = from.freq_start; }
        if locks.freq_end { self.freq_end = from.freq_end; }
        if locks.slide_curve { self.slide_curve = from.slide_curve; }
        if locks.sub_mix { self.sub_mix = from.sub_mix; }
        if locks.duty { self.duty = from.duty; }
        if locks.duty_end { self.duty_end = from.duty_end; }
        if locks.duration { self.duration = from.duration; }
        if locks.volume { self.volume = from.volume; }
        if locks.attack { self.attack = from.attack; }
        if locks.decay { self.decay = from.decay; }
        if locks.sustain { self.sustain = from.sustain; }
        if locks.release { self.release = from.release; }
        if locks.vibrato_depth { self.vibrato_depth = from.vibrato_depth; }
        if locks.vibrato_freq { self.vibrato_freq = from.vibrato_freq; }
        if locks.pitch_env_amount { self.pitch_env_amount = from.pitch_env_amount; }
        if locks.pitch_env_time { self.pitch_env_time = from.pitch_env_time; }
        if locks.pitch_jump_amount { self.pitch_jump_amount = from.pitch_jump_amount; }
        if locks.pitch_jump_interval { self.pitch_jump_interval = from.pitch_jump_interval; }
        if locks.tremolo_depth { self.tremolo_depth = from.tremolo_depth; }
        if locks.tremolo_freq { self.tremolo_freq = from.tremolo_freq; }
        if locks.noise_level { self.noise_level = from.noise_level; }
        if locks.noise_cutoff { self.noise_cutoff = from.noise_cutoff; }
        if locks.filter_cutoff { self.filter_cutoff = from.filter_cutoff; }
        if locks.filter_sweep { self.filter_sweep = from.filter_sweep; }
        if locks.distortion { self.distortion = from.distortion; }
        if locks.echo_time { self.echo_time = from.echo_time; }
        if locks.echo_feedback { self.echo_feedback = from.echo_feedback; }
        if locks.reverb_mix { self.reverb_mix = from.reverb_mix; }
        if locks.reverb_decay { self.reverb_decay = from.reverb_decay; }
        if locks.chorus_depth { self.chorus_depth = from.chorus_depth; }
        if locks.chorus_rate { self.chorus_rate = from.chorus_rate; }
        if locks.bitcrush { self.bitcrush = from.bitcrush; }
        if locks.pan { self.pan = from.pan; }
        if locks.pan_end { self.pan_end = from.pan_end; }
    }

    /// Share the sound as text: `SM3;seed;values...` (SM1/SM2 accepted on read).
    pub fn to_share_string(&self) -> String {
        let f = |v: f32| format!("{v:.4}");
        let vals = [
            f(self.freq_start), f(self.freq_end), f(self.duration), f(self.volume),
            f(self.attack), f(self.decay), f(self.sustain), f(self.release),
            f(self.duty), f(self.duty_end), f(self.vibrato_freq), f(self.vibrato_depth),
            f(self.pitch_env_amount), f(self.pitch_env_time), f(self.noise_level),
            f(self.noise_cutoff), f(self.filter_cutoff), f(self.distortion),
            f(self.echo_time), f(self.echo_feedback), f(self.pan),
            f(self.pan_end), f(self.slide_curve), f(self.filter_sweep),
            f(self.tremolo_depth), f(self.tremolo_freq),
            f(self.pitch_jump_amount), f(self.pitch_jump_interval), f(self.bitcrush),
            f(self.sub_mix), f(self.chorus_depth), f(self.chorus_rate),
            f(self.reverb_mix), f(self.reverb_decay),
        ];
        format!("SM3;{};{};{}", self.seed, self.wave.short(), vals.join(","))
    }

    pub fn from_share_string(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.trim().split(';').collect();
        if parts.len() != 4 || (parts[0] != "SM1" && parts[0] != "SM2" && parts[0] != "SM3") {
            return None;
        }
        let seed: u64 = parts[1].parse().ok()?;
        let wave = match parts[2] {
            "Sine" => WaveType::Sine,
            "Square" => WaveType::Square,
            "Saw" => WaveType::Saw,
            "Triangle" => WaveType::Triangle,
            "Noise" => WaveType::Noise,
            _ => return None,
        };
        let nums: Vec<f32> = parts[3].split(',').filter_map(|s| s.parse().ok()).collect();
        if nums.len() != 21 && nums.len() != 29 && nums.len() != 34 {
            return None;
        }
        let mut s = Self { wave, seed, ..Default::default() };
        s.freq_start = nums[0]; s.freq_end = nums[1]; s.duration = nums[2];
        s.volume = nums[3]; s.attack = nums[4]; s.decay = nums[5];
        s.sustain = nums[6]; s.release = nums[7]; s.duty = nums[8];
        s.duty_end = nums[9]; s.vibrato_freq = nums[10]; s.vibrato_depth = nums[11];
        s.pitch_env_amount = nums[12]; s.pitch_env_time = nums[13];
        s.noise_level = nums[14]; s.noise_cutoff = nums[15];
        s.filter_cutoff = nums[16]; s.distortion = nums[17];
        s.echo_time = nums[18]; s.echo_feedback = nums[19]; s.pan = nums[20];
        if nums.len() >= 29 {
            s.pan_end = nums[21]; s.slide_curve = nums[22]; s.filter_sweep = nums[23];
            s.tremolo_depth = nums[24]; s.tremolo_freq = nums[25];
            s.pitch_jump_amount = nums[26]; s.pitch_jump_interval = nums[27];
            s.bitcrush = nums[28];
        } else {
            s.pan_end = s.pan; // SM1: 21 values only
        }
        if nums.len() == 34 {
            s.sub_mix = nums[29]; s.chorus_depth = nums[30]; s.chorus_rate = nums[31];
            s.reverb_mix = nums[32]; s.reverb_decay = nums[33];
        }
        s.clamp();
        Some(s)
    }
}

pub struct Preset {
    pub name: &'static str,
    pub label: &'static str,
    pub settings: SoundSettings,
}

impl Preset {
    /// (name, settings, label); cloneable to avoid borrows in the UI.
    pub fn as_parts(&self) -> (&'static str, SoundSettings, &'static str) {
        (self.name, self.settings, self.label)
    }
}

pub const TEMP_NAME: &str = "__temporary_preset__";
pub const TEMP_LABEL: &str = "Temporary preset";

fn base() -> SoundSettings {
    SoundSettings::default()
}

pub fn presets() -> Vec<Preset> {
    let mut v = Vec::new();
    let mut add = |name: &'static str, label: &'static str, mut s: SoundSettings| {
        s.clamp();
        v.push(Preset { name, label, settings: s });
    };

    add("coin", "Coin",
        SoundSettings { wave: WaveType::Square, freq_start: 988.0, freq_end: 1319.0, duration: 0.28, volume: 0.5, attack: 0.001, decay: 0.05, sustain: 0.0, release: 0.18, duty: 0.5, duty_end: 0.5, ..base() });
    add("jump", "Jump",
        SoundSettings { wave: WaveType::Square, freq_start: 300.0, freq_end: 900.0, duration: 0.35, volume: 0.55, attack: 0.002, decay: 0.1, sustain: 0.4, release: 0.2, duty: 0.4, duty_end: 0.4, ..base() });
    add("laser", "Laser",
        SoundSettings { wave: WaveType::Saw, freq_start: 1800.0, freq_end: 120.0, duration: 0.25, volume: 0.6, attack: 0.001, decay: 0.1, sustain: 0.0, release: 0.15, pitch_env_amount: -0.4, pitch_env_time: 0.06, ..base() });
    add("explosion", "Explosion",
        SoundSettings { wave: WaveType::Noise, freq_start: 120.0, freq_end: 40.0, duration: 0.9, volume: 0.9, attack: 0.002, decay: 0.35, sustain: 0.25, release: 0.45, noise_level: 1.0, noise_cutoff: 800.0, filter_cutoff: 1200.0, distortion: 0.35, bitcrush: 0.12, ..base() });
    add("powerup", "Powerup",
        SoundSettings { wave: WaveType::Sine, freq_start: 523.0, freq_end: 1568.0, duration: 0.55, volume: 0.6, attack: 0.01, decay: 0.12, sustain: 0.5, release: 0.25, vibrato_freq: 5.0, vibrato_depth: 0.04, ..base() });
    add("hurt", "Hurt",
        SoundSettings { wave: WaveType::Square, freq_start: 400.0, freq_end: 140.0, duration: 0.25, volume: 0.65, attack: 0.002, decay: 0.08, sustain: 0.1, release: 0.12, duty: 0.3, duty_end: 0.3, distortion: 0.15, ..base() });
    add("click", "Click",
        SoundSettings { wave: WaveType::Sine, freq_start: 1200.0, freq_end: 900.0, duration: 0.07, volume: 0.6, attack: 0.001, decay: 0.02, sustain: 0.0, release: 0.04, ..base() });
    add("select", "Select",
        SoundSettings { wave: WaveType::Triangle, freq_start: 660.0, freq_end: 880.0, duration: 0.14, volume: 0.55, attack: 0.003, decay: 0.04, sustain: 0.2, release: 0.08, ..base() });
    add("error", "Error",
        SoundSettings { wave: WaveType::Square, freq_start: 180.0, freq_end: 160.0, duration: 0.35, volume: 0.55, attack: 0.002, decay: 0.05, sustain: 0.85, release: 0.1, duty: 0.45, duty_end: 0.45, vibrato_freq: 8.0, vibrato_depth: 0.02, ..base() });
    add("victory", "Victory",
        SoundSettings { wave: WaveType::Triangle, freq_start: 523.0, freq_end: 1047.0, duration: 0.9, volume: 0.65, attack: 0.01, decay: 0.2, sustain: 0.55, release: 0.4, vibrato_freq: 6.0, vibrato_depth: 0.03, echo_time: 0.18, echo_feedback: 0.25, ..base() });
    add("shoot", "Shoot",
        SoundSettings { wave: WaveType::Saw, freq_start: 1400.0, freq_end: 180.0, duration: 0.18, volume: 0.7, attack: 0.001, decay: 0.08, sustain: 0.0, release: 0.1, pitch_env_amount: -0.55, pitch_env_time: 0.04, noise_level: 0.25, noise_cutoff: 6000.0, distortion: 0.2, ..base() });
    add("powerdown", "Powerdown",
        SoundSettings { wave: WaveType::Sine, freq_start: 900.0, freq_end: 120.0, duration: 0.5, volume: 0.6, attack: 0.01, decay: 0.15, sustain: 0.3, release: 0.3, vibrato_freq: 4.0, vibrato_depth: 0.05, ..base() });
    add("gameover", "Game over",
        SoundSettings { wave: WaveType::Triangle, freq_start: 392.0, freq_end: 150.0, duration: 1.1, volume: 0.65, attack: 0.01, decay: 0.3, sustain: 0.5, release: 0.5, ..base() });
    add("checkpoint", "Checkpoint",
        SoundSettings { wave: WaveType::Sine, freq_start: 660.0, freq_end: 990.0, duration: 0.3, volume: 0.6, attack: 0.005, decay: 0.08, sustain: 0.4, release: 0.18, echo_time: 0.12, echo_feedback: 0.2, ..base() });
    add("pickup", "Pickup",
        SoundSettings { wave: WaveType::Square, freq_start: 750.0, freq_end: 1500.0, duration: 0.16, volume: 0.5, attack: 0.001, decay: 0.05, sustain: 0.1, release: 0.09, duty: 0.5, duty_end: 0.5, ..base() });
    add("sword", "Sword",
        SoundSettings { wave: WaveType::Noise, freq_start: 2500.0, freq_end: 700.0, duration: 0.22, volume: 0.65, attack: 0.001, decay: 0.1, sustain: 0.0, release: 0.12, noise_level: 0.9, noise_cutoff: 7000.0, filter_cutoff: 9000.0, ..base() });
    add("hit", "Hit",
        SoundSettings { wave: WaveType::Square, freq_start: 220.0, freq_end: 70.0, duration: 0.14, volume: 0.8, attack: 0.001, decay: 0.06, sustain: 0.0, release: 0.08, duty: 0.35, duty_end: 0.35, noise_level: 0.35, noise_cutoff: 1500.0, distortion: 0.3, ..base() });
    add("teleport", "Teleport",
        SoundSettings { wave: WaveType::Sine, freq_start: 300.0, freq_end: 2400.0, duration: 0.4, volume: 0.6, attack: 0.02, decay: 0.15, sustain: 0.4, release: 0.2, vibrato_freq: 12.0, vibrato_depth: 0.18, filter_sweep: 0.55, slide_curve: -0.3, echo_time: 0.09, echo_feedback: 0.3, ..base() });
    add("heal", "Heal",
        SoundSettings { wave: WaveType::Sine, freq_start: 880.0, freq_end: 1320.0, duration: 0.6, volume: 0.5, attack: 0.05, decay: 0.2, sustain: 0.6, release: 0.3, vibrato_freq: 5.0, vibrato_depth: 0.03, ..base() });
    add("bounce", "Bounce",
        SoundSettings { wave: WaveType::Sine, freq_start: 500.0, freq_end: 180.0, duration: 0.2, volume: 0.6, attack: 0.002, decay: 0.08, sustain: 0.2, release: 0.1, pitch_env_amount: -0.3, pitch_env_time: 0.05, ..base() });
    add("denied", "Denied",
        SoundSettings { wave: WaveType::Square, freq_start: 160.0, freq_end: 140.0, duration: 0.3, volume: 0.6, attack: 0.005, decay: 0.05, sustain: 0.8, release: 0.12, duty: 0.4, duty_end: 0.4, vibrato_freq: 6.0, vibrato_depth: 0.015, ..base() });
    add("alarm", "Alarm",
        SoundSettings { wave: WaveType::Square, freq_start: 950.0, freq_end: 650.0, duration: 0.7, volume: 0.6, attack: 0.002, decay: 0.1, sustain: 0.7, release: 0.2, duty: 0.5, duty_end: 0.5, vibrato_freq: 3.0, vibrato_depth: 0.22, pitch_jump_amount: 0.35, pitch_jump_interval: 0.18, ..base() });
    add("splash", "Splash",
        SoundSettings { wave: WaveType::Noise, freq_start: 800.0, freq_end: 300.0, duration: 0.45, volume: 0.7, attack: 0.005, decay: 0.2, sustain: 0.2, release: 0.25, noise_level: 0.85, noise_cutoff: 2500.0, filter_cutoff: 3500.0, ..base() });
    add("rocket", "Rocket",
        SoundSettings { wave: WaveType::Noise, freq_start: 200.0, freq_end: 900.0, duration: 1.2, volume: 0.75, attack: 0.05, decay: 0.4, sustain: 0.6, release: 0.5, noise_level: 0.9, noise_cutoff: 1800.0, filter_cutoff: 4000.0, distortion: 0.2, ..base() });
    add("sparkle", "Magic sparkle",
        SoundSettings { wave: WaveType::Sine, freq_start: 1800.0, freq_end: 3200.0, duration: 0.35, volume: 0.45, attack: 0.005, decay: 0.12, sustain: 0.3, release: 0.2, vibrato_freq: 9.0, vibrato_depth: 0.06, echo_time: 0.1, echo_feedback: 0.25, ..base() });
    add("door", "Door",
        SoundSettings { wave: WaveType::Saw, freq_start: 140.0, freq_end: 90.0, duration: 0.35, volume: 0.5, attack: 0.01, decay: 0.15, sustain: 0.3, release: 0.2, filter_cutoff: 900.0, noise_level: 0.15, noise_cutoff: 400.0, vibrato_freq: 2.0, vibrato_depth: 0.02, ..base() });

    add("bubble", "Bubble",
        SoundSettings { wave: WaveType::Sine, freq_start: 400.0, freq_end: 1200.0, duration: 0.18, volume: 0.55, attack: 0.005, decay: 0.08, sustain: 0.2, release: 0.09, pitch_env_amount: 0.3, pitch_env_time: 0.05, ..base() });
    add("footstep", "Footstep",
        SoundSettings { wave: WaveType::Noise, freq_start: 300.0, freq_end: 120.0, duration: 0.12, volume: 0.7, attack: 0.001, decay: 0.05, sustain: 0.0, release: 0.07, noise_level: 0.8, noise_cutoff: 900.0, filter_cutoff: 1400.0, ..base() });
    add("whistle", "Whistle",
        SoundSettings { wave: WaveType::Sine, freq_start: 2200.0, freq_end: 2600.0, duration: 0.5, volume: 0.5, attack: 0.02, decay: 0.15, sustain: 0.7, release: 0.2, vibrato_freq: 6.0, vibrato_depth: 0.05, ..base() });
    add("croak", "Frog croak",
        SoundSettings { wave: WaveType::Saw, freq_start: 180.0, freq_end: 90.0, duration: 0.25, volume: 0.6, attack: 0.005, decay: 0.1, sustain: 0.3, release: 0.12, filter_cutoff: 700.0, vibrato_freq: 18.0, vibrato_depth: 0.25, ..base() });
    add("engine", "Engine",
        SoundSettings { wave: WaveType::Saw, freq_start: 80.0, freq_end: 220.0, duration: 1.0, volume: 0.65, attack: 0.08, decay: 0.3, sustain: 0.7, release: 0.35, noise_level: 0.3, noise_cutoff: 600.0, filter_cutoff: 3200.0, distortion: 0.25, vibrato_freq: 9.0, vibrato_depth: 0.08, ..base() });
    add("robot", "Robot",
        SoundSettings { wave: WaveType::Square, freq_start: 600.0, freq_end: 420.0, duration: 0.4, volume: 0.55, attack: 0.003, decay: 0.12, sustain: 0.5, release: 0.18, duty: 0.35, duty_end: 0.6, vibrato_freq: 14.0, vibrato_depth: 0.2, distortion: 0.15, ..base() });
    add("sonar", "Sonar",
        SoundSettings { wave: WaveType::Sine, freq_start: 1400.0, freq_end: 1400.0, duration: 0.6, volume: 0.5, attack: 0.01, decay: 0.3, sustain: 0.4, release: 0.3, echo_time: 0.16, echo_feedback: 0.35, ..base() });
    add("whoosh", "Whoosh",
        SoundSettings { wave: WaveType::Noise, freq_start: 600.0, freq_end: 1800.0, duration: 0.45, volume: 0.65, attack: 0.06, decay: 0.2, sustain: 0.4, release: 0.2, noise_level: 0.9, noise_cutoff: 3500.0, filter_cutoff: 5000.0, ..base() });
    add("thunder", "Thunder",
        SoundSettings { wave: WaveType::Noise, freq_start: 140.0, freq_end: 50.0, duration: 1.4, volume: 0.9, attack: 0.01, decay: 0.5, sustain: 0.35, release: 0.8, noise_level: 1.0, noise_cutoff: 800.0, filter_cutoff: 1600.0, distortion: 0.45, ..base() });
    add("scanner", "Scanner",
        SoundSettings { wave: WaveType::Triangle, freq_start: 900.0, freq_end: 1600.0, duration: 0.5, volume: 0.5, attack: 0.005, decay: 0.2, sustain: 0.5, release: 0.25, vibrato_freq: 16.0, vibrato_depth: 0.12, echo_time: 0.08, echo_feedback: 0.2, ..base() });
    add("notification", "Notification",
        SoundSettings { wave: WaveType::Sine, freq_start: 1046.0, freq_end: 1318.0, duration: 0.3, volume: 0.5, attack: 0.005, decay: 0.1, sustain: 0.3, release: 0.15, echo_time: 0.1, echo_feedback: 0.2, ..base() });
    add("levelup", "Level up",
        SoundSettings { wave: WaveType::Square, freq_start: 523.0, freq_end: 1046.0, duration: 0.7, volume: 0.6, attack: 0.005, decay: 0.2, sustain: 0.5, release: 0.35, duty: 0.4, duty_end: 0.4, vibrato_freq: 5.0, vibrato_depth: 0.03, echo_time: 0.14, echo_feedback: 0.2, ..base() });
    add("fall", "Fall",
        SoundSettings { wave: WaveType::Saw, freq_start: 900.0, freq_end: 120.0, duration: 0.6, volume: 0.6, attack: 0.005, decay: 0.25, sustain: 0.2, release: 0.3, pitch_env_amount: -0.5, pitch_env_time: 0.1, ..base() });
    add("splash2", "Big splash",
        SoundSettings { wave: WaveType::Noise, freq_start: 900.0, freq_end: 250.0, duration: 0.7, volume: 0.75, attack: 0.01, decay: 0.3, sustain: 0.25, release: 0.35, noise_level: 0.9, noise_cutoff: 2000.0, filter_cutoff: 3000.0, ..base() });
    add("magic", "Magic",
        SoundSettings { wave: WaveType::Triangle, freq_start: 1200.0, freq_end: 2400.0, duration: 0.5, volume: 0.5, attack: 0.02, decay: 0.2, sustain: 0.4, release: 0.25, vibrato_freq: 8.0, vibrato_depth: 0.08, echo_time: 0.12, echo_feedback: 0.3, ..base() });
    add("switch", "Switch",
        SoundSettings { wave: WaveType::Square, freq_start: 900.0, freq_end: 500.0, duration: 0.08, volume: 0.6, attack: 0.001, decay: 0.03, sustain: 0.0, release: 0.04, duty: 0.45, duty_end: 0.45, noise_level: 0.2, noise_cutoff: 4000.0, ..base() });

    add("step", "Short step",
        SoundSettings { wave: WaveType::Triangle, freq_start: 700.0, freq_end: 350.0, duration: 0.08, volume: 0.55, attack: 0.001, decay: 0.03, sustain: 0.0, release: 0.04, ..base() });
    add("pop", "Pop",
        SoundSettings { wave: WaveType::Sine, freq_start: 600.0, freq_end: 180.0, duration: 0.12, volume: 0.7, attack: 0.001, decay: 0.05, sustain: 0.0, release: 0.06, pitch_env_amount: -0.35, pitch_env_time: 0.03, ..base() });
    add("coin2", "Big coin",
        SoundSettings { wave: WaveType::Square, freq_start: 988.0, freq_end: 1976.0, duration: 0.45, volume: 0.55, attack: 0.001, decay: 0.08, sustain: 0.2, release: 0.25, duty: 0.5, duty_end: 0.5, echo_time: 0.12, echo_feedback: 0.15, ..base() });
    add("jump2", "Double jump",
        SoundSettings { wave: WaveType::Square, freq_start: 350.0, freq_end: 1200.0, duration: 0.45, volume: 0.6, attack: 0.002, decay: 0.15, sustain: 0.35, release: 0.2, duty: 0.35, duty_end: 0.35, pitch_env_amount: 0.25, pitch_env_time: 0.08, ..base() });
    add("laser2", "Thin laser",
        SoundSettings { wave: WaveType::Sine, freq_start: 2400.0, freq_end: 300.0, duration: 0.2, volume: 0.55, attack: 0.001, decay: 0.08, sustain: 0.0, release: 0.1, pitch_env_amount: -0.5, pitch_env_time: 0.05, ..base() });
    add("boom_small", "Small boom",
        SoundSettings { wave: WaveType::Noise, freq_start: 180.0, freq_end: 60.0, duration: 0.35, volume: 0.8, attack: 0.001, decay: 0.15, sustain: 0.1, release: 0.18, noise_level: 0.9, noise_cutoff: 2200.0, filter_cutoff: 5000.0, distortion: 0.3, ..base() });
    add("swoosh", "Swoosh",
        SoundSettings { wave: WaveType::Noise, freq_start: 400.0, freq_end: 1400.0, duration: 0.3, volume: 0.6, attack: 0.03, decay: 0.12, sustain: 0.35, release: 0.15, noise_level: 0.85, noise_cutoff: 2800.0, filter_cutoff: 4500.0, ..base() });
    add("charge", "Charge",
        SoundSettings { wave: WaveType::Saw, freq_start: 120.0, freq_end: 900.0, duration: 0.8, volume: 0.55, attack: 0.05, decay: 0.3, sustain: 0.55, release: 0.2, filter_cutoff: 6000.0, vibrato_freq: 7.0, vibrato_depth: 0.05, ..base() });
    add("release", "Release",
        SoundSettings { wave: WaveType::Saw, freq_start: 1200.0, freq_end: 150.0, duration: 0.5, volume: 0.7, attack: 0.005, decay: 0.2, sustain: 0.2, release: 0.25, noise_level: 0.3, noise_cutoff: 4000.0, filter_cutoff: 12000.0, distortion: 0.2, ..base() });
    add("door_open", "Door open",
        SoundSettings { wave: WaveType::Saw, freq_start: 110.0, freq_end: 180.0, duration: 0.5, volume: 0.5, attack: 0.02, decay: 0.2, sustain: 0.35, release: 0.25, filter_cutoff: 1200.0, noise_level: 0.12, noise_cutoff: 500.0, ..base() });
    add("door_close", "Door close",
        SoundSettings { wave: WaveType::Saw, freq_start: 190.0, freq_end: 90.0, duration: 0.3, volume: 0.55, attack: 0.01, decay: 0.12, sustain: 0.2, release: 0.15, filter_cutoff: 1100.0, noise_level: 0.2, noise_cutoff: 400.0, ..base() });
    add("meow", "Meow",
        SoundSettings { wave: WaveType::Sine, freq_start: 700.0, freq_end: 450.0, duration: 0.45, volume: 0.55, attack: 0.03, decay: 0.2, sustain: 0.4, release: 0.2, pitch_env_amount: 0.3, pitch_env_time: 0.1, vibrato_freq: 8.0, vibrato_depth: 0.06, ..base() });
    add("bark", "Bark",
        SoundSettings { wave: WaveType::Saw, freq_start: 350.0, freq_end: 120.0, duration: 0.18, volume: 0.75, attack: 0.003, decay: 0.08, sustain: 0.0, release: 0.08, filter_cutoff: 3200.0, distortion: 0.35, pitch_env_amount: -0.3, pitch_env_time: 0.04, ..base() });
    add("alarm2", "Soft alarm",
        SoundSettings { wave: WaveType::Sine, freq_start: 880.0, freq_end: 1100.0, duration: 0.6, volume: 0.5, attack: 0.02, decay: 0.25, sustain: 0.5, release: 0.25, vibrato_freq: 4.0, vibrato_depth: 0.1, echo_time: 0.14, echo_feedback: 0.2, ..base() });
    add("achievement", "Achievement",
        SoundSettings { wave: WaveType::Square, freq_start: 659.0, freq_end: 1318.0, duration: 0.85, volume: 0.6, attack: 0.01, decay: 0.25, sustain: 0.55, release: 0.35, duty: 0.42, duty_end: 0.42, echo_time: 0.16, echo_feedback: 0.22, ..base() });
    add("die", "Die",
        SoundSettings { wave: WaveType::Saw, freq_start: 600.0, freq_end: 60.0, duration: 0.7, volume: 0.65, attack: 0.005, decay: 0.3, sustain: 0.2, release: 0.35, distortion: 0.25, pitch_env_amount: -0.45, pitch_env_time: 0.12, filter_cutoff: 12000.0, ..base() });

    add("retro_arcade", "Retro arcade (Arcade)",
        SoundSettings { wave: WaveType::Square, freq_start: 440.0, freq_end: 880.0, duration: 0.5, volume: 0.6, attack: 0.002, decay: 0.15, sustain: 0.4, release: 0.2, duty: 0.45, duty_end: 0.45, bitcrush: 0.45, pitch_jump_amount: 0.5, pitch_jump_interval: 0.12, ..base() });
    add("siren", "Siren",
        SoundSettings { wave: WaveType::Triangle, freq_start: 700.0, freq_end: 700.0, duration: 1.4, volume: 0.55, attack: 0.05, decay: 0.5, sustain: 0.8, release: 0.35, pitch_jump_amount: 0.4, pitch_jump_interval: 0.35, echo_time: 0.12, echo_feedback: 0.2, ..base() });
    add("ufo", "UFO",
        SoundSettings { wave: WaveType::Sine, freq_start: 300.0, freq_end: 1500.0, duration: 0.9, volume: 0.5, attack: 0.05, decay: 0.35, sustain: 0.5, release: 0.35, slide_curve: 0.65, vibrato_freq: 10.0, vibrato_depth: 0.12, tremolo_depth: 0.35, tremolo_freq: 9.0, pan: -0.7, pan_end: 0.7, echo_time: 0.1, echo_feedback: 0.3, ..base() });
    add("water_drop", "Water drop",
        SoundSettings { wave: WaveType::Sine, freq_start: 900.0, freq_end: 300.0, duration: 0.25, volume: 0.6, attack: 0.003, decay: 0.1, sustain: 0.0, release: 0.12, slide_curve: -0.5, pitch_env_amount: 0.35, pitch_env_time: 0.04, ..base() });
    add("laser_big", "Big laser",
        SoundSettings { wave: WaveType::Saw, freq_start: 2200.0, freq_end: 80.0, duration: 0.55, volume: 0.75, attack: 0.001, decay: 0.2, sustain: 0.1, release: 0.3, slide_curve: -0.45, filter_sweep: -0.6, filter_cutoff: 9000.0, distortion: 0.3, bitcrush: 0.25, ..base() });
    add("power_sweep", "Power sweep",
        SoundSettings { wave: WaveType::Saw, freq_start: 150.0, freq_end: 1800.0, duration: 1.0, volume: 0.6, attack: 0.05, decay: 0.4, sustain: 0.6, release: 0.3, slide_curve: 0.7, filter_sweep: 0.8, filter_cutoff: 600.0, tremolo_depth: 0.25, tremolo_freq: 8.0, ..base() });
    add("heartbeat", "Heartbeat",
        SoundSettings { wave: WaveType::Sine, freq_start: 90.0, freq_end: 55.0, duration: 0.8, volume: 0.85, attack: 0.01, decay: 0.25, sustain: 0.3, release: 0.4, pitch_jump_amount: 0.25, pitch_jump_interval: 0.22, ..base() });
    add("clock_alarm", "Clock alarm",
        SoundSettings { wave: WaveType::Square, freq_start: 1200.0, freq_end: 1200.0, duration: 1.0, volume: 0.55, attack: 0.003, decay: 0.3, sustain: 0.7, release: 0.3, duty: 0.5, duty_end: 0.5, tremolo_depth: 0.75, tremolo_freq: 22.0, pitch_jump_amount: 0.3, pitch_jump_interval: 0.2, ..base() });
    add("stereo_sweep", "Stereo sweep",
        SoundSettings { wave: WaveType::Triangle, freq_start: 500.0, freq_end: 1500.0, duration: 0.8, volume: 0.6, attack: 0.03, decay: 0.3, sustain: 0.5, release: 0.3, pan: -0.85, pan_end: 0.85, vibrato_freq: 9.0, vibrato_depth: 0.08, echo_time: 0.09, echo_feedback: 0.25, ..base() });
    add("bitcrush_jump", "8-bit jump",
        SoundSettings { wave: WaveType::Square, freq_start: 250.0, freq_end: 800.0, duration: 0.4, volume: 0.6, attack: 0.002, decay: 0.15, sustain: 0.35, release: 0.18, duty: 0.35, duty_end: 0.35, bitcrush: 0.65, pitch_jump_amount: -0.4, pitch_jump_interval: 0.1, ..base() });
    add("deep_voice", "Deep voice",
        SoundSettings { wave: WaveType::Saw, freq_start: 130.0, freq_end: 85.0, duration: 0.6, volume: 0.65, attack: 0.04, decay: 0.25, sustain: 0.55, release: 0.25, filter_cutoff: 700.0, filter_sweep: -0.4, tremolo_depth: 0.5, tremolo_freq: 5.0, distortion: 0.2, ..base() });
    add("chiptune_alert", "Chiptune alert",
        SoundSettings { wave: WaveType::Square, freq_start: 880.0, freq_end: 880.0, duration: 0.45, volume: 0.55, attack: 0.002, decay: 0.18, sustain: 0.5, release: 0.2, duty: 0.5, duty_end: 0.5, pitch_jump_amount: 0.5, pitch_jump_interval: 0.08, bitcrush: 0.3, ..base() });


    add("underwater", "Underwater",
        SoundSettings { wave: WaveType::Sine, freq_start: 600.0, freq_end: 400.0, duration: 0.8, volume: 0.6, attack: 0.04, decay: 0.3, sustain: 0.55, release: 0.35, filter_cutoff: 700.0, reverb_mix: 0.35, reverb_decay: 0.7, chorus_depth: 0.25, chorus_rate: 0.8, ..base() });
    add("ghost", "Ghost",
        SoundSettings { wave: WaveType::Sine, freq_start: 800.0, freq_end: 500.0, duration: 1.2, volume: 0.55, attack: 0.08, decay: 0.4, sustain: 0.6, release: 0.5, vibrato_freq: 5.0, vibrato_depth: 0.16, reverb_mix: 0.5, reverb_decay: 0.9, chorus_depth: 0.3, chorus_rate: 0.6, pan: -0.5, pan_end: 0.5, ..base() });
    add("crystal", "Crystal",
        SoundSettings { wave: WaveType::Sine, freq_start: 2600.0, freq_end: 3400.0, duration: 0.5, volume: 0.45, attack: 0.005, decay: 0.2, sustain: 0.25, release: 0.25, reverb_mix: 0.3, reverb_decay: 0.5, echo_time: 0.08, echo_feedback: 0.3, ..base() });
    add("guitar", "Distorted guitar",
        SoundSettings { wave: WaveType::Saw, freq_start: 220.0, freq_end: 110.0, duration: 0.7, volume: 0.7, attack: 0.005, decay: 0.25, sustain: 0.5, release: 0.3, distortion: 0.65, filter_cutoff: 5000.0, sub_mix: 0.35, ..base() });
    add("deep_hit", "Deep hit",
        SoundSettings { wave: WaveType::Sine, freq_start: 150.0, freq_end: 45.0, duration: 0.5, volume: 0.9, attack: 0.002, decay: 0.2, sustain: 0.15, release: 0.3, sub_mix: 0.55, pitch_env_amount: -0.4, pitch_env_time: 0.06, ..base() });
    add("space_echo", "Space echo",
        SoundSettings { wave: WaveType::Triangle, freq_start: 700.0, freq_end: 1050.0, duration: 0.9, volume: 0.55, attack: 0.02, decay: 0.3, sustain: 0.45, release: 0.4, echo_time: 0.22, echo_feedback: 0.45, reverb_mix: 0.4, reverb_decay: 0.8, chorus_depth: 0.2, chorus_rate: 1.2, ..base() });
    add("choir", "Soft choir",
        SoundSettings { wave: WaveType::Triangle, freq_start: 440.0, freq_end: 550.0, duration: 1.1, volume: 0.5, attack: 0.1, decay: 0.4, sustain: 0.65, release: 0.45, chorus_depth: 0.55, chorus_rate: 1.4, reverb_mix: 0.35, reverb_decay: 0.7, sub_mix: 0.15, ..base() });
    add("alarm_clock", "Alarm clock",
        SoundSettings { wave: WaveType::Square, freq_start: 1100.0, freq_end: 1100.0, duration: 1.0, volume: 0.55, attack: 0.003, decay: 0.3, sustain: 0.65, release: 0.3, duty: 0.5, duty_end: 0.5, tremolo_depth: 0.7, tremolo_freq: 18.0, ..base() });
    add("waterfall", "Waterfall",
        SoundSettings { wave: WaveType::Noise, freq_start: 500.0, freq_end: 900.0, duration: 1.3, volume: 0.65, attack: 0.1, decay: 0.5, sustain: 0.7, release: 0.5, noise_level: 0.85, noise_cutoff: 3200.0, filter_cutoff: 4200.0, filter_sweep: 0.3, reverb_mix: 0.2, reverb_decay: 0.5, ..base() });
    add("magic_wand", "Magic wand",
        SoundSettings { wave: WaveType::Sine, freq_start: 1500.0, freq_end: 3200.0, duration: 0.6, volume: 0.5, attack: 0.01, decay: 0.25, sustain: 0.35, release: 0.3, slide_curve: -0.4, vibrato_freq: 11.0, vibrato_depth: 0.09, echo_time: 0.09, echo_feedback: 0.35, reverb_mix: 0.25, reverb_decay: 0.45, ..base() });
    add("engine_start", "Engine start",
        SoundSettings { wave: WaveType::Saw, freq_start: 55.0, freq_end: 180.0, duration: 1.3, volume: 0.7, attack: 0.05, decay: 0.4, sustain: 0.65, release: 0.4, filter_cutoff: 2500.0, filter_sweep: 0.5, distortion: 0.3, sub_mix: 0.4, noise_level: 0.25, noise_cutoff: 800.0, ..base() });
    add("soft_ping", "Soft ping",
        SoundSettings { wave: WaveType::Sine, freq_start: 1800.0, freq_end: 1800.0, duration: 0.7, volume: 0.45, attack: 0.005, decay: 0.35, sustain: 0.08, release: 0.35, reverb_mix: 0.3, reverb_decay: 0.6, ..base() });
    add("retro_gameover", "Retro game over",
        SoundSettings { wave: WaveType::Square, freq_start: 700.0, freq_end: 180.0, duration: 1.2, volume: 0.6, attack: 0.005, decay: 0.4, sustain: 0.45, release: 0.5, duty: 0.4, duty_end: 0.4, bitcrush: 0.4, pitch_jump_amount: -0.3, pitch_jump_interval: 0.25, ..base() });
    add("bubble_big", "Big bubble",
        SoundSettings { wave: WaveType::Sine, freq_start: 300.0, freq_end: 1400.0, duration: 0.25, volume: 0.6, attack: 0.004, decay: 0.1, sustain: 0.15, release: 0.11, slide_curve: -0.55, pitch_env_amount: 0.4, pitch_env_time: 0.05, ..base() });
    add("laser_charge", "Laser charge",
        SoundSettings { wave: WaveType::Saw, freq_start: 150.0, freq_end: 2400.0, duration: 0.9, volume: 0.55, attack: 0.03, decay: 0.35, sustain: 0.55, release: 0.25, slide_curve: 0.6, filter_sweep: 0.7, filter_cutoff: 800.0, vibrato_freq: 8.0, vibrato_depth: 0.05, tremolo_depth: 0.3, tremolo_freq: 12.0, ..base() });

    add("confirm", "Confirm",
        SoundSettings { wave: WaveType::Triangle, freq_start: 784.0, freq_end: 1175.0, duration: 0.22, volume: 0.55, attack: 0.003, decay: 0.08, sustain: 0.3, release: 0.12, ..base() });
    add("cancel", "Cancel",
        SoundSettings { wave: WaveType::Triangle, freq_start: 1175.0, freq_end: 784.0, duration: 0.22, volume: 0.55, attack: 0.003, decay: 0.08, sustain: 0.3, release: 0.12, ..base() });
    add("geyser", "Geyser",
        SoundSettings { wave: WaveType::Noise, freq_start: 400.0, freq_end: 600.0, duration: 1.5, volume: 0.75, attack: 0.1, decay: 0.6, sustain: 0.7, release: 0.6, noise_level: 0.95, noise_cutoff: 5000.0, filter_cutoff: 7000.0, ..base() });
    add("laser_charge2", "Laser charge alt",
        SoundSettings { wave: WaveType::Sine, freq_start: 300.0, freq_end: 3500.0, duration: 0.8, volume: 0.5, attack: 0.01, decay: 0.3, sustain: 0.4, release: 0.3, vibrato_freq: 11.0, vibrato_depth: 0.12, filter_sweep: 0.6, filter_cutoff: 900.0, ..base() });
    add("thunk", "Thunk",
        SoundSettings { wave: WaveType::Sine, freq_start: 180.0, freq_end: 60.0, duration: 0.2, volume: 0.85, attack: 0.001, decay: 0.08, sustain: 0.0, release: 0.1, pitch_env_amount: -0.45, pitch_env_time: 0.05, sub_mix: 0.5, ..base() });
    add("click2", "Blip",
        SoundSettings { wave: WaveType::Square, freq_start: 1400.0, freq_end: 1100.0, duration: 0.09, volume: 0.5, attack: 0.001, decay: 0.03, sustain: 0.0, release: 0.05, duty: 0.3, duty_end: 0.3, ..base() });
    add("zap", "Zap",
        SoundSettings { wave: WaveType::Saw, freq_start: 2800.0, freq_end: 200.0, duration: 0.15, volume: 0.7, attack: 0.001, decay: 0.05, sustain: 0.0, release: 0.09, pitch_env_amount: -0.6, pitch_env_time: 0.03, noise_level: 0.35, noise_cutoff: 8000.0, bitcrush: 0.3, ..base() });
    add("fanfare", "Fanfare",
        SoundSettings { wave: WaveType::Square, freq_start: 659.0, freq_end: 1319.0, duration: 1.1, volume: 0.6, attack: 0.01, decay: 0.3, sustain: 0.6, release: 0.45, duty: 0.3, duty_end: 0.3, pitch_jump_amount: 0.42, pitch_jump_interval: 0.22, echo_time: 0.15, echo_feedback: 0.2, ..base() });
    add("drill", "Drill",
        SoundSettings { wave: WaveType::Saw, freq_start: 120.0, freq_end: 140.0, duration: 1.0, volume: 0.65, attack: 0.01, decay: 0.2, sustain: 0.6, release: 0.3, vibrato_freq: 24.0, vibrato_depth: 0.3, noise_level: 0.4, noise_cutoff: 1200.0, filter_cutoff: 3500.0, distortion: 0.25, ..base() });
    add("splash_small", "Small splash",
        SoundSettings { wave: WaveType::Noise, freq_start: 700.0, freq_end: 350.0, duration: 0.3, volume: 0.6, attack: 0.002, decay: 0.12, sustain: 0.15, release: 0.15, noise_level: 0.85, noise_cutoff: 2200.0, filter_cutoff: 3200.0, ..base() });
    add("wind", "Wind",
        SoundSettings { wave: WaveType::Noise, freq_start: 500.0, freq_end: 500.0, duration: 1.6, volume: 0.6, attack: 0.3, decay: 0.6, sustain: 0.6, release: 0.6, noise_level: 0.9, noise_cutoff: 900.0, filter_cutoff: 1600.0, filter_sweep: 0.4, ..base() });
    add("growl", "Growl",
        SoundSettings { wave: WaveType::Saw, freq_start: 100.0, freq_end: 70.0, duration: 0.8, volume: 0.8, attack: 0.01, decay: 0.3, sustain: 0.5, release: 0.3, vibrato_freq: 20.0, vibrato_depth: 0.35, filter_cutoff: 800.0, distortion: 0.4, sub_mix: 0.3, ..base() });
    add("chime", "Chime",
        SoundSettings { wave: WaveType::Sine, freq_start: 2093.0, freq_end: 2637.0, duration: 0.7, volume: 0.45, attack: 0.002, decay: 0.25, sustain: 0.1, release: 0.4, reverb_mix: 0.35, reverb_decay: 0.6, ..base() });
    add("buzzer", "Buzzer",
        SoundSettings { wave: WaveType::Square, freq_start: 140.0, freq_end: 140.0, duration: 0.5, volume: 0.7, attack: 0.001, decay: 0.05, sustain: 0.8, release: 0.1, duty: 0.2, duty_end: 0.2, distortion: 0.2, bitcrush: 0.2, ..base() });
    add("laser_down", "Laser down",
        SoundSettings { wave: WaveType::Square, freq_start: 2000.0, freq_end: 300.0, duration: 0.3, volume: 0.6, attack: 0.001, decay: 0.1, sustain: 0.1, release: 0.18, duty: 0.25, duty_end: 0.25, pitch_env_amount: -0.5, pitch_env_time: 0.08, ..base() });

    v
}


/// Lock button for one parameter. Amber when locked.
pub fn lock_btn(ui: &mut Ui, locked: &mut bool, tooltip: &str) -> Response {
    const ON: Color32 = Color32::from_rgb(255, 190, 60);
    const ON_FILL: Color32 = Color32::from_rgb(70, 58, 22);
    const OFF: Color32 = Color32::from_rgb(120, 126, 146);
    const OFF_FILL: Color32 = Color32::from_rgb(40, 44, 57);
    const EDGE: Color32 = Color32::from_rgb(58, 62, 78);

    let (icon, fill, edge, tint) = if *locked {
        ("\u{1f512}", ON_FILL, ON, ON)
    } else {
        ("\u{1f513}", OFF_FILL, EDGE, OFF)
    };
    let r = ui.add(
        egui::Button::new(egui::RichText::new(icon).size(14.0).color(tint))
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, edge))
            .min_size(egui::vec2(32.0, 28.0))
            .corner_radius(CornerRadius::same(4)),
    );
    if r.clicked() {
        *locked = !*locked;
    }
    let state = if *locked {
        "Locked: Random keeps this value."
    } else {
        "Unlocked: Random may change this value."
    };
    r.on_hover_text(format!("{tooltip}\n\n{state}"))
}

pub fn slider_lock(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    locked: &mut bool,
    tooltip: &str,
    fmt: impl Fn(f32) -> String + 'static,
) -> (bool, bool) {
    let after = fmt(*value);
    let mut touched = false;
    let mut released = false;
    ui.horizontal(|ui| {
        lock_btn(ui, locked, tooltip);
        // Label shrinks on narrow screens so the track keeps >= ~80 px.
        let label_w = (ui.available_width() - 180.0).clamp(80.0, 150.0);
        ui.add_sized([label_w, 20.0], egui::Label::new(label).truncate())
            .on_hover_text(tooltip);
        let slider_w = (ui.available_width() - 76.0).max(56.0);
        ui.spacing_mut().slider_width = slider_w;
        // Very wide ranges (freqs, times, cutoffs) use a log scale:
        // short values stop piling up on the left.
        let wide = *range.start() > 0.0
            && *range.end() / *range.start() >= 80.0;
        let r = ui.add(Slider::new(value, range).logarithmic(wide).show_value(false));
        if r.dragged() || r.changed() {
            touched = true;
        }
        if r.drag_stopped() {
            released = true;
            touched = true;
        }
        ui.add_sized([68.0, 20.0], egui::Label::new(after).halign(egui::Align::Max))
            .on_hover_text(tooltip);
    });
    (touched, released)
}

pub fn wave_combo(ui: &mut Ui, wave: &mut WaveType, locked: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        lock_btn(ui, locked, "Lock the wave so Random does not change it.");
        // Same height (20 px) and label width as the sliders.
        // Same label rule as the sliders.
        let label_w = (ui.available_width() - 180.0).clamp(80.0, 150.0);
        ui.add_sized([label_w, 20.0], egui::Label::new("Wave:").truncate())
            .on_hover_text("Shape of the sound.");
        let w = (ui.available_width() - 8.0).max(56.0);
        let btn = egui::Button::new(wave.label())
            .min_size(egui::vec2(w, 20.0))
            .corner_radius(CornerRadius::same(4));
        let resp = ui.add(btn).on_hover_text("Shape of the sound.");
        egui::Popup::menu(&resp).width(w).show(|ui| {
            ui.set_min_width(w);
            for cand in WaveType::all() {
                if ui.selectable_value(wave, *cand, cand.label()).clicked() {
                    changed = true;
                }
            }
        });
    });
    changed
}
