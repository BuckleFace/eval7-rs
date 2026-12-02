# eval7-rs

[![CI](https://github.com/BuckleFace/eval7-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/BuckleFace/eval7-rs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/eval7-rs.svg)](https://crates.io/crates/eval7-rs)

`eval7-rs` evaluates standard seven-card, 52-card high poker hands and returns
a compact, directly comparable rank. It has no runtime dependencies, allocation,
filesystem access, unsafe code or runtime table generation.

It does not provide five-card evaluation, equity calculation, ranges, game-state
logic or a poker solver. See [CHANGELOG.md](CHANGELOG.md) for release notes.

## Installation

```toml
[dependencies]
eval7-rs = "0.2.0"
```

The minimum supported Rust version is 1.85.

## Usage

```rust
use eval7_rs::{Card, HandCategory, evaluate_7};

let cards = ["As", "Ks", "Qs", "Js", "Ts", "2d", "3c"]
    .map(|text| text.parse::<Card>().unwrap());
let rank = evaluate_7(cards);

assert_eq!(rank.category(), HandCategory::StraightFlush);
```

Cards can also be constructed from an ID in `0..=51`, or a rank in `2..=14`
and suit in `0..=3`. IDs are suit-major: clubs, diamonds, hearts, spades,
with ranks from deuce through ace.

The same function accepts raw IDs or an existing engine's card type:

```rust
use eval7_rs::{CardId, evaluate_7};

struct EngineCard {
    canonical_id: u8,
    _engine_flags: u32,
}

impl CardId for EngineCard {
    fn id(&self) -> u8 {
        self.canonical_id
    }
}

let ids = [51_u8, 50, 49, 48, 47, 13, 1];
let cards = ids.map(|canonical_id| EngineCard {
    canonical_id,
    _engine_flags: 0,
});
assert_eq!(evaluate_7(ids), evaluate_7(cards));
```

`CardId` does not require `Copy`, `Clone`, allocation or a particular internal
layout. Each accessor is called once per supplied card.

The caller must supply seven distinct canonical IDs in `0..=51`. Debug builds
assert the range and uniqueness contract. Release builds deliberately perform
no explicit validation; violations may panic or return a meaningless rank, but
cannot cause undefined behaviour. Normal safe Rust bounds checks remain. An
in-range ID using a different deck encoding cannot be detected and evaluates
the wrong card.

For repeated evaluation against a fixed five-card board:

```rust
use eval7_rs::{Card, HandCategory, PreparedBoard};

let board = ["Ah", "Kh", "Qh", "2c", "3d"]
    .map(|text| text.parse::<Card>().unwrap());
let prepared = PreparedBoard::new(board);
let rank = prepared.evaluate([35_u8, 34_u8]); // Jh, Th
assert_eq!(rank.category(), HandCategory::StraightFlush);
```

Construction aggregates the board once and does not retain its card type. Hole
cards may therefore use a different `CardId` implementation. The board IDs must
be five distinct canonical IDs; hole IDs must be distinct from each other and
the board. These conditions follow the same debug-asserted, caller-owned release
contract as `evaluate_7`. Neither hole card must be used. The immutable board is
reusable and performs no heap allocation.

## Rank semantics

`HandRank` implements `Ord`: larger values are stronger, and equality means
the best five-card hands tie. Categories are ordered as follows:

```text
High card < Pair < Two pair < Trips < Straight < Flush
          < Full house < Quads < Straight flush
```

`HandRank::raw()` retains the stable v1 packed `u16` encoding. `category()`
returns the category, and `payload()` its category-local ordering value.
The compact backend changes table addressing, not rank values or ordering.

## Implementation

Cards contribute to thirteen three-bit rank-count lanes and four suit counters.
Original suit masks are retained for flush lookups. If a suit has at least
five cards, its 13-bit mask selects the best flush or straight flush directly.
With only seven cards, a full house or quads cannot coexist with that flush.

Other hands use a dense index over 49,205 rank-count vectors. A carry-free
prefix sum and four three-rank lookups calculate the same ordinal as serial
rank-count indexing, without a per-rank dependency chain. The recurrence,
ordering and packing invariants are documented next to the code in `src/index.rs`.

Core data is 148,458 bytes (about 145 KiB): a 114,858-byte rank binary,
32 KiB of indexing support and 832 bytes of card contributions, excluding
code/alignment. All data is static; no heap indexer is initialized. See
[data/README.md](data/README.md) for the binary layout and identity checks.

## Correctness and performance

The ignored exhaustive test compares complete raw ranks with the unchanged
direct evaluator over all 133,784,560 distinct hands, including ordinary and
prepared evaluation:

```text
cargo test --release exhaustive_all_seven_card_hands -- --ignored --nocapture
```

Routine tests also cover all 49,205 count-vector ordinals, every valid flush
mask in each suit, categories, wheels, debug-only contract assertions, generic
input representations, board partitions, suit permutations and 50,000
deterministic hands against both the direct evaluator and an independent
five-card-subset reference evaluator.

Run the public API benchmarks with:

```text
cargo bench --features bench-internals --bench evaluator
```

The benchmarks compare `Card`, raw `u8`, and a representative transparent
external wrapper across repeated, random, fixed-board, prepared-board and batch
workloads. Compare the same fixtures, compiler settings, CPU placement and
machine load. Historical V1 measurements do not describe the compact backend.

## Development

CI checks formatting, Clippy with warnings denied, default/all-feature tests,
Rustdoc, the complete table checksum and `cargo package`. See
[the workflow](.github/workflows/ci.yml). Exhaustive verification is an explicit
release-mode check rather than part of routine CI.

## Licence

Copyright (c) 2026 Jack Buckley.

Licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT licence](LICENSE-MIT), at your option.
