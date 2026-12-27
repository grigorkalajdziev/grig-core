use crate::crypto::hash;

pub struct State {
    value: Vec<u8>,
}

impl State {
    pub fn new(password: &[u8], salt: &[u8]) -> Self {
        Self {
            value: hash::hash_parts(&[password, salt]),
        }
    }

    pub fn update(&mut self, block: &[u8], index: usize) {
        let index = index.to_le_bytes();
        self.value = hash::hash_parts(&[&self.value, block, &index]);
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.value
    }
}
