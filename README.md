# Grig (Research Prototype)

⚠️ **WARNING:**  
This is a research prototype and MUST NOT be used in production systems.  
It has NOT been cryptographically reviewed, formally analyzed, or tested against real attackers.

---

## Overview

Grig is an experimental framework for a next-generation **memory-hard function (MHF)** designed for password hashing.

It explores a novel direction:
- Dynamic, state-dependent memory graphs
- Hidden logical dependencies
- Reduced observable memory access leakage

Modern designs like Argon2id provide strong security, but a fundamental tension remains:

> Data-dependent access (strong hardness) vs. data-independent access (side-channel safety)

Grig attempts to partially decouple these properties.

---

## Threat Model

Grig assumes an adversary with:

- Full knowledge of the algorithm
- Ability to perform offline password guessing
- Access to GPU / ASIC acceleration
- Capability to observe memory access patterns (side-channel attacker)

Out of scope:

- Physical attacks
- Fault injection
- Microarchitectural exploits (e.g. speculative execution)

---

## Design Goals

- Strong memory hardness
- Dynamic dependency evolution
- Reduced observable leakage
- Resistance to GPU / ASIC optimizations
- Mitigation of time-memory tradeoffs (TMTO)

---

## Architecture

The computation is modeled as a dynamic directed graph:

G = (V, E)

Where:
- V = memory blocks
- E = cryptographic dependencies

Graph evolution:

G(t+1) = F(G(t), S(t))

---

## Core Components

- **Memory Block** – Fixed-size memory unit
- **State** – Internal evolving cryptographic state
- **Graph** – Generates dynamic dependencies
- **Mixer** – Combines parent blocks + state
- **Permutation Layer** – Obfuscates observable memory access patterns

---

## Algorithm (Simplified)

S0 = H(password || salt || params)

for t in rounds:
parents = Graph.select(S_t)
block = Mixer(parents, S_t)
memory[i] = block
S_t+1 = update(S_t, block)

output = Finalize(S)

## Key Idea

Grig separates:

- Logical dependency graph (hidden)
- Physical memory access pattern (observable)

Goal:

> Preserve memory hardness while reducing leakage from access patterns

---

## Comparison

| Property | Argon2id | Grig |
|--------|--------|------|
| Memory-hard | ✅ | Research goal; not established |
| Data-dependent | Partial | Experimental |
| Side-channel resistance | Implementation-dependent | Not evaluated |
| Graph evolution | Static | Dynamic experiment |

## Performance Benchmarks

A Criterion.rs benchmark was run on Windows using the `grig_hash` API with its default parameters: **4096 blocks, 6 rounds, and 6 parents**. The benchmark source's old label incorrectly said “1024 blocks, 3 rounds”; this run does not measure that configuration.

### Latest reported run

| Metric | Result |
| :--- | :--- |
| Estimate | 50.038 ms per call |
| Reported interval | 49.763–50.320 ms |
| Samples | 50 |
| Outliers | 1 high mild outlier |

These are results from one user's Windows machine. Hardware, OS version, and Rust compiler version were not included in the output, so the numbers should not be treated as portable or directly comparable with prior snapshots. Run `cargo bench --bench grig_bench` on the target machine to reproduce and compare locally. Benchmark speed does not establish cryptographic strength, memory hardness, or resistance to optimized attacks.

*Criterion used its Plotters backend because Gnuplot was not installed; this does not affect the timing measurement.*

---

## Repository Structure

gr ig/
├── grig-core/ # Core Rust hashing implementation
├── benchmarks/ # Performance evaluation (planned)
├── tests/ # Test suite (planned)
└── documentation/ # Specs, research drafts

---

## Implementation

- Language: Rust
- Goal: Safety + performance
- Future: Potential low-level optimization in C

---

## Status

🚧 Early-stage research prototype  
🧪 Not security-audited  
📚 Intended for experimentation and exploration

---

## License

MIT
