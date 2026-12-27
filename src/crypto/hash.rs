use blake2::{Blake2b512, Digest};

pub fn hash(data: &[u8]) -> Vec<u8> {
    hash_parts(&[data])
}

pub fn hash_parts(parts: &[&[u8]]) -> Vec<u8> {
    let mut hasher = Blake2b512::new();
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().to_vec()
}
