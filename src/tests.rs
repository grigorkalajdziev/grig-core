#[cfg(test)]
mod tests {
    use crate::api::hash::{grig_hash, grig_hash_with_params};
    use crate::core::engine::Engine;
    use crate::core::params::{Params, ParamsError};
    use crate::security::constant_time::secure_eq;

    #[test]
    fn deterministic_output() {
        assert_eq!(
            grig_hash(b"password", b"salt"),
            grig_hash(b"password", b"salt")
        );
    }

    #[test]
    fn known_vector() {
        let hash = grig_hash(b"password", b"salt");
        // Regression vector for the current default parameters and graph construction.
        let expected_hex = "fc1f9cb38b25a8320af3ee7f96a3e4978ea779531d052bca45d0f14fd4d9763880891d61d77a782d9199e782dbe41770035ce4a095ecf58e112f4ecf2fae749d";
        let expected = hex::decode(expected_hex).unwrap();
        assert_eq!(hash, expected);
    }

    #[test]
    fn password_and_salt_change_output() {
        let salt = b"salt";
        assert_ne!(grig_hash(b"password", salt), grig_hash(b"password1", salt));
        assert_ne!(
            grig_hash(b"password", b"salt1"),
            grig_hash(b"password", b"salt2")
        );
    }

    #[test]
    fn output_length() {
        assert_eq!(grig_hash(b"password", b"salt").len(), 64);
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
            Err(ParamsError::ZeroBlocks)
        );
    }

    #[test]
    fn rejects_zero_rounds() {
        assert_eq!(
            grig_hash_with_params(b"password", b"salt", Params::new(1, 0, 1)),
            Err(ParamsError::ZeroRounds)
        );
    }

    #[test]
    fn rejects_too_many_parents() {
        assert_eq!(
            grig_hash_with_params(b"password", b"salt", Params::new(64, 1, 9)),
            Err(ParamsError::TooManyParents { maximum: 8 })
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
        assert_eq!(grig_hash(b"", b"").len(), 64);
        let password = vec![0u8; 10_000];
        let salt = vec![1u8; 1024];
        assert_eq!(grig_hash(&password, &salt).len(), 64);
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
}
