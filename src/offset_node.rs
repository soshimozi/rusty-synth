//! # `offset_node`
//!
//! Adds a constant offset and a control-voltage offset input to an incoming
//! audio signal.
//!
//! ```ignore
//! let offset = OffsetNode::new(OffsetParams::new(0.25));
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct OffsetParams {
    pub offset: FloatParam,
}

impl OffsetParams {
    pub fn new(offset: f32) -> Self {
        Self {
            offset: FloatParam::new(offset),
        }
    }
}

const OFFSET_INPUTS: [PortInfo; 2] = [
    PortInfo::new("input", PortKind::AudioIn),
    PortInfo::new("offset cv", PortKind::ControlIn),
];

const OFFSET_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

pub struct OffsetNode {
    params: OffsetParams,
}

impl OffsetNode {
    pub fn new(params: OffsetParams) -> Self {
        Self { params }
    }
}

impl AudioNode for OffsetNode {
    fn input_ports(&self) -> &[PortInfo] {
        &OFFSET_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &OFFSET_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let audio_in = inputs[0];
        let offset_cv = inputs[1];

        let audio_out = &mut outputs[0];

        let offset = self.params.offset.get();

        for i in 0..audio_out.len() {
            audio_out[i] = audio_in[i] + offset + offset_cv[i];
        }
    }
}
