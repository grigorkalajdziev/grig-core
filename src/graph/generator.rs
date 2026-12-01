use crate::crypto::hash::hash;

pub struct GraphGenerator {
    pub parents: usize,
}

impl GraphGenerator {
    pub fn select(
        &self,
        round: usize,
        index: usize,
        state: &[u8],
        total: usize,
    ) -> Vec<usize> {
        debug_assert!(total > 0);

        let mut seed = Vec::with_capacity(state.len() + 24);
        seed.extend_from_slice(state);
        seed.extend_from_slice(&round.to_le_bytes());
        seed.extend_from_slice(&index.to_le_bytes());

        let h = hash(&seed);
        let mut result = Vec::with_capacity(self.parents.saturating_add(1));

        for i in 0..self.parents.min(h.len() / 8) {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&h[i * 8..(i + 1) * 8]);
            result.push((u64::from_le_bytes(bytes) as usize) % total);
        }

        if index > 0 {
            result.push(index - 1);
        }

        result
    }
}
