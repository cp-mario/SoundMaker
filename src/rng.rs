/// PRNG xorshift64* — propio, sin depender de `rand`.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
    pub seed: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut s = seed;
        if s == 0 {
            s = 0x9E3779B97F4A7C15;
        }
        let mut r = Self { state: s, seed };
        // Calentar el estado.
        for _ in 0..8 {
            r.next_u64();
        }
        r
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    /// Uniforme en [0, 1).
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniforme en [lo, hi].
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.f32() * (hi - lo)
    }

    /// Uniforme logarítmico en [lo, hi] (útil para frecuencias / tiempos).
    pub fn log_range(&mut self, lo: f32, hi: f32) -> f32 {
        let l = lo.ln();
        let h = hi.ln();
        (l + self.f32() * (h - l)).exp()
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let idx = (self.f32() * items.len() as f32) as usize;
        &items[idx.min(items.len() - 1)]
    }
}
