# Changelog

## 0.3.0 — 2026-12-02

- Remove the stateless `Evaluator` wrapper. Use the existing `evaluate_7` and
  `PreparedBoard` entry points directly.
- Add the `CardId` trait and accept generic card inputs in `evaluate_7`,
  `PreparedBoard::new` and `PreparedBoard::evaluate`. The library `Card`, raw
  `u8` IDs and downstream card types all use the same static-dispatch API.
- Replace checked `Result` returns and `evaluate_7_unchecked` with one caller-
  validated contract returning `HandRank` directly. IDs and distinctness are
  asserted in debug builds; release builds perform no explicit validation.
- Remove `EvaluationError`. Migration requires removing `unwrap`/`?` from
  evaluation calls, replacing `evaluate_7_unchecked` with `evaluate_7`, and
  implementing `CardId` when evaluating an existing engine's card type.
- Preserve the hybrid algorithm, safe Rust implementation and exact packed
  `HandRank` values. `HandRank` now explicitly uses `#[repr(transparent)]`.
- Refresh the README and Rustdoc for the generic API, caller-owned input
  contract, suit-major card IDs, prepared boards and measured performance.

## 0.2.0 — 2026-10-17

- Replace the suit-canonical V1 backend with compact rank-count and flush
  lookups. Core lookup/support data is now 148,458 bytes (about 145 KiB),
  including a 114,858-byte rank binary instead of the former 12,018,382-byte
  binary. Evaluation requires no heap allocation or runtime table generation.
- Add `PreparedBoard` for checked evaluation of two hole cards against a
  validated, reusable five-card board.
- Preserve existing evaluation signatures, duplicate rejection and the exact
  `HandRank` encoding and ordering. The unchecked API remains safe Rust and
  requires distinct cards.
- Verify checked, unchecked and prepared-board results against the direct
  evaluator over all 133,784,560 distinct seven-card hands, with no mismatches.

Local matched benchmarks improved across all measured ordinary-evaluation
fixtures. Measurements and their limitations are recorded in
[the backend PR](https://github.com/BuckleFace/eval7-rs/pull/5); timings depend on
the workload, compiler and machine. The minimum supported Rust version remains
1.85, with no runtime dependencies.
