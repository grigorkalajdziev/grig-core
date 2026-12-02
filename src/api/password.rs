//! Password-hashing helpers backed by the established Argon2id algorithm.
//!
//! This API is separate from the experimental `grig_hash` construction. The PHC
//! string returned by [`hash_password`] contains its algorithm, parameters, salt,
//! and digest, and should be stored as-is.

use argon2::password_hash::{
    rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};
use argon2::Argon2;

/// Hashes a password using Argon2id and a fresh random salt.
///
/// The result is a PHC-encoded string suitable for storage. Use a unique result
/// for each account and do not log it. The library's default Argon2 parameters
/// are used; deployments should benchmark and tune these for their hardware and
/// latency/throughput requirements.
pub fn hash_password(password: &[u8]) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default().hash_password(password, &salt)?;
    Ok(hash.to_string())
}

/// Verifies a password against a PHC-encoded Argon2 password hash.
///
/// Returns `Ok(())` for a match and an error for a mismatch or malformed hash.
/// Do not treat malformed stored hashes as successful verification.
pub fn verify_password(
    password: &[u8],
    encoded_hash: &str,
) -> Result<(), argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(encoded_hash)?;
    Argon2::default().verify_password(password, &parsed_hash)
}

#[cfg(test)]
mod tests {
    use super::{hash_password, verify_password};

    #[test]
    fn creates_random_phc_argon2id_hashes_and_verifies_password() {
        let password = b"synthetic test password";
        let first = hash_password(password).unwrap();
        let second = hash_password(password).unwrap();

        assert_ne!(first, second, "each hash should use a fresh salt");
        assert!(first.starts_with("$argon2id$v=19$"));
        assert!(verify_password(password, &first).is_ok());
    }

    #[test]
    fn rejects_wrong_password() {
        let encoded = hash_password(b"synthetic test password").unwrap();
        assert!(verify_password(b"wrong password", &encoded).is_err());
    }

    #[test]
    fn rejects_malformed_hash() {
        assert!(verify_password(b"password", "not-a-phc-hash").is_err());
    }
}
