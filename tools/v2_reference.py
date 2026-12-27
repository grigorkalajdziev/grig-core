#!/usr/bin/env python3
"""Independent small-reference implementation for grig-v2-candidate-1.

This is a research executable, not a password-hashing implementation for
production use.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys


VERSION = "grig-v2-dynamic-graph-candidate"


def blake512(*parts: bytes) -> bytes:
    h = hashlib.blake2b(digest_size=64)
    for part in parts:
        h.update(part)
    return h.digest()


def frame_u64(value: int) -> bytes:
    return value.to_bytes(8, "little", signed=False)


def u32(value: int) -> bytes:
    return value.to_bytes(4, "little", signed=False)


def validate(blocks: int, rounds: int, parents: int) -> None:
    if blocks < 1024 or blocks > 65536 or blocks & (blocks - 1):
        raise ValueError("blocks must be a power of two from 1024 through 65536")
    if not 1 <= rounds <= 64:
        raise ValueError("rounds must be from 1 through 64")
    if not 1 <= parents <= 8:
        raise ValueError("parents must be from 1 through 8")
    if 2 * blocks * 64 > 256 * 1024 * 1024:
        raise ValueError("memory limit exceeded")


def selected_parents(
    state: bytes, round: int, index: int, blocks: int, parents: int
) -> list[int]:
    result: list[int] = []
    seen: set[int] = set()
    counter = 0

    while len(result) < parents:
        digest = blake512(
            b"grig-v2-graph\0",
            state,
            u32(round),
            u32(index),
            u32(counter),
        )
        counter += 1
        if counter > 0xffffffff:
            raise OverflowError("parent stream counter overflow")

        for offset in range(0, 64, 4):
            candidate = int.from_bytes(
                digest[offset : offset + 4], "little", signed=False
            ) & (blocks - 1)
            if candidate not in seen:
                seen.add(candidate)
                result.append(candidate)
                if len(result) == parents:
                    break

    return result


def grig_v2(password: bytes, salt: bytes, blocks: int, rounds: int, parents: int) -> bytes:
    validate(blocks, rounds, parents)
    if len(password) > 1024 * 1024:
        raise ValueError("password exceeds 1048576 bytes")
    if len(salt) > 64 * 1024:
        raise ValueError("salt exceeds 65536 bytes")

    params = u32(blocks) + u32(rounds) + u32(parents)
    state = blake512(
        b"grig-v2-init-state\0",
        params,
        frame_u64(len(password)),
        password,
        frame_u64(len(salt)),
        salt,
    )

    prev = [
        blake512(
            b"grig-v2-init-block\0",
            state,
            params,
            u32(index),
        )
        for index in range(blocks)
    ]
    next = [[0] * 64 for _ in range(blocks)]

    for round in range(rounds):
        for index in range(blocks):
            indices = selected_parents(state, round, index, blocks, parents)
            mixer = (
                b"grig-v2-mix\0"
                + u32(round)
                + u32(index)
                + params
                + u32(parents)
                + b"".join(prev[parent] for parent in indices)
                + state
            )
            next[index] = blake512(mixer)
            state = blake512(
                b"grig-v2-state\0",
                state,
                next[index],
                u32(round),
                u32(index),
                params,
            )
        prev, next = next, prev
        next = [[0] * 64 for _ in range(blocks)]

    final_input = (
        b"grig-v2-final\0"
        + VERSION.encode("ascii")
        + b"\0"
        + u32(rounds)
        + u32(blocks)
        + u32(parents)
        + state
        + b"".join(prev)
    )
    return blake512(final_input)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--password", default="")
    parser.add_argument("--salt", default="")
    parser.add_argument("--blocks", type=int, default=1024)
    parser.add_argument("--rounds", type=int, default=1)
    parser.add_argument("--parents", type=int, default=2)
    parser.add_argument("--json", action="store_true")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    password = args.password.encode("utf-8")
    salt = args.salt.encode("utf-8")
    result = grig_v2(password, salt, args.blocks, args.rounds, args.parents)
    record = {
        "password": args.password,
        "salt": args.salt,
        "blocks": args.blocks,
        "rounds": args.rounds,
        "parents": args.parents,
        "digest": result.hex(),
    }
    if args.json:
        print(json.dumps(record, sort_keys=True))
    else:
        print(record["digest"])
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (ValueError, OverflowError) as error:
        print(error, file=sys.stderr)
        raise SystemExit(2)
