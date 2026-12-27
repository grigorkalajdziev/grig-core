# Grig security research and review plan

**Current disposition: research-only.** No item in this checklist is a claim that the custom Grig construction is secure. A completed software checklist, passing tests, reproducible benchmarks, or an internal review cannot substitute for independent cryptographic analysis.

## Gate 0 — keep unsafe claims out of use

- Keep `grig_hash` explicitly marked experimental and unsuitable for production credentials.
- Do not direct real password-storage use to the custom Grig construction. The separate Argon2id wrapper is a comparative/experimental API; applications needing password storage should use an established implementation only after deployment-specific review.
- Do not publish claims of memory-hardness, side-channel resistance, GPU/ASIC resistance, or superiority without evidence and review.

## Gate 1 — freeze a construction before analyzing it

- Review and approve a complete, unambiguous algorithm specification, including integer widths, byte encodings, parameter constraints, initialization, graph selection, scheduling, finalization, and versioning.
- For any redesigned construction, use the separate research charter in `docs/GRIG-V2-DESIGN-CHARTER.md`. Do not treat it as a specification or silently change the legacy construction.
- Decide whether the research target is the current state-dependent-address algorithm or a new design with an oblivious/physical access schedule. These are distinct constructions and need separate specifications and analysis.
- Assign an immutable construction version and publish vectors produced independently by at least two implementations.
- Define the attacker model and explicit security goals. Specify what an observer sees (addresses, cache lines, timing, scheduling, power, or other signals).

## Gate 2 — implementation and empirical evaluation

- Add independent reference code, cross-platform vectors, property tests, fuzzing, and checked-in reproducible test artifacts.
- Audit parameter validation and resource bounds at every public entry point; test malformed and adversarial inputs and allocation-failure behavior.
- Instrument and publish memory-access traces for fixed and varying inputs; characterize leakage at the stated observation granularity. Trace experiments are evidence, not proof of constant-time behavior.
- Implement benchmarked, reproducible attack baselines: parallel guessing, reduced-memory recomputation, time-memory trade-offs, GPU/ASIC-oriented mapping, and graph/state prediction where applicable. Publish code, hardware, compiler, parameters, and methodology.
- Define and evaluate a quantum-assisted guessing model, including reversible KDF-oracle costs, logical qubits, circuit depth, error correction, and explicit qRAM assumptions. See `docs/QUANTUM-ATTACK-MODEL.md`; Grover query counts alone are insufficient evidence.
- Compare against appropriate established constructions under matched resource budgets. Runtime alone is not a security metric.
- Record the classical attacker methodology in `docs/CLASSICAL-ATTACK-ANALYSIS.md`; include memory, bandwidth, parallelism, reduced-memory attempts, and GPU/accelerator scope.

## Gate 3 — independent cryptographic review

- Commission qualified reviewers with relevant expertise in password hashing, memory-hard functions, side channels, and hardware attacks.
- Provide the frozen specification, reference implementation, attack code, trace datasets, and intended deployment model.
- Resolve findings publicly, version any design changes, and have reviewers evaluate the final version rather than an earlier draft.
- Treat a review as scoped evidence, not an absolute guarantee; record assumptions, limitations, and residual risks.

## Gate 4 — production decision (not currently met)

Production consideration requires, at minimum, a frozen interoperable construction, credible independent analysis, reproducible attack evaluation, explicit compatibility and migration policy, safe parameter policy, dependency and release process, vulnerability reporting process, and operational guidance. Even then, suitability depends on deployment-specific review. Until these gates are independently satisfied, the custom construction remains research-only.

## Repository gates completed

- The public `Engine::new` entry point now requires parameter validation.
- Compatibility rules are recorded in `docs/COMPATIBILITY-POLICY.md`.
- Vulnerability reporting is documented in `SECURITY.md`.
- Algorithm vectors and benchmarks remain explicitly research-only.
- A quantum-assisted password-guessing threat model and evaluation protocol are recorded in `docs/QUANTUM-ATTACK-MODEL.md`.

## Current known questions requiring analysis

- Concatenated variable-length password and salt inputs are not length-framed.
- `usize`-width integer encodings make the behavior architecture-dependent.
- Graph selection uses modulo reduction, permits duplicate/future/current indices, and has no access-obfuscation layer.
- The matrix starts as all-zero blocks; characterize what this means for dependency coverage and attack costs.
- Parameter values are not explicitly encoded into initialization/finalization.
- No formal memory-hardness argument, side-channel analysis, optimized attack study, or independent review is available.
- No reversible quantum attack circuit, quantum resource estimate, or independent quantum-cryptanalysis review is available.
