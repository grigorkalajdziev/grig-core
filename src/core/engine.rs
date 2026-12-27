use std::fmt;

use crate::{
    core::{params::Params, params::ParamsError, state::State},
    crypto::mixer,
    graph::generator::{GraphError, GraphGenerator},
    memory::matrix::{MemoryMatrix, MemoryMatrixError},
};

pub struct Engine {
    params: Params,
}

impl Engine {
    pub fn new(params: Params) -> Result<Self, ParamsError> {
        params.validate()?;
        Ok(Self { params })
    }

    pub fn try_new(params: Params) -> Result<Self, ParamsError> {
        Self::new(params)
    }

    pub fn run(&self, password: &[u8], salt: &[u8]) -> Result<Vec<u8>, EngineError> {
        let mut state = State::new(password, salt);
        let mut memory =
            MemoryMatrix::try_new(self.params.blocks, 64).map_err(EngineError::MemoryMatrix)?;

        let graph = GraphGenerator {
            parents: self.params.parents,
        };

        for round in 0..self.params.rounds {
            for i in 0..self.params.blocks {
                let parent_idx = graph
                    .select(round, i, state.as_bytes(), self.params.blocks)
                    .map_err(EngineError::Graph)?;

                let mut inputs = Vec::new();
                inputs.try_reserve_exact(parent_idx.len()).map_err(|_| {
                    EngineError::AllocationFailed {
                        bytes: parent_idx.len() * std::mem::size_of::<&[u8]>(),
                    }
                })?;
                for &parent in &parent_idx {
                    inputs.push(memory.get(parent).map_err(EngineError::MemoryMatrix)?);
                }

                let block = mixer::mix(&inputs, state.as_bytes(), i);

                memory.set(i, &block).map_err(EngineError::MemoryMatrix)?;
                state.update(&block, i);
            }
        }

        let output = state.as_bytes();
        let mut result = Vec::new();
        result
            .try_reserve_exact(output.len())
            .map_err(|_| EngineError::AllocationFailed {
                bytes: output.len(),
            })?;
        result.extend_from_slice(output);
        Ok(result)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineError {
    Graph(GraphError),
    MemoryMatrix(MemoryMatrixError),
    AllocationFailed { bytes: usize },
}

impl fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Graph(error) => write!(formatter, "graph operation failed: {error}"),
            Self::MemoryMatrix(error) => {
                write!(formatter, "memory matrix operation failed: {error}")
            }
            Self::AllocationFailed { bytes } => {
                write!(formatter, "failed to allocate {bytes} bytes")
            }
        }
    }
}

impl std::error::Error for EngineError {}
