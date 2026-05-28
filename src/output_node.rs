use crate::audio_node::{AudioNode, PortInfo, PortKind};

pub struct OutputNode;

const OUTPUTNODE_INPUTS: [PortInfo; 1] = [PortInfo::new("audio in", PortKind::AudioIn)];

const OUTPUTNODE_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

impl AudioNode for OutputNode {
    fn input_ports(&self) -> &[PortInfo] {
        &OUTPUTNODE_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &OUTPUTNODE_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        outputs[0].copy_from_slice(inputs[0]);
    }
}
