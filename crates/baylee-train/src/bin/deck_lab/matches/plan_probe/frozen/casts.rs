//! A fixed legal choice between two equal-cost creatures, one with a
//! same-type partner in the list. Neither card is duplicated in hand.
use super::{GamePreset, Plan, Session, opening_preset};
use anyhow::{Context as _, Result, ensure};
use baylee_core::generated::index::{CYLIAN_ELF, FOREST, GRIZZLY_BEARS};
use baylee_core::ids::PlayerId;
use baylee_core::preset::{ScenarioSetup, ScenarioStartStep};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_train::features4::{EncodedCandidates4, EncodedState4};
use baylee_view::PlayerView;
use serde::Serialize;

pub(super) fn preset() -> (Plan, GamePreset) {
    let (plan, mut preset) = opening_preset(&[
        "24 Forest".into(),
        "12 Grizzly Bears".into(),
        "12 Runeclaw Bear".into(),
        "12 Cylian Elf".into(),
    ]);
    preset.house_rules.starting_player = Some(0);
    preset.house_rules.scenario = Some(ScenarioSetup {
        start_step: Some(ScenarioStartStep::FirstMain),
        ..Default::default()
    });
    let seat = &mut preset.seats[0];
    // Move the cards out of the library, preserving the registered multiset.
    let mut take = |id| {
        let index = seat.deck.iter().position(|c| c.card == id).unwrap();
        seat.deck.remove(index)
    };
    seat.starting_hand = Some(vec![take(CYLIAN_ELF), take(GRIZZLY_BEARS)]);
    seat.starting_battlefield = vec![take(FOREST), take(FOREST)];
    (plan, preset)
}

#[derive(Serialize)]
pub(super) struct Cast {
    candidate: usize,
    entity: usize,
}

// E11 offers CastSpell after mana has been floated. Provide the recurrent
// player the passive view before each setup action just as in a real game.
pub(super) fn tap_forests(
    game: &mut Session,
    seat: PlayerId,
    mut observe: impl FnMut(&PlayerView) -> Result<()>,
) -> Result<()> {
    for _ in 0..2 {
        observe(&game.observe_view_with_announcement_context(seat))?;
        let (pending, view) = game
            .view_for_with_announcement_context(seat)
            .context("mana priority")?;
        let Pending::Priority { legal, .. } = pending else {
            anyhow::bail!("expected priority before tapping");
        };
        let source = *legal
            .mana_abilities
            .first()
            .context("missing mana source")?;
        ensure!(
            view.object(source)
                .and_then(|o| o.card)
                .is_some_and(|c| c.index == FOREST)
        );
        game.act_slice(seat, PlayerAction::ActivateManaAbility { source }, 0)
            .map_err(|_| anyhow::anyhow!("forest activation rejected"))?;
    }
    Ok(())
}

pub(super) fn locate(
    pending: &Pending,
    view: &PlayerView,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
) -> Result<[Cast; 2]> {
    let Pending::Priority { legal, .. } = pending else {
        anyhow::bail!("expected priority");
    };
    ensure!(legal.can_pass && legal.castable.len() == 2);
    let locate = |id| -> Result<Cast> {
        let obj = view
            .hand
            .iter()
            .find(|c| c.card.index == id)
            .context("spell in hand")?;
        ensure!(legal.castable.contains(&obj.id));
        let entity = state.find_entity(obj.id).context("hand row")?;
        let action = PlayerAction::CastSpell { card: obj.id };
        let (candidate, entry) = menu
            .candidates
            .iter()
            .enumerate()
            .find(|(_, c)| c.action.as_ref() == Some(&action))
            .context("cast candidate")?;
        ensure!(entry.card_id == id.get() && usize::try_from(entry.entity_idx)? == entity);
        Ok(Cast { candidate, entity })
    };
    let spells = [locate(GRIZZLY_BEARS)?, locate(CYLIAN_ELF)?];
    ensure!(spells[0].entity != spells[1].entity && spells[0].candidate != spells[1].candidate);
    Ok(spells)
}

#[test]
fn both_casts_are_accepted_from_the_same_position() -> Result<()> {
    use baylee_train::features11::{encode_candidates11, encode_state11};
    let (plan, preset) = preset();
    let seat = PlayerId::new(0);
    for selected in 0..2 {
        let mut game = Session::new(&preset).context("two-spell scenario")?;
        ensure!(game.take_over(seat));
        tap_forests(&mut game, seat, |_| Ok(()))?;
        let (pending, view) = game
            .view_for_with_announcement_context(seat)
            .context("spell choice")?;
        let state = encode_state11(&view, Some(&pending), None, &[None, None]);
        let menu = encode_candidates11(&state, &view, &pending);
        let spells = locate(&pending, &view, &state, &menu)?;
        let frame = super::project(&plan, &view, &state);
        let [bear, elf] = spells
            .each_ref()
            .map(|cast| frame.entities[cast.entity].unwrap()[2]);
        ensure!(bear > elf);
        let action = menu.candidates[spells[selected].candidate]
            .action
            .clone()
            .unwrap();
        game.act_slice(seat, action, 0)
            .map_err(|_| anyhow::anyhow!("cast rejected"))?;
    }
    Ok(())
}
