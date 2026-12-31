# Grig (Cryptographic Research Prototype)

⚠️ **Grig's custom construction is experimental and MUST NOT be used in production or to protect real passwords.** It has not been independently reviewed, formally analyzed, or tested against real attackers. Passing tests and benchmarks does not establish cryptographic security.

## Project scope

This repository explores dynamic, state-dependent memory graphs and related memory-hard-function research ideas. The custom `grig_hash` API remains a research experiment. Its memory-hardness, side-channel properties, resistance to time-memory trade-offs, GPU/ASIC cost, and overall security are **not established**.

For applications that need password hashing, this crate also exposes a separate API backed by the established Argon2id implementation from RustCrypto. That API does not make the Grig construction production-ready. Use a maintained password-hashing library and obtain a security review appropriate to your deployment.

## Security-property status

| Property | Argon2id | Grig custom construction |
|---|---|---|
| Memory-hardness | Established design goal; security depends on correct implementation and configuration | Research goal; not established or independently evaluated |
| Data-dependent behavior | Argon2id uses data-independent and data-dependent addressing according to its specified mode/schedule | Experimental state-dependent graph selection; exact behavior is not a validated security property |
| Side-channel resistance | Argon2id's design includes side-channel considerations; implementation, mode, hardware, and configuration matter | Not evaluated; no side-channel resistance claim |
| Graph evolution | Not a defining Argon2id feature | Dynamic-graph experiment; no security benefit established |
| Production status | Widely reviewed standard; use a maintained implementation and appropriate parameters | **Not production-ready** |

Do not interpret the table as a claim that the custom Grig construction is comparable to Argon2id. Argon2id is specified in RFC 9106; Grig is not a standardized or reviewed password-hashing scheme.

## Argon2id password API

`api::password::hash_password` generates a fresh random salt and returns a PHC-encoded hash string containing the algorithm, parameters, salt, and digest. Store the complete string as-is. `api::password::verify_password` verifies a candidate against that stored string.

The API uses the RustCrypto Argon2 library's default Argon2id parameters. Benchmark and configure password hashing for your service's hardware and acceptable latency/throughput, rate-limit authentication attempts, protect stored hashes, and keep the dependency updated. This API is not a substitute for application-level security review.

Example:

```rust
use grig_core::api::password::{hash_password, verify_password};

let encoded = hash_password(b"synthetic example password")?;
verify_password(b"synthetic example password", &encoded)?;
# Ok::<(), argon2::password_hash::Error>(())
```

Run checks locally:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

Tests exercise hashing, fresh salts, successful verification, wrong-password rejection, and malformed-hash rejection. They do not prove cryptographic strength.

## Research implementation and benchmarks

The Grig engine, graph generator, and mixer are retained for experimentation only. Their parameters and outputs are not a stable password-hash format. Do not store or rely on `grig_hash` outputs for real credentials.

The experimental `grig_hash` functions return `Result` so invalid parameters
and reported allocation failures can be handled explicitly. Parameter
validation caps the memory matrix and estimated mixing input at 256 MiB each;
these are resource-safety limits, not security recommendations.

Criterion benchmarks measure runtime on a specific machine and configuration; they do not measure security. Re-run them on the target hardware and report the exact source revision, Rust version, OS, CPU, and parameters. The current benchmark calls `grig_hash` with its default parameters and should be labeled accordingly.

## Status

- Argon2id wrapper: convenience API around a third-party, reviewed algorithm implementation; deploy only after application-level review and parameter tuning.
- Custom Grig construction: experimental research only; not production-ready or security-audited.

For the review process and compatibility rules, see:

- [`docs/GRIG-CURRENT-SPEC.md`](docs/GRIG-CURRENT-SPEC.md)
- [`docs/SECURITY-RESEARCH-PLAN.md`](docs/SECURITY-RESEARCH-PLAN.md)
- [`docs/QUANTUM-ATTACK-MODEL.md`](docs/QUANTUM-ATTACK-MODEL.md)
- [`docs/GRIG-V2-QUANTUM-RESOURCE-ANALYSIS.md`](docs/GRIG-V2-QUANTUM-RESOURCE-ANALYSIS.md)
- [`docs/GRIG-V2-DESIGN-CHARTER.md`](docs/GRIG-V2-DESIGN-CHARTER.md)
- [`docs/GRIG-V2-DYNAMIC-GRAPH-DRAFT.md`](docs/GRIG-V2-DYNAMIC-GRAPH-DRAFT.md)
- [`docs/GRIG-V2-SPEC-CANDIDATE.md`](docs/GRIG-V2-SPEC-CANDIDATE.md)
- [`docs/GRIG-V2-KNOWN-VECTORS.md`](docs/GRIG-V2-KNOWN-VECTORS.md)
- [`docs/CLASSICAL-ATTACK-ANALYSIS.md`](docs/CLASSICAL-ATTACK-ANALYSIS.md)
- [`docs/COMPATIBILITY-POLICY.md`](docs/COMPATIBILITY-POLICY.md)
- [`SECURITY.md`](SECURITY.md)

## License

MIT
