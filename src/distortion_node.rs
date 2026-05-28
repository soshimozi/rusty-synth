//! # `distortion_node`
//!
//! Waveshaping distortion with an internal HPF / LPF / HPF chain for tonal
//! shaping around the saturated stage.
//!
//! ```ignore
//! let dist = DistortionNode::new(DistortionParams::new(4.0, 1.0), 44_100.0);
//! ```

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    parameter::FloatParam,
};

struct SimpleIIRFilter {
    sample_rate: f32,
    cutoff: f32,
    resonance: f32,

    freq: f32,
    damp: f32,
    f: [f32; 4],
}

impl SimpleIIRFilter {
    fn new(sample_rate: f32, cutoff: f32) -> Self {
        let mut filter = Self {
            sample_rate,
            cutoff,
            resonance: 0.1,
            freq: 0.0,
            damp: 0.0,
            f: [0.0; 4],
        };

        filter.calc_coefficients();
        filter
    }

    fn calc_coefficients(&mut self) {
        let cutoff = self.cutoff.clamp(20.0, self.sample_rate * 0.45);
        let resonance = self.resonance.clamp(0.0, 1.0);

        self.freq =
            2.0 * (std::f32::consts::PI * (cutoff / (self.sample_rate * 2.0)).min(0.25)).sin();

        self.damp = (2.0 * (1.0 - resonance.powf(0.25)))
            .min(2.0)
            .min(2.0 / self.freq - self.freq * 0.5);
    }

    fn process_sample(&mut self, sample: f32) {
        for _ in 0..2 {
            self.f[3] = sample - self.damp * self.f[2];
            self.f[0] = self.f[0] + self.freq * self.f[2];
            self.f[1] = self.f[3] - self.f[0];
            self.f[2] = self.freq * self.f[1] + self.f[2];
        }
    }

    fn get_mix(&self, index: usize) -> f32 {
        self.f[index]
    }
}

#[derive(Clone)]
pub struct DistortionParams {
    pub gain: FloatParam,
    pub master: FloatParam,
}

impl DistortionParams {
    pub fn new(gain: f32, master: f32) -> Self {
        Self {
            gain: FloatParam::new(gain),
            master: FloatParam::new(master),
        }
    }
}

const DIST_INPUTS: [PortInfo; 1] = [PortInfo::new("audio in", PortKind::AudioIn)];

const DIST_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

pub struct DistortionNode {
    params: DistortionParams,

    hpf1: SimpleIIRFilter,
    lpf1: SimpleIIRFilter,
    hpf2: SimpleIIRFilter,
}

impl DistortionNode {
    pub fn new(params: DistortionParams, sample_rate: f32) -> Self {
        Self {
            params,
            hpf1: SimpleIIRFilter::new(sample_rate, 720.484),
            lpf1: SimpleIIRFilter::new(sample_rate, 723.431),
            hpf2: SimpleIIRFilter::new(sample_rate, 1.0),
        }
    }
}

impl AudioNode for DistortionNode {
    fn input_ports(&self) -> &[PortInfo] {
        &DIST_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &DIST_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let input = inputs[0];
        let output = &mut outputs[0];

        let gain = self.params.gain.get();
        let master = self.params.master.get();

        for i in 0..output.len() {
            let s = input[i];

            self.hpf1.process_sample(s);
            let mut smpl = self.hpf1.get_mix(1) * gain;

            smpl = smpl.atan() + smpl;
            smpl = smpl.clamp(-0.4, 0.4);

            self.lpf1.process_sample(smpl);

            self.hpf2.process_sample(self.lpf1.get_mix(0));

            output[i] = self.hpf2.get_mix(1) * master;
        }
    }
}
