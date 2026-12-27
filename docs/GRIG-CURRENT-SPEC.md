# Grig current construction: implementation specification (research draft)

**Status: descriptive draft, not a production specification.** This document records the behavior of the Rust implementation in this repository so experiments can be reproduced and reviewed. It is not a security argument, does not define a stable interoperable password-hash format, and must not be used to protect passwords or other secrets. The construction has not received independent cryptographic review.

## Scope and implementation reference

This draft describes the `Engine::run` path, `GraphGenerator::select`, `State`, `mixer::mix`, `crypto::hash::hash`, and `MemoryMatrix` in the repository revision accompanying this document. It does not specify the separate Argon2id API. Any code change to these components can change outputs and invalidates vectors or measurements until re-audited.

## Primitive

`H(x)` means BLAKE2b with a 512-bit digest, as provided by the `blake2` crate's `Blake2b512` type. The result is 64 bytes. All concatenations below are byte concatenations with no implicit delimiters. Integer encodings use `usize::to_le_bytes()` as implemented; consequently their width is platform-dependent (for example 32-bit versus 64-bit targets).

## Inputs and parameters

Inputs are arbitrary byte slices `password` and `salt`. The implementation does not validate a salt length, normalize text, or encode the lengths of password and salt. Parameters are `blocks`, `rounds`, and `parents`. `Params::validate` rejects zero blocks, zero rounds, more than eight parents, checked-arithmetic overflow, memory use above 256 MiB, or estimated mixing input above 256 MiB. Both `Engine::new` and its `Engine::try_new` alias validate parameters before constructing an engine. Execution reports memory-allocation and internal bounds errors through `Result`; these implementation limits are resource guards, not security-calibrated parameter recommendations.

The default parameters are 4096 blocks, 6 rounds, and 6 graph-selected parents. These are implementation defaults, not recommended or security-calibrated settings.

## State and memory initialization

Let `B = blocks`, `R = rounds`, and `P = parents`. Initialize a 64-byte state:

`S = H(password || salt)`

Create `B` memory blocks, each 64 zero bytes. There is no separate keyed initialization of each memory block. The entire memory matrix is retained across rounds.

## Graph selection

For each round `r` from zero through `R-1` and each block index `i` from zero through `B-1`:

1. Compute `g = H(S || LE_usize(r) || LE_usize(i))`.
2. For `j = 0 .. min(P, 8)`, interpret `g[8*j .. 8*j+8]` as a little-endian `u64`, convert it to `usize`, and select `parent_j = value mod B`.
3. If `i > 0`, append `i-1` as an additional parent.

The implementation allows duplicate selected indices and does not exclude the current or future index from hash-selected parents. Since only 64 digest bytes are available, at most eight hash-derived parents are selected. The modulo reduction is biased unless the range divides the source domain. A selected parent may refer to a zero-initialized block or a block written earlier in this or a previous round.

## Block mixing and state update

Read parent blocks in the order returned by graph selection and compute:

`X = H(memory[parent_0] || ... || memory[parent_n] || S || LE_usize(i))`

Replace `memory[i]` with `X`, then update:

`S = H(S || X || LE_usize(i))`

The mixer does not directly include `r`; round information affects selection, but not the mixer or state-update encodings. Parameter values are not explicitly included in the initial state or finalization.

## Output

After all `R * B` iterations, return the final 64-byte state `S`. The output is not PHC encoded and carries no salt or parameter metadata. Applications cannot safely infer the parameters or version from the output.

## Exact behavior versus security properties

The steps above are a description of code behavior only. They do **not** establish:

- password-hashing suitability, memory-hardness, or a quantified time-memory trade-off;
- unpredictability, collision resistance of the overall construction, or a security reduction;
- side-channel resistance or reduced memory-access leakage;
- resistance to GPU, ASIC, parallel, cache, timing, power, or other attacks;
- parameter recommendations or a stable cross-platform output format.

In particular, the graph selection uses state that evolves from the password and earlier computation, and directly indexes a memory matrix. The resulting access trace is therefore data-dependent. The implementation has no physical-access permutation or oblivious-memory layer. Do not describe the dependency graph as hidden from an observer who can see memory addresses.

## Compatibility warning

This draft is not a versioned serialization contract. Outputs can vary across architectures because `usize` encoding and conversion are architecture-dependent. Changes to hashing, graph selection, loop order, memory initialization, or parameters change outputs. Do not persist these outputs as password verifiers or promise backward compatibility.
