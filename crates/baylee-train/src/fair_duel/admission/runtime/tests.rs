use super::super::tests::admitted_fixture;
use super::*;

#[test]
fn each_encoder_observes_its_seat_before_either_action() -> Result<()> {
    let plan = admitted_fixture()?;
    for context in [
        ViewContext4::Plain,
        ViewContext4::Choice,
        ViewContext4::Payment,
        ViewContext4::Announcement,
    ] {
        for seat in [0, 1] {
            let mut duel = plan.duel(0, Opponent::Sharp, seat, 64)?;
            let mut observations = 0;
            let mut answered = false;
            let viewer = PlayerId::new(seat);
            while !answered {
                let house = duel.session.needs_pump();
                let before = duel.session.decision_seq();
                assert!(before < 32);
                assert!(!duel.advance(context, |passive, asked| {
                    observations += 1;
                    assert_eq!(passive.seat, viewer);
                    assert_eq!(asked.is_none(), house);
                    let Some((pending, active)) = asked else {
                        return Ok(None);
                    };
                    assert_eq!(pending.asked(), Some(viewer));
                    assert_eq!(active.seat, viewer);
                    assert_eq!(active.turn, passive.turn);
                    answered = true;
                    Ok(Some(PlayerAction::MulliganKeep))
                })?);
                assert_eq!(observations, duel.session.decision_seq());
            }
            assert!(observations >= 2);
            let before = duel.session.decision_seq();
            assert!(
                duel.advance(context, |_, _| anyhow::bail!("observation failed"))
                    .is_err()
            );
            assert_eq!(duel.session.decision_seq(), before);
            assert!(
                duel.advance(context, |_, _| panic!("retry after lost observation"))
                    .is_err()
            );
        }
    }
    Ok(())
}

fn until_network(duel: &mut Duel) -> Result<()> {
    while duel.session.needs_pump() {
        let seat = duel.network;
        let before = duel.session.decision_seq();
        assert!(before < 32);
        assert!(!duel.step(|view, question| {
            assert_eq!(view.seat, seat);
            assert!(question.is_none());
            Ok(None)
        })?);
        assert_eq!(duel.session.decision_seq(), before + 1);
    }
    Ok(())
}

#[test]
fn sliced_opening_matches_the_ordinary_host() -> Result<()> {
    let plan = admitted_fixture()?;
    for index in 0..3 {
        for opponent in [Opponent::Sharp, Opponent::Expert] {
            for seat in [0, 1] {
                let mut duel = plan.duel(index, opponent, seat, 64)?;
                let mut ordinary = plan.deal(index, opponent, seat)?;
                let network = PlayerId::new(seat);
                ordinary.pump();
                until_network(&mut duel)?;
                assert_eq!(duel.session.snapshot_hash(), ordinary.snapshot_hash());
                let before = duel.session.decision_seq();
                assert!(!duel.step(|view, question| {
                    assert_eq!(view.seat, network);
                    assert_eq!(question.and_then(Pending::asked), Some(network));
                    Ok(Some(PlayerAction::MulliganKeep))
                })?);
                assert_eq!(duel.session.decision_seq(), before + 1);
                ordinary
                    .act(network, PlayerAction::MulliganKeep)
                    .map_err(anyhow::Error::msg)?;
                until_network(&mut duel)?;
                assert_eq!(duel.session.snapshot_hash(), ordinary.snapshot_hash());
                assert_eq!(duel.session.decision_seq(), ordinary.decision_seq());
                assert!(
                    duel.session.take_record() == ordinary.take_record(),
                    "private records differ"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn bad_action_or_missing_answer_cannot_be_retried() -> Result<()> {
    let plan = admitted_fixture()?;
    for answer in [
        None,
        Some(PlayerAction::PassPriority),
        Some(PlayerAction::Concede),
    ] {
        let mut duel = plan.duel(0, Opponent::Expert, 1, 64)?;
        until_network(&mut duel)?;
        let before = duel.session.decision_seq();
        assert!(duel.step(|_, _| Ok(answer)).is_err());
        assert!(duel.step(|_, _| panic!("retry")).is_err());
        assert_eq!(duel.session.decision_seq(), before);
        assert!(duel.finish().is_err());
    }
    Ok(())
}

#[test]
fn altered_host_or_exhausted_budget_stops_before_observation() -> Result<()> {
    let plan = admitted_fixture()?;
    assert!(plan.duel(0, Opponent::Sharp, 0, 0).is_err());
    for change in 0..5 {
        let mut duel = plan.duel(0, Opponent::Sharp, 0, 64)?;
        match change {
            0 => duel.session.set_foresight(false),
            1 => duel.session.set_fair_scouting(false),
            2 => duel.house_seed ^= 1,
            3 => duel.opponent = Opponent::Expert,
            _ => assert!(duel.session.take_over(PlayerId::new(1))),
        }
        assert!(duel.step(|_, _| panic!("changed host")).is_err());
        assert_eq!(duel.session.decision_seq(), 0);
    }
    let mut duel = plan.duel(0, Opponent::Sharp, 0, 1)?;
    assert!(duel.session.needs_pump());
    assert!(!duel.step(|_, _| Ok(None))?);
    let error = duel.step(|_, _| panic!("past limit")).unwrap_err();
    assert_eq!(
        error.downcast_ref::<DuelCap>(),
        Some(&DuelCap::Decisions(duel.limit))
    );
    assert_eq!(duel.session.decision_seq(), 1);
    let mut duel = plan.duel(0, Opponent::Sharp, 0, 1)?;
    assert!(
        duel.step(|_, _| Ok(Some(PlayerAction::MulliganKeep)))
            .is_err()
    );
    assert_eq!(duel.session.decision_seq(), 0);
    Ok(())
}
