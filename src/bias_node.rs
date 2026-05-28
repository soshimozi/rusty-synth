//! # `bias_node`
//!
//! Adds a static bias parameter and a control-voltage bias input to an
//! incoming control signal.
//!
//! ```ignore
//! let bias = BiasNode::new(BiasParams::new(0.5));
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct BiasParams {
    pub bias: FloatParam,
}

impl BiasParams {
    pub fn new(bias: f32) -> Self {
        Self {
            bias: FloatParam::new(bias),
        }
    }
}

const BIAS_INPUTS: [PortInfo; 2] = [
    PortInfo::new("input", PortKind::ControlIn),
    PortInfo::new("bias cv", PortKind::ControlIn),
];

const BIAS_OUTPUTS: [PortInfo; 1] = [PortInfo::new("output", PortKind::ControlOut)];

pub struct BiasNode {
    params: BiasParams,
}

impl BiasNode {
    pub fn new(params: BiasParams) -> Self {
        Self { params }
    }
}

impl AudioNode for BiasNode {
    fn input_ports(&self) -> &[PortInfo] {
        &BIAS_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &BIAS_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let input = inputs[0];
        let bias_cv = inputs[1];

        let output = &mut outputs[0];

        let bias = self.params.bias.get();

        for i in 0..output.len() {
            output[i] = input[i] + bias + bias_cv[i];
        }
    }
}
