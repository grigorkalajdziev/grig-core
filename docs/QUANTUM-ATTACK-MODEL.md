# Quantum attack model for Grig password hashing

**Status: research plan, not a security analysis.** This document defines questions
and evidence needed to evaluate quantum-assisted password guessing. It does not
claim that Grig is quantum-resistant, memory-hard, or stronger than Argon2id.
No quantum circuit, attack implementation, or independent analysis is currently
available for Grig.

## What “quantum resistance” means here

The target is offline password guessing against a stored verifier. The attacker
has the verifier and can test candidates locally. The relevant objective is the
cost of finding a password that verifies, not protection of public-key
cryptography in general.

Shor's algorithm is not a direct attack on password hashing. Grover's algorithm
gives an idealized quadratic query reduction for unstructured search: searching
a space of size `N` takes on the order of `sqrt(N)` oracle queries rather than
`N`. This is not a free or automatic speedup for a password KDF. Each coherent
oracle query must reversibly evaluate the candidate KDF, compare its result,
and uncompute intermediate state. Circuit depth, logical qubits, error
correction, memory access, and parallelism all have costs.

An idealized query count alone is not an attack-cost estimate. It does not show
that a useful fault-tolerant machine or a practical coherent implementation
exists.

## Attacker capabilities to state explicitly

Any future analysis must define:

- Effective password candidate distribution and its entropy; do not model
  human passwords as uniformly random unless the experiment actually generates
  them that way.
- Whether each target has an independent random salt, and whether the attacker
  has one or many stored verifiers.
- Classical compute, memory capacity, memory bandwidth, and allowed wall-clock
  time.
- Quantum logical-qubit budget, gate set, logical error rate, circuit depth,
  error-correction overhead, and allowed wall-clock time.
- Whether quantum random-access memory (qRAM) is assumed. Report results both
  without qRAM and, if explored, under a specific qRAM construction and cost;
  never treat qRAM as free.
- Whether the attacker can perform parallel classical or quantum searches and
  the resource cost of that parallelism.
- The verifier and KDF construction/version available to the attacker.

Salts prevent reuse of a single precomputed table across independent targets
when chosen freshly and independently, but are public and do not add password
entropy. They do not prevent per-target guessing.

## Evaluation protocol

1. **Freeze the exact construction.** Specify byte encodings, integer widths,
   parameter limits, salt behavior, initialization, graph schedule, and output.
   The current Grig implementation is not frozen or portable enough for a
   definitive cost estimate.
2. **Measure classical baselines.** Characterize candidate throughput,
   memory use, bandwidth, and reduced-memory/time-memory trade-offs on stated
   CPUs and GPUs. Include Argon2id as a comparative baseline, not as a claim
   that the algorithms have equivalent security.
3. **Construct a reversible-oracle model.** For each candidate KDF, estimate
   the circuit needed to compute, compare, and uncompute one guess. Include
   the memory matrix and graph selection; do not count classical memory
   accesses as free coherent operations.
4. **Report quantum resource estimates.** Give logical qubits, gate counts by
   type, circuit depth, memory/qRAM assumptions, error-correction assumptions,
   and resulting wall-clock/resource estimates. Separate lower bounds,
   simulator results, and engineering projections.
5. **Account for parallel search and trade-offs.** Evaluate time-space and
   parallelism trade-offs rather than quoting Grover query complexity alone.
6. **Obtain independent review.** Have researchers experienced in quantum
   algorithms, memory-hard functions, and password security review the model,
   circuit assumptions, and conclusions.

Comparisons must use the same password distributions, salts, attacker budgets,
and success probabilities. Report defender latency and memory separately from
attacker cost. A slower implementation for legitimate users is not evidence of
greater attack cost.

## Current Grig-specific unknowns

- There is no reversible circuit or credible resource estimate for `Engine::run`.
- The dynamic graph depends on evolving state and directly indexes a
  classical-style memory matrix. The quantum cost of reproducing this schedule
  coherently, including its workspace and uncomputation, has not been analyzed.
- The current construction uses BLAKE2b-512, but the generic quantum search
  bound for a primitive does not establish a bound for the complete KDF.
- The implementation uses platform-width integers, unframed password/salt
  concatenation, and a non-versioned output. These are construction-definition
  problems; parameter tuning cannot fix them.
- No evidence shows that dynamic graph selection raises the cost of a
  quantum-assisted attack relative to Argon2id or any other baseline.

## Decision rule

Do not use “quantum-resistant,” “post-quantum,” or “stronger than Argon2id” as
claims unless a frozen construction has a transparent, reproducible resource
analysis and independent expert review. Until then, quantum resistance is an
open research question and Grig remains experimental.
