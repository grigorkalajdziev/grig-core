//! Research reference implementation for the Grig v2 dynamic-graph candidate.
//!
//! This module follows `docs/GRIG-V2-SPEC-CANDIDATE.md`. It is not
//! implemented as a stable password-hash format and must not protect
//! passwords or secrets.

use blake2::{Blake2b512, Digest};
use std::fmt;

pub const VERSION: &str = "grig-v2-dynamic-graph-candidate";
pub const FORMAT_VERSION: &str = "v2-candidate-1";
pub const BLOCK_BYTES: usize = 64;
pub const MAX_MEMORY_BYTES: usize = 256 * 1024 * 1024;
pub const MAX_WORK_BYTES: usize = 1024 * 1024 * 1024;
pub const MAX_PASSWORD_BYTES: usize = 1024 * 1024;
pub const MAX_SALT_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2Params {
    pub blocks: u32,
    pub rounds: u32,
    pub parents: u32,
}

impl V2Params {
    pub const fn new(blocks: u32, rounds: u32, parents: u32) -> Self {
        Self {
            blocks,
            rounds,
            parents,
        }
    }

    pub fn validate(&self) -> Result<(), V2Error> {
        if self.blocks < 1024 || self.blocks > 65536 || !self.blocks.is_power_of_two() {
            return Err(V2Error::InvalidBlocks {
                minimum: 1024,
                maximum: 65536,
            });
        }
        if !(1..=64).contains(&self.rounds) {
            return Err(V2Error::InvalidRounds { maximum: 64 });
        }
        if !(1..=8).contains(&self.parents) {
            return Err(V2Error::InvalidParents { maximum: 8 });
        }

        let blocks = u64::from(self.blocks);
        let memory_bytes = blocks
            .checked_mul(2)
            .and_then(|layers| layers.checked_mul(BLOCK_BYTES as u64))
            .ok_or(V2Error::SizeOverflow)?;
        if memory_bytes > MAX_MEMORY_BYTES as u64 {
            return Err(V2Error::MemoryLimit {
                maximum: MAX_MEMORY_BYTES,
            });
        }

        let work_bytes = blocks
            .checked_mul(u64::from(self.rounds))
            .and_then(|operations| operations.checked_mul(u64::from(self.parents)))
            .and_then(|inputs| inputs.checked_mul(BLOCK_BYTES as u64))
            .ok_or(V2Error::SizeOverflow)?;
        if work_bytes > MAX_WORK_BYTES as u64 {
            return Err(V2Error::WorkLimit {
                maximum: MAX_WORK_BYTES,
            });
        }

        Ok(())
    }

    fn encode(&self) -> [u8; 12] {
        let mut result = [0u8; 12];
        result[0..4].copy_from_slice(&self.blocks.to_le_bytes());
        result[4..8].copy_from_slice(&self.rounds.to_le_bytes());
        result[8..12].copy_from_slice(&self.parents.to_le_bytes());
        result
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V2Error {
    InvalidBlocks { minimum: u32, maximum: u32 },
    InvalidRounds { maximum: u32 },
    InvalidParents { maximum: u32 },
    PasswordTooLong { maximum: usize },
    SaltTooLong { maximum: usize },
    SizeOverflow,
    MemoryLimit { maximum: usize },
    WorkLimit { maximum: usize },
    AllocationFailed,
}

impl fmt::Display for V2Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidBlocks { minimum, maximum } => write!(
                formatter,
                "blocks must be a power of two between {minimum} and {maximum}"
            ),
            Self::InvalidRounds { maximum } => {
                write!(formatter, "rounds must be between 1 and {maximum}")
            }
            Self::InvalidParents { maximum } => {
                write!(formatter, "parents must be between 1 and {maximum}")
            }
            Self::PasswordTooLong { maximum } => {
                write!(formatter, "password exceeds {maximum} bytes")
            }
            Self::SaltTooLong { maximum } => {
                write!(formatter, "salt exceeds {maximum} bytes")
            }
            Self::SizeOverflow => formatter.write_str("v2 parameter or input size overflow"),
            Self::MemoryLimit { maximum } => {
                write!(formatter, "memory limit of {maximum} bytes exceeded")
            }
            Self::WorkLimit { maximum } => {
                write!(formatter, "work limit of {maximum} bytes exceeded")
            }
            Self::AllocationFailed => formatter.write_str("failed to allocate v2 memory"),
        }
    }
}

impl std::error::Error for V2Error {}

fn blake512(parts: &[&[u8]]) -> [u8; BLOCK_BYTES] {
    let mut hasher = Blake2b512::new();
    for part in parts {
        hasher.update(part);
    }
    let digest = hasher.finalize();
    let mut result = [0u8; BLOCK_BYTES];
    result.copy_from_slice(&digest);
    result
}

fn frame_u64(value: usize) -> [u8; 8] {
    (value as u64).to_le_bytes()
}

fn selected_parents(
    state: &[u8; BLOCK_BYTES],
    round: u32,
    index: u32,
    blocks: u32,
    parents: u32,
) -> Result<Vec<u32>, V2Error> {
    let mut result = Vec::new();
    result
        .try_reserve_exact(parents as usize)
        .map_err(|_| V2Error::AllocationFailed)?;
    let mut seen = [false; 65536];
    let mut counter = 0u32;

    while result.len() < parents as usize {
        let graph = blake512(&[
            b"grig-v2-graph\0",
            state,
            &round.to_le_bytes(),
            &index.to_le_bytes(),
            &counter.to_le_bytes(),
        ]);
        counter = counter.checked_add(1).ok_or(V2Error::SizeOverflow)?;

        for chunk in graph.as_chunks::<4>().0 {
            let candidate = u32::from_le_bytes(*chunk) & (blocks - 1);
            if !seen[candidate as usize] {
                seen[candidate as usize] = true;
                result.push(candidate);
                if result.len() == parents as usize {
                    break;
                }
            }
        }
    }
    Ok(result)
}

pub fn grig_v2_candidate(
    password: &[u8],
    salt: &[u8],
    params: V2Params,
) -> Result<[u8; BLOCK_BYTES], V2Error> {
    params.validate()?;
    if password.len() > MAX_PASSWORD_BYTES {
        return Err(V2Error::PasswordTooLong {
            maximum: MAX_PASSWORD_BYTES,
        });
    }
    if salt.len() > MAX_SALT_BYTES {
        return Err(V2Error::SaltTooLong {
            maximum: MAX_SALT_BYTES,
        });
    }

    let params_bytes = params.encode();
    let password_len = frame_u64(password.len());
    let salt_len = frame_u64(salt.len());
    let mut state = blake512(&[
        b"grig-v2-init-state\0",
        &params_bytes,
        &password_len,
        password,
        &salt_len,
        salt,
    ]);

    let block_count = params.blocks as usize;
    let mut prev = Vec::new();
    prev.try_reserve_exact(block_count)
        .map_err(|_| V2Error::AllocationFailed)?;
    for index in 0..params.blocks {
        let block = blake512(&[
            b"grig-v2-init-block\0",
            &state,
            &params_bytes,
            &index.to_le_bytes(),
        ]);
        prev.push(block);
    }

    let mut next = Vec::new();
    next.try_reserve_exact(block_count)
        .map_err(|_| V2Error::AllocationFailed)?;
    next.resize(block_count, [0u8; BLOCK_BYTES]);

    for round in 0..params.rounds {
        for index in 0..params.blocks {
            let parent_indices =
                selected_parents(&state, round, index, params.blocks, params.parents)?;

            let mut mixer = Vec::new();
            let expected =
                64 + 4 + 4 + 12 + 4 + params.parents as usize * BLOCK_BYTES + BLOCK_BYTES;
            mixer
                .try_reserve_exact(expected)
                .map_err(|_| V2Error::AllocationFailed)?;
            mixer.extend_from_slice(b"grig-v2-mix\0");
            mixer.extend_from_slice(&round.to_le_bytes());
            mixer.extend_from_slice(&index.to_le_bytes());
            mixer.extend_from_slice(&params_bytes);
            mixer.extend_from_slice(&params.parents.to_le_bytes());
            for parent in parent_indices {
                mixer.extend_from_slice(&prev[parent as usize]);
            }
            mixer.extend_from_slice(&state);
            next[index as usize] = blake512(&[&mixer]);

            state = blake512(&[
                b"grig-v2-state\0",
                &state,
                &next[index as usize],
                &round.to_le_bytes(),
                &index.to_le_bytes(),
                &params_bytes,
            ]);
        }
        std::mem::swap(&mut prev, &mut next);
        next.fill([0u8; BLOCK_BYTES]);
    }

    let mut final_input = Vec::new();
    let base_final_size =
        64 + VERSION.len() + 1 + 4 + 4 + 4 + BLOCK_BYTES + block_count * BLOCK_BYTES;
    final_input
        .try_reserve_exact(base_final_size)
        .map_err(|_| V2Error::AllocationFailed)?;
    final_input.extend_from_slice(b"grig-v2-final\0");
    final_input.extend_from_slice(VERSION.as_bytes());
    final_input.push(0);
    final_input.extend_from_slice(&params.rounds.to_le_bytes());
    final_input.extend_from_slice(&params.blocks.to_le_bytes());
    final_input.extend_from_slice(&params.parents.to_le_bytes());
    final_input.extend_from_slice(&state);
    for block in &prev {
        final_input.extend_from_slice(block);
    }

    Ok(blake512(&[&final_input]))
}

#[cfg(test)]
mod tests {
    use super::{grig_v2_candidate, V2Params};

    #[test]
    fn known_vector_password_salt() {
        let digest = grig_v2_candidate(b"password", b"salt", V2Params::new(1024, 1, 2)).unwrap();
        assert_eq!(
            hex::encode(digest),
            "e61da70a34973f8503b9537eb82c00dccbb09ef318612d467cf2bbbdc1f8b0c115abd4b8fcfd50f0574297fa82e644b1d2b0ec18f3192ea4fb873d76f9c073cf"
        );
    }

    #[test]
    fn known_vector_empty_inputs() {
        let digest = grig_v2_candidate(b"", b"", V2Params::new(1024, 1, 2)).unwrap();
        assert_eq!(
            hex::encode(digest),
            "781a04cf2f2f4ea285aa2625689758e964f1f03d92be86fcd00bbd44225000b5cb2ffc6e2708baacd9417630aab4c925b3203bb5bca0510396b54da2f27df8af"
        );
    }

    #[test]
    fn password_and_salt_change_vector() {
        let params = V2Params::new(1024, 1, 2);
        assert_ne!(
            grig_v2_candidate(b"password", b"salt", params).unwrap(),
            grig_v2_candidate(b"password1", b"salt", params).unwrap()
        );
        assert_ne!(
            grig_v2_candidate(b"password", b"salt", params).unwrap(),
            grig_v2_candidate(b"password", b"salt1", params).unwrap()
        );
    }

    #[test]
    fn rejects_invalid_resource_parameters() {
        assert!(V2Params::new(1000, 1, 2).validate().is_err());
        assert!(V2Params::new(1024, 0, 2).validate().is_err());
        assert!(V2Params::new(1024, 1, 9).validate().is_err());
    }
}
