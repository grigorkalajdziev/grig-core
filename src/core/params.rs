use std::fmt;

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

        let operations = self
            .blocks
            .checked_mul(self.rounds)
            .ok_or(ParamsError::SizeOverflow)?;
        let memory_bytes = operations
            .checked_mul(64)
            .and_then(|bytes| bytes.checked_mul(self.parents.saturating_add(1)))
            .ok_or(ParamsError::SizeOverflow)?;

        if memory_bytes > 256 * 1024 * 1024 {
            return Err(ParamsError::MemoryTooLarge {
                maximum: 256 * 1024 * 1024,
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
                    "requested memory exceeds the {maximum}-byte safety limit"
                )
            }
        }
    }
}

impl std::error::Error for ParamsError {}
