//! Exact seven-card poker hand evaluation using embedded compact rank tables.
//!
//! [`evaluate_7`] accepts the library's validated [`Card`], raw suit-major `u8`
//! IDs, or downstream card types implementing [`CardId`]. [`PreparedBoard`]
//! aggregates a five-card board once for repeated evaluation with different
//! two-card hands; board and hole cards may use different input types.
//!
//! Card IDs use `suit * 13 + (rank - 2)`: suits are clubs through spades
//! in `0..=3`, and ranks are deuce through ace in `2..=14`. Inputs must use IDs
//! in `0..=51` and be distinct within each seven-card combination. These
//! caller-owned preconditions are asserted in debug builds. Release builds
//! perform no explicit validation; invalid inputs may panic or return
//! meaningless ranks, but cannot cause undefined behavior.
//!
//! The evaluator aggregates rank multiplicities and suit masks. Flushes use a
//! direct suit-mask lookup; other hands use a dense combinatorial rank-count
//! index. All support data is static, with no runtime allocation or file access.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "bench-internals")]
#[doc(hidden)]
pub mod benchmark_support;
#[cfg(feature = "bench-internals")]
mod canonical;
mod card;
#[cfg(test)]
mod direct;
mod evaluator;
mod hybrid;
mod index;
mod prepared;
mod rank;
#[cfg(test)]
mod reference;
#[cfg(test)]
mod state;
mod table;
#[cfg(test)]
mod tables;
#[cfg(test)]
mod tests;

pub use card::{Card, CardError, CardId};
pub use evaluator::evaluate_7;
pub use prepared::PreparedBoard;
pub use rank::{HandCategory, HandRank};
