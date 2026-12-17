//! The packed net the client runs gives the trainer's scores and picks on
//! every fixture row, through every kernel of this machine, and the
//! definition's on random nets (`MANA-CLIENT-TESTPLAN.md` B1–B5, L2).
mod common;

use baylee_mana_net::fast::kernel::Kernel;
use baylee_mana_net::fast::{PackedNet, Row, Scratch};
use baylee_mana_net::net2::{Candidate, Net, Score, Situation};
use baylee_mana_net::shape2::{
    CANDIDATES, CLASS_FEATURES, CLASSES, CONTEXT, DEMAND_FEATURES, DEMANDS, ROW_BYTES,
};
use common::Rng;

/// The fixture's rows.
fn rows() -> &'static [[u8; ROW_BYTES]] {
    let rows = common::ROWS.as_chunks::<ROW_BYTES>().0;
    assert_eq!(rows.len(), 1_000, "the fixture is 1,000 rows");
    rows
}

/// Row `index` through `kernel` against the trainer's scores and pick.
fn check_row(
    packed: &PackedNet,
    kernel: Kernel,
    scratch: &mut Scratch,
    index: usize,
    scores: &[i32],
    picks: &[i32],
) {
    let name = kernel.kind().name();
    let row = Row::read(&rows()[index]).unwrap_or_else(|| panic!("row {index} reads"));
    let ours = packed.scores(kernel, &row.situation(), scratch);
    assert_eq!(
        ours.len(),
        row.situation().candidates.len(),
        "{name} row {index}: one score a present candidate"
    );
    let theirs = &scores[index * CANDIDATES * 2..][..CANDIDATES * 2];
    for (at, score) in ours.iter().enumerate() {
        let slot = row.slot(at).expect("a slot for every present candidate");
        assert_eq!(
            (score.m, score.f),
            (theirs[2 * slot], theirs[2 * slot + 1]),
            "{name} row {index} slot {slot}"
        );
    }
    let pick = Net::pick(ours).expect("a candidate");
    assert_eq!(
        row.slot(pick).map(|slot| slot as i32),
        Some(picks[index]),
        "{name} row {index}: the pick"
    );
}

/// B1: every row, every kernel: the trainer's M and F of each present
/// candidate and its pick.
#[test]
fn the_packed_net_gives_jax_scores_on_every_fixture_row() {
    let packed = PackedNet::from_bytes(common::NET).expect("the fixture's net");
    let (scores, picks) = (common::scores(), common::picks());
    assert_eq!(scores.len(), 1_000 * CANDIDATES * 2);
    assert_eq!(picks.len(), 1_000);
    for kernel in Kernel::available() {
        let mut scratch = Scratch::new(packed.width());
        for index in 0..1_000 {
            check_row(&packed, kernel, &mut scratch, index, &scores, &picks);
        }
    }
}

/// B2: one scratch for every row, forwards, backwards and each row twice:
/// nothing of the row before stays behind.
#[test]
fn one_scratch_serves_rows_in_any_order() {
    let packed = PackedNet::from_bytes(common::NET).expect("the fixture's net");
    let (scores, picks) = (common::scores(), common::picks());
    let order = (0..1_000)
        .chain((0..1_000).rev())
        .chain((0..1_000).flat_map(|index| [index, index]));
    for kernel in Kernel::available() {
        let mut scratch = Scratch::new(packed.width());
        for index in order.clone() {
            check_row(&packed, kernel, &mut scratch, index, &scores, &picks);
        }
    }
}

/// A random situation: 1..=32 class tokens, 1..=16 demand tokens, 1..=32
/// candidates, every feature byte anything (so `clamp` caps some).
struct Random {
    classes: Vec<[u8; CLASS_FEATURES]>,
    demands: Vec<[u8; DEMAND_FEATURES]>,
    context: [u8; CONTEXT],
    candidates: Vec<Candidate>,
}

impl Random {
    fn new(rng: &mut Rng) -> Self {
        fn token<const N: usize>(rng: &mut Rng) -> [u8; N] {
            let mut out = [0; N];
            for value in &mut out {
                *value = rng.byte();
            }
            out
        }
        let classes = (0..rng.within(1, CLASSES)).map(|_| token(rng)).collect();
        let demands = (0..rng.within(1, DEMANDS)).map(|_| token(rng)).collect();
        let context = token(rng);
        let candidates = (0..rng.within(1, CANDIDATES))
            .map(|_| {
                let mut used = [0; CLASSES];
                for value in &mut used {
                    *value = rng.byte();
                }
                Candidate {
                    used,
                    taps: rng.byte(),
                    priced: rng.byte(),
                    planner: rng.chance(30),
                    pay: rng.next() as u16,
                    pair: rng.next() as u32,
                    creatures: rng.byte(),
                    power: rng.byte(),
                    life: rng.byte(),
                    permanents: rng.byte(),
                }
            })
            .collect();
        Self {
            classes,
            demands,
            context,
            candidates,
        }
    }

    fn situation(&self) -> Situation<'_> {
        Situation {
            classes: &self.classes,
            demands: &self.demands,
            context: &self.context,
            candidates: &self.candidates,
        }
    }
}

/// B3: 200 random nets (width 16, 32, 64 or 96, one to three rounds, every
/// weight any `i8`, shifts anywhere the format allows) on 20 random
/// situations each: the packed net is the definition through every kernel.
#[test]
fn fuzzed_weights_give_the_definitions_scores() {
    const SEED: u64 = 0xB3B3_5EED_0000_0003;
    let mut rng = Rng(SEED);
    let mut without_planner = 0;
    for net_at in 0..200 {
        let width = [16, 32, 64, 96][rng.below(4) as usize];
        let rounds = rng.within(1, 3);
        let reads_planner = rng.chance(70);
        let bytes = common::random_net(&mut rng, width, rounds, reads_planner);
        let net = Net::from_bytes(&bytes)
            .unwrap_or_else(|why| panic!("seed {SEED:#x} net {net_at}: {why:?}"));
        let packed = PackedNet::new(&net);
        assert_eq!(packed.width(), width);
        assert_eq!(packed.reads_planner(), reads_planner);
        assert_eq!(net.reads_planner(), reads_planner);
        without_planner += usize::from(!reads_planner);
        let mut scratch = Scratch::new(width);
        for situation_at in 0..20 {
            let random = Random::new(&mut rng);
            let at = random.situation();
            let want: Vec<Score> = net.scores(&at);
            for kernel in Kernel::available() {
                assert_eq!(
                    packed.scores(kernel, &at, &mut scratch),
                    &want[..],
                    "seed {SEED:#x} net {net_at} (w{width} r{rounds}) situation {situation_at} kernel {}",
                    kernel.kind().name()
                );
            }
        }
    }
    assert!(without_planner > 0, "a net without the planner column");
}

/// B4: a scratch made for another width is refused, not misread.
#[test]
#[should_panic(expected = "a scratch of another width")]
fn a_scratch_of_another_width_is_refused() {
    let packed = PackedNet::from_bytes(common::NET).expect("the fixture's net");
    let row = Row::read(&rows()[0]).expect("a row");
    let mut scratch = Scratch::new(packed.width() / 2);
    let _ = packed.scores(Kernel::SCALAR, &row.situation(), &mut scratch);
}

/// B5: the built-in file is the one its sidecar names, and is named so.
#[cfg(feature = "embedded-model")]
#[test]
fn the_model_file_is_what_the_sidecar_says() {
    use baylee_mana_net::model::{
        self, EMBEDDED, EMBEDDED_SUM, FALLBACK_V2, FALLBACK_V2_SUM, Model,
    };
    for (bytes, sum) in [(EMBEDDED, EMBEDDED_SUM), (FALLBACK_V2, FALLBACK_V2_SUM)] {
        assert_eq!(Some(model::checksum(bytes)), model::parse_sum(sum));
    }
    // The shipped net: the P7 net (`models/mana-v3-p7.bmn`).
    let embedded = Model::embedded().expect("the built-in model verifies");
    assert_eq!(embedded.id().to_string(), "bmn3-w64r2-a96ddc40ac4adb46");
    assert_eq!(embedded.id().bytes, 81_936);
    // The v2 fallback: the net the client shipped before, the fixture's.
    let fallback = Model::fallback_v2().expect("the fallback verifies");
    assert_eq!(fallback.id().to_string(), "bmn2-w64r2-a7385770381a5040");
    assert_eq!(fallback.id().bytes, 81_160);
    assert_eq!(FALLBACK_V2, common::NET, "the fallback is the fixture's");
    for bytes in [EMBEDDED, common::NET, b"", b"BMN2"] {
        let text = model::sum_text(bytes);
        assert!(text.ends_with('\n'), "{text:?}");
        assert_eq!(model::parse_sum(&text), Some(model::checksum(bytes)));
    }
}

/// L2: the gate's guard that the build holds a model that verifies; a
/// `.bmn` swapped without its `.sum` would otherwise only make the
/// heuristic pay, quietly.
#[cfg(feature = "embedded-model")]
#[test]
fn the_embedded_model_verifies() {
    let model = baylee_mana_net::model::Model::embedded();
    assert_eq!(
        model.as_ref().err(),
        None,
        "the built-in model fails its check"
    );
}
