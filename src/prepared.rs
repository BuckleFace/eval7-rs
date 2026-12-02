#[cfg(debug_assertions)]
use crate::evaluator::extract_ids;
use crate::hybrid::HandState;
use crate::{CardId, HandRank};

/// A prepared five-card board reusable with different two-card hands.
///
/// Uses the same evaluator and rank ordering as [`crate::evaluate_7`]. The board
/// is aggregated once and the input card type is not retained, so hole cards
/// may use a different [`CardId`] implementation. Board and hole-card order do
/// not affect the result.
///
/// The immutable object requires no heap allocation or shared initialization;
/// all indexing support and rank tables are embedded in the library. It can be
/// copied or shared for repeated evaluation without mutation.
///
/// # Examples
///
/// ```
/// use eval7_rs::{Card, HandCategory, PreparedBoard};
///
/// let board = ["Ah", "Kh", "Qh", "2c", "3d"]
///     .map(|text| text.parse::<Card>().unwrap());
/// let prepared = PreparedBoard::new(board);
/// let straight_flush = prepared.evaluate([35_u8, 34_u8]); // Jh, Th
/// let trips = prepared.evaluate([51_u8, 12_u8]); // As, Ac
///
/// assert_eq!(straight_flush.category(), HandCategory::StraightFlush);
/// assert_eq!(trips.category(), HandCategory::Trips);
/// assert!(straight_flush > trips);
/// ```
#[derive(Clone, Copy)]
pub struct PreparedBoard {
    state: HandState,
}

impl PreparedBoard {
    /// Prepares five distinct board cards in any order.
    ///
    /// Each [`CardId`] accessor is called exactly once. IDs must be in `0..=51`
    /// and pairwise distinct. Debug builds assert those preconditions; release
    /// builds perform no explicit validation. Invalid input may panic or make
    /// later evaluations meaningless, but cannot cause undefined behavior. An
    /// in-range value using a different deck encoding cannot be detected.
    #[inline]
    pub fn new<C: CardId>(board: [C; 5]) -> Self {
        #[cfg(debug_assertions)]
        {
            let ids = extract_ids(board);
            crate::evaluator::debug_assert_distinct(&ids);
            Self {
                state: HandState::from_ids(ids),
            }
        }
        #[cfg(not(debug_assertions))]
        {
            Self {
                state: HandState::from_cards_5(board),
            }
        }
    }

    /// Evaluates two hole cards against this board without changing it.
    ///
    /// Returns the rank of the best five-card hand among all seven cards. Neither
    /// hole card is required to be used, and hole-card order is immaterial.
    ///
    /// Each [`CardId`] accessor is called exactly once. Both IDs must be in
    /// `0..=51`, distinct from each other, and absent from the prepared board.
    /// Debug builds assert those preconditions; release builds perform no
    /// explicit validation. Invalid input may panic or return a meaningless
    /// rank, but cannot cause undefined behavior. An in-range value using a
    /// different deck encoding cannot be detected.
    #[inline]
    pub fn evaluate<C: CardId>(&self, holes: [C; 2]) -> HandRank {
        #[cfg(debug_assertions)]
        {
            let ids = extract_ids(holes);
            crate::evaluator::debug_assert_distinct(&ids);
            for &id in &ids {
                debug_assert!(
                    !self.state.contains_id(id),
                    "card ID {id} overlaps the board"
                );
            }
            let mut state = self.state;
            for id in ids {
                state.add_id(id);
            }
            state.rank()
        }
        #[cfg(not(debug_assertions))]
        {
            // Copying the aggregate leaves this board immutable and reusable.
            let mut state = self.state;
            state.add_cards_2(holes);
            state.rank()
        }
    }
}
