//! The v2 net answers what the trainer's integer forward answered
//! (`tools/trainer/mana_jax`, `model2.forward(INT, ...)`) for the same rows,
//! bit for bit: M and F of every present candidate, and the lexicographic pick.
//! The fixture is `mana_jax.train2`'s own export: the net it chose
//! (`data/v2/net.bmn`), 1,000 rows of `mana4-shard-v2` (half of them with two or
//! more candidates tied at the greatest M, so the tie-break is exercised), the
//! trainer's scores (little-endian `i32`, M then F for each of the 32 slots) and
//! its pick per row (the slot, little-endian `i32`).
use baylee_mana_net::net2::{Net, Score};
use baylee_mana_net::shape2::{CANDIDATE_BYTES, CANDIDATES, FLAG_PRESENT, OFFSETS, ROW_BYTES, at};

fn i32s(bytes: &[u8]) -> Vec<i32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&b| i32::from_le_bytes(b))
        .collect()
}

#[test]
fn scores_and_picks_are_the_trainers_on_a_thousand_rows() {
    let net = Net::from_bytes(include_bytes!("data/v2/net.bmn")).expect("a weights file");
    let rows = include_bytes!("data/v2/rows.bin");
    let scores = i32s(include_bytes!("data/v2/scores.bin"));
    let picks = i32s(include_bytes!("data/v2/picks.bin"));
    assert_eq!(rows.len() % ROW_BYTES, 0);
    let count = rows.len() / ROW_BYTES;
    assert_eq!(count, 1000, "the fixture is 1,000 rows");
    assert_eq!(scores.len(), count * CANDIDATES * 2);
    assert_eq!(picks.len(), count);
    let (mut compared, mut tied_rows, mut picks_checked) = (0, 0, 0);
    for (index, row) in rows.as_chunks::<ROW_BYTES>().0.iter().enumerate() {
        let (slot, ours) = net.row_pick(row).expect("a row with a candidate");
        assert_eq!(
            i32::try_from(slot).unwrap(),
            picks[index],
            "row {index}: the pick"
        );
        picks_checked += 1;
        let theirs = &scores[index * CANDIDATES * 2..][..CANDIDATES * 2];
        let top = ours.iter().flatten().map(|s| s.m).max().unwrap();
        tied_rows += usize::from(ours.iter().flatten().filter(|s| s.m == top).count() > 1);
        for (slot, ours) in ours.iter().enumerate() {
            let candidate = &row[OFFSETS[3] + slot * CANDIDATE_BYTES..];
            assert_eq!(ours.is_some(), candidate[at::FLAGS] & FLAG_PRESENT != 0);
            if let Some(Score { m, f }) = ours {
                assert_eq!(
                    (*m, *f),
                    (theirs[2 * slot], theirs[2 * slot + 1]),
                    "row {index} slot {slot}"
                );
                compared += 1;
            }
        }
    }
    assert_eq!(picks_checked, 1000);
    assert!(compared > 2000, "the fixture holds real candidates");
    assert!(
        tied_rows >= 100,
        "the fixture exercises the tie-break: {tied_rows} rows tie at the top M"
    );
}

#[test]
fn a_truncated_file_is_refused() {
    let whole = include_bytes!("data/v2/net.bmn");
    assert!(Net::from_bytes(&whole[..whole.len() - 1]).is_err());
    let mut longer = whole.to_vec();
    longer.push(0);
    assert!(Net::from_bytes(&longer).is_err());
}
