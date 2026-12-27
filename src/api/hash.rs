use std::fmt;

use crate::core::{
    engine::{Engine, EngineError},
    params::{Params, ParamsError},
};

/// Runs the experimental Grig construction with its default parameters.
///
/// Returns an error if parameter validation, allocation, or execution fails.
pub fn grig_hash(password: &[u8], salt: &[u8]) -> Result<Vec<u8>, HashError> {
    let engine = Engine::new(Params::default()).map_err(HashError::Parameters)?;
    engine.run(password, salt).map_err(HashError::Execution)
}

/// Runs the experimental Grig construction with caller-supplied parameters.
///
/// Memory and estimated work are bounded by [`Params::validate`]. Returns an
/// error rather than panicking for invalid parameters or reported allocation
/// failures.
pub fn grig_hash_with_params(
    password: &[u8],
    salt: &[u8],
    params: Params,
) -> Result<Vec<u8>, HashError> {
    let engine = Engine::new(params).map_err(HashError::Parameters)?;
    engine.run(password, salt).map_err(HashError::Execution)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashError {
    Parameters(ParamsError),
    Execution(EngineError),
}

impl fmt::Display for HashError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Parameters(error) => write!(formatter, "invalid Grig parameters: {error}"),
            Self::Execution(error) => write!(formatter, "Grig execution failed: {error}"),
        }
    }
}

impl std::error::Error for HashError {}
