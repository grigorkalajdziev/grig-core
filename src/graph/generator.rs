use std::fmt;

use crate::crypto::hash::hash_parts;

pub struct GraphGenerator {
    pub parents: usize,
}

impl GraphGenerator {
    pub fn select(
        &self,
        round: usize,
        index: usize,
        state: &[u8],
        total: usize,
    ) -> Result<Vec<usize>, GraphError> {
        if total == 0 {
            return Err(GraphError::EmptyGraph);
        }
        if index >= total {
            return Err(GraphError::IndexOutOfBounds { index, total });
        }
        if self.parents > 8 {
            return Err(GraphError::TooManyParents { maximum: 8 });
        }

        let round = round.to_le_bytes();
        let index_bytes = index.to_le_bytes();
        let h = hash_parts(&[state, &round, &index_bytes]);
        let capacity = self.parents + usize::from(index > 0);
        let mut result = Vec::new();
        result
            .try_reserve_exact(capacity)
            .map_err(|_| GraphError::AllocationFailed { indices: capacity })?;

        for i in 0..self.parents.min(h.len() / 8) {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&h[i * 8..(i + 1) * 8]);
            result.push((u64::from_le_bytes(bytes) as usize) % total);
        }

        if index > 0 {
            result.push(index - 1);
        }

        Ok(result)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphError {
    EmptyGraph,
    IndexOutOfBounds { index: usize, total: usize },
    TooManyParents { maximum: usize },
    AllocationFailed { indices: usize },
}

impl fmt::Display for GraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::EmptyGraph => formatter.write_str("graph must contain at least one node"),
            Self::IndexOutOfBounds { index, total } => {
                write!(
                    formatter,
                    "node index {index} is outside graph of {total} nodes"
                )
            }
            Self::TooManyParents { maximum } => {
                write!(formatter, "parent count must be at most {maximum}")
            }
            Self::AllocationFailed { indices } => {
                write!(
                    formatter,
                    "failed to allocate space for {indices} parent indices"
                )
            }
        }
    }
}

impl std::error::Error for GraphError {}
