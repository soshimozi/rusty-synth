//! # `xor_shift32`
//!
//! Small, fast 32-bit XorShift PRNG used by the noise oscillators.
//!
//! ```ignore
//! let mut rng = XorShift32::new(0xbaadbeef);
//! let sample: f32 = rng.next_f32();
//! ```

pub struct XorShift32 {
    pub state: u32,
}

impl XorShift32 {
    pub fn new(seed: u32) -> Self {
        Self { state: seed.max(1) }
    }

    pub fn next_f32(&mut self) -> f32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;

        let normalized = x as f32 / u32::MAX as f32;
        normalized * 2.0 - 1.0
    }
}
