//! # `lp12_filter_node`
//!
//! 12 dB/octave resonant lowpass filter with smoothed parameter changes and
//! additive cutoff/resonance CV inputs.
//!
//! ```ignore
//! let filter = LP12FilterNode::new(LP12FilterParams::new(700.0, 1.0), 44_100.0);
//! ```

use std::f32::consts::TAU;

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct LP12FilterParams {
    pub cutoff: FloatParam,
    pub resonance: FloatParam,
}

impl LP12FilterParams {
    pub fn new(cutoff: f32, resonance: f32) -> Self {
        Self {
            cutoff: FloatParam::new(cutoff),
            resonance: FloatParam::new(resonance),
        }
    }
}

pub struct LP12FilterNode {
    // =========================================================
    // Base parameters (user controlled)
    // =========================================================
    params: LP12FilterParams,

    // =========================================================
    // Smoothed internal values
    // =========================================================
    smoothed_cutoff: f32,
    smoothed_resonance: f32,

    smoothing_ms: f32,

    // =========================================================
    // Filter coefficients
    // =========================================================
    r: f32,
    c: f32,

    // =========================================================
    // Filter state
    // =========================================================
    vibra_speed: f32,
    vibra_pos: f32,

    sample_rate: f32,
}

const LP12_INPUTS: [PortInfo; 3] = [
    PortInfo::new("audio in", PortKind::AudioIn),
    PortInfo::new("cutoff cv", PortKind::ControlIn),
    PortInfo::new("resonance cv", PortKind::ControlIn),
];

const LP12_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

impl LP12FilterNode {
    pub fn new(params: LP12FilterParams, sample_rate: f32) -> Self {
        let cutoff = params.cutoff.get();
        let resonance = params.resonance.get();

        let mut filter = Self {
            params,

            smoothed_cutoff: cutoff,
            smoothed_resonance: resonance,

            smoothing_ms: 25.0,

            r: 0.0,
            c: 0.0,

            vibra_speed: 0.0,
            vibra_pos: 0.0,

            sample_rate,
        };

        filter.calc_coefficients(cutoff, resonance, sample_rate);

        filter
    }

    // =========================================================
    // Builder-style configuration
    // =========================================================

    // pub fn with_cutoff(mut self, cutoff: f32) -> Self {
    //     self.target_cutoff = cutoff;
    //     self.smoothed_cutoff = cutoff;
    //     self
    // }

    // pub fn with_resonance(mut self, resonance: f32) -> Self {
    //     self.target_resonance = resonance;
    //     self.smoothed_resonance = resonance;
    //     self
    // }

    pub fn with_smoothing_ms(mut self, smoothing_ms: f32) -> Self {
        self.smoothing_ms = smoothing_ms.max(0.0);
        self
    }

    // =========================================================
    // Runtime parameter changes
    // =========================================================

    // pub fn set_cutoff(&mut self, cutoff: f32) {
    //     self.target_cutoff = cutoff;
    // }

    // pub fn set_resonance(&mut self, resonance: f32) {
    //     self.target_resonance = resonance;
    // }

    // =========================================================
    // Internal helpers
    // =========================================================

    fn smoothing_coefficient(&self, sample_rate: f32) -> f32 {
        if self.smoothing_ms <= 0.0 {
            return 1.0;
        }

        let time_seconds = self.smoothing_ms / 1000.0;

        1.0 - (-1.0 / (time_seconds * sample_rate)).exp()
    }

    fn calc_coefficients(&mut self, cutoff: f32, resonance: f32, sample_rate: f32) {
        let cutoff = cutoff.clamp(20.0, sample_rate * 0.45);

        let resonance = resonance.max(0.0);

        let w = TAU * cutoff / sample_rate;

        let q = 1.0 - w / (2.0 * (resonance + 0.5 / (1.0 + w)) + w - 2.0);

        self.r = q * q;

        self.c = self.r + 1.0 - 2.0 * w.cos() * q;
    }
}

impl AudioNode for LP12FilterNode {
    fn input_ports(&self) -> &[PortInfo] {
        &LP12_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &LP12_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let audio_in = inputs[0];
        let cutoff_cv = inputs[1];
        let resonance_cv = inputs[2];

        let audio_out = &mut outputs[0];

        let smoothing = self.smoothing_coefficient(self.sample_rate);

        let target_cutoff = self.params.cutoff.get();
        let target_resonance = self.params.resonance.get();

        for i in 0..audio_out.len() {
            // =================================================
            // Smooth base parameters
            // =================================================

            self.smoothed_cutoff += (target_cutoff - self.smoothed_cutoff) * smoothing;

            self.smoothed_resonance += (target_resonance - self.smoothed_resonance) * smoothing;

            // =================================================
            // Apply CV modulation
            //
            // CV values are additive:
            //
            // cutoff_cv     = Hz delta
            // resonance_cv  = resonance delta
            // =================================================

            let cutoff = self.smoothed_cutoff + cutoff_cv[i];

            let resonance = self.smoothed_resonance + resonance_cv[i];

            // =================================================
            // Recalculate coefficients
            // =================================================

            self.calc_coefficients(cutoff, resonance, self.sample_rate);

            // =================================================
            // Filter processing
            // =================================================

            let sample = audio_in[i];

            self.vibra_speed += (sample - self.vibra_pos) * self.c;

            self.vibra_pos += self.vibra_speed;

            self.vibra_speed *= self.r;

            audio_out[i] = self.vibra_pos;
        }
    }
}
