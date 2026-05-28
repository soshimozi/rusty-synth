# Rusty Synth

Rusty Synth is a small modular audio-synthesis playground written in Rust.
It builds a graph of audio and control nodes, renders that graph in fixed-size
blocks, and streams the result to the default output device with
[CPAL](https://github.com/RustAudio/cpal).

The project is currently an experiment rather than a polished instrument. It is
useful for trying out oscillator, filter, modulation, envelope, and effects
building blocks while keeping the signal-flow code easy to inspect.

## Features

- Block-based audio graph renderer with typed audio/control ports.
- Topological render-plan rebuilds with cycle detection.
- PolyBLEP oscillator with sine, square, saw, pulse, white noise, pink noise,
  and brown noise modes.
- 12 dB/octave resonant lowpass filter with smoothed cutoff and resonance
  parameters.
- ADSR envelope generator driven by a gate signal.
- Utility nodes for gain, multiply, offset, bias, clamp, delay, distortion,
  and output.
- Shareable atomic `f32` parameters for simple runtime control.

## Requirements

- Rust 2024 edition toolchain.
- A working system audio output device supported by CPAL.
- An output device/configuration that supports `f32` samples. The current
  example exits if the default output stream uses another sample format.

## Running

Clone the repository, then run:

```bash
cargo run
```

The current `main.rs` patch builds this signal chain:

```text
Saw oscillator -> LP12 lowpass filter -> delay -> output
```

When it starts, the program prints the sample rate, channel count, render plan,
and then streams audio until the process is stopped.

## Project Layout

```text
src/
  audio_node.rs        AudioNode trait and port metadata
  audio_graph.rs       Node ownership, connections, render planning, block render
  oscillator_node.rs   Oscillators and noise generation
  lp12_filter_node.rs  Resonant lowpass filter
  envelope_node.rs     ADSR envelope
  delay_node.rs        Mono delay with feedback and mix
  distortion_node.rs   Waveshaping distortion
  gain_node.rs         Audio gain with CV input
  gate_node.rs         Constant gate/control source
  bias_node.rs         Control-signal bias
  offset_node.rs       Audio-signal offset
  multiply_node.rs     Audio-rate multiply
  clamp_node.rs        Signal clamp
  output_node.rs       Graph output sink
  parameter.rs         Atomic FloatParam wrapper
  xor_shift32.rs       Lightweight noise RNG
  main.rs              Example graph and CPAL output stream
```

## How The Graph Works

Each node implements the `AudioNode` trait:

```rust
pub trait AudioNode: Send {
    fn input_ports(&self) -> &[PortInfo];
    fn output_ports(&self) -> &[PortInfo];

    fn process(
        &mut self,
        inputs: &[&[f32]],
        outputs: &mut [&mut [f32]],
    );
}
```

The graph owns boxed nodes, allocates one block-sized buffer per port, validates
connections by port kind, and renders only after building a dependency-ordered
plan from the selected output node.

Audio and control signals are both represented as `f32` buffers. Port kinds keep
connections explicit while still allowing audio/control crossover where useful.

## Example: Building A Simple Chain

```rust
let mut graph = AudioGraph::new(256);

let osc_id = graph.add_node(OscillatorNode::new(
    Waveform::Saw,
    220.0,
    sample_rate,
));

let filter_id = graph.add_node(LP12FilterNode::new(
    LP12FilterParams::new(700.0, 1.0),
    sample_rate,
));

let out_id = graph.add_node(OutputNode);

graph.set_output_node(out_id)?;
graph.connect(osc_id, 0, filter_id, 0)?;
graph.connect(filter_id, 0, out_id, 0)?;
graph.rebuild_render_plan()?;
```

## Status

This is early-stage code. The core pieces are intentionally direct and readable,
with plenty of room for future work:

- More ergonomic patch definitions.
- Real-time parameter control from MIDI, UI, or automation.
- More oscillator/filter/effect modules.
- Tests around graph validation and DSP behavior.
- Support for non-`f32` output stream formats.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for
details.
