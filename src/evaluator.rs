use crate::hybrid::HandState;
use crate::{CardId, HandRank};

/// Returns the rank of the best five-card hand among seven distinct cards.
///
/// Card order does not affect the result. Inputs may be [`crate::Card`], raw
/// suit-major `u8` IDs, or downstream types implementing [`CardId`].
///
/// Each [`CardId`] accessor is called exactly once. The returned IDs must be in
/// `0..=51` and pairwise distinct. Debug builds assert those preconditions;
/// release builds perform no explicit validation. Invalid input may panic or
/// return a meaningless rank, but cannot cause undefined behavior. An in-range
/// value using a different deck encoding cannot be detected.
///
/// # Examples
///
/// ```
/// use eval7_rs::{Card, HandCategory, evaluate_7};
///
/// let cards = ["Ah", "Kh", "Qh", "Jh", "Th", "2c", "3d"]
///     .map(|text| text.parse::<Card>().unwrap());
/// let rank = evaluate_7(cards);
///
/// assert_eq!(rank.category(), HandCategory::StraightFlush);
/// ```
///
/// Raw suit-major IDs and downstream card types use the same entry point:
///
/// ```
/// use eval7_rs::{CardId, evaluate_7};
///
/// struct EngineCard { card_id: u8, _engine_flags: u32 }
/// impl CardId for EngineCard {
///     fn id(&self) -> u8 { self.card_id }
/// }
///
/// let ids = [51_u8, 50, 49, 48, 47, 13, 1];
/// let cards = ids.map(|card_id| EngineCard { card_id, _engine_flags: 0 });
/// assert_eq!(evaluate_7(ids), evaluate_7(cards));
/// ```
#[inline(always)]
pub fn evaluate_7<C: CardId>(cards: [C; 7]) -> HandRank {
    #[cfg(debug_assertions)]
    {
        let ids = extract_ids(cards);
        debug_assert_distinct(&ids);
        HandState::from_ids(ids).rank()
    }
    #[cfg(not(debug_assertions))]
    {
        HandState::from_cards_7(cards).rank()
    }
}

#[cfg(debug_assertions)]
#[inline]
pub(crate) fn extract_ids<C: CardId, const N: usize>(cards: [C; N]) -> [u8; N] {
    cards.map(|card| card.id())
}

#[cfg(debug_assertions)]
#[inline]
pub(crate) fn debug_assert_distinct<const N: usize>(ids: &[u8; N]) {
    let mut seen = 0u64;
    for &id in ids {
        debug_assert!(id < 52, "card ID must be in 0..=51, got {id}");
        let bit = 1u64 << id;
        debug_assert!(seen & bit == 0, "duplicate card ID {id}");
        seen |= bit;
    }
}
