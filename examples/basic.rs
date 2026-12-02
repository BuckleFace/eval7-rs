use eval7_rs::{Card, CardId, HandCategory, PreparedBoard, evaluate_7};

struct EngineCard {
    canonical_id: u8,
    _engine_flags: u32,
}

impl CardId for EngineCard {
    fn id(&self) -> u8 {
        self.canonical_id
    }
}

fn main() {
    let straight_flush = ["As", "Ks", "Qs", "Js", "Ts", "2d", "3c"]
        .map(|text| text.parse::<Card>().expect("valid card literal"));
    let pair = ["Ac", "Ad", "Kh", "9s", "7c", "4d", "2h"]
        .map(|text| text.parse::<Card>().expect("valid card literal"));

    let straight_flush_rank = evaluate_7(straight_flush);
    let pair_rank = evaluate_7(pair);
    let raw_rank = evaluate_7([51_u8, 50, 49, 48, 47, 13, 1]);
    let engine_rank = evaluate_7(
        [51_u8, 50, 49, 48, 47, 13, 1].map(|canonical_id| EngineCard {
            canonical_id,
            _engine_flags: 0,
        }),
    );

    let board = PreparedBoard::new([38_u8, 37, 36, 0, 14]);
    let prepared_rank = board.evaluate([35_u8, 34]);

    assert_eq!(straight_flush_rank.category(), HandCategory::StraightFlush);
    assert!(straight_flush_rank > pair_rank);
    assert_eq!(raw_rank, straight_flush_rank);
    assert_eq!(engine_rank, straight_flush_rank);
    assert_eq!(prepared_rank.category(), HandCategory::StraightFlush);
    println!("packed rank: {}", straight_flush_rank.raw());
}
