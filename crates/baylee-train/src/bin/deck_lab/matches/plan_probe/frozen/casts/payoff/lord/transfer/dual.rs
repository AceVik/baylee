//! Two simultaneous sources. Only the removal test needs a third land and the Seal.
use super::{
    BearElf, CardIndex, Cast, ELVISH_ARCHDRUID, EncodedCandidates4, EncodedState4,
    GENERAL_KUDRO_OF_DRANNITH, GamePreset, NORWOOD_RANGER, PILOT, PLUS_ONE, Pending, Plan,
    PlayerAction, PlayerId, PlayerView, Position, SEAL_OF_REMOVAL, SPELLS, Session, TRAINED_JACKAL,
    WOODLAND_DRUID, bounce, encode_candidates11, encode_state11, permanent, place, project,
    relations, resolve, switched_positions,
};
use anyhow::{Context as _, Result, ensure};
use baylee_core::{generated::index::FOREST, ids::ObjectId};
use std::collections::BTreeSet;

const SOURCES: [CardIndex; 2] = [ELVISH_ARCHDRUID, GENERAL_KUDRO_OF_DRANNITH];

pub(in crate::matches::plan_probe::frozen) struct DualPosition {
    pub name: String,
    pub plan: Plan,
    pub preset: GamePreset,
}

/// Column order is independent of the order of permanents and menu items.
#[derive(serde::Serialize)]
pub(in crate::matches::plan_probe::frozen) struct Rows {
    /// Norwood Ranger, Woodland Druid, Trained Jackal.
    pub casts: [Cast; 3],
    /// Elvish Archdruid, General Kudro of Drannith.
    pub sources: [usize; 2],
}

pub(in crate::matches::plan_probe::frozen) fn positions() -> impl Iterator<Item = DualPosition> {
    switched_positions()
        .filter(|p| p.partner == ELVISH_ARCHDRUID)
        .map(|mut pos| {
            place(&mut pos.preset, GENERAL_KUDRO_OF_DRANNITH);
            DualPosition {
                name: pos.name.replacen("archdruid_", "dual_", 1),
                plan: pos.plan,
                preset: pos.preset,
            }
        })
}

impl DualPosition {
    pub fn locate(
        &self,
        pending: &Pending,
        view: &PlayerView,
        state: &EncodedState4,
        menu: &EncodedCandidates4,
    ) -> Result<Rows> {
        let order = self.preset.seats[0]
            .starting_hand
            .as_ref()
            .context("hand")?;
        ensure!(
            view.hand
                .iter()
                .map(|h| h.card.index)
                .eq(order.iter().map(|c| c.card))
        );
        ensure!(
            view.battlefield.len() == 4
                && view
                    .battlefield
                    .iter()
                    .filter(|o| o.card.is_some_and(|c| c.index == FOREST))
                    .count()
                    == 2
        );
        locate_rows(&self.plan, pending, view, state, menu)
    }
}

#[test]
fn six_dual_menus_bind_both_source_columns_without_the_seal() -> Result<()> {
    let mut keys = BTreeSet::new();
    for pos in positions() {
        let seat = &pos.preset.seats[0];
        assert_eq!(
            seat.deck
                .iter()
                .filter(|c| c.card == SEAL_OF_REMOVAL)
                .count(),
            1
        );
        let mut game = Session::new(&pos.preset).context("dual transfer")?;
        game.set_fair_scouting(true);
        game.discard_frames();
        ensure!(game.take_over(PILOT));
        BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
        let (pending, view) = game
            .view_for_with_announcement_context(PILOT)
            .context("priority")?;
        let state = encode_state11(&view, Some(&pending), None, &[None, None]);
        let menu = encode_candidates11(&state, &view, &pending);
        let rows = pos.locate(&pending, &view, &state, &menu)?;
        let mut key = String::from("dual_");
        for held in &view.hand {
            let i = SPELLS
                .iter()
                .position(|&id| id == held.card.index)
                .context("spell")?;
            key.push(['0', '1', '2'][i]);
        }
        assert_eq!(pos.name, key);
        assert!(keys.insert(key));
        for (cast, spell) in rows.casts.iter().zip(SPELLS) {
            assert_eq!(menu.candidates[cast.candidate].card_id, spell.get());
            assert_eq!(state.entity_card_ids[cast.entity], spell.get());
        }
        for (row, source) in rows.sources.into_iter().zip(SOURCES) {
            assert_eq!(state.entity_card_ids[row], source.get());
        }
        check_masks(&view, &pending, &state, &menu, rows.sources)?;

        // A crossed identity is invalid even though the two casts would
        // still have exactly one positive link each if columns were swapped.
        let [a, b] = rows.sources;
        let mut crossed = state.clone();
        crossed.entity_card_ids.swap(a, b);
        assert!(pos.locate(&pending, &view, &crossed, &menu).is_err());
        let mut stale = menu.clone();
        stale.candidates[rows.casts[0].candidate].entity_idx =
            menu.candidates[rows.casts[1].candidate].entity_idx;
        assert!(pos.locate(&pending, &view, &state, &stale).is_err());

        // Re-encode a different presentation of the same legal position.
        // The source columns must follow the objects, even in reverse order.
        let mut reordered = view.clone();
        let [i, j] = SOURCES.map(|id| {
            view.battlefield
                .iter()
                .position(|o| o.card.is_some_and(|c| c.index == id))
                .unwrap()
        });
        reordered.battlefield.swap(i, j);
        let other = encode_state11(&reordered, Some(&pending), None, &[None, None]);
        let mut reversed = encode_candidates11(&other, &reordered, &pending);
        reversed.candidates.reverse();
        let changed = pos.locate(&pending, &reordered, &other, &reversed)?;
        assert_eq!(changed.sources, [b, a]);
        for (left, right) in rows.casts.iter().zip(changed.casts) {
            assert_eq!(left.entity, right.entity);
            assert_eq!(left.candidate + right.candidate + 1, menu.candidates.len());
        }
    }
    assert_eq!(keys.len(), 6);
    Ok(())
}

#[test]
fn removing_one_of_two_sources_only_changes_its_own_recipient() -> Result<()> {
    let mut hands = BTreeSet::new();
    for mut pos in switched_positions().filter(|p| p.partner == ELVISH_ARCHDRUID) {
        // Move one more land out of this same registered list to cast all three.
        for id in [FOREST, GENERAL_KUDRO_OF_DRANNITH, SEAL_OF_REMOVAL] {
            place(&mut pos.preset, id);
        }
        let hand: Vec<_> = pos.preset.seats[0]
            .starting_hand
            .as_ref()
            .context("hand")?
            .iter()
            .map(|c| c.card)
            .collect();
        assert!(hands.insert(hand));
        for first in SPELLS {
            for removed in SOURCES {
                play(&pos, first, removed).with_context(|| {
                    format!("{}, first={first:?}, removed={removed:?}", pos.name)
                })?;
            }
        }
    }
    assert_eq!(hands.len(), 6);
    Ok(())
}

fn check_menu(pos: &Position, pending: &Pending, view: &PlayerView) -> Result<()> {
    let state = encode_state11(view, Some(pending), None, &[None, None]);
    let menu = encode_candidates11(&state, view, pending);
    let rows = locate_rows(&pos.plan, pending, view, &state, &menu)?;
    check_masks(view, pending, &state, &menu, rows.sources)
}

fn locate_rows(
    plan: &Plan,
    pending: &Pending,
    view: &PlayerView,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
) -> Result<Rows> {
    let Pending::Priority { legal, .. } = pending else {
        anyhow::bail!("missing priority")
    };
    ensure!(legal.can_pass && legal.castable.len() == SPELLS.len());
    let frame = project(plan, view, state);
    let links = relations::links(view, pending, state, menu);
    ensure!(links.len() == 6, "expected six aligned dual links");
    let row = |id, card: CardIndex| -> Result<usize> {
        let index = state.find_entity(id).context("missing E11 row")?;
        ensure!(state.entity_card_ids[index] == card.get());
        // The aligned row copies the printed features without arithmetic.
        let actual = frame.entities[index].context("missing features")?;
        let expected = plan.features(card).context("unregistered card")?;
        ensure!(actual.iter().eq(expected.iter()));
        Ok(index)
    };
    let archdruid = row(permanent(view, ELVISH_ARCHDRUID)?.id, ELVISH_ARCHDRUID)?;
    let kudro = row(
        permanent(view, GENERAL_KUDRO_OF_DRANNITH)?.id,
        GENERAL_KUDRO_OF_DRANNITH,
    )?;
    ensure!(archdruid != kudro);
    let n = menu.candidates.len();
    let mut casts = Vec::new();
    let mut counts = vec![None; n];
    let mut bonuses = vec![None; n];
    for spell in SPELLS {
        let card = view
            .hand
            .iter()
            .find(|h| h.card.index == spell)
            .context("spell")?
            .id;
        ensure!(legal.castable.contains(&card));
        let action = PlayerAction::CastSpell { card };
        let (candidate, item) = menu
            .candidates
            .iter()
            .enumerate()
            .find(|(_, item)| item.action.as_ref() == Some(&action))
            .context("missing cast")?;
        let entity = row(card, spell)?;
        ensure!(item.card_id == spell.get() && usize::try_from(item.entity_idx)? == entity);
        ensure!(
            casts
                .iter()
                .all(|other: &Cast| other.candidate != candidate && other.entity != entity)
        );
        casts.push(Cast { candidate, entity });
        let elf = spell == NORWOOD_RANGER;
        let human = spell == WOODLAND_DRUID;
        for (partner, shared_type, hit) in [(archdruid, elf || human, elf), (kudro, human, human)] {
            ensure!(links.contains(&relations::Link {
                candidate,
                partner,
                copies: 1,
                shared_type,
                entry_counter: None,
                mana_cast_counter: None,
                subtype_bonus: Some(hit),
            }));
        }
        counts[candidate] = Some([2, usize::from(elf) + 2 * usize::from(human), 0, 0]);
        bonuses[candidate] = Some([2, usize::from(spell != TRAINED_JACKAL)]);
    }
    assert_eq!(relations::candidate_counts(&links, n), counts);
    assert_eq!(relations::mana_cast_counts(&links, n), vec![None; n]);
    assert_eq!(relations::lord_counts(&links, n), bonuses);
    check_coverage(view, pending, state, menu)?;
    Ok(Rows {
        casts: casts
            .try_into()
            .map_err(|_| anyhow::anyhow!("expected three spells"))?,
        sources: [archdruid, kudro],
    })
}

fn check_coverage(
    view: &PlayerView,
    pending: &Pending,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
) -> Result<()> {
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(view, pending, state, menu)?;
    let totals = serde_json::to_value(coverage)?;
    assert_eq!(
        totals["subtype_sources"],
        serde_json::json!({
            "menus_with_source": 1, "source_copies": 2,
            "menus_with_cast": 1, "menus_with_alternatives": 1
        })
    );
    assert_eq!(
        totals["subtype_bonus"],
        serde_json::json!({
            "menus_with_match": 1, "menus_with_contrast": 1, "casts_with_match": 2,
            "matched_copies": 2, "unmatched_copies": 4, "unknown_copies": 0
        })
    );
    assert_eq!(totals["unknown_entry_copies"], 6);
    assert_eq!(totals["mana_cast"]["unknown_copies"], 6);
    Ok(())
}

fn check_masks(
    view: &PlayerView,
    pending: &Pending,
    state: &EncodedState4,
    menu: &EncodedCandidates4,
    sources: [usize; 2],
) -> Result<()> {
    // A stale row for one source must leave the other source's links intact.
    let links = relations::links(view, pending, state, menu);
    for row in sources {
        let mut stale = state.clone();
        stale.entity_card_ids[row] = TRAINED_JACKAL.get();
        let kept = relations::links(view, pending, &stale, menu);
        assert_eq!(kept.len(), 3);
        assert!(
            kept.iter()
                .eq(links.iter().filter(|link| link.partner != row))
        );
    }

    // Each positive has a miss against the other source. Neither is a
    // negative control once the only true miss loses its alignment.
    let mut stale = menu.clone();
    let jackal = stale
        .candidates
        .iter()
        .position(|item| item.card_id == TRAINED_JACKAL.get())
        .context("Jackal")?;
    stale.candidates[jackal].entity_idx = -1;
    let kept = relations::links(view, pending, state, &stale);
    assert_eq!(kept.len(), 4);
    assert_eq!(
        relations::lord_counts(&kept, menu.candidates.len())[jackal],
        None
    );
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(view, pending, state, &stale)?;
    let totals = serde_json::to_value(coverage)?;
    assert_eq!(totals["unlinked_creatures"], 1);
    assert_eq!(totals["subtype_bonus"]["casts_with_match"], 2);
    assert_eq!(totals["subtype_bonus"]["menus_with_contrast"], 0);
    Ok(())
}

fn check_size(view: &PlayerView, spell: CardIndex, id: ObjectId, bonus: bool) -> Result<()> {
    let creature = permanent(view, spell)?;
    let power = 1 + i16::from(bonus);
    assert_eq!(creature.id, id);
    assert_eq!(
        (creature.power, creature.toughness),
        (Some(power), Some(power + 1))
    );
    assert_eq!(creature.counter_count(PLUS_ONE), 0);
    Ok(())
}

fn play(pos: &Position, first: CardIndex, removed: CardIndex) -> Result<()> {
    let mut game = Session::new(&pos.preset).context("two sources")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    let opening = game.observe_view_with_announcement_context(PILOT);
    for land in opening
        .battlefield
        .iter()
        .filter(|o| o.card.is_some_and(|c| c.index == FOREST))
    {
        game.act_slice(
            PILOT,
            PlayerAction::ActivateManaAbility { source: land.id },
            0,
        )
        .map_err(anyhow::Error::msg)?;
    }
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("cast priority")?;
    check_menu(pos, &pending, &view)?;
    let order = pos.preset.seats[0].starting_hand.as_ref().context("hand")?;
    assert!(
        view.hand
            .iter()
            .map(|h| h.card.index)
            .eq(order.iter().map(|c| c.card))
    );
    let mut hand = view.hand.clone();
    let start = hand
        .iter()
        .position(|h| h.card.index == first)
        .context("first spell")?;
    hand.rotate_left(start);
    for held in &hand {
        game.act_slice(PILOT, PlayerAction::CastSpell { card: held.id }, 0)
            .map_err(anyhow::Error::msg)?;
        resolve(&mut game)?;
    }
    let before = game.observe_view_with_announcement_context(PILOT);
    let source = permanent(&view, removed)?.id;
    assert_eq!(permanent(&before, removed)?.id, source);
    let after = bounce(&mut game, source)?;
    assert_eq!(view.turn, after.turn);
    assert!(
        after
            .hand
            .iter()
            .any(|h| h.id == source && h.card.index == removed)
    );
    let [archdruid, kudro] = SOURCES;
    let remaining = if removed == archdruid {
        kudro
    } else {
        archdruid
    };
    assert_eq!(
        permanent(&after, remaining)?.id,
        permanent(&view, remaining)?.id
    );
    for held in &hand {
        let spell = held.card.index;
        check_size(&before, spell, held.id, spell != TRAINED_JACKAL)?;
        let keeps_bonus = (remaining == archdruid && spell == NORWOOD_RANGER)
            || (remaining == kudro && spell == WOODLAND_DRUID);
        check_size(&after, spell, held.id, keeps_bonus)?;
    }
    Ok(())
}
