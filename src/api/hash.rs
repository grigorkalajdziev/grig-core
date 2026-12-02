use crate::core::{engine::Engine, params::Params};

pub fn grig_hash(password: &[u8], salt: &[u8]) -> Vec<u8> {
    let engine = Engine::try_new(Params::default()).expect("default Grig parameters must be valid");
    engine.run(password, salt)
}

pub fn grig_hash_with_params(
    password: &[u8],
    salt: &[u8],
    params: Params,
) -> Result<Vec<u8>, crate::core::params::ParamsError> {
    let engine = Engine::try_new(params)?;
    Ok(engine.run(password, salt))
}
