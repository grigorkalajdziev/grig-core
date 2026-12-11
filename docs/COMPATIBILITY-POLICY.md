# Grig compatibility and migration policy

**Status: research policy.** This policy does not constitute a production
compatibility guarantee for the custom Grig construction.

## Current research format

`grig_hash` and `grig_hash_with_params` are not a stable serialized format.
Their byte output carries no algorithm version, salt, or parameter metadata.
The implementation can change without a major-version guarantee until a
construction freeze is published and independently reviewed.

Do not store `grig_hash` output as an interoperable verifier or rely on it
for password verification. Use the separate Argon2id PHC-string API for
password-verification experiments.

## Required freeze before compatibility promises

Before any compatibility claim:

1. Publish an immutable construction version and a complete byte-level
   specification.
2. Publish at least two independent implementation vectors for every supported
   parameter class.
3. Define integer widths and eliminate architecture-dependent encodings.
4. Define length framing and a canonical parameter/initialization encoding.
5. Document supported Rust/platform combinations and compiler requirements.
6. Publish migration, rollback, deprecation, and verification procedures.
7. Obtain and address the scoped independent cryptographic review.

## Versioned result format

A future format should be self-describing and include at least:

- construction identifier and version;
- encoded parameter values;
- salt length and salt;
- digest length and digest;
- an explicit endianness/encoding profile.

The format must be authenticated in application storage and changed through
a documented migration process. A format version change must not silently
reuse existing credentials.
