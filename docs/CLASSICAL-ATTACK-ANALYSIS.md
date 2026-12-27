# Grig v2 classical attack analysis plan

**Status: methodology for research measurement, not a security result.**
These experiments do not prove that Grig v2 is memory-hard or stronger than
any established password KDF.

## Purpose

Measure the candidate's defender runtime and memory use, then compare its
cost with an established password KDF under matched policy and hardware.
The analysis must cover optimized parallel guessing, bandwidth, reduced-memory
trade-offs, and graph predictability.

## Required reported environment

Every run must record:

- source revision and candidate specification hash;
- operating system and kernel;
- CPU model, core count, clocks, cache sizes, and NUMA topology;
- RAM size and bandwidth if available;
- Rust and LLVM versions;
- compiler flags, optimization profile, and any CPU feature flags;
- benchmark date, load state, and number of repetitions;
- password-candidate distribution and salt policy.

Do not report a benchmark as a portable result or use the developer's laptop
as a calibrated attacker or defender estimate.

## Minimum comparisons

Run the same synthetic password batch through:

1. Grig v2 candidate parameters from `V2Params`;
2. Argon2id under a documented parameter set;
3. scrypt or another established memory-hard baseline, if available;
4. a reduced-memory version of Grig v2, if it can be constructed exactly.

The result must compare:

- median and tail runtime;
- bytes allocated and peak resident memory;
- peak memory bandwidth or cache misses;
- guesses per second per core;
- guesses per second per watt if measured;
- parallel and single-core scaling;
- success probability for the stated candidate distribution.

Matching defender runtime alone is not a matching security budget. Report
memory and bandwidth separately.

## Parallel guessing protocol

For CPU measurements:

1. Predefine a deterministic candidate batch.
2. Predefine independent random salts or, if comparing one salt, state this
   explicitly.
3. Run isolated serial, 1-core, 2-core, and multi-core batches.
4. Record complete wall time and per-thread tails.
5. Account for allocator reuse and ensure each guess uses the intended salt
   and parameters.
6. Repeat under fixed and shared-memory-limited runs.

Do not optimize a candidate to accept a batch internally unless the same
optimization is implemented and reported for every baseline. Batch
optimization is an attacker strategy and must be measured separately.

## Memory-tradeoff analysis

The candidate stores two logical layers of 64-byte blocks and derives
state-dependent parents. The analysis must attempt to answer:

- how many blocks must remain available to reproduce a prior layer;
- whether recomputation can reduce memory per guess;
- the best known time-memory trade-off;
- whether dependencies allow cheap graph prediction or partial replay;
- whether extra computation or bandwidth can beat the straightforward CPU
   implementation;
- how the address trace changes candidate ranking or recovery.

Reduced-memory implementations must reproduce the exact output. An optimized
recommputation that skips the specification's memory writes but produces the
same output is a valid attack result and must publish its algorithm.

## GPU and accelerator baseline

Do not claim ASIC resistance from a CPU benchmark. A GPU or accelerator report
must include:

- kernel structure and occupancy;
- register and shared-memory use;
- global memory transactions;
- branch/divergence behavior;
- host transfers;
- batch size and per-GPU throughput;
- power and hardware cost if available.

No GPU result exists in this repository yet.

## Address-trace analysis

Address observations are in scope for the dynamic-graph candidate:

- instrument logical parent reads and writes;
- compare exact and cache-line/page-level reductions;
- test whether traces rank synthetic candidates;
- compare training and test sets;
- publish negative and positive results;
- do not claim a physical DRAM observation from effective-address simulation.

## Interpretation rules

Passing tests and lower benchmark latency do not establish security.
“Stronger” requires an explicit metric, comparable budgets, uncertainty,
replication, and independent review. Until a formal and empirical analysis
is published, this candidate remains experimental.

## Initial local baseline

The following numbers are from one sandbox run on 2026-12-27. They are
defender-side Rust timings, not attacker throughput, hardware-cost estimates,
memory-tradeoff lower bounds, or security measurements.

Environment:

```text
rustc 1.100.1
Linux 6.12.121-adc.1
AMD EPYC 9V74 80-Core Processor
1 socket, 1 reported core in the benchmark environment
L1d 32 KiB, L2 1 MiB, L3 32 MiB
```

Criterion optimized-build results:

```text
legacy grig_hash (4096 blocks, 6 rounds, 6 parents)
28.196 ms to 28.483 ms

v2 candidate (1024 blocks, 1 round, 2 parents)
1.6088 ms to 1.6160 ms

v2 candidate (4096 blocks, 6 rounds, 6 parents)
40.673 ms to 41.074 ms
```

Re-run on each target platform and keep this baseline separate from a
claim of classical or quantum attack resistance. The comparison between
legacy and v2 is particularly unsuitable for security conclusions because
the constructions and parameters differ and the benchmark includes Rust
reference implementation costs rather than a verified optimized attacker
implementation.
