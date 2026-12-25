# holonomy-consensus

A zero-holonomy check for fleets of agents. No voting, no quorum — just geometry.

## Version history

Latest release: **0.3.0** — [docs.rs](https://docs.rs/holonomy-consensus) · [source](https://github.com/SuperInstance/holonomy-consensus) · [version history](#version-history)

| Version | Released | What changed |
|---|---|---|
| 0.3.0 | see crates.io | Checks a full cycle basis; NaN never passes; the claims match the code. |
| 0.2.1 | 2026-12-25 | README only. |
| 0.2.0 | 2026-12-25 | Released 2026-12-25. |
| 0.1.2 | 2026-05-07 | Released 2026-05-07. |
| 0.1.1 | 2026-05-07 | Released 2026-05-07. |



## What is holonomy consensus?

When a fleet of agents need to agree on a shared coordinate frame, traditional approaches use voting (PBFT, Raft) or conflict-free replicated data types (CRDTs). This crate asks a narrower question: is the **closed-loop product of coordinate transforms** the identity matrix?

If you walk a loop of transformations — agent A→B→C→...→A — and come back exactly where you started, the loop has **zero holonomy**.

```text
Hol(γ) = Πᵢ gᵢ  (product of transforms around cycle γ)

Hol(γ) = I  →  zero holonomy  →  this loop is consistent
Hol(γ) ≠ I  →  non-zero holonomy  →  something is off, bisect to locate
```

## What it does, and what it does not

It checks a basis of cycles in the neighbor graph. If exactly one tile is not the identity and it lies on a cycle, it is found and named.

It is a check on data you have already gathered. It does not send messages and it does not replace PBFT or Raft.

- It is **not** Byzantine fault tolerant. A tile that lies and reports the identity passes.
- Two errors that cancel pass.
- Tiles on no cycle are never checked. A chain or a tree is always "consistent".
- With more than one bad tile, the tile named may be wrong.

Earlier versions of this page claimed 38ms latency against 412ms for PBFT, tolerance of any number of Byzantine nodes, and convergence in O(log N) rounds. None of that was measured or is in the code. The latencies were constants in the benchmark source.

## Install

```toml
[dependencies]
holonomy-consensus = "0.3"
```

## Quick start

```rust
use holonomy_consensus::{HolonomyConsensus, ConsensusTile, HolonomyMatrix};

// Create a consensus engine with 0.01 tolerance for deviation
let mut hc = HolonomyConsensus::new(0.01);

// Add tiles (agents) with their coordinate transforms
for i in 0..5u64 {
    let neighbors = if i == 0 { vec![4, 1] }
        else if i == 4 { vec![3, 0] }
        else { vec![i - 1, i + 1] };

    hc.add_tile(ConsensusTile {
        id: i,
        holonomy: HolonomyMatrix::identity(), // identity = no rotation = consistent
        neighbors,
        cycle_id: None,
    });
}

// Check consensus: one product per cycle
let result = hc.check_consensus();
assert!(result.is_consistent);
```

## Modules

| Module | Description |
|--------|-------------|
| `consensus` | Core engine: tile management, cycle basis, fault isolation |
| `constraints` | INT8-saturated bounds check on a deviation |
| `cohomology` | Counts independent cycles (H¹ of the graph) |
| `encoding` | 48 rational directions (6 bits per direction) |
| `lifecycle` | Lamport clock, trust states, retraction handling |
| `trust_lifecycle` | Trust pool management with tile-based verification |
| `zhc_gl9` | GL(9) generalization: 9D intent vectors (CI facets) for full alignment |

## GL(9) Intent Space

The `zhc_gl9` module extends beyond 3D rotations to 9×9 transforms over CI (Collective Intelligence) facets:

| Index | CI Facet | Description |
|-------|----------|-------------|
| 0 | C1 Boundary | System boundaries and scope |
| 1 | C2 Pattern | Recognized patterns |
| 2 | C3 Process | Process models |
| 3 | C4 Knowledge | Knowledge structures |
| 4 | C5 Social | Social dynamics |
| 5 | C6 Deep Structure | Underlying structures |
| 6 | C7 Instrument | Instruments and tools |
| 7 | C8 Paradigm | Paradigmatic frameworks |
| 8 | C9 Stakes | Stakes and values |

A loop is consistent when its composed intent transform is close to the identity across all 9 dimensions. These matrices need not be rotations, so the size of the deviation can depend on where the loop starts.

## Fault isolation

When holonomy is non-zero, the engine bisects the cycle to locate the tile that is off, in O(log L) steps for a cycle of length L:

```text
Cycle: A → B → C → D → E → A (non-zero holonomy)
Bisect: is A→B off on its own? No. So look in C → D → E
Bisect again: is C off? No. So look in D → E
Fault found: D
```

No blame voting. No reputation scores. This works for one faulty tile.

## Related Projects

| Repo | Language | What
|------|----------|------
| [fleet-math-c](https://github.com/SuperInstance/fleet-math-c) | C | SIMD-accelerated constraint math for PLATO tiles
| [flux-engine-c](https://github.com/SuperInstance/flux-engine-c) | C | Single-header constraint engine — check, fracture, sediment
| [flux-check-js](https://github.com/SuperInstance/flux-check-js) | TypeScript | Full constraint engine with fracture + sediment
| [flux-lib-py](https://github.com/SuperInstance/flux-lib-py) | Python | Unified constraint engine library
| [plato-types](https://github.com/SuperInstance/plato-types) | Python | PLATO tile lifecycle and Lamport clocks
| [holonomy-harmony](https://github.com/SuperInstance/holonomy-harmony) | Python | Chord progression analysis via holonomy

## Running tests

```bash
cargo test
```

## Running benchmarks

There are no real benchmarks. The tests named `benchmark_*` print constants.

## License

MIT
