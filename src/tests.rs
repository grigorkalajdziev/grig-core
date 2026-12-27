#[cfg(test)]
mod tests {
    use crate::api::hash::{grig_hash, grig_hash_with_params, HashError};
    use crate::core::engine::Engine;
    use crate::core::params::{Params, ParamsError, MAX_MEMORY_BYTES, MAX_WORK_BYTES};
    use crate::graph::generator::{GraphError, GraphGenerator};
    use crate::memory::matrix::{MemoryMatrix, MemoryMatrixError};
    use crate::security::constant_time::secure_eq;

    #[test]
    fn deterministic_output() {
        assert_eq!(
            grig_hash(b"password", b"salt").unwrap(),
            grig_hash(b"password", b"salt").unwrap()
        );
    }

    #[test]
    fn known_vector() {
        let hash = grig_hash(b"password", b"salt").unwrap();
        // Regression vector for the current default parameters and graph construction.
        let expected_hex = "fc1f9cb38b25a8320af3ee7f96a3e4978ea779531d052bca45d0f14fd4d9763880891d61d77a782d9199e782dbe41770035ce4a095ecf58e112f4ecf2fae749d";
        let expected = hex::decode(expected_hex).unwrap();
        assert_eq!(hash, expected);
    }

    #[test]
    fn password_and_salt_change_output() {
        let salt = b"salt";
        assert_ne!(
            grig_hash(b"password", salt).unwrap(),
            grig_hash(b"password1", salt).unwrap()
        );
        assert_ne!(
            grig_hash(b"password", b"salt1").unwrap(),
            grig_hash(b"password", b"salt2").unwrap()
        );
    }

    #[test]
    fn output_length() {
        assert_eq!(grig_hash(b"password", b"salt").unwrap().len(), 64);
    }

    #[test]
    fn parameter_changes_output() {
        let p1 = Params::new(512, 2, 4);
        let p2 = Params::new(4096, 6, 6);
        let h1 = grig_hash_with_params(b"password", b"salt", p1).unwrap();
        let h2 = grig_hash_with_params(b"password", b"salt", p2).unwrap();
        assert_ne!(h1, h2);
    }

    #[test]
    fn rejects_zero_blocks() {
        assert_eq!(
            grig_hash_with_params(b"password", b"salt", Params::new(0, 1, 1)),
            Err(HashError::Parameters(ParamsError::ZeroBlocks))
        );
    }

    #[test]
    fn rejects_zero_rounds() {
        assert_eq!(
            grig_hash_with_params(b"password", b"salt", Params::new(1, 0, 1)),
            Err(HashError::Parameters(ParamsError::ZeroRounds))
        );
    }

    #[test]
    fn rejects_too_many_parents() {
        assert_eq!(
            grig_hash_with_params(b"password", b"salt", Params::new(64, 1, 9)),
            Err(HashError::Parameters(ParamsError::TooManyParents {
                maximum: 8
            }))
        );
    }

    #[test]
    fn engine_constructor_rejects_unvalidated_parameters() {
        assert_eq!(
            Engine::new(Params::new(0, 1, 1)).err(),
            Some(ParamsError::ZeroBlocks)
        );
        assert_eq!(
            Engine::new(Params::new(64, 1, 9)).err(),
            Some(ParamsError::TooManyParents { maximum: 8 })
        );
    }

    #[test]
    fn rejects_checked_arithmetic_overflow() {
        let params = Params::new(usize::MAX, usize::MAX, 8);
        assert_eq!(params.validate(), Err(ParamsError::SizeOverflow));
    }

    #[test]
    fn constant_time_eq() {
        assert!(secure_eq(b"same_data", b"same_data"));
        assert!(!secure_eq(b"same_data", b"different"));
    }

    #[test]
    fn empty_and_long_inputs() {
        assert_eq!(grig_hash(b"", b"").unwrap().len(), 64);
        let password = vec![0u8; 10_000];
        let salt = vec![1u8; 1024];
        assert_eq!(grig_hash(&password, &salt).unwrap().len(), 64);
    }

    #[test]
    fn large_memory_runs() {
        let params = Params::new(4096, 6, 6);
        assert_eq!(
            grig_hash_with_params(b"password", b"salt", params)
                .unwrap()
                .len(),
            64
        );
    }

    #[test]
    fn rejects_memory_and_work_limits() {
        let too_much_memory = Params::new(MAX_MEMORY_BYTES / 64 + 1, 1, 0);
        assert_eq!(
            too_much_memory.validate(),
            Err(ParamsError::MemoryTooLarge {
                maximum: MAX_MEMORY_BYTES
            })
        );

        let too_much_work = Params::new(1, MAX_WORK_BYTES / (2 * 64) + 1, 1);
        assert_eq!(
            too_much_work.validate(),
            Err(ParamsError::WorkTooLarge {
                maximum: MAX_WORK_BYTES
            })
        );
    }

    #[test]
    fn graph_selector_rejects_invalid_indices() {
        let graph = GraphGenerator { parents: 2 };
        assert_eq!(graph.select(0, 0, b"state", 0), Err(GraphError::EmptyGraph));
        assert_eq!(
            graph.select(0, 2, b"state", 2),
            Err(GraphError::IndexOutOfBounds { index: 2, total: 2 })
        );
        assert_eq!(
            GraphGenerator { parents: 9 }.select(0, 0, b"state", 2),
            Err(GraphError::TooManyParents { maximum: 8 })
        );
    }

    #[test]
    fn memory_matrix_checks_sizes_and_indices() {
        assert_eq!(
            MemoryMatrix::try_new(usize::MAX, 64).err(),
            Some(MemoryMatrixError::SizeOverflow)
        );
        let mut matrix = MemoryMatrix::try_new(2, 4).unwrap();
        assert_eq!(
            matrix.get(2),
            Err(MemoryMatrixError::IndexOutOfBounds {
                index: 2,
                blocks: 2
            })
        );
        assert_eq!(
            matrix.set(0, &[1, 2]),
            Err(MemoryMatrixError::BlockSizeMismatch {
                expected: 4,
                actual: 2
            })
        );
        matrix.set(1, &[1, 2, 3, 4]).unwrap();
        assert_eq!(matrix.get(1).unwrap(), &[1, 2, 3, 4]);
    }
}
