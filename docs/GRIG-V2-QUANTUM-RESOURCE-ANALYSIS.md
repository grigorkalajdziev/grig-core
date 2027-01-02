# Grig v2 quantum resource analysis

**Status: methodology and worksheet, not a quantum-security result.** This
document does not claim that Grig v2 is quantum-resistant or that its quantum
attack cost is known. No reversible circuit, qRAM circuit, fault-tolerance
analysis, or independent quantum cryptanalysis is currently available.

## 1. Verification objective

For a candidate password distribution of size `N`, model the cost of testing
candidate passwords against one stored verifier in a Grover-style search.
Report both:

1. idealized oracle-query complexity; and
2. the resource cost of one reversible KDF oracle and the resulting full
   fault-tolerant attack.

The first number is only a function of search space size. It is not a resource
estimate for Grig v2.

## 2. Password candidate-space model

Before applying Grover estimates, specify the candidate distribution rather
than assuming `N = 2^E` for a human password:

- exact candidate source and file or generator;
- independent target count;
- salt availability;
- candidate entropy estimate and confidence interval;
- success probability;
- classically known rules or priors;
- whether candidate validation is a probabilistic membership test.

An attacker who already knows password structure may search a much smaller
effective space than the full raw input length suggests. Salted hashes prevent
reuse of a precomputed table across targets, but they do not add entropy.

## 3. Idealized Grover worksheet

For an unstructured search with `N` equally likely candidates and one marked
item, Grover uses on the order of `sqrt(N)` oracle calls for the ideal
success probability. For `N = 2^E`, the idealized call count is on the order
of `2^(E/2)`.

Examples:

| Candidate entropy `E` | Idealized oracle calls |
|---|---:|
| 40 bits | about 2^20 |
| 80 bits | about 2^40 |
| 128 bits | about 2^64 |
| 256 bits | about 2^128 |

These entries are not wall-time estimates, logical-qubit estimates, or
evidence of a practical quantum attack. They ignore oracle construction,
error correction, memory, and Grover scheduling.

For known candidate counts `N`, use:

```text
idealized_queries = ceil(sqrt(N))
```

Do not represent this as a lower or upper bound for Grig v2 unless the
assumptions and search model are formally established.

## 4. Reversible one-guess oracle

Constructing the oracle requires a reversible circuit for:

1. encoding the candidate password and salt;
2. evaluating the initial-state BLAKE2b-512 operations;
3. initializing the memory layers;
4. selecting every dynamic parent;
5. reading and mixing the selected memory values;
6. updating the serial state;
7. performing all rounds and finalization;
8. comparing the full output to the target; and
9. uncomputing all intermediate values and memory.

For v2, report:

- logical and physical qubits;
- Clifford and T-gate counts;
- circuit depth and T depth;
- temporary and persistent quantum workspace;
- reversible memory size;
- qRAM organization and cost, if assumed;
- uncomputation depth and width;
- comparison circuit size;
- gate set and synthesis assumptions;
- Clifford+T approximation error;
- surface-code or other fault-tolerance assumptions.

The memory model must distinguish:

- logical state;
- classical memory copied into a quantum workspace;
- coherent address generation;
- reversible table or qRAM lookup;
- uncomputation workspace;
- persistent output/error state.

Classical address observation is not automatically coherent address access.
Do not count one classical memory read as one zero-cost quantum gate.

## 5. Fault-tolerant resource table

Every report must fill these fields:

```text
construction: grig-v2-candidate-1
password_entropy_model:
candidate_count:
idealized_grover_queries:
oracle_logical_qubits:
oracle_T_gates:
oracle_clifford_gates:
oracle_depth:
oracle_T_depth:
oracle_temporary_qubits:
qRAM_model:
qRAM_logical_qubits:
qRAM_gate_cost:
fault_tolerance_code:
physical_error_rate:
logical_error_target:
physical_qubits:
wall_time_estimate:
parallel_schedule:
reviewer_status:
```

Do not publish only an idealized graph or one guessed qubit count. Include the
resource source, circuit compiler, and exact assumptions.

## 6. Memory and parallelism

Grover search has a cost trade-off for time, depth, and width. Parallel
quantum search is not simply `sqrt(N/p)` with no overhead for `p` processors.
Report:

- sequential depth;
- parallel branch count;
- success probability;
- shared versus independent oracle copies;
- qRAM sharing or partitioning;
- oracle warm-up and reset costs;
- error accumulation.

The candidate's dynamic graph may require coherent hashing and random-access
memory for every block read. This may dominate or invalidate a simplistic
resource estimate.

## 7. Comparisons

For any comparison against Argon2id or scrypt:

- use the same candidate distribution;
- use the same salt and target model;
- use the same success probability;
- use a reversible circuit for each KDF;
- report qRAM and error-correction assumptions for both;
- compare full fault-tolerant resources, not only Grover calls;
- preserve uncertainty intervals and reproduce the circuit data.

The existing BLAKE2b primitive is not sufficient to claim a complete
quantum oracle cost. The dynamic graph and serial state update are part of
the oracle.

## 8. Current status

No reversible v2 oracle exists in this repository. No quantum resource estimate
has been published. No claim of post-quantum, quantum-resistant, or
quantum-superior status is supported.

Before publication of a resource claim:

1. complete and freeze the construction;
2. implement independent classical reference vectors;
3. compile or formally model a reversible oracle;
4. specify fault-tolerant assumptions;
5. independently reproduce the resource estimate;
6. commission expert quantum and cryptographic review.
