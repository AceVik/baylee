//! The v3 net answers what the trainer's integer forward answered
//! (`tools/trainer/mana_jax`, `model3.forward(INT, ...)`) for the same v3 rows,
//! bit for bit: M and F of every present candidate and the lexicographic pick.
//! Two fixtures, one per input mode: `serve` (a net trained on the static mana
//! left, riders and mana later 0) and `census` (trained on the resolved fork's
//! answers; its header says so). Each is `mana_jax.train3`'s own export: the
//! net, the rows as the shards hold them (`mana4-shard-v3`, half of them with
//! two or more candidates tied at the greatest M), the trainer's scores
//! (little-endian `i32`, M then F for each of the 32 slots) and its pick.
use baylee_mana_net::net2;
use baylee_mana_net::net3::{Net, RowParts};
use baylee_mana_net::shape2::{CANDIDATE_BYTES, CANDIDATES, FLAG_PRESENT, OFFSETS, at};
use baylee_mana_net::shape3::{self, ROW_BYTES};

fn i32s(bytes: &[u8]) -> Vec<i32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&b| i32::from_le_bytes(b))
        .collect()
}

fn check(net: &[u8], rows: &[u8], scores: &[u8], picks: &[u8], census: bool, least: usize) {
    let net = Net::from_bytes(net).expect("a BMN3 file");
    assert_eq!(net.census_inputs(), census, "the header names the inputs");
    assert!(net.reads_planner());
    let scores = i32s(scores);
    let picks = i32s(picks);
    assert_eq!(rows.len() % ROW_BYTES, 0);
    let count = rows.len() / ROW_BYTES;
    assert!(count >= least);
    assert_eq!(scores.len(), count * CANDIDATES * 2);
    assert_eq!(picks.len(), count);
    let (mut compared, mut tied_rows, mut fallbacks, mut outside) = (0, 0, 0, 0);
    for (index, row) in rows.as_chunks::<ROW_BYTES>().0.iter().enumerate() {
        shape3::check_labels(row).expect("a row whose labels read back");
        fallbacks += usize::from(shape3::fell_back(row));
        outside += usize::from(shape3::source(row) != shape3::from::HAND);
        let (slot, ours) = net.row_pick(row, census).expect("a row with a candidate");
        assert_eq!(
            i32::try_from(slot).unwrap(),
            picks[index],
            "row {index}: the pick"
        );
        let theirs = &scores[index * CANDIDATES * 2..][..CANDIDATES * 2];
        let top = ours.iter().flatten().map(|s| s.m).max().unwrap();
        tied_rows += usize::from(ours.iter().flatten().filter(|s| s.m == top).count() > 1);
        for (slot, ours) in ours.iter().enumerate() {
            let candidate = &row[OFFSETS[3] + slot * CANDIDATE_BYTES..];
            assert_eq!(ours.is_some(), candidate[at::FLAGS] & FLAG_PRESENT != 0);
            if let Some(net2::Score { m, f }) = ours {
                assert_eq!(
                    (*m, *f),
                    (theirs[2 * slot], theirs[2 * slot + 1]),
                    "row {index} slot {slot}"
                );
                compared += 1;
            }
        }
        // `row_scores` is `row_pick` without the pick, and the net's own flag chooses the inputs.
        assert_eq!(net.row_scores(row).unwrap(), ours);
        // The parts a caller builds by hand score the same.
        let parts = RowParts::read(row, census).unwrap();
        assert_eq!(
            net.scores(&parts.situation()).len(),
            parts.slots.iter().flatten().count()
        );
    }
    assert!(compared > 500, "the fixture holds real candidates");
    assert!(
        tied_rows * 3 >= count,
        "the tie-break is exercised: {tied_rows} of {count} rows"
    );
    assert!(fallbacks > 0 || count < 100, "a FALLBACK row is among them");
    assert!(
        outside > 0 || count < 100,
        "a cast from outside the hand is among them"
    );
}

#[test]
fn a_serve_net_scores_the_trainers_rows_bit_for_bit() {
    check(
        include_bytes!("data/v3/serve/net.bmn"),
        include_bytes!("data/v3/serve/rows.bin"),
        include_bytes!("data/v3/serve/scores.bin"),
        include_bytes!("data/v3/serve/picks.bin"),
        false,
        300,
    );
}

#[test]
fn a_census_net_scores_the_trainers_rows_bit_for_bit() {
    check(
        include_bytes!("data/v3/census/net.bmn"),
        include_bytes!("data/v3/census/rows.bin"),
        include_bytes!("data/v3/census/scores.bin"),
        include_bytes!("data/v3/census/picks.bin"),
        true,
        150,
    );
}

#[test]
fn the_two_formats_refuse_each_other() {
    let v2 = include_bytes!("data/v2/net.bmn");
    let v3 = include_bytes!("data/v3/serve/net.bmn");
    assert!(Net::from_bytes(v2).is_err());
    assert!(net2::Net::from_bytes(v3).is_err());
    assert!(Net::from_bytes(&v3[..v3.len() - 1]).is_err());
    let mut longer = v3.to_vec();
    longer.push(0);
    assert!(Net::from_bytes(&longer).is_err());
}

/// The census inputs differ from the serve ones only where the fork's answers differ from the static ones.
#[test]
fn the_census_reading_of_a_row_differs_from_the_serve_reading_only_in_the_added_fields() {
    let rows = include_bytes!("data/v3/serve/rows.bin");
    let net = Net::from_bytes(include_bytes!("data/v3/census/net.bmn")).unwrap();
    let mut differing = 0;
    for row in rows.as_chunks::<ROW_BYTES>().0 {
        let serve = net.row_scores_with(row, false).unwrap();
        let census = net.row_scores_with(row, true).unwrap();
        assert_eq!(serve.len(), census.len());
        differing += usize::from(serve != census);
        if shape3::fell_back(row) {
            assert_eq!(
                serve, census,
                "a FALLBACK row has no fork answer: the serve inputs stand"
            );
        }
    }
    assert!(differing > 0);
}

/// The candidate net of the full P7 run (`models/mana-v3-p7.bmn`, the same bytes as `p7/net.bmn`):
/// 1,000 rows of the gate sets scored by the JAX integer forward.
#[test]
fn the_p7_candidate_net_scores_the_trainers_rows_bit_for_bit() {
    assert_eq!(
        include_bytes!("data/v3/p7/net.bmn").as_slice(),
        include_bytes!("../models/mana-v3-p7.bmn").as_slice()
    );
    check(
        include_bytes!("data/v3/p7/net.bmn"),
        include_bytes!("data/v3/p7/rows.bin"),
        include_bytes!("data/v3/p7/scores.bin"),
        include_bytes!("data/v3/p7/picks.bin"),
        false,
        1000,
    );
}
