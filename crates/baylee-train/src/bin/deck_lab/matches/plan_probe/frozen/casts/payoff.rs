//! A rules outcome for the two legal actions, independent of policy scores.
use super::{Choice::BearElf, GamePreset, Plan, Session, setup};
use crate::matches::plan_probe::alignment::relations;
use crate::matches::plan_probe::{project, tests::opening_preset};
use anyhow::{Context as _, Result, ensure};
use baylee_core::generated::index::{CYLIAN_ELF, ELVISH_VANGUARD, GRIZZLY_BEARS, WILLOW_ELF};
use baylee_core::ids::{CardIndex, PlayerId};
use baylee_engine::choice::PlayerAction;
use baylee_train::features4::EncodedCandidates4;
use baylee_train::features11::{encode_candidates11, encode_state11};
use baylee_view::{CounterKind, PlayerView, PublicObject};

pub(in crate::matches::plan_probe::frozen) mod lord;
pub(in crate::matches::plan_probe::frozen) mod mana_value;

const PILOT: PlayerId = PlayerId::new(0);
const PLUS_ONE: CounterKind = CounterKind::Plus {
    power: 1,
    toughness: 1,
};

fn permanent(view: &PlayerView, card: CardIndex) -> Result<&PublicObject> {
    let mut matching = view.battlefield.iter().filter(|obj| {
        obj.owner == PILOT
            && obj.controller == PILOT
            && obj.card.is_some_and(|identity| identity.index == card)
    });
    let object = matching.next().context("missing creature")?;
    ensure!(matching.next().is_none(), "ambiguous creature");
    Ok(object)
}

fn resolve(game: &mut Session) -> Result<PlayerView> {
    for _ in 0..16 {
        let view = game.observe_view_with_announcement_context(PILOT);
        if view.stack.is_empty() {
            ensure!(
                view.owed.is_none() && view.casting.is_none(),
                "unfinished cast"
            );
            return Ok(view);
        }
        let seat = game.pending().asked().context("priority on stack")?;
        game.act_slice(seat, PlayerAction::PassPriority, 0)
            .map_err(anyhow::Error::msg)?;
    }
    anyhow::bail!("creature or trigger did not resolve")
}

fn play(plan: &Plan, preset: &GamePreset, partner: CardIndex, selected: usize) -> Result<()> {
    let mut game = Session::new(preset).context("payoff scenario")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("spell choice")?;
    let before = permanent(&view, partner)?;
    assert_eq!((before.power, before.toughness), (Some(1), Some(1)));
    assert_eq!(before.counter_count(PLUS_ONE), 0);

    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let casts = BearElf.locate(&pending, &view, &state, &menu)?;
    let frame = project(plan, &view, &state);
    let partner_row = state.find_entity(before.id).context("partner entity")?;
    let links = relations::links(&view, &pending, &state, &menu);
    assert_eq!(links.len(), 2);
    for (index, cast) in casts.iter().enumerate() {
        assert!(
            links.contains(&relations::Link {
                candidate: cast.candidate,
                partner: partner_row,
                copies: 1,
                shared_type: index == 1,
                entry_counter: Some(index == 1 && partner == ELVISH_VANGUARD),
                mana_cast_counter: (partner == WILLOW_ELF).then_some(false),
                subtype_bonus: (partner == WILLOW_ELF).then_some(false),
            }),
            "{links:?}"
        );
    }
    let features = frame.entities[partner_row].context("missing partner features")?;
    assert_eq!(Some(features), plan.features(partner));
    let cards = [GRIZZLY_BEARS, CYLIAN_ELF];
    for (cast, card) in casts.iter().zip(cards) {
        let row = frame.entities[cast.entity].context("missing hand features")?;
        assert_eq!(Some(row), plan.features(card));
    }
    let action = menu.candidates[casts[selected].candidate]
        .action
        .clone()
        .context("missing cast")?;
    let PlayerAction::CastSpell { card } = action else {
        anyhow::bail!("expected a creature cast");
    };
    game.act_slice(PILOT, action, 0)
        .map_err(anyhow::Error::msg)?;
    let after = resolve(&mut game)?;
    assert_eq!(view.turn, after.turn);
    let entered = permanent(&after, cards[selected])?;
    assert_eq!(entered.id, card);
    assert_eq!((entered.power, entered.toughness), (Some(2), Some(2)));
    assert_eq!(after.hand.len(), 1);
    assert_eq!(after.hand[0].card.index, cards[1 - selected]);
    let partner_after = permanent(&after, partner)?;
    assert_eq!(before.id, partner_after.id);
    let grows = partner == ELVISH_VANGUARD && cards[selected] == CYLIAN_ELF;
    assert_eq!(partner_after.counter_count(PLUS_ONE), u16::from(grows));
    let size = Some(1 + i16::from(grows));
    assert_eq!((partner_after.power, partner_after.toughness), (size, size));
    Ok(())
}

// Same registered cards and plan in every session. The second
// partner stays in the library. Neither action draws or searches.
fn position(partner: CardIndex, reversed: bool) -> (Plan, GamePreset) {
    let (plan, mut preset) = opening_preset(&[
        "24 Forest".into(),
        "17 Grizzly Bears".into(),
        "17 Cylian Elf".into(),
        "1 Elvish Vanguard".into(),
        "1 Willow Elf".into(),
    ]);
    setup(&mut preset);
    let seat = &mut preset.seats[0];
    let index = seat.deck.iter().position(|c| c.card == partner).unwrap();
    seat.starting_battlefield.push(seat.deck.remove(index));
    if reversed {
        seat.starting_hand.as_mut().unwrap().reverse();
    }
    (plan, preset)
}

#[test]
fn mask_unavailable_sources_and_misaligned_candidates() -> Result<()> {
    use baylee_view::ObjectStatus;
    let (_, preset) = position(ELVISH_VANGUARD, false);
    let mut game = Session::new(&preset).context("link scenario")?;
    ensure!(game.take_over(PILOT));
    BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("spell choice")?;
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let [bear, elf] = BearElf.locate(&pending, &view, &state, &menu)?;
    let source = permanent(&view, ELVISH_VANGUARD)?.id;
    let mask = |change: fn(&mut PublicObject)| {
        let mut altered = view.clone();
        change(
            altered
                .battlefield
                .iter_mut()
                .find(|obj| obj.id == source)
                .unwrap(),
        );
        assert!(relations::links(&altered, &pending, &state, &menu).is_empty());
    };
    mask(|obj| obj.status = ObjectStatus::FACE_DOWN);
    mask(|obj| obj.status = ObjectStatus::PHASED_OUT);
    mask(|obj| obj.status = ObjectStatus::NO_ABILITIES);
    mask(|obj| obj.controller = PlayerId::new(1));
    mask(|obj| obj.owner = PlayerId::new(1));
    mask(|obj| obj.rules = None);
    mask(|obj| obj.rules.as_mut().unwrap().card = WILLOW_ELF);
    let mut wrong = menu.clone();
    wrong.candidates[elf.candidate].entity_idx = menu.candidates[bear.candidate].entity_idx;
    let remaining = relations::links(&view, &pending, &state, &wrong);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].candidate, bear.candidate);
    assert_eq!(remaining[0].entry_counter, Some(false));
    Ok(())
}

#[test]
fn grouped_vanguards_require_agreement_from_both_members() -> Result<()> {
    use baylee_train::features4::pack_object_id;
    use baylee_view::ObjectStatus;

    let (_, mut preset) = opening_preset(&[
        "24 Forest".into(),
        "17 Grizzly Bears".into(),
        "17 Cylian Elf".into(),
        "2 Elvish Vanguard".into(),
    ]);
    setup(&mut preset);
    let seat = &mut preset.seats[0];
    for _ in 0..2 {
        let index = seat
            .deck
            .iter()
            .position(|c| c.card == ELVISH_VANGUARD)
            .context("missing registered Vanguard")?;
        seat.starting_battlefield.push(seat.deck.remove(index));
    }
    let mut game = Session::new(&preset).context("grouped partners")?;
    ensure!(game.take_over(PILOT));
    BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    let (pending, mut view) = game
        .view_for_with_announcement_context(PILOT)
        .context("spell choice")?;
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let casts = BearElf.locate(&pending, &view, &state, &menu)?;
    let ids: Vec<_> = view
        .battlefield
        .iter()
        .filter(|o| o.card.is_some_and(|c| c.index == ELVISH_VANGUARD))
        .map(|o| o.id)
        .collect();
    assert_eq!(ids.len(), 2);
    let partner = state.find_entity(ids[0]).context("partner row")?;
    assert_eq!(state.find_entity(ids[1]), Some(partner));
    let members = &state.entity_group_members[partner];
    assert_eq!(members.len(), 2);
    let links = relations::links(&view, &pending, &state, &menu);
    assert_eq!(links.len(), 2);
    let counts = relations::candidate_counts(&links, menu.candidates.len());
    assert_eq!(counts[casts[0].candidate], Some([2, 0, 2, 0]));
    assert_eq!(counts[casts[1].candidate], Some([2, 2, 2, 2]));
    assert_eq!(counts.iter().flatten().count(), 2);
    let coverage = |menu: &EncodedCandidates4| -> Result<_> {
        let mut totals = relations::CastCoverage::default();
        totals.observe(&view, &pending, &state, menu)?;
        Ok(serde_json::to_value(totals)?)
    };
    let totals = coverage(&menu)?;
    assert_eq!(totals["legal_hand_casts"], 2);
    assert_eq!(totals["linked_creatures"], 2);
    assert_eq!(totals["partner_copies"], 4);
    assert_eq!(totals["matched_entry_copies"], 2);
    assert_eq!(totals["unmatched_entry_copies"], 2);
    assert_eq!(totals["casts_with_entry_match"], 1);
    let mut changed = menu.clone();
    changed.candidates.remove(casts[0].candidate);
    assert_eq!(coverage(&changed)?["missing_from_menu"], 1);
    changed
        .candidates
        .push(menu.candidates[casts[1].candidate].clone());
    assert!(coverage(&changed).is_err());
    for (index, cast) in casts.iter().enumerate() {
        assert!(links.contains(&relations::Link {
            candidate: cast.candidate,
            partner,
            copies: 2,
            shared_type: index == 1,
            entry_counter: Some(index == 1),
            mana_cast_counter: None,
            subtype_bonus: None,
        }));
    }

    // Keep the original grouping. Re-encoding would split the two objects
    // and no longer test whether the non-representative member is checked.
    let second = view
        .battlefield
        .iter_mut()
        .find(|obj| pack_object_id(obj.id) == members[1])
        .context("second Vanguard")?;
    second.status = ObjectStatus::NO_ABILITIES;
    assert!(relations::links(&view, &pending, &state, &menu).is_empty());
    Ok(())
}

pub(in crate::matches::plan_probe::frozen) fn positions()
-> impl Iterator<Item = (&'static str, CardIndex, (Plan, GamePreset))> {
    [
        ("vanguard", ELVISH_VANGUARD, false),
        ("willow", WILLOW_ELF, false),
        ("vanguard_reversed", ELVISH_VANGUARD, true),
        ("willow_reversed", WILLOW_ELF, true),
    ]
    .into_iter()
    .map(|(name, partner, reversed)| (name, partner, position(partner, reversed)))
}

#[test]
fn only_the_elf_cast_grows_vanguard_and_neither_cast_grows_willow() -> Result<()> {
    for (_, partner, (plan, preset)) in positions() {
        play(&plan, &preset, partner, 0)?;
        play(&plan, &preset, partner, 1)?;
    }
    Ok(())
}
