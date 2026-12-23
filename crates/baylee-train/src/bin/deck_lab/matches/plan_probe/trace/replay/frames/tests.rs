use super::*;
use baylee_train::convert4::{Asks4, TeamHands, stream_game4_asking};

#[test]
fn actual_frames_must_match_their_probe_in_order() -> Result<()> {
    let record = super::super::tests::seat_record()?;
    let queue = Frames::new(0);
    let mut steps = Vec::new();
    stream_game4_asking(
        &record,
        17,
        true,
        None,
        None,
        None,
        false,
        11,
        None,
        TeamHands::Private,
        Asks4 {
            value_only: true,
            probe: Some(&|p| {
                if queue.waiting.borrow().len() < 2 {
                    let _ = queue.probe(p);
                }
            }),
            ..Default::default()
        },
        |s| {
            if s.seat == 0 && s.seat_input.is_some() && steps.len() < 2 {
                steps.push(s);
            }
            Ok(())
        },
    )
    .map_err(|_| anyhow::anyhow!("test replay failed"))?;
    assert_eq!(steps.len(), 2);
    let fresh = || {
        let q = Frames::new(0);
        for digest in queue.waiting.borrow().iter() {
            q.waiting
                .borrow_mut()
                .push_back(Ok(digest.as_ref().unwrap().clone()));
        }
        q
    };
    assert!(fresh().finish().is_err());
    assert!(fresh().check(&steps[1]).is_err());
    let rejects = |change: fn(&mut Step4)| {
        let mut altered = steps[0].clone();
        change(&mut altered);
        assert!(fresh().check(&altered).is_err());
    };
    rejects(|s| s.step_cursor += 1);
    rejects(|s| s.record_input_n = None);
    rejects(|s| s.seat_input = Some(u32::MAX));
    rejects(|s| s.state.global_feat[0] += 1.);
    rejects(|s| s.cand_entity_idx.push(-1));
    rejects(|s| s.cand_rule_refs.push(vec![]));
    rejects(|s| s.target.single_idx ^= 1);
    steps[1].is_terminal = true;
    for step in &steps {
        queue.check(step).map_err(anyhow::Error::msg)?;
    }
    queue.finish()
}
