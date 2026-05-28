//! # `audio_graph`
//!
//! Owns the node graph, validates port connections, builds a topological
//! render plan, and mixes block-sized port buffers between nodes.
//!
//! ```ignore
//! let mut graph = AudioGraph::new(256);
//! let osc_id = graph.add_node(OscillatorNode::new(Waveform::Saw, 220.0, 44_100.0));
//! let out_id = graph.add_node(OutputNode);
//! graph.connect(osc_id, 0, out_id, 0)?;
//! graph.set_output_node(out_id)?;
//! let block = graph.render_block()?;
//! ```

use anyhow::Result;

use crate::audio_node::{AudioNode, PortKind};

pub type NodeId = usize;
pub type PortId = usize;
pub type ConnectionId = usize;

#[derive(Debug, Clone, Copy)]
pub struct Connection {
    pub id: ConnectionId,
    pub from_node: NodeId,
    pub from_port: PortId,
    pub to_node: NodeId,
    pub to_port: PortId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisitState {
    Unvisited,
    Visiting,
    Visited,
}

pub struct AudioGraph {
    nodes: Vec<Box<dyn AudioNode>>,

    connections: Vec<Option<Connection>>,
    incoming: Vec<Vec<ConnectionId>>,
    outgoing: Vec<Vec<ConnectionId>>,

    input_buffers: Vec<Vec<Vec<f32>>>,
    output_buffers: Vec<Vec<Vec<f32>>>,

    output_node: Option<NodeId>,
    render_plan: Vec<NodeId>,

    block_size: usize,
    dirty: bool,
}

impl AudioGraph {
    pub fn new(block_size: usize) -> Self {
        Self {
            nodes: Vec::new(),

            connections: Vec::new(),
            incoming: Vec::new(),
            outgoing: Vec::new(),

            input_buffers: Vec::new(),
            output_buffers: Vec::new(),

            output_node: None,
            render_plan: Vec::new(),

            block_size,
            dirty: true,
        }
    }

    pub fn add_node<N>(&mut self, node: N) -> NodeId
    where
        N: AudioNode + 'static,
    {
        let node_id = self.nodes.len();

        self.input_buffers
            .push(vec![vec![0.0; self.block_size]; node.input_ports().len()]);

        self.output_buffers
            .push(vec![vec![0.0; self.block_size]; node.output_ports().len()]);

        self.incoming.push(Vec::new());
        self.outgoing.push(Vec::new());

        self.nodes.push(Box::new(node));
        self.dirty = true;

        node_id
    }

    pub fn set_output_node(&mut self, node_id: NodeId) -> Result<()> {
        self.validate_node(node_id)?;

        if self.nodes[node_id].output_ports().is_empty() {
            anyhow::bail!("Output node must expose at least one output port");
        }

        self.output_node = Some(node_id);
        self.dirty = true;

        Ok(())
    }

    pub fn connect(
        &mut self,
        from_node: NodeId,
        from_port: PortId,
        to_node: NodeId,
        to_port: PortId,
    ) -> Result<ConnectionId> {
        self.validate_connection_ports(from_node, from_port, to_node, to_port)?;

        let id = self.connections.len();

        let connection = Connection {
            id,
            from_node,
            from_port,
            to_node,
            to_port,
        };

        self.connections.push(Some(connection));
        self.outgoing[from_node].push(id);
        self.incoming[to_node].push(id);

        self.dirty = true;

        Ok(id)
    }

    pub fn disconnect(&mut self, connection_id: ConnectionId) -> Result<()> {
        let connection = self
            .connections
            .get_mut(connection_id)
            .ok_or_else(|| anyhow::anyhow!("Invalid connection id {}", connection_id))?
            .take()
            .ok_or_else(|| anyhow::anyhow!("Connection {} already disconnected", connection_id))?;

        self.outgoing[connection.from_node].retain(|&id| id != connection_id);
        self.incoming[connection.to_node].retain(|&id| id != connection_id);

        self.dirty = true;

        Ok(())
    }

    pub fn reconnect(
        &mut self,
        connection_id: ConnectionId,
        from_node: NodeId,
        from_port: PortId,
        to_node: NodeId,
        to_port: PortId,
    ) -> Result<ConnectionId> {
        self.disconnect(connection_id)?;

        self.connect(from_node, from_port, to_node, to_port)
    }

    pub fn clear_connections_to_port(&mut self, to_node: NodeId, to_port: PortId) -> Result<()> {
        self.validate_node(to_node)?;

        let connection_ids: Vec<ConnectionId> = self.incoming[to_node]
            .iter()
            .copied()
            .filter(|&id| {
                self.connections[id]
                    .as_ref()
                    .is_some_and(|c| c.to_port == to_port)
            })
            .collect();

        for id in connection_ids {
            self.disconnect(id)?;
        }

        Ok(())
    }

    pub fn rebuild_render_plan(&mut self) -> Result<()> {
        let output_node = self
            .output_node
            .ok_or_else(|| anyhow::anyhow!("No output node set"))?;

        let mut states = vec![VisitState::Unvisited; self.nodes.len()];
        let mut plan = Vec::new();

        self.visit(output_node, &mut states, &mut plan)?;

        self.render_plan = plan;
        self.dirty = false;

        Ok(())
    }

    pub fn render_block_into(&mut self, destination: &mut [f32]) -> Result<()> {
        if destination.len() != self.block_size {
            anyhow::bail!(
                "Destination buffer length {} does not match block size {}",
                destination.len(),
                self.block_size
            );
        }

        if self.dirty {
            self.rebuild_render_plan()?;
        }

        self.clear_buffers();

        let render_plan = self.render_plan.clone();

        for node_id in render_plan {
            self.mix_inputs_for_node(node_id)?;
            self.process_node(node_id);
        }

        let output_node = self.output_node.unwrap();

        destination.copy_from_slice(&self.output_buffers[output_node][0]);

        Ok(())
    }

    pub fn render_block(&mut self) -> Result<&[f32]> {
        if self.dirty {
            self.rebuild_render_plan()?;
        }

        self.clear_buffers();

        let render_plan = self.render_plan.clone();

        for node_id in render_plan {
            for &connection_id in &self.incoming[node_id] {
                let connection = *self.connection(connection_id)?;

                let source =
                    self.output_buffers[connection.from_node][connection.from_port].clone();

                let destination = &mut self.input_buffers[node_id][connection.to_port];

                for i in 0..self.block_size {
                    destination[i] += source[i];
                }
            }

            let inputs: Vec<&[f32]> = self.input_buffers[node_id]
                .iter()
                .map(|buffer| buffer.as_slice())
                .collect();

            let mut outputs: Vec<&mut [f32]> = self.output_buffers[node_id]
                .iter_mut()
                .map(|buffer| buffer.as_mut_slice())
                .collect();

            self.nodes[node_id].process(&inputs, &mut outputs);
        }

        let output_node = self
            .output_node
            .ok_or_else(|| anyhow::anyhow!("No output node set"))?;

        Ok(&self.output_buffers[output_node][0])
    }

    fn visit(
        &self,
        node_id: NodeId,
        states: &mut [VisitState],
        plan: &mut Vec<NodeId>,
    ) -> Result<()> {
        match states[node_id] {
            VisitState::Visited => return Ok(()),
            VisitState::Visiting => {
                anyhow::bail!("Cycle detected involving node {}", node_id);
            }
            VisitState::Unvisited => {}
        }

        states[node_id] = VisitState::Visiting;

        for &connection_id in &self.incoming[node_id] {
            let connection = self.connection(connection_id)?;

            self.visit(connection.from_node, states, plan)?;
        }

        states[node_id] = VisitState::Visited;
        plan.push(node_id);

        Ok(())
    }

    fn mix_inputs_for_node(&mut self, node_id: NodeId) -> Result<()> {
        for &connection_id in &self.incoming[node_id] {
            let connection = self.connection(connection_id)?;

            let source_node = connection.from_node;
            let source_port = connection.from_port;
            let target_port = connection.to_port;

            let source = self.output_buffers[source_node][source_port].clone();

            let destination = &mut self.input_buffers[node_id][target_port];

            for i in 0..self.block_size {
                destination[i] += source[i];
            }
        }

        Ok(())
    }

    fn process_node(&mut self, node_id: NodeId) {
        let inputs: Vec<&[f32]> = self.input_buffers[node_id]
            .iter()
            .map(|buffer| buffer.as_slice())
            .collect();

        let mut outputs: Vec<&mut [f32]> = self.output_buffers[node_id]
            .iter_mut()
            .map(|buffer| buffer.as_mut_slice())
            .collect();

        self.nodes[node_id].process(&inputs, &mut outputs);
    }

    fn clear_buffers(&mut self) {
        for node_inputs in &mut self.input_buffers {
            for port_buffer in node_inputs {
                port_buffer.fill(0.0);
            }
        }

        for node_outputs in &mut self.output_buffers {
            for port_buffer in node_outputs {
                port_buffer.fill(0.0);
            }
        }
    }

    fn connection(&self, connection_id: ConnectionId) -> Result<&Connection> {
        self.connections
            .get(connection_id)
            .ok_or_else(|| anyhow::anyhow!("Invalid connection id {}", connection_id))?
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Connection {} is disconnected", connection_id))
    }

    fn validate_node(&self, node_id: NodeId) -> Result<()> {
        if node_id >= self.nodes.len() {
            anyhow::bail!("Invalid node id {}", node_id);
        }

        Ok(())
    }

    fn validate_connection_ports(
        &self,
        from_node: NodeId,
        from_port: PortId,
        to_node: NodeId,
        to_port: PortId,
    ) -> Result<()> {
        self.validate_node(from_node)?;
        self.validate_node(to_node)?;

        let from_kind = self.nodes[from_node]
            .output_ports()
            .get(from_port)
            .ok_or_else(|| {
                anyhow::anyhow!("Invalid output port {} on node {}", from_port, from_node)
            })?
            .kind();

        let to_kind = self.nodes[to_node]
            .input_ports()
            .get(to_port)
            .ok_or_else(|| anyhow::anyhow!("Invalid input port {} on node {}", to_port, to_node))?
            .kind();

        let valid = matches!(
            (from_kind, to_kind),
            (PortKind::AudioOut, PortKind::AudioIn)
                | (PortKind::ControlOut, PortKind::ControlIn)
                | (PortKind::AudioOut, PortKind::ControlIn)
                | (PortKind::ControlOut, PortKind::AudioIn)
        );

        if !valid {
            anyhow::bail!("Cannot connect {:?} to {:?}", from_kind, to_kind);
        }

        Ok(())
    }

    pub fn render_plan(&self) -> &[NodeId] {
        &self.render_plan
    }
}
