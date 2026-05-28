//! # `delay_node`
//!
//! Simple mono delay line with feedback and dry/wet mix control.
//!
//! ```ignore
//! let delay = DelayNode::new(
//!     DelayParams::new(250.0, 0.5, 0.3),
//!     44_100.0,
//!     2_000.0,
//! );
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct DelayParams {
    pub delay_ms: FloatParam,
    pub feedback: FloatParam,
    pub mix: FloatParam,
}

impl DelayParams {
    pub fn new(delay_ms: f32, feedback: f32, mix: f32) -> Self {
        Self {
            delay_ms: FloatParam::new(delay_ms),
            feedback: FloatParam::new(feedback),
            mix: FloatParam::new(mix),
        }
    }
}

const DELAY_INPUTS: [PortInfo; 1] = [PortInfo::new("audio in", PortKind::AudioIn)];

const DELAY_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

pub struct DelayNode {
    params: DelayParams,
    sample_rate: f32,

    buffer: Vec<f32>,
    write_index: usize,
}

impl DelayNode {
    pub fn new(params: DelayParams, sample_rate: f32, max_delay_ms: f32) -> Self {
        let max_samples = ((max_delay_ms / 1000.0) * sample_rate).ceil() as usize;

        Self {
            params,
            sample_rate,
            buffer: vec![0.0; max_samples.max(1)],
            write_index: 0,
        }
    }

    fn delay_samples(&self) -> usize {
        let delay_ms = self.params.delay_ms.get().max(0.0);

        let samples = ((delay_ms / 1000.0) * self.sample_rate).round() as usize;

        samples.min(self.buffer.len() - 1)
    }
}

impl AudioNode for DelayNode {
    fn input_ports(&self) -> &[PortInfo] {
        &DELAY_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &DELAY_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let input = inputs[0];
        let output = &mut outputs[0];

        let delay_samples = self.delay_samples();
        let feedback = self.params.feedback.get().clamp(-0.99, 0.99);
        let mix = self.params.mix.get().clamp(0.0, 1.0);

        for i in 0..output.len() {
            let read_index =
                (self.write_index + self.buffer.len() - delay_samples) % self.buffer.len();

            let delayed = self.buffer[read_index];
            let dry = input[i];

            output[i] = dry * (1.0 - mix) + delayed * mix;

            self.buffer[self.write_index] = dry + delayed * feedback;

            self.write_index = (self.write_index + 1) % self.buffer.len();
        }
    }
}
