# Security policy

## Supported status

The custom `grig_hash` construction is an experimental cryptographic research
implementation. It is not production-ready and must not be used to protect
real passwords, credentials, or other secrets.

The separate `api::password` API uses the maintained RustCrypto Argon2
implementation and Argon2id. Applications using that API must still tune
parameters for their deployment and perform application-level security review.

## Reporting vulnerabilities

Please report suspected vulnerabilities through GitHub Security Advisories:

https://github.com/grigorkalajdziev/grig-core/security/advisories/new

Include:

- affected component and source revision;
- reproduction steps or a minimal test;
- platform, Rust version, parameters, and relevant configuration;
- impact assessment and proposed mitigation;
- whether the issue affects the experimental Grig construction or Argon2id wrapper.

Do not publish an unpatched, exploitable secret-handling or authentication
issue in a public issue or pull request.

## Review limitations

Passing unit tests, benchmarks, formatting, or CI checks does not establish
that Grig is memory-hard, side-channel resistant, or resistant to GPU/ASIC
or time-memory trade-off attacks. Independent cryptographic review is required
before any production-readiness claim.
