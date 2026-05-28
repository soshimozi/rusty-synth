//! # Rusty Synth
//!
//! Binary entry point. Builds a small audio graph and streams the rendered
//! blocks to the default CPAL output device.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::{
    audio_graph::AudioGraph,
    delay_node::{DelayNode, DelayParams},
    distortion_node::{DistortionNode, DistortionParams},
    envelope_node::{EnvelopeNode, EnvelopeParams},
    gain_node::{GainNode, GainParams},
    gate_node::{GateNode, GateParams},
    lp12_filter_node::{LP12FilterNode, LP12FilterParams},
    oscillator_node::{NoiseType, OscillatorNode, Waveform},
    output_node::OutputNode,
};

mod audio_graph;

mod audio_node;
mod bias_node;
mod clamp_node;
mod delay_node;
mod distortion_node;
mod envelope_node;
mod gain_node;
mod gate_node;
mod lp12_filter_node;
mod multiply_node;
mod offset_node;
mod oscillator_node;
mod output_node;

mod parameter;
mod xor_shift32;

const BLOCK_SIZE: usize = 256;

fn main() -> anyhow::Result<()> {
    let host = cpal::default_host();

    let device = host
        .default_output_device()
        .expect("No output device found");

    let config = device.default_output_config()?;

    let sample_rate = config.sample_rate() as f32;
    let channels = config.channels() as usize;

    println!("Sample Rate: {}", sample_rate);
    println!("Channels: {}", channels);

    let mut graph = AudioGraph::new(BLOCK_SIZE);

    ////////////////
    // FM
    //////////////

    // let lfo_id = graph.add_node(OscillatorNode::new(Waveform::Sine, 8.0, sample_rate));

    // let lfo_gain_params = GainParams::new(2.0);
    // let lfo_gain_id = graph.add_node(GainNode::new(lfo_gain_params.clone()));

    // let osc_id = graph.add_node(OscillatorNode::new(Waveform::Saw, 220.0, sample_rate));

    // let filter_params = LP12FilterParams::new(700.0, 1.0);
    // let filter_id = graph.add_node( LP12FilterNode::new(filter_params.clone(), sample_rate));
    // let out_id = graph.add_node(OutputNode);

    // let distortion_params = DistortionParams::new(4.0, 1.0);

    // let distortion_id = graph.add_node(
    //     DistortionNode::new(distortion_params.clone(), sample_rate)
    // );

    // graph.set_output_node(out_id)?;

    // graph.connect(lfo_id, 0, lfo_gain_id, 0)?;
    // graph.connect(lfo_gain_id, 0, osc_id, 0)?;
    // graph.connect(osc_id, 0, filter_id, 0)?;
    // graph.connect(filter_id, 0, distortion_id, 0)?;
    // graph.connect(distortion_id, 0, out_id, 0)?;

    /////////////////////////////////////////////

    //////////////////////////////////////////
    // Envelope
    ///////////////////////////////////////////
    // let gate_params = GateParams::new(0.0);
    // let adsr_params = EnvelopeParams::new(1220.0, 150.0, 0.6, 300.0);
    // let amp_params = GainParams::new(0.0);

    // let gate_id = graph.add_node(GateNode::new(gate_params.clone()));
    // let env_id = graph.add_node(EnvelopeNode::new(adsr_params.clone(), sample_rate));
    // let osc_id = graph.add_node(OscillatorNode::new(Waveform::Saw, 220.0, sample_rate));
    // let amp_id = graph.add_node(GainNode::new(amp_params.clone()));
    // let out_id = graph.add_node(OutputNode);

    // graph.connect(gate_id, 0, env_id, 0)?;
    // graph.connect(osc_id, 0, amp_id, 0)?;
    // graph.connect(env_id, 0, amp_id, 1)?;
    // graph.connect(amp_id, 0, out_id, 0)?;

    // graph.set_output_node(out_id)?;

    let delay_params = DelayParams::new(
        50.0, // delay ms
        0.85, // feedback
        0.2,  // wet mix
    );

    let delay_id = graph.add_node(DelayNode::new(
        delay_params.clone(),
        sample_rate,
        2000.0, // max delay memory, ms
    ));

    let osc_id = graph.add_node(OscillatorNode::new(Waveform::Saw, 220.0, sample_rate));

    let filter_params = LP12FilterParams::new(700.0, 1.0);
    let filter_id = graph.add_node(LP12FilterNode::new(filter_params.clone(), sample_rate));

    let out_id = graph.add_node(OutputNode);

    graph.set_output_node(out_id)?;

    graph.connect(osc_id, 0, filter_id, 0)?;
    graph.connect(filter_id, 0, delay_id, 0)?;
    graph.connect(delay_id, 0, out_id, 0)?;

    graph.rebuild_render_plan()?;

    println!("Render plan: {:?}", graph.render_plan());
    println!("Playing...");

    let mut block_index = BLOCK_SIZE;
    let mut current_block = [0.0f32; BLOCK_SIZE];

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_output_stream(
            &config.config(),
            move |data: &mut [f32], _| {
                fill_output(
                    data,
                    channels,
                    &mut graph,
                    &mut block_index,
                    &mut current_block,
                );
            },
            move |err| eprintln!("Audio stream error: {err}"),
            None,
        )?,

        _ => anyhow::bail!("This example currently expects an f32 output device"),
    };

    stream.play()?;
    std::thread::park();

    Ok(())
}

fn fill_output(
    data: &mut [f32],
    channels: usize,
    graph: &mut AudioGraph,
    block_index: &mut usize,
    current_block: &mut [f32; BLOCK_SIZE],
) {
    for frame in data.chunks_mut(channels) {
        if *block_index >= BLOCK_SIZE {
            match graph.render_block() {
                Ok(block) => {
                    current_block.copy_from_slice(block);
                    *block_index = 0;
                }
                Err(err) => {
                    eprintln!("Render error: {err}");
                    frame.fill(0.0);
                    continue;
                }
            }
        }

        let sample = current_block[*block_index].clamp(-1.0, 1.0);
        *block_index += 1;

        for out in frame {
            *out = sample;
        }
    }
}
