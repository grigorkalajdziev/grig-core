use std::fmt;

pub const MAX_MEMORY_BYTES: usize = 256 * 1024 * 1024;
pub const MAX_WORK_BYTES: usize = 256 * 1024 * 1024;
const BLOCK_BYTES: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    pub blocks: usize,
    pub rounds: usize,
    pub parents: usize,
}

impl Params {
    pub const fn new(blocks: usize, rounds: usize, parents: usize) -> Self {
        Self {
            blocks,
            rounds,
            parents,
        }
    }

    pub fn validate(&self) -> Result<(), ParamsError> {
        if self.blocks == 0 {
            return Err(ParamsError::ZeroBlocks);
        }
        if self.rounds == 0 {
            return Err(ParamsError::ZeroRounds);
        }
        if self.parents > 8 {
            return Err(ParamsError::TooManyParents { maximum: 8 });
        }

        let memory_bytes = self
            .blocks
            .checked_mul(BLOCK_BYTES)
            .ok_or(ParamsError::SizeOverflow)?;

        if memory_bytes > MAX_MEMORY_BYTES {
            return Err(ParamsError::MemoryTooLarge {
                maximum: MAX_MEMORY_BYTES,
            });
        }

        let work_bytes = self
            .blocks
            .checked_mul(self.rounds)
            .and_then(|operations| operations.checked_mul(self.parents.saturating_add(1)))
            .and_then(|inputs| inputs.checked_mul(BLOCK_BYTES))
            .ok_or(ParamsError::SizeOverflow)?;
        if work_bytes > MAX_WORK_BYTES {
            return Err(ParamsError::WorkTooLarge {
                maximum: MAX_WORK_BYTES,
            });
        }

        Ok(())
    }
}

impl Default for Params {
    fn default() -> Self {
        Self::new(4096, 6, 6)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamsError {
    ZeroBlocks,
    ZeroRounds,
    TooManyParents { maximum: usize },
    SizeOverflow,
    MemoryTooLarge { maximum: usize },
    WorkTooLarge { maximum: usize },
}

impl fmt::Display for ParamsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ZeroBlocks => formatter.write_str("blocks must be greater than zero"),
            Self::ZeroRounds => formatter.write_str("rounds must be greater than zero"),
            Self::TooManyParents { maximum } => {
                write!(formatter, "parents must be at most {maximum}")
            }
            Self::SizeOverflow => formatter.write_str("parameter values overflow a usize"),
            Self::MemoryTooLarge { maximum } => {
                write!(
                    formatter,
                    "requested memory exceeds the {maximum}-byte limit"
                )
            }
            Self::WorkTooLarge { maximum } => {
                write!(formatter, "requested work exceeds the {maximum}-byte limit")
            }
        }
    }
}

impl std::error::Error for ParamsError {}
