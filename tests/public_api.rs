use std::cell::Cell;
use std::mem::{align_of, size_of};
use std::rc::Rc;

use eval7_rs::{Card, CardError, CardId, HandCategory, HandRank, PreparedBoard, evaluate_7};

fn cards<const N: usize>(text: [&str; N]) -> [Card; N] {
    text.map(|card| card.parse().expect("test card should be valid"))
}

struct EngineCard {
    canonical_id: u8,
    _engine_metadata: String,
}

impl CardId for EngineCard {
    fn id(&self) -> u8 {
        self.canonical_id
    }
}

struct CountingCard {
    canonical_id: u8,
    calls: Rc<Cell<usize>>,
}

impl CardId for CountingCard {
    fn id(&self) -> u8 {
        self.calls.set(self.calls.get() + 1);
        self.canonical_id
    }
}

#[test]
fn all_supported_input_representations_return_identical_ranks() {
    let hand = cards(["Ac", "Ad", "Kh", "9s", "7c", "4d", "2h"]);
    let ids = hand.map(Card::id);
    let external = ids.map(|canonical_id| EngineCard {
        canonical_id,
        _engine_metadata: format!("engine-card-{canonical_id}"),
    });

    let expected = evaluate_7(hand);
    assert_eq!(evaluate_7(ids), expected);
    assert_eq!(evaluate_7(external), expected);
    assert_eq!(expected.category(), HandCategory::Pair);
}

#[test]
fn custom_accessors_are_called_once_per_supplied_card() {
    let calls = Rc::new(Cell::new(0));
    let hand = [38, 37, 36, 35, 34, 0, 14].map(|canonical_id| CountingCard {
        canonical_id,
        calls: Rc::clone(&calls),
    });
    assert_eq!(evaluate_7(hand).category(), HandCategory::StraightFlush);
    assert_eq!(calls.get(), 7);

    calls.set(0);
    let board = [38, 37, 36, 0, 14].map(|canonical_id| CountingCard {
        canonical_id,
        calls: Rc::clone(&calls),
    });
    let prepared = PreparedBoard::new(board);
    assert_eq!(calls.get(), 5);

    calls.set(0);
    let holes = [35, 34].map(|canonical_id| CountingCard {
        canonical_id,
        calls: Rc::clone(&calls),
    });
    assert_eq!(
        prepared.evaluate(holes).category(),
        HandCategory::StraightFlush
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn prepared_board_supports_mixed_types_reuse_and_ties() {
    let board = [38_u8, 37, 36, 0, 14];
    let prepared = PreparedBoard::new(board);
    let straight_flush = prepared.evaluate([
        EngineCard {
            canonical_id: 35,
            _engine_metadata: String::from("Jh"),
        },
        EngineCard {
            canonical_id: 34,
            _engine_metadata: String::from("Th"),
        },
    ]);
    let trips = prepared.evaluate(cards(["As", "Ac"]));
    assert_eq!(straight_flush.category(), HandCategory::StraightFlush);
    assert_eq!(trips.category(), HandCategory::Trips);
    assert!(straight_flush > trips);
    assert_eq!(prepared.evaluate([35_u8, 34_u8]), straight_flush);

    let plays_board = PreparedBoard::new(cards(["Ac", "Kd", "Qh", "Js", "Tc"]));
    assert_eq!(
        plays_board.evaluate([0_u8, 14_u8]),
        plays_board.evaluate([1_u8, 15_u8])
    );

    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<PreparedBoard>();
}

#[test]
fn prepared_board_matches_ordinary_evaluation_across_partitions_and_suits() {
    let cases = [
        cards(["Ac", "2d", "3h", "4s", "5c", "Kd", "Qh"]),
        cards(["Ac", "2c", "3c", "4c", "5c", "Kd", "Qh"]),
        cards(["Ac", "Ad", "Ah", "Ks", "Kc", "Kd", "2h"]),
        cards(["Ac", "Ad", "Ah", "As", "Kc", "4d", "2h"]),
        cards(["Ac", "Jc", "9c", "7c", "4c", "Kd", "2h"]),
    ];
    for hand in cases {
        let expected = evaluate_7(hand);
        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    for d in 0..4 {
                        let suits = [a, b, c, d];
                        if (0..4).any(|i| suits[..i].contains(&suits[i])) {
                            continue;
                        }
                        let hand = hand.map(|card| {
                            Card::from_rank_suit(card.rank(), suits[card.suit() as usize]).unwrap()
                        });
                        for first in 0..7 {
                            for second in first + 1..7 {
                                let mut board = [hand[0]; 5];
                                let mut next = 0;
                                for (i, &card) in hand.iter().enumerate() {
                                    if i != first && i != second {
                                        board[next] = card;
                                        next += 1;
                                    }
                                }
                                let prepared = PreparedBoard::new(board);
                                assert_eq!(
                                    prepared.evaluate([hand[first], hand[second]]),
                                    expected
                                );
                                board.reverse();
                                assert_eq!(
                                    PreparedBoard::new(board).evaluate([hand[first], hand[second]]),
                                    expected
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn input_order_does_not_affect_the_rank() {
    let hand = cards(["Ac", "Ad", "Kh", "9s", "7c", "4d", "2h"]);
    let expected = evaluate_7(hand);
    for offset in 0..7 {
        let rotated = std::array::from_fn(|i| hand[(i + offset) % 7]);
        assert_eq!(evaluate_7(rotated), expected);
    }
    let mut reversed = hand;
    reversed.reverse();
    assert_eq!(evaluate_7(reversed), expected);
}

#[test]
fn hand_rank_layout_encoding_and_ordering_are_preserved() {
    assert_eq!(size_of::<HandRank>(), size_of::<u16>());
    assert_eq!(align_of::<HandRank>(), align_of::<u16>());

    let pair = evaluate_7(cards(["Ac", "Ad", "Kh", "9s", "7c", "4d", "2h"]));
    let royal_flush = evaluate_7(cards(["Ac", "Kc", "Qc", "Jc", "Tc", "4d", "2h"]));
    assert_eq!(pair.category(), HandCategory::Pair);
    assert_eq!(royal_flush.category(), HandCategory::StraightFlush);
    assert_eq!(royal_flush.raw(), 0x8009);
    assert!(royal_flush > pair);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "card ID must be in 0..=51")]
fn debug_build_rejects_invalid_ids() {
    let _ = evaluate_7([0_u8, 1, 2, 3, 4, 5, 52]);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "card ID must be in 0..=51")]
fn debug_build_rejects_invalid_board_ids() {
    let _ = PreparedBoard::new([0_u8, 1, 2, 3, 52]);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "card ID must be in 0..=51")]
fn debug_build_rejects_invalid_hole_ids() {
    let prepared = PreparedBoard::new([0_u8, 1, 2, 3, 4]);
    let _ = prepared.evaluate([5_u8, 52]);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "duplicate card ID")]
fn debug_build_rejects_duplicate_seven_card_inputs() {
    let _ = evaluate_7([0_u8, 1, 2, 3, 4, 5, 0]);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "duplicate card ID")]
fn debug_build_rejects_duplicate_boards() {
    let _ = PreparedBoard::new([0_u8, 1, 2, 3, 0]);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "duplicate card ID")]
fn debug_build_rejects_duplicate_hole_cards() {
    let prepared = PreparedBoard::new([0_u8, 1, 2, 3, 4]);
    let _ = prepared.evaluate([5_u8, 5]);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "overlaps the board")]
fn debug_build_rejects_board_overlap() {
    let prepared = PreparedBoard::new([0_u8, 1, 2, 3, 4]);
    let _ = prepared.evaluate([4_u8, 5]);
}

#[test]
fn public_card_constructors_cannot_create_invalid_cards() {
    for id in 0..52 {
        assert!(Card::new(id).is_ok());
    }
    for id in 52..=u8::MAX {
        assert_eq!(Card::new(id), Err(CardError::InvalidId));
    }

    for rank in 0..=u8::MAX {
        for suit in 0..=u8::MAX {
            let valid = (2..=14).contains(&rank) && suit <= 3;
            assert_eq!(Card::from_rank_suit(rank, suit).is_ok(), valid);
        }
    }
}
