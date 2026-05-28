//! # `audio_node`
//!
//! Defines the [`AudioNode`] trait and supporting port-description types
//! ([`PortInfo`], [`PortKind`]) that every node in the graph implements.

use anyhow::Result;

pub type NodeId = usize;
pub type PortId = usize;
pub type ConnectionId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortKind {
    AudioIn,
    AudioOut,
    ControlIn,
    ControlOut,
}

#[derive(Debug, Clone, Copy)]
pub struct PortInfo {
    pub name: &'static str,
    pub kind: PortKind,
}

impl PortInfo {
    pub const fn new(name: &'static str, kind: PortKind) -> Self {
        Self { name, kind }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn kind(&self) -> PortKind {
        self.kind
    }
}

pub trait AudioNode: Send {
    fn input_ports(&self) -> &[PortInfo];
    fn output_ports(&self) -> &[PortInfo];

    fn process(
        &mut self,
        inputs: &[&[f32]],
        outputs: &mut [&mut [f32]],
    );
}
