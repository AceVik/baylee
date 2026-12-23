//! Distinguish a trigger on casting from a trigger on entering the battlefield.
use super::super::Choice::{CourserSpider, IngotTome};
use super::{GamePreset, PILOT, PLUS_ONE, Plan, opening_preset, permanent, resolve};
use crate::matches::plan_probe::alignment::relations;
use crate::matches::plan_probe::project;
use anyhow::{Context as _, Result, ensure};
use baylee_core::generated::index::{
    CENTAUR_COURSER, DARKSTEEL_INGOT, FOREST, GIANT_SPIDER, JAYEMDAE_TOME, LURKING_LIZARDS,
    WILLOW_ELF,
};
use baylee_core::ids::{CardIndex, PlayerId};
use baylee_core::preset::{ScenarioSetup, ScenarioStartStep};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_train::features4::{EncodedCandidates4, EncodedState4};
use baylee_train::features11::{encode_candidates11, encode_state11};
use baylee_view::PlayerView;

fn position(partner: CardIndex, reversed: bool) -> (Plan, GamePreset) {
    pair_position(
        partner,
        reversed,
        [
            (CENTAUR_COURSER, "Centaur Courser"),
            (GIANT_SPIDER, "Giant Spider"),
        ],
    )
}

fn pair_position(
    partner: CardIndex,
    reversed: bool,
    [(low, low_name), (high, high_name)]: [(CardIndex, &str); 2],
) -> (Plan, GamePreset) {
    let (plan, mut preset) = opening_preset(&[
        "24 Forest".into(),
        format!("17 {low_name}"),
        format!("17 {high_name}"),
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
    let mut hand = vec![take(low), take(high)];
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
    (plan, preset)
}

pub(in crate::matches::plan_probe::frozen) fn positions()
-> impl Iterator<Item = (&'static str, CardIndex, (Plan, GamePreset))> {
    [
        ("lizards", LURKING_LIZARDS, false),
        ("mana_willow", WILLOW_ELF, false),
        ("lizards_reversed", LURKING_LIZARDS, true),
        ("mana_willow_reversed", WILLOW_ELF, true),
    ]
    .into_iter()
    .map(|(name, partner, reversed)| (name, partner, position(partner, reversed)))
}

#[test]
fn subtype_source_in_hand_requires_legal_and_aligned_cast() -> Result<()> {
    use baylee_core::generated::index::ELVISH_ARCHDRUID;
    for reversed in [false, true] {
        let (_, preset) = pair_position(
            WILLOW_ELF,
            reversed,
            [
                (ELVISH_ARCHDRUID, "Elvish Archdruid"),
                (GIANT_SPIDER, "Giant Spider"),
            ],
        );
        let mut game = Session::new(&preset).context("hand source")?;
        ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
        let mut coverage = relations::CastCoverage::default();
        let (pending, view) = game
            .view_for_with_announcement_context(PILOT)
            .context("before mana")?;
        let state = encode_state11(&view, Some(&pending), None, &[None, None]);
        let menu = encode_candidates11(&state, &view, &pending);
        coverage.observe(&view, &pending, &state, &menu)?;
        assert_eq!(
            serde_json::to_value(&coverage)?["subtype_hand"]["legal_copies"],
            0
        );
        CourserSpider.tap_forests(&mut game, PILOT, |_| Ok(()))?;
        let (pending, view) = game
            .view_for_with_announcement_context(PILOT)
            .context("after mana")?;
        let state = encode_state11(&view, Some(&pending), None, &[None, None]);
        let mut menu = encode_candidates11(&state, &view, &pending);
        coverage.observe(&view, &pending, &state, &menu)?;
        let index = menu
            .candidates
            .iter()
            .position(|c| {
                c.card_id == ELVISH_ARCHDRUID.get()
                    && matches!(c.action, Some(PlayerAction::CastSpell { .. }))
            })
            .context("source missing from menu")?;
        menu.candidates[index].entity_idx = -1;
        coverage.observe(&view, &pending, &state, &menu)?;
        menu.candidates.remove(index);
        coverage.observe(&view, &pending, &state, &menu)?;
        let totals = serde_json::to_value(coverage)?;
        assert_eq!(
            totals["subtype_hand"],
            serde_json::json!({
                "menus_with_source":4, "source_copies":4, "menus_with_legal":3,
                "legal_copies":3, "menus_with_candidate":1, "candidate_copies":1
            })
        );
        assert_eq!(totals["subtype_sources"]["source_copies"], 0);
    }
    Ok(())
}

fn creature_coverage(
    view: &PlayerView,
    pending: &Pending,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
    partner: CardIndex,
) -> Result<()> {
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(view, pending, state, menu)?;
    let totals = serde_json::to_value(coverage)?;
    let matching = u64::from(partner == LURKING_LIZARDS);
    assert_eq!(totals["partner_copies"], 2);
    assert_eq!(totals["mana_cast"]["casts_with_match"], matching);
    assert_eq!(totals["mana_cast"]["matched_copies"], matching);
    assert_eq!(totals["mana_cast"]["unmatched_copies"], 2 - matching);
    assert_eq!(totals["mana_cast"]["unknown_copies"], 0);
    assert_eq!(totals["matched_entry_copies"], 0);
    Ok(())
}

fn play(plan: &Plan, preset: &GamePreset, partner: CardIndex, selected: CardIndex) -> Result<()> {
    let mut game = Session::new(preset).context("mana value scenario")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    CourserSpider.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("cast")?;
    let Pending::Priority { legal, .. } = &pending else {
        anyhow::bail!("expected priority");
    };
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let spells = CourserSpider.locate(&pending, &view, &state, &menu)?;
    let frame = project(plan, &view, &state);
    assert_eq!(legal.castable.len(), 2);
    assert_eq!(
        relations::artifact_mana_counts(&view, &pending, &state, &menu),
        vec![None; menu.candidates.len()]
    );
    let before = permanent(&view, partner)?;
    let partner_row = state.find_entity(before.id).context("partner entity")?;
    let features = frame.entities[partner_row].context("missing partner features")?;
    assert_eq!(Some(features), plan.features(partner));
    let links = relations::links(&view, &pending, &state, &menu);
    assert_eq!(links.len(), 2);
    let counts = relations::mana_cast_counts(&links, menu.candidates.len());
    assert_eq!(counts.iter().flatten().count(), 2);
    creature_coverage(&view, &pending, &state, &menu, partner)?;
    assert_eq!(before.counter_count(PLUS_ONE), 0);
    let mut choice = None;
    for (spell, (incoming, value)) in spells.iter().zip([(CENTAUR_COURSER, 3), (GIANT_SPIDER, 4)]) {
        let held = view
            .hand
            .iter()
            .find(|c| c.card.index == incoming)
            .context("hand")?;
        assert_eq!(held.mana_value, value);
        assert!(legal.castable.contains(&held.id));
        let action = PlayerAction::CastSpell { card: held.id };
        let candidate = spell.candidate;
        assert_eq!(menu.candidates[candidate].action.as_ref(), Some(&action));
        let row = frame.entities[spell.entity].context("missing hand features")?;
        assert_eq!(Some(row), plan.features(incoming));
        let link = links
            .iter()
            .find(|l| l.candidate == candidate)
            .context("link")?;
        assert_eq!(link.partner, partner_row);
        assert!(!link.shared_type);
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
        assert_eq!(state.find_entity(held.id), Some(spell.entity));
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
    for (_, partner, (plan, preset)) in positions() {
        for selected in [CENTAUR_COURSER, GIANT_SPIDER] {
            play(&plan, &preset, partner, selected)?;
        }
    }
    Ok(())
}

// Keep the type-transfer control outside the creature examples used to
// determine the projection direction. Both choices are noncreature spells.
pub(in crate::matches::plan_probe::frozen) fn artifact_positions()
-> impl Iterator<Item = (&'static str, CardIndex, (Plan, GamePreset))> {
    let pair = [
        (DARKSTEEL_INGOT, "Darksteel Ingot"),
        (JAYEMDAE_TOME, "Jayemdae Tome"),
    ];
    [
        ("artifact_lizards", LURKING_LIZARDS, false),
        ("artifact_willow", WILLOW_ELF, false),
        ("artifact_lizards_reversed", LURKING_LIZARDS, true),
        ("artifact_willow_reversed", WILLOW_ELF, true),
    ]
    .into_iter()
    .map(move |(name, partner, reversed)| (name, partner, pair_position(partner, reversed, pair)))
}

fn no_creature_links(
    view: &PlayerView,
    pending: &Pending,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
) -> Result<()> {
    let links = relations::links(view, pending, state, menu);
    let n = menu.candidates.len();
    assert!(links.is_empty());
    assert_eq!(relations::candidate_counts(&links, n), vec![None; n]);
    assert_eq!(relations::mana_cast_counts(&links, n), vec![None; n]);
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(view, pending, state, menu)?;
    let totals = serde_json::to_value(coverage)?;
    assert_eq!(totals["legal_hand_casts"], 2);
    assert_eq!(totals["partner_copies"], 0);
    assert_eq!(totals["mana_cast"]["casts_with_match"], 0);
    Ok(())
}

#[test]
fn mana_value_trigger_transfers_to_artifacts_in_both_hand_orders() -> Result<()> {
    for (_, partner, (_, preset)) in artifact_positions() {
        for selected in [DARKSTEEL_INGOT, JAYEMDAE_TOME] {
            let mut game = Session::new(&preset).context("artifact cast")?;
            ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
            IngotTome.tap_forests(&mut game, PILOT, |_| Ok(()))?;
            let (pending, view) = game
                .view_for_with_announcement_context(PILOT)
                .context("artifact choice")?;
            let state = encode_state11(&view, Some(&pending), None, &[None, None]);
            let menu = encode_candidates11(&state, &view, &pending);
            let spells = IngotTome.locate(&pending, &view, &state, &menu)?;
            let before = permanent(&view, partner)?;
            assert_eq!(before.counter_count(PLUS_ONE), 0);
            no_creature_links(&view, &pending, &state, &menu)?;
            let mut expected = vec![None; menu.candidates.len()];
            let mut chosen = None;
            for (cast, (id, value)) in spells
                .iter()
                .zip([(DARKSTEEL_INGOT, 3), (JAYEMDAE_TOME, 4)])
            {
                let spell = view
                    .hand
                    .iter()
                    .find(|c| c.card.index == id)
                    .context("artifact")?;
                let row = state.find_entity(spell.id).context("artifact row")?;
                assert_eq!(spell.mana_value, value);
                let action = PlayerAction::CastSpell { card: spell.id };
                let options = menu
                    .candidates
                    .iter()
                    .filter(|v| v.action.as_ref() == Some(&action));
                assert_eq!(options.count(), 1);
                let candidate = cast.candidate;
                assert_eq!(menu.candidates[candidate].action.as_ref(), Some(&action));
                assert_eq!(cast.entity, row);
                let hit = partner == LURKING_LIZARDS && id == JAYEMDAE_TOME;
                expected[candidate] = Some([1, usize::from(hit)]);
                if id == selected {
                    chosen = Some((spell.id, action, candidate));
                }
            }
            assert_eq!(
                relations::artifact_mana_counts(&view, &pending, &state, &menu),
                expected
            );
            let (card, action, candidate) = chosen.context("chosen artifact")?;
            // Corrupt only the selected spell. The other legal choice must
            // retain its exact counts, and non-cast rows must stay masked.
            expected[candidate] = None;
            let mut changed = view.clone();
            let held = changed
                .hand
                .iter_mut()
                .find(|c| c.id == card)
                .context("selected spell")?;
            held.mana_value = if selected == DARKSTEEL_INGOT { 4 } else { 3 };
            assert_eq!(
                relations::artifact_mana_counts(&changed, &pending, &state, &menu),
                expected
            );
            let other = view
                .hand
                .iter()
                .find(|c| c.id != card)
                .context("other spell")?;
            let mut wrong = menu.clone();
            wrong.candidates[candidate].entity_idx =
                i16::try_from(state.find_entity(other.id).context("other row")?)?;
            assert_eq!(
                relations::artifact_mana_counts(&view, &pending, &state, &wrong),
                expected
            );
            let mut stale = pending.clone();
            let Pending::Priority { legal, .. } = &mut stale else {
                anyhow::bail!("expected priority before artifact cast");
            };
            assert_eq!(legal.castable.len(), 2);
            legal.castable.retain(|id| *id != card);
            assert_eq!(
                relations::artifact_mana_counts(&view, &stale, &state, &menu),
                expected
            );
            game.act_slice(PILOT, action, 0)
                .map_err(anyhow::Error::msg)?;
            let grows = partner == LURKING_LIZARDS && selected == JAYEMDAE_TOME;
            let stack = game.observe_view_with_announcement_context(PILOT);
            assert_eq!(stack.stack.len(), 1 + usize::from(grows));
            let after = resolve(&mut game)?;
            assert_eq!(permanent(&after, selected)?.id, card);
            let source = permanent(&after, partner)?;
            assert_eq!(source.id, before.id);
            assert_eq!(source.counter_count(PLUS_ONE), u16::from(grows));
        }
    }
    Ok(())
}
