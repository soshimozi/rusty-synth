//! # `oscillator_node`
//!
//! PolyBLEP oscillator supporting sine, square, saw, pulse and noise
//! (white/pink/brown) waveforms with a frequency CV input.
//!
//! ```ignore
//! let osc = OscillatorNode::new(Waveform::Saw, 220.0, 44_100.0);
//! ```

use std::f32::consts::TAU;

use crate::{
    audio_node::{AudioNode, PortInfo, PortKind},
    xor_shift32::XorShift32,
};

const OSC_INPUTS: [PortInfo; 1] = [PortInfo::new("frequency cv", PortKind::ControlIn)];

const OSC_OUTPUTS: [PortInfo; 1] = [PortInfo::new("audio out", PortKind::AudioOut)];

#[derive(Debug, Clone, Copy)]
pub enum NoiseType {
    White,
    Pink,
    Brown,
}

struct PinkNoiseState {
    b0: f32,
    b1: f32,
    b2: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum Waveform {
    Sine,
    Square,
    Saw,
    Pulse { width: f32 },
    Noise { noise_type: NoiseType },
}

pub struct OscillatorNode {
    waveform: Waveform,

    frequency: f32,
    phase: f32,
    sample_rate: f32,

    rng: XorShift32,

    brown_state: f32,
    pink_state: PinkNoiseState,
}

impl OscillatorNode {
    pub fn new(waveform: Waveform, frequency: f32, sample_rate: f32) -> Self {
        Self {
            waveform,
            frequency,
            phase: 0.0,
            sample_rate,
            rng: XorShift32::new(0xbaadbeef),
            brown_state: 0.0,
            pink_state: PinkNoiseState {
                b0: 0.0,
                b1: 0.0,
                b2: 0.0,
            },
        }
    }

    fn next_sample(&mut self, frequency_cv: f32) -> f32 {
        let dt = self.frequency / self.sample_rate;

        let sample = match self.waveform {
            Waveform::Sine => (self.phase * TAU).sin(),

            Waveform::Square => {
                let mut sample = if self.phase < 0.5 { 1.0 } else { -1.0 };

                sample += poly_blep(self.phase, dt);

                let t2 = (self.phase + 0.5) % 1.0;
                sample -= poly_blep(t2, dt);

                sample
            }

            Waveform::Saw => {
                let sample = 2.0 * self.phase - 1.0;
                sample - poly_blep(self.phase, dt)
            }

            Waveform::Pulse { width } => {
                let width = width.clamp(0.01, 0.99);
                let mut sample = if self.phase < width { 1.0 } else { -1.0 };

                sample += poly_blep(self.phase, dt);

                let t2 = (self.phase + 1.0 - width) % 1.0;
                sample -= poly_blep(t2, dt);

                sample
            }

            Waveform::Noise { noise_type } => {
                match noise_type {
                    NoiseType::White => self.rng.next_f32(),
                    NoiseType::Pink => {
                        let white = self.rng.next_f32();

                        self.pink_state.b0 = 0.99765 * self.pink_state.b0 + white * 0.0990460;

                        self.pink_state.b1 = 0.96300 * self.pink_state.b1 + white * 0.2965164;

                        self.pink_state.b2 = 0.57000 * self.pink_state.b2 + white * 1.0526913;

                        self.pink_state.b0
                            + self.pink_state.b1
                            + self.pink_state.b2
                            + white * 0.1848
                    }

                    NoiseType::Brown => {
                        let white = self.rng.next_f32();

                        self.brown_state += white * 0.02;

                        // prevent runaway drift
                        self.brown_state = self.brown_state.clamp(-1.0, 1.0);

                        self.brown_state
                    }
                }
            }
        };

        if !matches!(self.waveform, Waveform::Noise { noise_type: _ }) {
            let frequency = (self.frequency + frequency_cv).max(0.00);
            self.phase += frequency / self.sample_rate;

            while self.phase >= 1.0 {
                self.phase -= 1.0;
            }
        }

        sample
    }
}

impl AudioNode for OscillatorNode {
    fn input_ports(&self) -> &[PortInfo] {
        &OSC_INPUTS
    }

    fn output_ports(&self) -> &[PortInfo] {
        &OSC_OUTPUTS
    }

    fn process(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let out = &mut outputs[0];
        let frequency_cv = inputs[0];

        for i in 0..out.len() {
            let sample = self.next_sample(frequency_cv[i]);
            out[i] = sample;
        }
    }
}

fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}
