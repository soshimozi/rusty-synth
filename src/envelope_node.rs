//! # `envelope_node`
//!
//! Linear ADSR envelope generator driven by a gate control input.
//!
//! ```ignore
//! let env = EnvelopeNode::new(
//!     EnvelopeParams::new(20.0, 150.0, 0.7, 300.0),
//!     44_100.0,
//! );
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

#[derive(Clone)]
pub struct EnvelopeParams {
    pub attack: FloatParam,
    pub decay: FloatParam,
    pub sustain: FloatParam,
    pub release: FloatParam,
}

impl EnvelopeParams {
    pub fn new(attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        Self {
            attack: FloatParam::new(attack),
            decay: FloatParam::new(decay),
            sustain: FloatParam::new(sustain),
            release: FloatParam::new(release),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnvelopeStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

const ADSR_INPUTS: [PortInfo; 1] = [PortInfo::new("gate", PortKind::ControlIn)];

const ADSR_OUTPUTS: [PortInfo; 1] = [PortInfo::new("envelope out", PortKind::ControlOut)];

pub struct EnvelopeNode {
    params: EnvelopeParams,
    sample_rate: f32,

    stage: EnvelopeStage,
    value: f32,
    previous_gate: f32,
}

impl EnvelopeNode {
    pub fn new(params: EnvelopeParams, sample_rate: f32) -> Self {
        Self {
            params,
            sample_rate,
            stage: EnvelopeStage::Idle,
            value: 0.0,
            previous_gate: 0.0,
        }
    }

    fn ms_to_step(ms: f32, sample_rate: f32) -> f32 {
        if ms <= 0.0 {
            return 1.0;
        }

        1.0 / ((ms / 1000.0) * sample_rate)
    }
}

impl AudioNode for EnvelopeNode {
    fn input_ports(&self) -> &[PortInfo] {
        &ADSR_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &ADSR_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let gate = inputs[0];
        let output = &mut outputs[0];

        let attack_ms = self.params.attack.get().max(0.0);
        let decay_ms = self.params.decay.get().max(0.0);
        let sustain = self.params.sustain.get().clamp(0.0, 1.0);
        let release_ms = self.params.release.get().max(0.0);

        let attack_step = Self::ms_to_step(attack_ms, self.sample_rate);
        let decay_step = Self::ms_to_step(decay_ms, self.sample_rate);
        let release_step = Self::ms_to_step(release_ms, self.sample_rate);

        for i in 0..output.len() {
            let gate_value = gate[i];

            let gate_on = gate_value > 0.0;
            let previous_gate_on = self.previous_gate > 0.0;

            if gate_on && !previous_gate_on {
                self.stage = EnvelopeStage::Attack;
            } else if !gate_on && previous_gate_on {
                self.stage = EnvelopeStage::Release;
            }

            self.previous_gate = gate_value;

            match self.stage {
                EnvelopeStage::Idle => {
                    self.value = 0.0;
                }

                EnvelopeStage::Attack => {
                    self.value += attack_step;

                    if self.value >= 1.0 {
                        self.value = 1.0;
                        self.stage = EnvelopeStage::Decay;
                    }
                }

                EnvelopeStage::Decay => {
                    self.value -= decay_step;

                    if self.value <= sustain {
                        self.value = sustain;
                        self.stage = EnvelopeStage::Sustain;
                    }
                }

                EnvelopeStage::Sustain => {
                    self.value = sustain;
                }

                EnvelopeStage::Release => {
                    self.value -= release_step;

                    if self.value <= 0.0 {
                        self.value = 0.0;
                        self.stage = EnvelopeStage::Idle;
                    }
                }
            }

            output[i] = self.value;
        }
    }
}
