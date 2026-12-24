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

mod sequence;
pub(in crate::matches::plan_probe::frozen) mod transfer;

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

pub(in crate::matches::plan_probe::frozen) fn frozen_positions()
-> impl Iterator<Item = (&'static str, (Plan, GamePreset))> {
    [
        ("archdruid", ELVISH_ARCHDRUID, false),
        ("archdruid_reversed", ELVISH_ARCHDRUID, true),
        ("warrior", ELVISH_WARRIOR, false),
        ("warrior_reversed", ELVISH_WARRIOR, true),
    ]
    .into_iter()
    .map(|(name, partner, reversed)| {
        let (plan, mut preset) = position(partner, reversed);
        // Only the rules test needs the bounce action. Preserve the registered
        // list and leave a single nonland partner for the frozen decision.
        let seat = &mut preset.seats[0];
        let seal = seat
            .starting_battlefield
            .pop()
            .expect("missing Seal of Removal");
        assert_eq!(seal.card, SEAL_OF_REMOVAL);
        seat.deck.push(seal);
        (name, (plan, preset))
    })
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
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(&view, &pending, &state, &menu)?;
    let expected = u64::from(partner == ELVISH_ARCHDRUID);
    assert_eq!(
        serde_json::to_value(coverage)?["subtype_sources"],
        serde_json::json!({
            "menus_with_source": expected, "source_copies": expected,
            "menus_with_cast": expected, "menus_with_alternatives": expected
        })
    );
    assert_eq!(
        frame.entities[source].context("missing source features")?,
        plan.features(partner).unwrap()
    );
    let rules = before.rules.context("missing partner identity")?;
    assert_eq!(rules.card, partner);
    let mut expected = vec![None; menu.candidates.len()];
    let spells = [GRIZZLY_BEARS, CYLIAN_ELF];
    for (cast, id) in casts.iter().zip(spells) {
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
        let hit = partner == ELVISH_ARCHDRUID && id == CYLIAN_ELF;
        assert_eq!(link.subtype_bonus, Some(hit));
        expected[cast.candidate] = Some([1, usize::from(hit)]);
    }
    assert_eq!(
        relations::lord_counts(&links, menu.candidates.len()),
        expected
    );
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

#[test]
fn sharing_druid_does_not_grant_the_elf_bonus() -> Result<()> {
    use baylee_core::generated::index::SYLVOK_EXPLORER;
    let (_, mut preset) = opening_preset(&[
        "24 Forest".into(),
        "17 Grizzly Bears".into(),
        "17 Cylian Elf".into(),
        "1 Elvish Archdruid".into(),
        "1 Sylvok Explorer".into(),
    ]);
    setup(&mut preset);
    let seat = &mut preset.seats[0];
    let source = seat
        .deck
        .iter()
        .position(|c| c.card == ELVISH_ARCHDRUID)
        .unwrap();
    seat.starting_battlefield.push(seat.deck.remove(source));
    let hand = seat.starting_hand.as_mut().unwrap();
    let bear = hand.iter_mut().find(|c| c.card == GRIZZLY_BEARS).unwrap();
    let explorer = seat
        .deck
        .iter_mut()
        .find(|c| c.card == SYLVOK_EXPLORER)
        .unwrap();
    std::mem::swap(bear, explorer);

    let mut game = Session::new(&preset).context("two shared types")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("priority")?;
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let links = relations::links(&view, &pending, &state, &menu);
    assert_eq!(links.len(), 2);
    assert!(links.iter().all(|link| link.shared_type));
    let counts = relations::lord_counts(&links, menu.candidates.len());
    let find = |id: CardIndex| {
        menu.candidates
            .iter()
            .position(|c| {
                c.card_id == id.get() && matches!(c.action, Some(PlayerAction::CastSpell { .. }))
            })
            .unwrap()
    };
    let elf = find(CYLIAN_ELF);
    let druid = find(SYLVOK_EXPLORER);
    assert_eq!(counts[elf], Some([1, 1]));
    assert_eq!(counts[druid], Some([1, 0]));
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(&view, &pending, &state, &menu)?;
    let summary = serde_json::to_value(coverage)?;
    assert_eq!(
        summary["subtype_bonus"],
        serde_json::json!({
            "menus_with_match": 1, "menus_with_contrast": 1, "casts_with_match": 1,
            "matched_copies": 1, "unmatched_copies": 1, "unknown_copies": 0
        })
    );
    assert_eq!(summary["mana_cast"]["menus_with_match"], 0);
    let mut wrong = menu.clone();
    wrong.candidates[elf].entity_idx = menu.candidates[druid].entity_idx;
    let stale = relations::links(&view, &pending, &state, &wrong);
    assert_eq!(relations::lord_counts(&stale, counts.len())[elf], None);
    let mut other = view.clone();
    let source = permanent(&view, ELVISH_ARCHDRUID)?.id;
    other
        .battlefield
        .iter_mut()
        .find(|o| o.id == source)
        .unwrap()
        .controller = PlayerId::new(1);
    assert!(relations::links(&other, &pending, &state, &menu).is_empty());
    let mut masked = menu.clone();
    masked
        .candidates
        .retain(|c| !matches!(c.action, Some(PlayerAction::CastSpell { .. })));
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(&other, &pending, &state, &menu)?;
    coverage.observe(&view, &pending, &state, &masked)?;
    coverage.observe(&view, &pending, &state, &wrong)?;
    let summary = serde_json::to_value(coverage)?;
    assert_eq!(
        summary["subtype_sources"],
        serde_json::json!({
            "menus_with_source": 2, "source_copies": 2,
            "menus_with_cast": 1, "menus_with_alternatives": 0
        })
    );
    assert_eq!(summary["subtype_bonus"]["menus_with_match"], 0);
    let action = menu.candidates[druid].action.clone().unwrap();
    game.act_slice(PILOT, action, 0)
        .map_err(anyhow::Error::msg)?;
    let after = resolve(&mut game)?;
    let entered = permanent(&after, SYLVOK_EXPLORER)?;
    assert_eq!((entered.power, entered.toughness), (Some(1), Some(1)));
    assert_eq!(entered.counter_count(PLUS_ONE), 0);
    Ok(())
}
