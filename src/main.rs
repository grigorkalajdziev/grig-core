use grig_core::api::hash::grig_hash_with_params;
use grig_core::core::params::Params;

fn main() {
    let params = Params::new(16, 2, 0);

    match grig_hash_with_params(b"password123", b"salty", params) {
        Ok(hash) => println!("Grig hash: {:x?}", hash),
        Err(error) => eprintln!("Invalid parameters: {error}"),
    }
}
