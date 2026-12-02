//! Packed-card aggregation and flush/non-flush dispatch shared by ordinary and
//! prepared-board evaluation.

#[cfg(not(debug_assertions))]
use crate::CardId;
use crate::HandRank;
use crate::index::{NON_FLUSH_ENTRIES, non_flush_index};
use crate::table::rank_at;

const SUIT_BIAS: u64 = 0x3333u64 << 48;
const FLUSH_BITS: u64 = 0x8888u64 << 48;
const RANK_COUNT_MASK: u64 = (1u64 << 39) - 1;

const fn contributions() -> [[u64; 2]; 52] {
    let mut cards = [[0; 2]; 52];
    let mut id = 0;
    while id < 52 {
        cards[id] = [
            (1u64 << (3 * (id % 13))) | (1u64 << (48 + 4 * (id / 13))),
            1u64 << id,
        ];
        id += 1;
    }
    cards
}

static CONTRIBUTIONS: [[u64; 2]; 52] = contributions();

#[derive(Clone, Copy)]
pub(crate) struct HandState {
    // Thirteen three-bit rank counts, plus four biased suit-count nibbles.
    key: u64,
    // Original suit-major card bits: four adjacent 13-bit rank masks. Retain
    // suit alignment so a prepared board can be extended with real hole cards.
    cards: u64,
}

impl HandState {
    #[inline]
    pub(crate) fn empty() -> Self {
        Self {
            key: SUIT_BIAS,
            cards: 0,
        }
    }

    #[cfg(debug_assertions)]
    #[inline]
    pub(crate) fn from_ids<const N: usize>(ids: [u8; N]) -> Self {
        let mut state = Self::empty();
        for id in ids {
            state.add_id(id);
        }
        state
    }

    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn from_cards_7<C: CardId>(cards: [C; 7]) -> Self {
        let [a, b, c, d, e, f, g] = cards;
        let mut state = Self::empty();
        state.add_card(a);
        state.add_card(b);
        state.add_card(c);
        state.add_card(d);
        state.add_card(e);
        state.add_card(f);
        state.add_card(g);
        state
    }

    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn from_cards_5<C: CardId>(cards: [C; 5]) -> Self {
        let [a, b, c, d, e] = cards;
        let mut state = Self::empty();
        state.add_card(a);
        state.add_card(b);
        state.add_card(c);
        state.add_card(d);
        state.add_card(e);
        state
    }

    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn add_cards_2<C: CardId>(&mut self, cards: [C; 2]) {
        let [a, b] = cards;
        self.add_card(a);
        self.add_card(b);
    }

    #[cfg(not(debug_assertions))]
    #[inline(always)]
    fn add_card<C: CardId>(&mut self, card: C) {
        self.add_id(card.id());
    }

    #[cfg(debug_assertions)]
    #[inline]
    pub(crate) fn contains_id(self, id: u8) -> bool {
        self.cards & (1u64 << id) != 0
    }

    #[inline]
    pub(crate) fn add_id(&mut self, id: u8) {
        let [count, mask] = CONTRIBUTIONS[id as usize];
        // At most seven additions: even duplicate inputs cannot
        // carry between three-bit rank digits or biased suit nibbles (max 10).
        self.key += count;
        self.cards |= mask;
    }

    /// Requires a seven-card aggregate; distinct cards are needed for its rank.
    #[inline]
    pub(crate) fn index(self) -> usize {
        // Bias three means a suit nibble's high bit becomes set at five cards.
        // With seven cards at most one suit qualifies; its bit is at 51+4*suit.
        let qualifying = self.key & FLUSH_BITS;
        if qualifying != 0 {
            let suit = (qualifying.trailing_zeros() - 51) / 4;
            let mask = ((self.cards >> (13 * suit)) & 0x1fff) as usize;
            // A flush leaves at most two off-suit cards. Quads and full houses
            // each require at least three, so neither can beat this flush.
            // The direct mask table already accounts for straight flushes.
            NON_FLUSH_ENTRIES + mask
        } else {
            non_flush_index(self.key & RANK_COUNT_MASK)
        }
    }

    #[inline]
    pub(crate) fn rank(self) -> HandRank {
        rank_at(self.index())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_cards_do_not_carry_between_fields() {
        for id in 0..52 {
            let mut state = HandState::empty();
            for _ in 0..7 {
                state.add_id(id);
            }
            assert_eq!(state.key & RANK_COUNT_MASK, 7 << (3 * (id % 13)));
            assert_eq!((state.key >> (48 + 4 * (id / 13))) & 15, 10);
        }
    }
}
