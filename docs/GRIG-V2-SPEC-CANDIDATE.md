# Grig v2 specification candidate

**Status: frozen-format candidate draft, research-only, not implemented or
independently analyzed.** This document is the first attempt at a byte-exact
v2 definition. It does not establish memory-hardness or quantum resistance.
Any change to the construction, encodings, parameter rules, or primitive
creates a new candidate version and invalidates vectors.

## 1. Design identifier

The construction identifier is `grig-v2-dynamic-graph-candidate`.
The serialized format version is `v2-candidate-1`.

This is intentionally not described as an Argon2 replacement or a production
password-hashing format.

## 2. Primitive and domains

The candidate primitive is BLAKE2b-512 as implemented by the Rust `blake2`
`Blake2b512` type.

All domain separators are lowercase ASCII labels followed by a single byte `0x00`,
encoded in the order listed. Domain tags are not reusable between operations:

```text
D_INITIAL_STATE = "grig-v2-init-state\0"
D_INITIAL_BLOCK = "grig-v2-init-block\0"
D_GRAPH         = "grig-v2-graph\0"
D_MIX           = "grig-v2-mix\0"
D_STATE         = "grig-v2-state\0"
D_FINAL         = "grig-v2-final\0"
```

All integers are unsigned little-endian. Do not use `usize` encodings.
Integer widths are:

- parameter `blocks`: 32-bit
- parameter `rounds`: 32-bit
- parameter `parents`: 32-bit
- round and block indices: 32-bit
- parent stream counter: 32-bit
- input lengths: 64-bit

## 3. Inputs and parameter encoding

Let `password` and `salt` be arbitrary byte strings.

Encode each input as:

```text
FRAME(length, bytes) = U64LE(length) || bytes
```

The parameter record is:

```text
PARAMS = U32LE(blocks) || U32LE(rounds) || U32LE(parents)
```

Password and salt lengths are included by this framing; implementers must not
omit or reinterpret lengths.

The candidate parameter constraints are:

- `blocks` is a power of two;
- `1024 <= blocks <= 65536`;
- `1 <= rounds <= 64`;
- `1 <= parents <= 8`;
- `password_len <= 1048576`;
- `salt_len <= 65536`;
- total memory is at most `256 MiB`;
- total work/estimated parent-input bytes are at most `1 GiB`.

The memory bound for this candidate is one block layer, as a 64-byte block
per value of `blocks`. Two layers are allocated logically, but an implementation
may swap one 64-byte layer and reuse storage only if it proves that this produces
the exact same bytes.

Memory bytes are:

```text
2 * blocks * 64
```

If parameter values exceed bounds, the implementation returns a parameter
error and performs no memory allocation.

The constraints above are resource and draft-compatibility limits, not
recommendations or evidence of security.

## 4. Initial state and memory

Let:

```text
INIT = D_INITIAL_STATE ||
       PARAMS ||
       U64LE(password_len) ||
       password ||
       U64LE(salt_len) ||
       salt
S = BLAKE2b-512(INIT)
```

Allocate two memory layers, each with `blocks` blocks of 64 bytes.
For `i = 0 .. blocks-1`:

```text
BLOCK_INIT = D_INITIAL_BLOCK ||
             S ||
             PARAMS ||
             U32LE(i)
M0[i] = BLAKE2b-512(BLOCK_INIT)
```

Set `prev = M0` and `next = M1`.

## 5. Graph derivation

For each `r = 0 .. rounds-1` and `i = 0 .. blocks-1`:

1. Derive `parents` distinct parent indices from `S`, `r`, and `i`.
2. Read exactly those `parents` blocks from `prev`.
3. Mix them and `S` into block `next[i]`.
4. Update `S` using the same block and index.

To derive parent indices:

```text
log_blocks = floor(log2(blocks))
parent_stream_counter = 0
used = empty set
slot = 0

while slot < parents:
    GRAPH_INPUT = D_GRAPH ||
                  S ||
                  U32LE(r) ||
                  U32LE(i) ||
                  U32LE(parent_stream_counter)
    words = BLAKE2b-512(GRAPH_INPUT)
    parent_stream_counter += 1

    for j = 0 .. 7:
        candidate = U32LE(words[4*j .. 4*j+4]) & (blocks - 1)
        if candidate is not in used:
            used.add(candidate)
            emit candidate
            slot += 1
            if slot == parents: stop
```

The implementation may stop after all required indices. The parent stream
counter is the 32-bit sequence of graph expansions; overflow is a parameter
failure before execution.

## 6. Block mixing

For derived parent indices `p[0 .. parents-1]`, compute:

```text
MIX = D_MIX ||
      U32LE(r) ||
      U32LE(i) ||
      PARAMS ||
      U32LE(parents) ||
      prev[p[0]] ||
      prev[p[1]] ||
      ... ||
      prev[p[parents-1]] ||
      S
next[i] = BLAKE2b-512(MIX)
```

Every parent block is ordered by graph derivation, not sorted. This ordering is
part of the specification.

The physical address of each `prev[p]` read is data-dependent and observably
depends on `S`. The candidate therefore assumes address leakage as a research
threat model and does not claim side-channel resistance.

## 7. State update and round transition

After writing `next[i]`:

```text
STATE = D_STATE ||
        S ||
        next[i] ||
        U32LE(r) ||
        U32LE(i) ||
        PARAMS
S = BLAKE2b-512(STATE)
```

After a round, set:

```text
swap(prev, next)
```

There is no fixed previous-index edge. Every parent is selected from the
completed previous logical layer. There are no references to uninitialized,
future, or current blocks.

## 8. Finalization

After all rounds:

```text
FINAL = D_FINAL ||
        "grig-v2-dynamic-graph-candidate\0" ||
        U32LE(rounds) ||
        U32LE(blocks) ||
        U32LE(parents) ||
        S ||
        prev in block-index order
output = first 64 bytes of BLAKE2b-512(FINAL)
```

`prev in block-index order` means concatenate `prev[0]`, `prev[1]`, ..., in
the full block-array order.

The output is 64 bytes. It is not a password-hash string. The candidate format
for future stored output must be defined separately and must include salt,
parameters, and algorithm version.

## 9. Serialization research format

No legacy `grig_hash` bytes are compatible with this candidate.

A future stored verifier should have the following conceptual fields:

```text
"grig" || "v2-candidate-1" || params || salt_length || salt || output
```

The exact PHC-style delimiter and encoding remain out of scope until a format
review is complete.

## 10. Security and compatibility warnings

This specification:

- does not prove memory-hardness;
- does not prove resistance to memory-tradeoff, GPU, ASIC, or quantum attacks;
- explicitly permits observable data-dependent effective addresses;
- does not frame password use with a random-salt generation policy;
- does not define an interoperability test for more than one independent
  implementation;
- does not establish that parameter sizes are safe or cost-calibrated;
- must not be used to protect real passwords.

Independent implementers must use a separate reference, not translate the
Rust source mechanically, and publish the exact source revision and results.
Candidate vectors are tracked in `GRIG-V2-KNOWN-VECTORS.md`. They are
compatibility data for the candidate and not cryptographic validation.
