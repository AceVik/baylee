//! The net answers what the trainer's integer forward answered
//! (`tools/trainer/mana_jax`, `model.forward(INT, ...)`) for the same rows,
//! bit for bit. The fixture is a small net trained on house self-play rows:
//! `net.bmn`, 24 rows of `mana4-shard-v1`, and the trainer's scores, one
//! little-endian `i32` per candidate slot.
use baylee_mana_net::Net;
use baylee_mana_net::shape::{CANDIDATES, ROW_BYTES};

#[test]
fn scores_are_the_trainers() {
    let net = Net::from_bytes(include_bytes!("data/net.bmn")).expect("a weights file");
    let rows = include_bytes!("data/rows.bin");
    let scores: Vec<i32> = include_bytes!("data/scores.bin")
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&bytes| i32::from_le_bytes(bytes))
        .collect();
    assert_eq!(rows.len(), 24 * ROW_BYTES);
    let mut compared = 0;
    for (row, theirs) in rows
        .as_chunks::<ROW_BYTES>()
        .0
        .iter()
        .zip(scores.as_chunks::<CANDIDATES>().0)
    {
        let ours = net.row_scores(row).expect("a row");
        for (ours, theirs) in ours.iter().zip(theirs) {
            if let Some(ours) = ours {
                assert_eq!(ours, theirs);
                compared += 1;
            }
        }
    }
    assert!(compared > 48, "the fixture holds real candidates");
}

#[test]
fn a_truncated_file_is_refused() {
    let whole = include_bytes!("data/net.bmn");
    assert!(Net::from_bytes(&whole[..whole.len() - 1]).is_err());
    let mut longer = whole.to_vec();
    longer.push(0);
    assert!(Net::from_bytes(&longer).is_err());
}
