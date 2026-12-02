//! Criterion benchmarks for the public ordinary and prepared-board APIs.
//!
//! The repeated, distributed, fixed-board and prepared-board groups perform one
//! evaluation per measured iteration. The sequential-batch group measures one
//! complete pass over 4,096 hands; Criterion calculates element throughput from
//! that measured batch time. All generated fixtures are deterministic.

use std::hint::black_box;
use std::time::Duration;

use criterion::measurement::WallTime;
use criterion::{
    BenchmarkGroup, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
};
use eval7_rs::{Card, CardId, PreparedBoard, evaluate_7};

const RANDOM_HAND_COUNT: usize = 4_096;

#[repr(transparent)]
#[derive(Clone, Copy)]
struct ExternalCard(u8);

impl CardId for ExternalCard {
    #[inline]
    fn id(&self) -> u8 {
        self.0
    }
}

fn cards<const N: usize>(text: [&str; N]) -> [Card; N] {
    text.map(|card| card.parse().expect("benchmark card should be valid"))
}

fn random_ids() -> Vec<[u8; 7]> {
    let mut seed = 0xc0ff_ee12_34ab_cdefu64;
    let mut hands = Vec::with_capacity(RANDOM_HAND_COUNT);

    for _ in 0..RANDOM_HAND_COUNT {
        let mut hand = [0; 7];
        let mut seen = 0u64;
        for id in &mut hand {
            loop {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let candidate = ((seed >> 32) % 52) as u8;
                let bit = 1u64 << candidate;
                if seen & bit == 0 {
                    seen |= bit;
                    *id = candidate;
                    break;
                }
            }
        }
        hands.push(hand);
    }
    hands
}

fn fixed_board_ids() -> Vec<[u8; 7]> {
    let board = cards(["As", "Kd", "7h", "4c", "2s"]);
    let board = board.map(Card::id);
    let board_mask = board.iter().fold(0u64, |mask, &id| mask | (1u64 << id));
    let available: Vec<u8> = (0..52)
        .filter(|&id| board_mask & (1u64 << id) == 0)
        .collect();
    let mut hands = Vec::with_capacity(1_081);
    for first in 0..available.len() - 1 {
        for second in first + 1..available.len() {
            hands.push([
                board[0],
                board[1],
                board[2],
                board[3],
                board[4],
                available[first],
                available[second],
            ]);
        }
    }
    assert_eq!(hands.len(), 1_081);
    hands
}

fn as_cards(hands: &[[u8; 7]]) -> Vec<[Card; 7]> {
    hands
        .iter()
        .map(|hand| hand.map(|id| Card::new(id).unwrap()))
        .collect()
}

fn as_external(hands: &[[u8; 7]]) -> Vec<[ExternalCard; 7]> {
    hands.iter().map(|hand| hand.map(ExternalCard)).collect()
}

fn bench_repeated<C: CardId + Copy>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &str,
    hand: [C; 7],
) {
    group.bench_function(name, |bencher| bencher.iter(|| evaluate_7(black_box(hand))));
}

fn bench_round_robin<C: CardId + Copy>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &str,
    hands: &[[C; 7]],
) {
    let mut cursor = 0usize;
    group.bench_function(name, |bencher| {
        bencher.iter(|| {
            let hand = hands[cursor];
            cursor += 1;
            if cursor == hands.len() {
                cursor = 0;
            }
            evaluate_7(black_box(hand))
        })
    });
}

fn bench_prepared<C: CardId + Copy>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &str,
    prepared: &PreparedBoard,
    hands: &[[C; 7]],
) {
    let mut cursor = 0usize;
    group.bench_function(name, |bencher| {
        bencher.iter(|| {
            let hand = black_box(hands[cursor]);
            cursor += 1;
            if cursor == hands.len() {
                cursor = 0;
            }
            prepared.evaluate([hand[5], hand[6]])
        })
    });
}

fn bench_batch<C: CardId + Copy>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &str,
    hands: &[[C; 7]],
) {
    group.bench_with_input(
        BenchmarkId::new(name, hands.len()),
        hands,
        |bencher, hands| {
            bencher.iter(|| {
                let mut checksum = 0u64;
                for &hand in hands {
                    checksum = checksum.wrapping_add(evaluate_7(black_box(hand)).raw() as u64);
                }
                black_box(checksum)
            })
        },
    );
}

fn benchmark_repeated_hand(criterion: &mut Criterion) {
    let cards = cards(["As", "Ks", "Qs", "Js", "Ts", "2d", "3c"]);
    let ids = cards.map(Card::id);
    let external = ids.map(ExternalCard);
    let mut group = criterion.benchmark_group("repeated_hand");

    bench_repeated(&mut group, "card", cards);
    bench_repeated(&mut group, "u8", ids);
    bench_repeated(&mut group, "external", external);
    group.finish();
}

fn benchmark_distributed_hands(criterion: &mut Criterion) {
    let ids = random_ids();
    let cards = as_cards(&ids);
    let external = as_external(&ids);
    let mut group = criterion.benchmark_group("random_distributed");

    bench_round_robin(&mut group, "card", &cards);
    bench_round_robin(&mut group, "u8", &ids);
    bench_round_robin(&mut group, "external", &external);
    group.finish();
}

fn benchmark_fixed_board(criterion: &mut Criterion) {
    let ids = fixed_board_ids();
    let cards = as_cards(&ids);
    let external = as_external(&ids);
    let mut group = criterion.benchmark_group("fixed_board");

    bench_round_robin(&mut group, "card", &cards);
    bench_round_robin(&mut group, "u8", &ids);
    bench_round_robin(&mut group, "external", &external);
    group.finish();
}

fn benchmark_prepared_board(criterion: &mut Criterion) {
    let ids = fixed_board_ids();
    let cards = as_cards(&ids);
    let external = as_external(&ids);
    let prepared_from_cards = PreparedBoard::new(cards[0][..5].try_into().unwrap());
    let prepared_from_ids = PreparedBoard::new(ids[0][..5].try_into().unwrap());
    let prepared_from_external = PreparedBoard::new(external[0][..5].try_into().unwrap());
    let mut group = criterion.benchmark_group("prepared_board");

    bench_prepared(&mut group, "card", &prepared_from_cards, &cards);
    bench_prepared(&mut group, "u8", &prepared_from_ids, &ids);
    bench_prepared(&mut group, "external", &prepared_from_external, &external);
    group.finish();
}

fn benchmark_sequential_batches(criterion: &mut Criterion) {
    let ids = random_ids();
    let cards = as_cards(&ids);
    let external = as_external(&ids);
    let mut group = criterion.benchmark_group("sequential_batch");
    group.throughput(Throughput::Elements(ids.len() as u64));

    bench_batch(&mut group, "card", &cards);
    bench_batch(&mut group, "u8", &ids);
    bench_batch(&mut group, "external", &external);
    group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_secs(3))
        .measurement_time(Duration::from_secs(5))
        .sample_size(100);
    targets =
        benchmark_repeated_hand,
        benchmark_distributed_hands,
        benchmark_fixed_board,
        benchmark_prepared_board,
        benchmark_sequential_batches
}
criterion_main!(benches);
