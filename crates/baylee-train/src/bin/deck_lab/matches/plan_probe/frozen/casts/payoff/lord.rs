//! Play both legal spells, then remove the source without changing turns.
use super::{
    BearElf, CYLIAN_ELF, CardIndex, GRIZZLY_BEARS, GamePreset, PILOT, PLUS_ONE, Plan, PlayerAction,
    PlayerId, PlayerView, Session, encode_candidates11, encode_state11, opening_preset, permanent,
    project, relations, resolve, setup,
};
use anyhow::{Context as _, Result, ensure};
use baylee_core::generated::index::{ELVISH_ARCHDRUID, ELVISH_WARRIOR, SEAL_OF_REMOVAL};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::Pending;
use baylee_train::card_revision::card;

fn position(partner: CardIndex, reversed: bool) -> (Plan, GamePreset) {
    let (plan, mut preset) = opening_preset(&[
        "23 Forest".into(),
        "17 Grizzly Bears".into(),
        "17 Cylian Elf".into(),
        "1 Elvish Archdruid".into(),
        "1 Elvish Warrior".into(),
        "1 Seal of Removal".into(),
    ]);
    setup(&mut preset);
    let seat = &mut preset.seats[0];
    for id in [partner, SEAL_OF_REMOVAL] {
        let index = seat.deck.iter().position(|c| c.card == id).unwrap();
        seat.starting_battlefield.push(seat.deck.remove(index));
    }
    if reversed {
        seat.starting_hand.as_mut().unwrap().reverse();
    }
    (plan, preset)
}

fn bounce(game: &mut Session, target: ObjectId) -> Result<PlayerView> {
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("seal priority")?;
    let seal = permanent(&view, SEAL_OF_REMOVAL)?.id;
    let Pending::Priority { legal, .. } = pending else {
        anyhow::bail!("missing priority")
    };
    let &(source, ability_index) = legal
        .abilities
        .iter()
        .find(|(source, _)| *source == seal)
        .context("missing seal activation")?;
    game.act_slice(
        PILOT,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
        0,
    )
    .map_err(anyhow::Error::msg)?;
    let Pending::ChooseTargets {
        player, options, ..
    } = game.pending()
    else {
        anyhow::bail!("missing bounce choice")
    };
    ensure!(
        *player == PILOT && options.contains(&target),
        "cannot target partner"
    );
    game.act_slice(
        PILOT,
        PlayerAction::ChooseObjects {
            objects: vec![target],
        },
        0,
    )
    .map_err(anyhow::Error::msg)?;
    let after = resolve(game)?;
    ensure!(
        !after
            .battlefield
            .iter()
            .any(|o| o.id == target || o.id == seal)
    );
    Ok(after)
}

fn play(plan: &Plan, preset: &GamePreset, partner: CardIndex, selected: usize) -> Result<()> {
    let mut game = Session::new(preset).context("static bonus scenario")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("cast priority")?;
    let before = permanent(&view, partner)?;
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let casts = BearElf.locate(&pending, &view, &state, &menu)?;
    let frame = project(plan, &view, &state);
    let source = state.find_entity(before.id).context("missing source")?;
    let links = relations::links(&view, &pending, &state, &menu);
    assert_eq!(links.len(), 2);
    assert_eq!(
        frame.entities[source].context("missing source features")?,
        plan.features(partner).unwrap()
    );
    let rules = before.rules.context("missing partner identity")?;
    assert_eq!(rules.card, partner);
    let abilities = card(rules.card)
        .unwrap()
        .abilities_for_face(usize::from(rules.face));
    let kind = relations::lord::lord_type(abilities);
    let spells = [GRIZZLY_BEARS, CYLIAN_ELF];
    for (cast, id) in casts.iter().zip(spells) {
        let held = view
            .hand
            .iter()
            .find(|c| c.card.index == id)
            .context("missing spell")?;
        let incoming = relations::creature_types(held).context("unclassified creature")?;
        let link = links
            .iter()
            .find(|l| l.candidate == cast.candidate)
            .context("missing link")?;
        assert_eq!((link.partner, link.copies), (source, 1));
        assert_eq!(link.shared_type, id == CYLIAN_ELF);
        assert_ne!(link.entry_counter, Some(true));
        assert_eq!(
            frame.entities[cast.entity].context("missing spell features")?,
            plan.features(id).unwrap()
        );
        assert_eq!(
            kind.is_some_and(|ty| incoming.contains(ty)),
            partner == ELVISH_ARCHDRUID && id == CYLIAN_ELF
        );
    }
    let action = menu.candidates[casts[selected].candidate]
        .action
        .clone()
        .context("missing cast")?;
    let PlayerAction::CastSpell { card } = action else {
        anyhow::bail!("wrong action")
    };
    game.act_slice(PILOT, action, 0)
        .map_err(anyhow::Error::msg)?;
    let after = resolve(&mut game)?;
    let entered = permanent(&after, spells[selected])?;
    let size = Some(if partner == ELVISH_ARCHDRUID && selected == 1 {
        3
    } else {
        2
    });
    assert_eq!(entered.id, card);
    assert_eq!((entered.power, entered.toughness), (size, size));
    assert_eq!(entered.counter_count(PLUS_ONE), 0);
    let remaining = permanent(&after, partner)?;
    assert_eq!(remaining.id, before.id);
    assert_eq!(
        (remaining.power, remaining.toughness),
        (before.power, before.toughness)
    );
    assert_eq!(remaining.counter_count(PLUS_ONE), 0);
    let end = bounce(&mut game, remaining.id)?;
    assert_eq!(end.turn, view.turn);
    assert!(end.hand.iter().any(|h| h.card.index == partner));
    let survivor = permanent(&end, spells[selected])?;
    assert_eq!(survivor.id, entered.id);
    assert_eq!((survivor.power, survivor.toughness), (Some(2), Some(2)));
    assert_eq!(survivor.counter_count(PLUS_ONE), 0);
    Ok(())
}

#[test]
fn subtype_bonus_ends_when_the_source_leaves() -> Result<()> {
    for partner in [ELVISH_ARCHDRUID, ELVISH_WARRIOR] {
        for reversed in [false, true] {
            let (plan, preset) = position(partner, reversed);
            for selected in 0..2 {
                play(&plan, &preset, partner, selected).with_context(|| {
                    format!("{partner:?}, reversed={reversed}, selected={selected}")
                })?;
            }
        }
    }
    Ok(())
}
