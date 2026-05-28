//! # `parameter`
//!
//! Lock-free atomic [`f32`] parameter, shareable across threads via cloning.
//!
//! ```ignore
//! let p = FloatParam::new(0.0);
//! p.set(0.5);
//! let v = p.get();
//! ```

use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

#[derive(Clone)]
pub struct FloatParam {
    value: Arc<AtomicU32>,
}

impl FloatParam {
    pub fn new(value: f32) -> Self {
        Self {
            value: Arc::new(AtomicU32::new(value.to_bits())),
        }
    }

    pub fn set(&self, value: f32) {
        self.value.store(value.to_bits(), Ordering::Relaxed);
    }

    pub fn get(&self) -> f32 {
        f32::from_bits(self.value.load(Ordering::Relaxed))
    }
}
