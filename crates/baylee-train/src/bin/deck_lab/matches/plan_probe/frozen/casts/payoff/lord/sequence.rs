//! Follow the exact chosen objects from one priority menu to the next.
use super::super::super::Choice::CourserSpider;
use super::{
    BearElf, CYLIAN_ELF, CardIndex, ELVISH_ARCHDRUID, ELVISH_WARRIOR, GRIZZLY_BEARS, ObjectId,
    PILOT, PLUS_ONE, Pending, PlayerAction, PlayerId, SEAL_OF_REMOVAL, Session,
    encode_candidates11, encode_state11, permanent, position, relations, resolve,
};
use anyhow::{Context as _, Result, ensure};
use baylee_core::generated::index::FOREST;

fn opening(partner: CardIndex, reversed: bool) -> Result<Session> {
    let (_, mut preset) = position(partner, false);
    let seat = &mut preset.seats[0];
    let seal = seat.starting_battlefield.pop().context("seal")?;
    ensure!(seal.card == SEAL_OF_REMOVAL);
    seat.deck.push(seal);
    let source = seat.starting_battlefield.pop().context("partner")?;
    ensure!(source.card == partner);
    let hand = seat.starting_hand.as_mut().context("creatures")?;
    hand.push(source);
    if reversed {
        hand.reverse();
    }
    for _ in 0..4 {
        let index = seat
            .deck
            .iter()
            .position(|c| c.card == FOREST)
            .context("forest")?;
        seat.starting_battlefield.push(seat.deck.remove(index));
    }
    let mut game = Session::new(&preset).context("source in hand")?;
    ensure!(game.take_over(PILOT) && game.take_over(PlayerId::new(1)));
    CourserSpider.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    BearElf.tap_forests(&mut game, PILOT, |_| Ok(()))?;
    Ok(game)
}

fn cast(game: &mut Session, selected: CardIndex, held: bool, active: bool) -> Result<ObjectId> {
    let (pending, view) = game
        .view_for_with_announcement_context(PILOT)
        .context("priority")?;
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let menu = encode_candidates11(&state, &view, &pending);
    let mut coverage = relations::CastCoverage::default();
    coverage.observe(&view, &pending, &state, &menu)?;
    let totals = serde_json::to_value(coverage)?;
    for field in ["source_copies", "legal_copies", "candidate_copies"] {
        assert_eq!(totals["subtype_hand"][field], u64::from(held));
    }
    assert_eq!(
        totals["subtype_sources"]["source_copies"],
        u64::from(active)
    );
    assert_eq!(
        totals["subtype_bonus"]["menus_with_contrast"],
        u64::from(active)
    );
    let card = view
        .hand
        .iter()
        .find(|h| h.card.index == selected)
        .context("held card")?
        .id;
    ensure!(matches!(&pending, Pending::Priority { legal, .. } if legal.castable.contains(&card)));
    let action = PlayerAction::CastSpell { card };
    let (index, candidate) = menu
        .candidates
        .iter()
        .enumerate()
        .find(|(_, c)| c.action.as_ref() == Some(&action))
        .context("cast")?;
    assert_eq!(candidate.card_id, selected.get());
    assert_eq!(
        state.find_entity(card),
        Some(usize::try_from(candidate.entity_idx)?)
    );
    if active {
        let partner = permanent(&view, ELVISH_ARCHDRUID)?;
        let links = relations::links(&view, &pending, &state, &menu);
        let link = links
            .iter()
            .find(|l| l.candidate == index)
            .context("partner")?;
        assert_eq!(state.find_entity(partner.id), Some(link.partner));
        assert_eq!(link.subtype_bonus, Some(selected == CYLIAN_ELF));
    }
    game.act_slice(PILOT, action, 0)
        .map_err(anyhow::Error::msg)?;
    let stack = game.observe_view_with_announcement_context(PILOT);
    assert_eq!(stack.stack.len(), 1);
    assert_eq!(stack.stack[0].id, card);
    assert!(!stack.hand.iter().any(|h| h.id == card));
    assert!(!stack.battlefield.iter().any(|o| o.id == card));
    // The Elf already on the battlefield must wait for the source to resolve.
    if selected == ELVISH_ARCHDRUID {
        for creature in view.battlefield.iter().filter(|o| o.power.is_some()) {
            let unchanged = stack
                .object(creature.id)
                .context("creature before resolution")?;
            assert_eq!(
                (unchanged.power, unchanged.toughness),
                (creature.power, creature.toughness)
            );
        }
    }
    let after = resolve(game)?;
    assert_eq!(permanent(&after, selected)?.id, card);
    Ok(card)
}

#[test]
fn offered_source_only_buffs_the_other_elf_after_resolution() -> Result<()> {
    for partner in [ELVISH_ARCHDRUID, ELVISH_WARRIOR] {
        let bonus = partner == ELVISH_ARCHDRUID;
        for reversed in [false, true] {
            for other in [CYLIAN_ELF, GRIZZLY_BEARS] {
                for first in [partner, other] {
                    let mut game = opening(partner, reversed)?;
                    let second = if first == partner { other } else { partner };
                    let initial = game.observe_view_with_announcement_context(PILOT);
                    let waiting = initial
                        .hand
                        .iter()
                        .find(|h| h.card.index == second)
                        .context("second spell")?;
                    let first_id = cast(&mut game, first, bonus, false)?;
                    let middle = game.observe_view_with_announcement_context(PILOT);
                    let alone = permanent(&middle, first)?;
                    assert_eq!(alone.power, Some(2));
                    assert_eq!(
                        alone.toughness,
                        Some(if first == ELVISH_WARRIOR { 3 } else { 2 })
                    );
                    let second_id = cast(
                        &mut game,
                        second,
                        bonus && first == other,
                        bonus && first == partner,
                    )?;
                    assert_eq!(waiting.id, second_id);
                    let end = game.observe_view_with_announcement_context(PILOT);
                    assert_eq!(middle.turn, end.turn);
                    assert_eq!(permanent(&end, first)?.id, first_id);
                    assert_eq!(permanent(&end, second)?.id, second_id);
                    let source = permanent(&end, partner)?;
                    let creature = permanent(&end, other)?;
                    let size = Some(2 + i16::from(bonus && other == CYLIAN_ELF));
                    assert_eq!((creature.power, creature.toughness), (size, size));
                    assert_eq!(source.power, Some(2));
                    assert_eq!(source.toughness, Some(if bonus { 2 } else { 3 }));
                    assert_eq!(source.counter_count(PLUS_ONE), 0);
                    assert_eq!(creature.counter_count(PLUS_ONE), 0);
                }
            }
        }
    }
    Ok(())
}
