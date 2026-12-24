//! Equal cost and printed size. Only one of the two shared types matters.
use super::super::super::setup_hand;
use super::{
    BearElf, CardIndex, ELVISH_ARCHDRUID, ELVISH_WARRIOR, GamePreset, PILOT, PLUS_ONE, Pending,
    Plan, PlayerAction, PlayerId, SEAL_OF_REMOVAL, Session, bounce, encode_candidates11,
    encode_state11, opening_preset, permanent, project, relations, resolve,
};
use anyhow::{Context as _, Result, ensure};
use baylee_core::generated::index::{NORWOOD_RANGER, TRAINED_JACKAL, WOODLAND_DRUID};

const SPELLS: [CardIndex; 3] = [NORWOOD_RANGER, WOODLAND_DRUID, TRAINED_JACKAL];

#[test]
fn one_mana_elf_druid_and_jackal_separate_matching_from_sharing() -> Result<()> {
    let (plan, base) = opening_preset(&[
        "24 Forest".into(),
        "11 Norwood Ranger".into(),
        "11 Woodland Druid".into(),
        "11 Trained Jackal".into(),
        "1 Elvish Archdruid".into(),
        "1 Elvish Warrior".into(),
        "1 Seal of Removal".into(),
    ]);
    for partner in [ELVISH_ARCHDRUID, ELVISH_WARRIOR] {
        for mut order in [SPELLS, [SPELLS[1], SPELLS[0], SPELLS[2]]] {
            for _ in 0..3 {
                let mut preset = base.clone();
                setup_hand(&mut preset, &order);
                let seat = &mut preset.seats[0];
                for id in [partner, SEAL_OF_REMOVAL] {
                    let index = seat
                        .deck
                        .iter()
                        .position(|c| c.card == id)
                        .context("partner")?;
                    seat.starting_battlefield.push(seat.deck.remove(index));
                }
                for spell in SPELLS {
                    play(&plan, &preset, partner, spell).with_context(|| {
                        format!("partner={partner:?}, order={order:?}, cast={spell:?}")
                    })?;
                }
                order.rotate_left(1);
            }
        }
    }
    Ok(())
}

fn play(plan: &Plan, preset: &GamePreset, partner: CardIndex, selected: CardIndex) -> Result<()> {
    let mut game = Session::new(preset).context("one-mana comparison")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("priority")?;
    let Pending::Priority { legal, .. } = &pending else {
        anyhow::bail!("missing cast menu")
    };
    let order = preset.seats[0].starting_hand.as_ref().context("hand")?;
    assert!(
        view.hand
            .iter()
            .map(|h| h.card.index)
            .eq(order.iter().map(|c| c.card))
    );
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let frame = project(plan, &view, &state);
    let source = permanent(&view, partner)?;
    let row = state.find_entity(source.id).context("source entity")?;
    let archdruid = partner == ELVISH_ARCHDRUID;
    let links = relations::links(&view, &pending, &state, &menu);
    assert_eq!(links.len(), SPELLS.len());
    let mut counts = vec![None; menu.candidates.len()];
    let mut chosen = None;
    for spell in SPELLS {
        let card = view
            .hand
            .iter()
            .find(|h| h.card.index == spell)
            .context("spell")?
            .id;
        assert!(legal.castable.contains(&card));
        let action = PlayerAction::CastSpell { card };
        let (candidate, item) = menu
            .candidates
            .iter()
            .enumerate()
            .find(|(_, item)| item.action.as_ref() == Some(&action))
            .context("E11 cast")?;
        let entity = state.find_entity(card).context("spell entity")?;
        assert_eq!(usize::try_from(item.entity_idx)?, entity);
        assert_eq!(item.card_id, spell.get());
        assert_eq!(
            frame.entities[entity].context("features")?,
            plan.features(spell).unwrap()
        );
        let hit = archdruid && spell == NORWOOD_RANGER;
        assert!(links.contains(&relations::Link {
            candidate,
            partner: row,
            copies: 1,
            shared_type: spell == NORWOOD_RANGER || (archdruid && spell == WOODLAND_DRUID),
            entry_counter: (!archdruid).then_some(false),
            mana_cast_counter: (!archdruid).then_some(false),
            subtype_bonus: Some(hit),
        }));
        counts[candidate] = Some([1, usize::from(hit)]);
        if spell == selected {
            chosen = Some((card, action));
        }
    }
    assert_eq!(
        relations::lord_counts(&links, menu.candidates.len()),
        counts
    );
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(&view, &pending, &state, &menu)?;
    let matches = u64::from(archdruid);
    assert_eq!(
        serde_json::to_value(coverage)?["subtype_bonus"],
        serde_json::json!({
            "menus_with_match": matches, "menus_with_contrast": matches,
            "casts_with_match": matches, "matched_copies": matches,
            "unmatched_copies": 3 - matches, "unknown_copies": 0
        })
    );
    let (card, action) = chosen.context("chosen spell")?;
    game.act_slice(PILOT, action, 0)
        .map_err(anyhow::Error::msg)?;
    let after = resolve(&mut game)?;
    let entered = permanent(&after, selected)?;
    assert_eq!(entered.id, card);
    let bonus = i16::from(archdruid && selected == NORWOOD_RANGER);
    assert_eq!(
        (entered.power, entered.toughness),
        (Some(1 + bonus), Some(2 + bonus))
    );
    assert_eq!(entered.counter_count(PLUS_ONE), 0);
    let end = bounce(&mut game, source.id)?;
    assert_eq!(view.turn, end.turn);
    let returned = permanent(&end, selected)?;
    assert_eq!(returned.id, card);
    assert_eq!((returned.power, returned.toughness), (Some(1), Some(2)));
    assert_eq!(returned.counter_count(PLUS_ONE), 0);
    Ok(())
}
