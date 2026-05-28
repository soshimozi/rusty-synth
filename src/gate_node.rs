//! # `gate_node`
//!
//! Emits a constant gate/control value for driving envelopes or other
//! control-rate inputs.
//!
//! ```ignore
//! let gate = GateNode::new(GateParams::new(1.0));
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct GateParams {
    pub gate: FloatParam,
}

impl GateParams {
    pub fn new(value: f32) -> Self {
        Self {
            gate: FloatParam::new(value),
        }
    }
}

const GATE_INPUTS: [PortInfo; 0] = [];

const GATE_OUTPUTS: [PortInfo; 1] = [PortInfo::new("gate out", PortKind::ControlOut)];

pub struct GateNode {
    params: GateParams,
}

impl GateNode {
    pub fn new(params: GateParams) -> Self {
        Self { params }
    }
}

impl AudioNode for GateNode {
    fn input_ports(&self) -> &[PortInfo] {
        &GATE_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &GATE_OUTPUTS
    }

    fn process(&mut self, _inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let gate = self.params.gate.get();
        outputs[0].fill(gate);
    }
}
