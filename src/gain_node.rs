//! # `gain_node`
//!
//! Multiplies an audio signal by a gain parameter plus a control-voltage
//! gain input.
//!
//! ```ignore
//! let gain = GainNode::new(GainParams::new(0.8));
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct GainParams {
    pub gain: FloatParam,
}

impl GainParams {
    pub fn new(gain: f32) -> Self {
        Self {
            gain: FloatParam::new(gain),
        }
    }
}

const GAIN_INPUTS: [PortInfo; 2] = [
    PortInfo::new("audio in", PortKind::AudioIn),
    PortInfo::new("gain cv", PortKind::ControlIn),
];

const GAIN_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

pub struct GainNode {
    params: GainParams,
}

impl GainNode {
    pub fn new(params: GainParams) -> Self {
        Self { params }
    }
}

impl AudioNode for GainNode {
    fn input_ports(&self) -> &[PortInfo] {
        &GAIN_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &GAIN_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let audio_in = inputs[0];
        let gain_cv = inputs[1];

        let audio_out = &mut outputs[0];

        let gain = self.params.gain.get();

        for i in 0..audio_out.len() {
            audio_out[i] = audio_in[i] * (gain + gain_cv[i]);
        }
    }
}
