# Grig v2 known-answer vectors

**Status: research compatibility vectors for the candidate specification**
`v2-candidate-1`. These vectors do not validate cryptographic security,
memory-hardness, or quantum resistance.

## Method

Both the Rust and Python reference executables below were run with:

```text
blocks=1024
rounds=1
parents=2
```

The Rust reference is `grig_core::v2::grig_v2_candidate`.
The independent Python reference is `tools/v2_reference.py`.

The values were produced independently from the specification and matched
after the implementations were run with the same inputs. A maintainer or
independent reviewer must verify the implementations against the specification
before these vectors can establish a frozen format.

## Vector 1

```text
password = UTF-8 "password"
salt     = UTF-8 "salt"
digest   = e61da70a34973f8503b9537eb82c00dccbb09ef318612d467cf2bbbdc1f8b0c115abd4b8fcfd50f0574297fa82e644b1d2b0ec18f3192ea4fb873d76f9c073cf
```

## Vector 2

```text
password = empty byte string
salt     = empty byte string
digest   = 781a04cf2f2f4ea285aa2625689758e964f1f03d92be86fcd00bbd44225000b5cb2ffc6e2708baacd9417630aab4c925b3203bb5bca0510396b54da2f27df8af
```

## Reproduce

Python:

```bash
python3 tools/v2_reference.py \
  --password password --salt salt \
  --blocks 1024 --rounds 1 --parents 2 --json
```

Rust:

```bash
cargo run --example v2_vectors
```

No vector may be treated as a compatibility guarantee or security proof until
the full v2 specification is frozen and independently reviewed.
