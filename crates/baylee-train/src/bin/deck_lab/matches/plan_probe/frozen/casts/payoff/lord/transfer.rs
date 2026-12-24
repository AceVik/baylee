//! Equal cost and printed size. Only one of the two shared types matters.
use super::super::super::{Cast, setup_hand};
use super::{
    BearElf, CardIndex, ELVISH_ARCHDRUID, ELVISH_WARRIOR, GamePreset, PILOT, PLUS_ONE, Pending,
    Plan, PlayerAction, PlayerId, SEAL_OF_REMOVAL, Session, bounce, encode_candidates11,
    encode_state11, opening_preset, permanent, project, relations, resolve,
};
use anyhow::{Context as _, Result, ensure};
use baylee_core::generated::index::{
    GENERAL_KUDRO_OF_DRANNITH, NORWOOD_RANGER, TRAINED_JACKAL, WOODLAND_DRUID,
};
use baylee_train::features4::{EncodedCandidates4, EncodedState4};
use baylee_view::PlayerView;

pub(in crate::matches::plan_probe::frozen) mod dual;

const SPELLS: [CardIndex; 3] = [NORWOOD_RANGER, WOODLAND_DRUID, TRAINED_JACKAL];

pub(in crate::matches::plan_probe::frozen) struct Position {
    pub name: String,
    pub partner: CardIndex,
    pub plan: Plan,
    pub preset: GamePreset,
}

fn place(preset: &mut GamePreset, id: CardIndex) {
    let seat = &mut preset.seats[0];
    let index = seat.deck.iter().position(|c| c.card == id).unwrap();
    seat.starting_battlefield.push(seat.deck.remove(index));
}

// Each suffix describes the hand as indices into the fixed R/D/J order.
// The seal stays in the registered library outside the removal test.
pub(in crate::matches::plan_probe::frozen) fn positions() -> impl Iterator<Item = Position> {
    with_partner("warrior", ELVISH_WARRIOR, "1 Elvish Warrior")
}

pub(in crate::matches::plan_probe::frozen) fn switched_positions() -> impl Iterator<Item = Position>
{
    with_partner(
        "kudro",
        GENERAL_KUDRO_OF_DRANNITH,
        "1 General Kudro of Drannith",
    )
}

fn with_partner(
    label: &'static str,
    card: CardIndex,
    line: &'static str,
) -> impl Iterator<Item = Position> {
    [("archdruid", ELVISH_ARCHDRUID), (label, card)]
        .into_iter()
        .flat_map(move |(name, partner)| {
            [
                [0, 1, 2],
                [1, 2, 0],
                [2, 0, 1],
                [1, 0, 2],
                [0, 2, 1],
                [2, 1, 0],
            ]
            .into_iter()
            .map(move |order @ [a, b, c]| {
                let (plan, mut preset) = opening_preset(&[
                    "24 Forest".into(),
                    "11 Norwood Ranger".into(),
                    "11 Woodland Druid".into(),
                    "11 Trained Jackal".into(),
                    "1 Elvish Archdruid".into(),
                    line.into(),
                    "1 Seal of Removal".into(),
                ]);
                setup_hand(&mut preset, &order.map(|index| SPELLS[index]));
                place(&mut preset, partner);
                Position {
                    name: format!("{name}_{a}{b}{c}"),
                    partner,
                    plan,
                    preset,
                }
            })
        })
}

#[test]
fn one_mana_elf_druid_and_jackal_separate_matching_from_sharing() -> Result<()> {
    check_outcomes(positions())
}

#[test]
fn switching_the_bonus_source_changes_which_one_mana_spell_gets_the_bonus() -> Result<()> {
    check_menus(switched_positions())?;
    check_outcomes(switched_positions())
}

fn check_outcomes(positions: impl Iterator<Item = Position>) -> Result<()> {
    for mut position in positions {
        place(&mut position.preset, SEAL_OF_REMOVAL);
        for spell in SPELLS {
            play(&position, spell).with_context(|| format!("{}, cast={spell:?}", position.name))?;
        }
    }
    Ok(())
}

impl Position {
    fn recipient(&self) -> Option<CardIndex> {
        match self.partner {
            ELVISH_ARCHDRUID => Some(NORWOOD_RANGER),
            GENERAL_KUDRO_OF_DRANNITH => Some(WOODLAND_DRUID),
            ELVISH_WARRIOR => None,
            _ => panic!("unexpected source"),
        }
    }

    pub fn locate(
        &self,
        pending: &Pending,
        view: &PlayerView,
        state: &EncodedState4,
        menu: &EncodedCandidates4,
    ) -> Result<[Cast; 3]> {
        let Pending::Priority { legal, .. } = pending else {
            anyhow::bail!("missing cast menu")
        };
        ensure!(legal.can_pass && legal.castable.len() == SPELLS.len());
        let order = self.preset.seats[0]
            .starting_hand
            .as_ref()
            .context("hand")?;
        ensure!(
            view.hand
                .iter()
                .map(|h| h.card.index)
                .eq(order.iter().map(|c| c.card)),
            "unexpected transfer hand order"
        );
        let frame = project(&self.plan, view, state);
        let source = permanent(view, self.partner)?;
        let row = state.find_entity(source.id).context("source entity")?;
        let vanilla = self.partner == ELVISH_WARRIOR;
        let links = relations::links(view, pending, state, menu);
        ensure!(links.len() == SPELLS.len(), "expected three aligned links");
        let mut counts = vec![None; menu.candidates.len()];
        let mut casts = Vec::new();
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
            ensure!(
                usize::try_from(item.entity_idx)? == entity && item.card_id == spell.get(),
                "misaligned transfer candidate"
            );
            assert_eq!(
                frame.entities[entity].context("features")?,
                self.plan.features(spell).unwrap()
            );
            let hit = self.recipient() == Some(spell);
            assert!(links.contains(&relations::Link {
                candidate,
                partner: row,
                copies: 1,
                shared_type: match self.partner {
                    GENERAL_KUDRO_OF_DRANNITH => spell == WOODLAND_DRUID,
                    ELVISH_ARCHDRUID => spell != TRAINED_JACKAL,
                    _ => spell == NORWOOD_RANGER,
                },
                entry_counter: vanilla.then_some(false),
                mana_cast_counter: vanilla.then_some(false),
                subtype_bonus: Some(hit),
            }));
            counts[candidate] = Some([1, usize::from(hit)]);
            ensure!(
                casts
                    .iter()
                    .all(|other: &Cast| other.candidate != candidate && other.entity != entity)
            );
            casts.push(Cast { candidate, entity });
        }
        assert_eq!(
            relations::lord_counts(&links, menu.candidates.len()),
            counts
        );
        let mut coverage = relations::CastCoverage::default();
        coverage.observe(view, pending, state, menu)?;
        let matches = u64::from(self.recipient().is_some());
        assert_eq!(
            serde_json::to_value(coverage)?["subtype_bonus"],
            serde_json::json!({
                "menus_with_match": matches, "menus_with_contrast": matches,
                "casts_with_match": matches, "matched_copies": matches,
                "unmatched_copies": 3 - matches, "unknown_copies": 0
            })
        );
        casts
            .try_into()
            .map_err(|_| anyhow::anyhow!("expected three spells"))
    }
}

fn play(position: &Position, selected: CardIndex) -> Result<()> {
    let mut game = Session::new(&position.preset).context("one-mana comparison")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("priority")?;
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let source = permanent(&view, position.partner)?;
    let casts = position.locate(&pending, &view, &state, &menu)?;
    let index = SPELLS
        .iter()
        .position(|&id| id == selected)
        .context("spell")?;
    let Some(action @ PlayerAction::CastSpell { card }) =
        menu.candidates[casts[index].candidate].action.clone()
    else {
        anyhow::bail!("missing cast")
    };
    game.act_slice(PILOT, action, 0)
        .map_err(anyhow::Error::msg)?;
    let after = resolve(&mut game)?;
    let entered = permanent(&after, selected)?;
    assert_eq!(entered.id, card);
    let bonus = i16::from(position.recipient() == Some(selected));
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

#[test]
fn twelve_transfer_menus_bind_all_three_casts_without_a_removal_source() -> Result<()> {
    check_menus(positions())
}

fn check_menus(positions: impl Iterator<Item = Position>) -> Result<()> {
    let mut keys = std::collections::BTreeSet::new();
    let mut hands = std::collections::BTreeSet::new();
    for position in positions {
        let mut game = Session::new(&position.preset).context("transfer setup")?;
        game.set_fair_scouting(true);
        game.discard_frames();
        ensure!(game.take_over(PILOT));
        BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
        let (pending, view) = game
            .view_for_with_announcement_context(PILOT)
            .context("priority")?;
        assert_eq!(view.battlefield.len(), 3);
        assert!(
            !view
                .battlefield
                .iter()
                .any(|obj| obj.card.is_some_and(|c| c.index == SEAL_OF_REMOVAL))
        );
        assert!(keys.insert(position.name.clone()));
        let hand: Vec<_> = view.hand.iter().map(|h| h.card.index).collect();
        assert!(hands.insert((position.partner, hand)));
        let state = encode_state11(&view, Some(&pending), None, &[None, None]);
        let menu = encode_candidates11(&state, &view, &pending);
        let casts = position.locate(&pending, &view, &state, &menu)?;
        for (cast, spell) in casts.iter().zip(SPELLS) {
            assert_eq!(menu.candidates[cast.candidate].card_id, spell.get());
        }
        let mut stale = menu.clone();
        stale.candidates[casts[0].candidate].entity_idx =
            menu.candidates[casts[1].candidate].entity_idx;
        assert!(position.locate(&pending, &view, &state, &stale).is_err());
    }
    assert_eq!((keys.len(), hands.len()), (12, 12));
    Ok(())
}
