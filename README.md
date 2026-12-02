# eval7-rs

[![CI](https://github.com/BuckleFace/eval7-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/BuckleFace/eval7-rs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/eval7-rs.svg)](https://crates.io/crates/eval7-rs)
[![docs.rs](https://img.shields.io/docsrs/eval7-rs)](https://docs.rs/eval7-rs)

`eval7-rs` evaluates standard seven-card, 52-card high poker hands and returns
a compact, directly comparable rank. It has no runtime dependencies, allocation,
filesystem access, unsafe code or runtime table generation.

It does not provide five-card evaluation, equity calculation, ranges, game-state
logic or a poker solver. See [CHANGELOG.md](CHANGELOG.md) for release notes and
migration guidance.

## Installation

```toml
[dependencies]
eval7-rs = "0.3.0"
```

The minimum supported Rust version is 1.85.

## Basic evaluation

```rust
use eval7_rs::{Card, HandCategory, evaluate_7};

let cards = ["As", "Ks", "Qs", "Js", "Ts", "2d", "3c"]
    .map(|text| text.parse::<Card>().unwrap());
let rank = evaluate_7(cards);

assert_eq!(rank.category(), HandCategory::StraightFlush);
```

Card order does not affect the result. `evaluate_7` returns the rank of the best
five-card hand contained in the seven supplied cards.

## Card inputs and encoding

The same evaluation functions accept the library's validated `Card`, raw `u8`
IDs, or a downstream type implementing `CardId`. A suit-major card ID is
calculated as `suit * 13 + (rank - 2)`, using the following values:

| Suit | Suit value | ID range |
| --- | ---: | ---: |
| Clubs | 0 | 0–12 |
| Diamonds | 1 | 13–25 |
| Hearts | 2 | 26–38 |
| Spades | 3 | 39–51 |

Ranks use their poker values from `2` through `14`, where `14` is ace. Within
each suit, IDs therefore run from deuce through ace. For example, `2c` is ID 0,
`Ah` is ID 38 and `As` is ID 51.

An existing engine can expose its cards without conversion or allocation:

```rust
use eval7_rs::{CardId, evaluate_7};

struct EngineCard {
    card_id: u8,
    _engine_flags: u32,
}

impl CardId for EngineCard {
    fn id(&self) -> u8 {
        self.card_id
    }
}

let ids = [51_u8, 50, 49, 48, 47, 13, 1];
let cards = ids.map(|card_id| EngineCard {
    card_id,
    _engine_flags: 0,
});
assert_eq!(evaluate_7(ids), evaluate_7(cards));
```

`CardId` does not require `Copy`, `Clone`, allocation or a particular internal
layout. Evaluation calls `id()` exactly once for each supplied card.

## Input-validity contract

Input validity is owned by the caller:

- `evaluate_7` requires seven IDs in `0..=51` that are pairwise distinct.
- `PreparedBoard::new` requires five IDs in `0..=51` that are pairwise distinct.
- `PreparedBoard::evaluate` requires two in-range IDs that are distinct from
  each other and absent from the prepared board.

Debug builds assert these requirements. Release builds deliberately perform no
explicit validation; invalid inputs may panic or return a meaningless rank, but
cannot cause undefined behaviour. Normal safe Rust bounds checks remain. An
in-range ID using a different deck encoding cannot be detected and evaluates
the wrong card.

Use `Card` when input should be range-checked during construction or parsing.
Distinctness remains an evaluation-call precondition for every input type.

## Prepared boards

For repeated evaluation against a fixed five-card board, aggregate the board
once and evaluate different two-card hands against it:

```rust
use eval7_rs::{Card, HandCategory, PreparedBoard};

let board = ["Ah", "Kh", "Qh", "2c", "3d"]
    .map(|text| text.parse::<Card>().unwrap());
let prepared = PreparedBoard::new(board);
let rank = prepared.evaluate([35_u8, 34_u8]); // Jh, Th

assert_eq!(rank.category(), HandCategory::StraightFlush);
```

Construction retains only the aggregated board state, not its card type. Hole
cards may therefore use a different `CardId` implementation. Board and hole-card
order do not affect the result, and neither hole card is required to appear in
the best five-card hand. `PreparedBoard` is immutable, `Copy`, reusable and
performs no heap allocation.

## Rank representation

`HandRank` implements `Ord`: larger values are stronger, and equality means the
best five-card hands tie. Categories are ordered as follows:

```text
High card < Pair < Two pair < Trips < Straight < Flush
          < Full house < Quads < Straight flush
```

`HandRank::raw()` returns the stable packed `u16` encoding. The high four bits
hold the `HandCategory` discriminant and the low twelve bits hold its
category-local ordering payload. `category()` and `payload()` expose those
components. Compare complete `HandRank` values rather than payloads belonging to
different categories.

## Correctness and safety

The crate retains `#![forbid(unsafe_code)]`. Its ignored exhaustive test compares
complete raw ranks with the unchanged direct evaluator over all 133,784,560
distinct hands, including ordinary and prepared-board evaluation:

```text
cargo test --release exhaustive_all_seven_card_hands -- --ignored --nocapture
```

Routine tests also cover all 49,205 count-vector ordinals, every valid flush mask
in each suit, categories, wheels, debug-only contract assertions, generic input
representations, board partitions, suit permutations and 50,000 deterministic
hands against both the direct evaluator and an independent five-card-subset
reference evaluator.

## Performance

The following Criterion slope estimates were measured after the generic API
redesign. Times in this table are measured latency per evaluation:

| Workload | `Card` | Raw `u8` | External wrapper |
| --- | ---: | ---: | ---: |
| Repeated hand | 4.844 ns | 5.191 ns | 4.924 ns |
| Distributed hands | 5.804 ns | 6.263 ns | 5.936 ns |
| Fixed board, ordinary evaluation | 5.810 ns | 6.089 ns | 6.155 ns |
| Prepared board | 3.204 ns | 3.228 ns | 3.449 ns |

The batch benchmark measures the complete time for 4,096 evaluations. Throughput
is calculated from that measured batch time rather than measured independently:

| Input | Measured batch time | Calculated throughput |
| --- | ---: | ---: |
| `Card` | 24.256 µs | 168.87 million evaluations/s |
| Raw `u8` | 23.733 µs | 172.59 million evaluations/s |
| External wrapper | 25.348 µs | 161.59 million evaluations/s |

Measurements used an AMD Ryzen 9 7950X3D on Windows NT build 26200, rustc 1.96.1
for `x86_64-pc-windows-msvc` with LLVM 22.1.2, and Criterion 0.8.2. `cargo bench`
used the release profile, a three-second warm-up, five-second measurement period
and 100 samples. CPU affinity was not fixed. These results are a local workload
snapshot, not a performance guarantee for other machines or applications.

The repeated workload evaluates one fixed hand. The distributed workload cycles
through 4,096 deterministically generated hands. The fixed-board workloads cover
all 1,081 two-card combinations available around one five-card board. The
external representation is a transparent `u8` wrapper implementing `CardId`.

Run the same public API benchmarks with:

```text
cargo bench --features bench-internals --bench evaluator
```

When comparing results, keep fixtures, compiler settings, CPU placement and
machine load consistent. Results from other evaluator backends are not directly
comparable.

## Implementation

Cards contribute to thirteen three-bit rank-count lanes and four suit counters.
Original suit masks are retained for flush lookups. If a suit has at least five
cards, its 13-bit mask selects the best flush or straight flush directly. With
only seven cards, a full house or quads cannot coexist with that flush.

Other hands use a dense index over 49,205 rank-count vectors. A carry-free prefix
sum and four three-rank lookups calculate the same ordinal as serial rank-count
indexing, without a per-rank dependency chain. The recurrence, ordering and
packing invariants are documented next to the code in `src/index.rs`.

Core data is 148,458 bytes (about 145 KiB): a 114,858-byte rank binary, 32 KiB
of indexing support and 832 bytes of card contributions, excluding code and
alignment. All data is static; no heap indexer is initialized. See
[data/README.md](data/README.md) for the binary layout and identity checks.

## Development

CI checks formatting, Clippy with warnings denied, default/all-feature tests,
Rustdoc, the complete table checksum and `cargo package`. See
[the workflow](.github/workflows/ci.yml). Exhaustive verification is an explicit
release-mode check rather than part of routine CI.

The packaged example demonstrates `Card`, raw IDs, a custom `CardId` type and
prepared-board evaluation:

```text
cargo run --example basic
```

## Licence

Copyright (c) 2026 Jack Buckley.

Licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT licence](LICENSE-MIT), at your option.
