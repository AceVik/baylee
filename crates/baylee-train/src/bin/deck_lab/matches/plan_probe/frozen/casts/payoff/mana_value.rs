//! Distinguish a trigger on casting from a trigger on entering the battlefield.
use super::{PILOT, PLUS_ONE, opening_preset, permanent, resolve, tap_forests};
use crate::matches::plan_probe::alignment::relations;
use anyhow::{Context as _, Result, ensure};
use baylee_core::generated::index::{
    CENTAUR_COURSER, FOREST, GIANT_SPIDER, LURKING_LIZARDS, WILLOW_ELF,
};
use baylee_core::ids::{CardIndex, PlayerId};
use baylee_core::preset::{ScenarioSetup, ScenarioStartStep};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_train::features11::{encode_candidates11, encode_state11};

fn table(partner: CardIndex, reversed: bool) -> Result<Session> {
    let (_, mut preset) = opening_preset(&[
        "24 Forest".into(),
        "17 Centaur Courser".into(),
        "17 Giant Spider".into(),
        "1 Lurking Lizards".into(),
        "1 Willow Elf".into(),
    ]);
    preset.house_rules.starting_player = Some(0);
    preset.house_rules.scenario = Some(ScenarioSetup {
        start_step: Some(ScenarioStartStep::FirstMain),
        ..Default::default()
    });
    let chair = &mut preset.seats[0];
    let mut take = |index| {
        let pos = chair.deck.iter().position(|c| c.card == index).unwrap();
        chair.deck.remove(pos)
    };
    let mut hand = vec![take(CENTAUR_COURSER), take(GIANT_SPIDER)];
    if reversed {
        hand.reverse();
    }
    chair.starting_hand = Some(hand);
    chair.starting_battlefield = vec![
        take(FOREST),
        take(FOREST),
        take(FOREST),
        take(FOREST),
        take(partner),
    ];
    let mut game = Session::new(&preset).context("mana value scenario")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    tap_forests(&mut game, PILOT, |_| Ok(()))?;
    tap_forests(&mut game, PILOT, |_| Ok(()))?;
    Ok(game)
}

fn play(partner: CardIndex, reversed: bool, selected: CardIndex) -> Result<()> {
    let mut game = table(partner, reversed)?;
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("cast")?;
    let Pending::Priority { legal, .. } = &pending else {
        anyhow::bail!("expected priority");
    };
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    assert_eq!(legal.castable.len(), 2);
    let before = permanent(&view, partner)?;
    let links = relations::links(&view, &pending, &state, &menu);
    assert_eq!(links.len(), 2);
    let counts = relations::mana_cast_counts(&links, menu.candidates.len());
    assert_eq!(counts.iter().flatten().count(), 2);
    assert_eq!(before.counter_count(PLUS_ONE), 0);
    let mut choice = None;
    for (incoming, value) in [(CENTAUR_COURSER, 3), (GIANT_SPIDER, 4)] {
        let held = view
            .hand
            .iter()
            .find(|c| c.card.index == incoming)
            .context("hand")?;
        assert_eq!(held.mana_value, value);
        assert!(legal.castable.contains(&held.id));
        let action = PlayerAction::CastSpell { card: held.id };
        let (candidate, row) = menu
            .candidates
            .iter()
            .enumerate()
            .find(|(_, c)| c.action.as_ref() == Some(&action))
            .context("candidate")?;
        assert_eq!(row.card_id, incoming.get());
        let link = links
            .iter()
            .find(|l| l.candidate == candidate)
            .context("link")?;
        assert_eq!(Some(link.partner), state.find_entity(before.id));
        assert_eq!(link.entry_counter, (partner == WILLOW_ELF).then_some(false));
        let matches = partner == LURKING_LIZARDS && value == 4;
        assert_eq!(link.mana_cast_counter, Some(matches));
        assert_eq!(counts[candidate], Some([1, usize::from(matches)]));
        let mut changed = view.clone();
        changed
            .hand
            .iter_mut()
            .find(|obj| obj.id == held.id)
            .unwrap()
            .mana_value ^= 1;
        let altered = relations::links(&changed, &pending, &state, &menu);
        let mut expected = counts.clone();
        expected[candidate] = None;
        assert_eq!(
            relations::mana_cast_counts(&altered, menu.candidates.len()),
            expected
        );
        assert_eq!(
            altered
                .iter()
                .find(|l| l.candidate == candidate)
                .unwrap()
                .mana_cast_counter,
            None
        );
        assert_eq!(
            state.find_entity(held.id),
            Some(usize::try_from(row.entity_idx)?)
        );
        if incoming == selected {
            choice = Some((held.id, action));
        }
    }
    let (card, action) = choice.context("chosen spell")?;
    game.act_slice(PILOT, action, 0)
        .map_err(anyhow::Error::msg)?;
    let grows = partner == LURKING_LIZARDS && selected == GIANT_SPIDER;
    let stack = game.observe_view_with_announcement_context(PILOT);
    assert_eq!(stack.stack.len(), 1 + usize::from(grows));
    let after = resolve(&mut game)?;
    assert_eq!(after.turn, view.turn);
    assert_eq!(permanent(&after, selected)?.id, card);
    let source = permanent(&after, partner)?;
    assert_eq!(source.id, before.id);
    assert_eq!(source.counter_count(PLUS_ONE), u16::from(grows));
    Ok(())
}

#[test]
fn four_mana_triggers_on_cast_but_three_mana_does_not() -> Result<()> {
    for partner in [LURKING_LIZARDS, WILLOW_ELF] {
        for reversed in [false, true] {
            for selected in [CENTAUR_COURSER, GIANT_SPIDER] {
                play(partner, reversed, selected)?;
            }
        }
    }
    Ok(())
}
