//! # `multiply_node`
//!
//! Multiplies two audio signals together and scales the result by a constant
//! multiplier parameter.
//!
//! ```ignore
//! let mul = MultiplyNode::new(MultiplyParams::new(1.0));
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct MultiplyParams {
    pub multiplier: FloatParam,
}

impl MultiplyParams {
    pub fn new(multiplier: f32) -> Self {
        Self {
            multiplier: FloatParam::new(multiplier),
        }
    }
}

const MULTIPLY_INPUTS: [PortInfo; 2] = [
    PortInfo::new("input a", PortKind::AudioIn),
    PortInfo::new("input b", PortKind::AudioIn),
];

const MULTIPLY_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

pub struct MultiplyNode {
    params: MultiplyParams,
}

impl MultiplyNode {
    pub fn new(params: MultiplyParams) -> Self {
        Self { params }
    }
}

impl AudioNode for MultiplyNode {
    fn input_ports(&self) -> &[PortInfo] {
        &MULTIPLY_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &MULTIPLY_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let audio_in_a = inputs[0];
        let audio_in_b = inputs[1];

        let audio_out = &mut outputs[0];

        let multiplier = self.params.multiplier.get();

        for i in 0..audio_out.len() {
            audio_out[i] = audio_in_a[i] * audio_in_b[i] * multiplier;
        }
    }
}
