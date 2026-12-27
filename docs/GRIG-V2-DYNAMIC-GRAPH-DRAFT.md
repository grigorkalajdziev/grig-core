# Grig v2 dynamic-graph candidate

**Status: architecture draft only. Not a complete algorithm specification,**
not a security analysis, and not suitable for protecting passwords or other
secrets. This document records a first design direction for study; it makes no
claim of memory-hardness, quantum resistance, side-channel resistance, or
advantage over Argon2id.

## Why a new document

[`GRIG-CURRENT-SPEC.md`](GRIG-CURRENT-SPEC.md) describes the legacy code as it
exists. It is not a specification for a new construction. This draft starts a
separate v2 research candidate and must not be used to change legacy outputs.

## Selected research direction

The first v2 candidate explores a **state-dependent graph**: the evolving
computation state influences which blocks in the previous memory layer are
read. This direction preserves the central graph-evolution idea from the
legacy research prototype.

The research decision is to **accept data-dependent memory addresses as
observable** rather than add an access-hiding mechanism to this candidate.
This is a threat-model choice, not a finding that the leakage is harmless or
acceptable for production. Dynamic graph selection is not an oblivious-memory
mechanism or a side-channel defense. Any later design that hides physical
accesses (for example, by scanning or using an oblivious-memory scheme) would
be a distinct construction with separate costs and analysis.

### Address observer model

The conservative observer considered for analysis can record the ordered
effective address (or memory-block identifier in a simulator) of every parent
read and block write during a victim invocation. This is stronger than an
observer limited to cache-line or page granularity, but it is not a claim that
an attacker can directly observe DRAM chip-level physical addresses. The record
includes round, output-block index, parent slot, and logical memory-block
index. The model does not assume the observer can read the password or
internal hash state.

Timing, cache contention, speculative execution, power, electromagnetic
emanations, and fault injection are separate channels. They are not covered by
the address trace alone and must not be described as covered by this model.
The modeled leakage can reveal a password-dependent trace. That an attacker
obtains such a trace is an explicit assumption for this research evaluation,
not a claim that every deployment exposes it. Whether the trace helps recover
or rank password candidates is an open empirical and analytic question.

## Candidate dependency schedule

The first byte-exact candidate specification is
[`GRIG-V2-SPEC-CANDIDATE.md`](GRIG-V2-SPEC-CANDIDATE.md). That document
defines inputs, domains, parameter bounds, the graph, and finalization. It is
still a research candidate and is not implemented or independently reviewed.

Use two logical layers of `B` blocks, each block 64 bytes. Let `M[-1]` be the
initial layer and `M[r]` the layer being written during round `r`.

For each round `r = 0 .. R-1`, process indices `i = 0 .. B-1` in order:

1. Use the current state `S`, `r`, and `i` to derive `P` parent indices into
   the **previous layer only**, `M[r-1]`.
2. Compute the new block from `S`, the round and block indices, and the
   selected previous-layer blocks.
3. Store the result at `M[r][i]`.
4. Update `S` from its previous value, the new block, and the indices.

After a round, its completed layer becomes the previous layer for the next
round. Initialize every block in `M[-1]` from the password, salt, parameters,
and its index using a domain-separated hash. Derive an initial `S` separately
from those same inputs. A final domain-separated hash combines the final state,
parameters, and output-format identifier.

This layered schedule makes the **logical dependency graph acyclic**: every
selected memory parent exists in a completed prior layer. It avoids references
to uninitialized, current, or future blocks present in the legacy design.
Parent indices can still change with `S`, and therefore with the password and
prior computation. The state update also imposes a serial order across blocks.

This is a schedule proposal, not a complete construction. In particular, it
does not settle how parent indices are sampled, which primitive/API is used,
how exact encodings are formed, or what parameter values are safe.

## Encoding and primitive constraints

A byte-exact specification must use:

- fixed-width unsigned integers with an explicit endianness;
- length-framed password and salt byte strings;
- separate domain tags for initialization, parent selection, block mixing,
  state update, and finalization;
- explicit version and parameter encoding in initialization and output;
- a versioned, self-describing stored representation if results are ever
  serialized.

The existing BLAKE2b-512 use is not automatically selected for v2. Any
candidate primitive and digest size must be justified for classical and
reversible quantum evaluation, and changing it creates a new candidate
version. Avoiding modulo bias, defining duplicate-parent behavior, bounding
parent-selection retries, and defining all failure cases are open
specification requirements.

## Evaluation questions created by this schedule

- Does the evolving state make parent selection costly for optimized
  classical attackers, or can they predict, parallelize, or recompute it
  cheaply?
- What are the best reduced-memory and time-memory trade-offs for this
  layered graph?
- How much useful memory traffic is guaranteed, and can an attacker use a
  faster GPU/ASIC strategy than a defender?
- What leaks through address, cache-line, timing, power, and other observation
  channels? Is the leakage acceptable for any intended deployment?
- What reversible circuit evaluates the graph for a quantum password-guessing
  oracle? What are its logical qubits, gates, depth, uncomputation cost, and
  memory-access assumptions?
- Does adding parallel lanes improve defender throughput while weakening
  attacker cost or changing the graph's properties?

The answers require analysis and attack implementations; they cannot be
inferred from the schedule's appearance or from a benchmark of the Rust
implementation.

## Address-trace evaluation protocol

Once a byte-exact candidate exists, evaluate leakage in stages:

1. **Logical trace:** instrument a reference implementation to emit ordered
   tuples `(round, output_index, operation, parent_slot, logical_block)`.
   Keep this trace separate from digest outputs and never use real credentials.
2. **Reproducibility:** run the same synthetic password, salt, and parameters
   repeatedly; confirm the trace is reproducible for the specified version.
   Cross-check traces from independent implementations.
3. **Controlled variation:** vary one input at a time across synthetic
   candidate sets, including controlled shared prefixes and candidate
   distributions. Report the exact sampling procedure and avoid inferring
   human-password entropy from synthetic data.
4. **Observer reductions:** derive cache-line and page traces from documented
   block layout and observer granularity. Report effective virtual addresses
   only when collected from the implementation; do not label them physical
   DRAM addresses. Do not call a logical block trace a hardware trace.
5. **Attack utility:** test whether the trace improves candidate ranking or
   recovery over a baseline with the same verifier access but no trace.
   Separate training and test candidate sets, publish the metric and
   confidence interval, and include negative results.
6. **Independent replication:** publish the trace tooling, versioned test data,
   machine/compiler configuration, and have an independent team reproduce the
   results.

Trace difference or correlation is evidence of leakage, not evidence of
password recovery. Conversely, an unsuccessful ranking experiment does not
prove the trace safe or uninformative under other models.

## Decisions still required before a byte-level v2 specification

1. Specify how the observer obtains address traces and which granularity is
   evaluated on each target platform; full effective-address observation is
   the conservative research model, with cache-line and page reductions
   reported separately.
2. Select and justify the hash/PRF construction, output size, domain encoding,
   and keying strategy.
3. Define exact parent selection, including uniformity, duplicates, bounded
   retries, and parameter edge cases.
4. Define a concrete input/PHC-like format, salt requirements, parameter
   policy, output, and version/migration behavior.
5. Analyze the construction and its quantum reversible evaluation before
   claiming that it raises attacker cost.
6. Have independent researchers review the specification and attack model
   before implementation is presented as anything beyond an experiment.

Until these decisions are resolved, there is no complete Grig v2 specification
and no basis for implementing or claiming a secure v2 password KDF.
