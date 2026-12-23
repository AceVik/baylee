use super::super::super::tests::admitted_fixture;
use super::*;
use baylee_engine::{
    choice::timeout_answer,
    win::{EndReason, Victor},
};

#[test]
fn private_record_requires_a_complete_matching_host_game() -> Result<()> {
    let plan = admitted_fixture()?;
    let table = plan.table(0).unwrap().0;
    let first = table.starting_seat;
    let seat = 1 - first;
    let start = || plan.duel(0, Opponent::Sharp, seat, 4096);
    assert!(start()?.finish().is_err());
    let mut duel = start()?;
    // Both decks contain only lands. The second player keeps seven,
    // draws first and loses to an empty library under ordinary rules.
    let mut positions = Vec::new();
    let mut index = 0;
    while !duel.step(|view, question| {
        let n = index;
        index += 1;
        let Some(pending) = question else {
            return Ok(None);
        };
        positions.push(n);
        if let Pending::DiscardChoice { count, .. } = pending {
            return Ok(Some(PlayerAction::ChooseObjects {
                objects: view
                    .hand
                    .iter()
                    .take(usize::from(*count))
                    .map(|h| h.id)
                    .collect(),
            }));
        }
        Ok(Some(
            timeout_answer(pending).context("unexpected land-only decision")?,
        ))
    })? {}
    let (host, verified) = duel.finish_with_positions()?;
    assert!(!positions.is_empty() && positions.len() < usize::try_from(index)?);
    assert_eq!(verified, positions);
    let facts = host.facts();
    assert_eq!(facts.result.reason, EndReason::LastPlayerStanding);
    assert_eq!(
        facts.result.winner,
        Some(Victor::Player(PlayerId::new(first)))
    );
    assert_eq!(facts.registration, plan.plan().registration);
    assert_eq!(facts.network.get(), seat);
    assert_eq!(facts.house_seed, table.house_seeds[usize::from(first)]);
    assert_eq!((facts.corrections, facts.refusals), (0, 0));
    assert!(facts.fair_scouting && facts.foresight);
    let bytes = host.private_record();
    let lines: Vec<_> = bytes.split_inclusive(|&b| b == b'\n').collect();
    assert_eq!(lines.len() as u64, facts.decisions + 2);
    let rejected = |v: &[u8]| assert!(facts.verify(v, &[first]).is_err());
    rejected(&bytes[..bytes.len() - 1]);
    let last = lines.len() - 1;
    // Swapping the controllers leaves the initial engine hash unchanged.
    // It must still be rejected as a different assignment.
    let Line::Header { mut preset, .. } = serde_json::from_slice(lines[0])? else {
        anyhow::bail!("missing header");
    };
    let [a, b] = preset.seats.as_mut_slice() else {
        anyhow::bail!("seats")
    };
    std::mem::swap(&mut a.controller, &mut b.controller);
    rejected(&lines[..last].concat());
    rejected(&[bytes, lines[last]].concat());
    rejected(&[bytes, b"partial"].concat());
    for (index, key, value) in [
        (0, "preset", serde_json::to_value(preset)?),
        (last, "winners", serde_json::json!([seat])),
        (last, "reason", serde_json::json!("Draw")),
        (last, "turn", serde_json::json!(0)),
        (1, "by", serde_json::json!("clock")),
        (1, "n", serde_json::json!(85)),
        (1, "hash", serde_json::json!("0000000000000000")),
    ] {
        let mut line: serde_json::Value = serde_json::from_slice(lines[index])?;
        line[key] = value;
        let mut modified = serde_json::to_vec(&line)?;
        modified.push(b'\n');
        let mut changed = lines.clone();
        changed[index] = &modified;
        rejected(&changed.concat());
    }
    Ok(())
}
