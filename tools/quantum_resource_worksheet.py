#!/usr/bin/env python3
"""Generate the idealized Grover-query portion of a quantum-resource worksheet.

This script deliberately does not estimate a KDF oracle, qRAM, fault tolerance,
or cryptographic security.
"""

from __future__ import annotations

import argparse
import json
import math


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--candidate-entropy", type=float, required=True)
    parser.add_argument("--candidate-count", type=int)
    parser.add_argument("--password-model", default="unspecified")
    parser.add_argument("--success-probability", type=float, default=0.5)
    parser.add_argument("--target-count", type=int, default=1)
    parser.add_argument("--qram-model", default="not modeled")
    parser.add_argument("--json", action="store_true")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    if not math.isfinite(args.candidate_entropy):
        raise ValueError("candidate-entropy must be finite")
    if args.candidate_entropy < 0:
        raise ValueError("candidate-entropy must be non-negative")
    if not 0 < args.success_probability < 1:
        raise ValueError("success-probability must be between 0 and 1")
    if args.target_count < 1:
        raise ValueError("target-count must be at least 1")

    if args.candidate_count is not None:
        if args.candidate_count < 1:
            raise ValueError("candidate-count must be at least 1")
        candidate_count = args.candidate_count
    else:
        candidate_count = math.ceil(2.0 ** args.candidate_entropy)

    idealized_queries = math.ceil(math.sqrt(candidate_count))
    entropy_note = (
        f"2^({args.candidate_entropy:g})"
        if args.candidate_count is None
        else str(candidate_count)
    )

    record = {
        "construction": "grig-v2-candidate-1",
        "password_model": args.password_model,
        "candidate_entropy_bits": args.candidate_entropy,
        "candidate_count": candidate_count,
        "candidate_count_source": entropy_note,
        "target_count": args.target_count,
        "success_probability": args.success_probability,
        "idealized_grover_queries": idealized_queries,
        "idealized_grover_bound_basis": "unstructured unmarked/marked search",
        "qram_model": args.qram_model,
        "oracle_logical_qubits": "not modeled",
        "oracle_gate_count": "not modeled",
        "oracle_depth": "not modeled",
        "fault_tolerance": "not modeled",
        "claim": "No quantum-resource or security conclusion",
    }

    if args.json:
        print(json.dumps(record, sort_keys=True))
    else:
        print(
            f"Construction: {record['construction']}\n"
            f"Candidate count: {candidate_count}\n"
            f"Idealized Grover oracle calls: {idealized_queries}\n"
            f"qRAM: {args.qram_model}\n"
            "Oracle and fault-tolerance resources: not modeled"
        )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (ValueError, OverflowError) as error:
        import sys

        print(error, file=sys.stderr)
        raise SystemExit(2)
