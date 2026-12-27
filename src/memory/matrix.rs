use std::fmt;

pub struct MemoryMatrix {
    blocks: Vec<u8>,
    block_count: usize,
    block_size: usize,
}

impl MemoryMatrix {
    pub fn try_new(block_count: usize, block_size: usize) -> Result<Self, MemoryMatrixError> {
        if block_count == 0 {
            return Err(MemoryMatrixError::ZeroBlocks);
        }
        if block_size == 0 {
            return Err(MemoryMatrixError::ZeroBlockSize);
        }

        let bytes = block_count
            .checked_mul(block_size)
            .ok_or(MemoryMatrixError::SizeOverflow)?;
        let mut blocks = Vec::new();
        blocks
            .try_reserve_exact(bytes)
            .map_err(|_| MemoryMatrixError::AllocationFailed { bytes })?;
        blocks.resize(bytes, 0);

        Ok(Self {
            blocks,
            block_count,
            block_size,
        })
    }

    pub fn get(&self, index: usize) -> Result<&[u8], MemoryMatrixError> {
        let start = self.offset(index)?;
        Ok(&self.blocks[start..start + self.block_size])
    }

    pub fn set(&mut self, index: usize, data: &[u8]) -> Result<(), MemoryMatrixError> {
        if data.len() != self.block_size {
            return Err(MemoryMatrixError::BlockSizeMismatch {
                expected: self.block_size,
                actual: data.len(),
            });
        }
        let start = self.offset(index)?;
        self.blocks[start..start + self.block_size].copy_from_slice(data);
        Ok(())
    }

    fn offset(&self, index: usize) -> Result<usize, MemoryMatrixError> {
        if index >= self.block_count {
            return Err(MemoryMatrixError::IndexOutOfBounds {
                index,
                blocks: self.block_count,
            });
        }
        index
            .checked_mul(self.block_size)
            .ok_or(MemoryMatrixError::SizeOverflow)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryMatrixError {
    ZeroBlocks,
    ZeroBlockSize,
    SizeOverflow,
    AllocationFailed { bytes: usize },
    IndexOutOfBounds { index: usize, blocks: usize },
    BlockSizeMismatch { expected: usize, actual: usize },
}

impl fmt::Display for MemoryMatrixError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ZeroBlocks => {
                formatter.write_str("memory matrix must contain at least one block")
            }
            Self::ZeroBlockSize => formatter.write_str("memory blocks must have nonzero size"),
            Self::SizeOverflow => formatter.write_str("memory matrix size overflows usize"),
            Self::AllocationFailed { bytes } => {
                write!(
                    formatter,
                    "failed to allocate {bytes} bytes for memory matrix"
                )
            }
            Self::IndexOutOfBounds { index, blocks } => {
                write!(
                    formatter,
                    "block index {index} is outside matrix of {blocks} blocks"
                )
            }
            Self::BlockSizeMismatch { expected, actual } => {
                write!(
                    formatter,
                    "block size {actual} does not match expected size {expected}"
                )
            }
        }
    }
}

impl std::error::Error for MemoryMatrixError {}
