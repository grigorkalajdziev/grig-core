fn main() {
    use grig_core::v2::{grig_v2_candidate, V2Params};

    for (password, salt) in [(b"password".as_slice(), b"salt".as_slice()), (b"", b"")] {
        let digest = grig_v2_candidate(password, salt, V2Params::new(1024, 1, 2)).unwrap();
        println!("{}", hex::encode(digest));
    }
}
