# Grig v2 research design charter

**Status: design constraints, not an algorithm specification.** This charter
does not define a password hash, recommend deployment parameters, or establish
security. Grig v2 is a research direction only. No v2 algorithm should be
implemented or advertised as secure until its construction is completely
specified and independently analyzed.

## Purpose

Investigate whether a new memory-hard password KDF can increase the cost of
offline password guessing under explicitly bounded classical and quantum
attacker resources, compared with established password KDFs at matched
defender-side latency and memory.

“Stronger” is not a standalone metric. A result must state the password
distribution, attacker capabilities, success probability, defender budget,
and measured or estimated attacker resources. The current goal is a testable
research hypothesis, not a promised improvement over Argon2id.

## Scope and separation

- Treat v2 as a new construction with a new specification, identifier, and
  independent test vectors.
- Keep the existing Grig implementation as a legacy research prototype. Do not
  silently change its output or imply that a v2 design retroactively validates
  it.
- The target is offline password guessing against a stored verifier. Online
  rate limits, account recovery, credential reuse, and application security
  remain separate concerns.
- Password hashing slows guesses; it cannot add entropy to a weak password or
  guarantee that an account will never be compromised.

## Required design decisions

The v2 specification must explicitly resolve, rather than leave implicit:

1. **Attacker model:** password candidate distribution; number of targets;
   classical compute, memory and bandwidth; quantum logical qubits, circuit
   depth, error correction, parallelism, and qRAM assumptions.
2. **Access-pattern goal:** whether memory addresses are intentionally
   data-dependent or data-independent, what observers can see, and what
   leakage is in or out of scope. Dynamic graph evolution alone is not a
   side-channel defense.
3. **Construction:** primitives and domains; initialization; memory filling;
   dependency schedule; finalization; parallelism; parameter constraints; and
   failure behavior.
4. **Canonical encoding:** fixed-width integer representation, explicit
   endianness, unambiguous length-framed inputs, domain separation, version,
   salt, parameters, and output encoding.
5. **Resource policy:** defender latency and memory targets, supported
   hardware, upper bounds, and denial-of-service considerations. Defaults must
   be calibrated and versioned, not selected from a single developer machine.
6. **Compatibility:** immutable version identifier, serialization format,
   known-answer vectors, and migration policy. A construction change creates a
   new version.

The first architecture candidate is a dynamic state-dependent graph, recorded
in [`GRIG-V2-DYNAMIC-GRAPH-DRAFT.md`](GRIG-V2-DYNAMIC-GRAPH-DRAFT.md). This is
the selected research direction, not a validated design. The byte-exact
candidate attempt is recorded in
[`GRIG-V2-SPEC-CANDIDATE.md`](GRIG-V2-SPEC-CANDIDATE.md). Its research threat
model assumes an observer can obtain an effective-address trace; this does not
claim such observation is harmless or universally available. Data-independent
access or an oblivious access layer remain alternatives for a separate
candidate and would require separate specifications and analysis.

## Evidence required before implementation claims

Before calling a candidate “stronger” than a baseline, the research record must
include:

- A complete, byte-exact specification and a small independent reference
  implementation.
- Matching vectors from at least two independently written implementations.
- Record candidate vectors in `docs/GRIG-V2-KNOWN-VECTORS.md` and retain the
  source commands and implementations used to reproduce them.
- Cross-platform tests for encoding, parameters, and reproducibility.
- Classical cost analysis covering parallel guessing, reduced-memory
  recomputation, time-memory trade-offs, GPU mapping, and memory bandwidth.
- Quantum resource estimates that account for reversible evaluation,
  comparison, uncomputation, logical qubits, circuit depth, error correction,
  and explicit qRAM construction/cost assumptions. Grover query counts alone
  do not satisfy this requirement.
- Comparisons against established KDFs at matched defender latency, memory,
  password distributions, and attacker success probability.
- Independent review by cryptographers with relevant password-hashing,
  memory-hard-function, side-channel, and quantum-algorithm expertise.

Tests, benchmarks, and resource estimates support review; none alone proves
memory-hardness, side-channel resistance, or security against future attackers.

## Current status

One v2 architecture direction has been selected for exploration, but no v2
algorithm or byte-level specification exists. There is no implementation,
attack result, or independent review. The quantum model in
[`QUANTUM-ATTACK-MODEL.md`](QUANTUM-ATTACK-MODEL.md) describes the evaluation
questions, not evidence that Grig resists quantum attacks. Keep all Grig code
research-only.
