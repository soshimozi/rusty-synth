//! # `clamp_node`
//!
//! Clamps an audio signal between configurable minimum and maximum values.
//!
//! ```ignore
//! let clamp = ClampNode::new(ClampParams::new(-1.0, 1.0));
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct ClampParams {
    pub min: FloatParam,
    pub max: FloatParam,
}

impl ClampParams {
    pub fn new(min: f32, max: f32) -> Self {
        Self {
            min: FloatParam::new(min),
            max: FloatParam::new(max),
        }
    }
}

const CLAMP_INPUTS: [PortInfo; 1] = [PortInfo::new("input", PortKind::AudioIn)];

const CLAMP_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

pub struct ClampNode {
    params: ClampParams,
}

impl ClampNode {
    pub fn new(params: ClampParams) -> Self {
        Self { params }
    }
}

impl AudioNode for ClampNode {
    fn input_ports(&self) -> &[PortInfo] {
        &CLAMP_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &CLAMP_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let audio_in = inputs[0];

        let audio_out = &mut outputs[0];

        let min = self.params.min.get();
        let max = self.params.max.get();

        for i in 0..audio_out.len() {
            audio_out[i] = audio_in[i].clamp(min, max);
        }
    }
}
