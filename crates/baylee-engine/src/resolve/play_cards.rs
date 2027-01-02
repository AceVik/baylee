//! Composable mid-resolution play/cast instructions (`Effect::Play`, `CR 608.2g`, `CR 707.12`).

use super::{
    AwaitingOp, ChoicePrompt, Effect, GameState, ObjectId, Pending, Resolution, ZoneLocation,
    players_of, subjects,
};
use crate::object::{GameObject, Status};
use crate::zone::Zone;
use baylee_cards_dsl::{CardDef, Filter, PlayCostMode, PlayCount, PlaySource, TargetSpec, ZoneRef};
use baylee_core::ids::{DamageSourceRef, PlayerId};
use std::sync::Arc;

/// Per-play mode flags carried by [`PlayOffer`].
#[derive(Clone, Copy, Debug, Hash)]
pub struct PlayFlags {
    /// Whether land plays are excluded.
    pub cast_only: bool,
    /// Whether a `SpellCopy` copy of the chosen card is cast instead of the original.
    pub copy: bool,
    /// Whether cast spells gain `Rider::ExileInsteadOfGraveyard`.
    pub exile_instead_of_graveyard: bool,
}

/// Suspended state for [`Effect::Play`] across one or more nested plays.
#[derive(Clone, Debug, Hash)]
pub struct PlayOffer {
    /// Seat instructed to play/cast.
    pub player: PlayerId,
    /// Candidate card incarnations remaining to be offered.
    pub cards: Vec<DamageSourceRef>,
    /// Remaining plays allowed (`None` for [`PlayCount::All`] and
    /// [`PlayCount::OneOfEachOwner`]).
    pub remaining_plays: Option<u8>,
    /// Cost mode for each play.
    pub cost: PlayCostMode,
    /// Casting flags (`cast_only`, `copy`, `exile_instead_of_graveyard`).
    pub flags: PlayFlags,
    /// Whether declining (`&[]`) is legal.
    pub optional: bool,
}

/// The filter of an offer to cast a spell, where it asks about the spell: each
/// face a card could be cast as is asked for itself (CR 601.3e). Darkchild is
/// no Hero, whoever is on her front, and a back that costs 7 is not cheap for a
/// front that costs 2.
fn spell_filter(state: &GameState, op: &Effect) -> Option<&'static Filter> {
    // COMPAT(rules_revision 6): below it the card's front face answered for
    // every face.
    // COMPAT(rules_revision 7): below it, it still did except for the cards
    // exiled with the source.
    match *op {
        Effect::Play {
            source,
            filter,
            cast_only: true,
            copy,
            ..
        } if !matches!(filter, Filter::Any)
            && (state.rules_revision >= 7 && !asks_the_card(source, filter, copy)
                || state.rules_revision >= 6 && matches!(source, PlaySource::LinkedExile)) =>
        {
            Some(filter)
        }
        _ => None,
    }
}

/// Whether the filter of a cast is about the card and not about the spell it
/// becomes, so that a card that passes may be cast as any of its faces: "if
/// it's a creature card …, you may cast it" of a card on the library
/// (Descendants' Path), "choose an instant or sorcery card in it", of which a
/// copy is cast (Reversal of Fortune), and the kind of the one card that was
/// looked for (Chaos Wand). What such a sentence says of a mana value is said
/// of the spell (Breaching Dragonstorm).
pub(crate) fn asks_the_card(source: PlaySource, filter: &Filter, copy: bool) -> bool {
    fn names_a_kind(filter: &Filter) -> bool {
        match filter {
            Filter::And(parts) | Filter::Or(parts) => parts.iter().any(names_a_kind),
            Filter::HasType(_) => true,
            _ => false,
        }
    }
    copy || match source {
        PlaySource::Zone { zone, .. } => zone == ZoneRef::Library,
        PlaySource::Subject(_) => names_a_kind(filter),
        _ => false,
    }
}

/// Whether the offer `res` is making allows `card` to be cast as `face`.
pub(crate) fn allows_face(
    state: &GameState,
    res: &Resolution,
    card: &GameObject,
    def: &CardDef,
    face: usize,
) -> bool {
    let Some(filter) = res
        .effects
        .get(res.pc)
        .and_then(|op| spell_filter(state, op))
    else {
        return true;
    };
    let shown = !card.status.contains(Status::FACE_DOWN)
        && usize::from(card.face_index) == face
        && !crate::object::reads_both_halves(def);
    let spell = if shown {
        None
    } else {
        as_the_spell(state, card, def, face)
    };
    let spell = spell.as_ref().unwrap_or(card);
    super::matches_in_resolution(filter, state, spell, res.controller, res, None)
}

/// `card` as the spell it would be cast as `face` of `def`, under every
/// continuous effect that would apply to it then (CR 601.3e): a face-down card
/// turned up, or another face than the one that shows.
///
/// It is worked out on a copy of the game, because the card's own ability may
/// be what makes the difference and works only once the card shows it: off the
/// battlefield Grist, the Hunger Tide is a creature.
fn as_the_spell(
    state: &GameState,
    card: &GameObject,
    def: &CardDef,
    face: usize,
) -> Option<GameObject> {
    let turned = card.turned_up();
    let spell = crate::casting::spell_as_face(state, turned.as_ref().unwrap_or(card), def, face);
    let mut shown = state.clone();
    *shown.object_mut(card.id)? = spell;
    shown.invalidate_projections();
    let bases = Arc::clone(&shown.bases);
    shown.sync_board_rules(bases.as_ref());
    shown.refresh_characteristics();
    shown.object(card.id).cloned()
}

pub(super) fn start(state: &GameState, res: &mut Resolution, op: &Effect) -> Option<Pending> {
    let Effect::Play {
        source,
        filter,
        controller,
        count,
        cost,
        cast_only,
        copy,
        exile_instead_of_graveyard,
        optional,
    } = *op
    else {
        unreachable!("Effect::Play expected");
    };
    super::remembered::open_play_receipt(res);
    let remaining_plays = match count {
        PlayCount::One => Some(1),
        PlayCount::UpTo(0) => return None,
        PlayCount::UpTo(n) => Some(n),
        PlayCount::All | PlayCount::OneOfEachOwner => None,
    };
    let player = *players_of(controller, state, res.controller, res).first()?;
    if state.has_left(player) {
        return None;
    }
    let cost = match cost {
        PlayCostMode::WithoutPayingIfManaValueWithin(limit) => {
            let limit = super::amount2(limit, state, res.controller, res);
            PlayCostMode::WithoutPayingIfManaValueAtMost(u8::try_from(limit).unwrap_or(u8::MAX))
        }
        cost => cost,
    };
    let raw_candidates = gather_candidates(state, res, source);
    let mut cards = Vec::new();
    for candidate in raw_candidates {
        if cards.contains(&candidate) {
            continue;
        }
        let Some(obj) = state
            .object(candidate.object)
            .filter(|o| o.version == candidate.version && o.zone != Zone::Battlefield)
        else {
            continue;
        };
        if spell_filter(state, op).is_some()
            && (matches!(source, PlaySource::LinkedExile)
                || !obj.status.contains(Status::FACE_DOWN))
        {
            // `allows_face` asks it of every face, where the card is known. A
            // card its player may not look at stays out: no offer says what
            // is hidden.
            if !obj.status.contains(Status::FACE_DOWN) || obj.may_look_at_exile(player) {
                cards.push(candidate);
            }
            continue;
        }
        if matches!(source, PlaySource::LinkedExile)
            && obj.status.contains(Status::FACE_DOWN)
            && !matches!(filter, Filter::Any)
        {
            // It is the spell the card would be that has to qualify, not the
            // blank one lying there (CR 406.3a), and only a player who may
            // look at it can say so.
            if obj.may_look_at_exile(player)
                && let Some(card) = obj.turned_up()
                && super::matches_in_resolution(filter, state, &card, res.controller, res, None)
            {
                cards.push(candidate);
            }
            continue;
        }
        if super::matches_in_resolution(filter, state, obj, res.controller, res, None) {
            cards.push(candidate);
        }
    }
    continue_play(
        state,
        res,
        PlayOffer {
            player,
            cards,
            remaining_plays,
            cost,
            flags: PlayFlags {
                cast_only,
                copy,
                exile_instead_of_graveyard,
            },
            optional,
        },
    )
}

/// The offer `res` made was taken up with `card`: "if you cast a spell this
/// way" is about this one.
pub(crate) fn played(res: &mut Resolution, card: ObjectId) {
    super::remembered::note_played(res, card);
}

/// Takes off the offer `res` makes what a play of `card` used up besides the
/// card: with one card of each owner, every other card of that owner.
pub(crate) fn retire_owner(
    state: &GameState,
    res: &Resolution,
    offer: &mut PlayOffer,
    card: ObjectId,
) {
    if let Some(Effect::Play {
        count: PlayCount::OneOfEachOwner,
        ..
    }) = res.effects.get(res.pc)
        && let Some(owner) = state.object(card).map(|o| o.owner)
    {
        offer
            .cards
            .retain(|r| state.object(r.object).is_some_and(|o| o.owner != owner));
    }
}

pub(crate) fn continue_play(
    state: &GameState,
    res: &mut Resolution,
    mut offer: PlayOffer,
) -> Option<Pending> {
    if offer.remaining_plays == Some(0) || state.has_left(offer.player) {
        return None;
    }
    offer.cards.retain(|r| {
        state
            .object(r.object)
            .is_some_and(|o| o.version == r.version && o.zone != Zone::Battlefield)
    });
    if offer.cards.is_empty() {
        return None;
    }
    let options: Vec<ObjectId> = offer.cards.iter().map(|r| r.object).collect();
    let player = offer.player;
    let min = u8::from(!offer.optional);
    res.awaiting = Some(AwaitingOp::PlayCards(Box::new(offer)));
    Some(Pending::ChooseCards {
        player,
        options,
        min,
        max: 1,
        prompt: ChoicePrompt::PlayFromExile,
        total: None,
    })
}

fn gather_candidates(
    state: &GameState,
    res: &Resolution,
    source: PlaySource,
) -> Vec<DamageSourceRef> {
    match source {
        PlaySource::LinkedExile => super::hidden_exile::linked(state, res),
        PlaySource::ExiledForCost => state
            .object(res.on_stack)
            .and_then(|ability| ability.paid.as_ref())
            .map_or_else(Vec::new, |paid| paid.exiled.clone()),
        PlaySource::OfGrant => super::grant_about::card(state, res).into_iter().collect(),
        PlaySource::Remembered => res
            .subject
            .remembered_objects
            .iter()
            .flat_map(|cards| cards.iter())
            .map(|card| card.reference)
            .filter(|card| subjects::is_current(state, *card))
            .collect(),
        PlaySource::Subject(spec) => match spec {
            TargetSpec::ThisObject => subjects::moving_source(state, res).into_iter().collect(),
            TargetSpec::EventObject => subjects::event(state, res)
                .filter(|r| subjects::is_current(state, *r))
                .into_iter()
                .collect(),
            TargetSpec::CardInFirstTargetsGraveyard(_)
            | TargetSpec::ObjectOfFirstTargetsPlayer(_) => res
                .second_targets
                .iter()
                .filter_map(|&id| {
                    subjects::target(state, res, id).or_else(|| state.source_identity(id))
                })
                .filter(|r| subjects::is_current(state, *r))
                .collect(),
            _ => {
                if res.targets.is_empty() {
                    res.subject
                        .found
                        .iter()
                        .copied()
                        .filter(|r| subjects::is_current(state, *r))
                        .collect()
                } else {
                    res.targets
                        .iter()
                        .filter_map(|&id| {
                            subjects::target(state, res, id).or_else(|| state.source_identity(id))
                        })
                        .filter(|r| subjects::is_current(state, *r))
                        .collect()
                }
            }
        },
        PlaySource::Zone { zone, owner } => {
            let owners = players_of(owner, state, res.controller, res);
            let mut out = Vec::new();
            for seat in owners {
                match zone {
                    ZoneRef::Hand => {
                        for &id in state.zones.list(ZoneLocation::Hand(seat)) {
                            if let Some(r) = state.source_identity(id) {
                                out.push(r);
                            }
                        }
                    }
                    ZoneRef::Graveyard => {
                        for &id in state.zones.list(ZoneLocation::Graveyard(seat)) {
                            if let Some(r) = state.source_identity(id) {
                                out.push(r);
                            }
                        }
                    }
                    ZoneRef::Exile => {
                        for &id in state.zones.list(ZoneLocation::Exile(seat)) {
                            if let Some(r) = state.source_identity(id) {
                                out.push(r);
                            }
                        }
                    }
                    ZoneRef::Library => {
                        if let Some(&top) = state.zones.list(ZoneLocation::Library(seat)).last()
                            && let Some(r) = state.source_identity(top)
                        {
                            out.push(r);
                        }
                    }
                    ZoneRef::Command => {
                        for &id in state.zones.list(ZoneLocation::Command(seat)) {
                            if let Some(r) = state.source_identity(id) {
                                out.push(r);
                            }
                        }
                    }
                    ZoneRef::Battlefield
                    | ZoneRef::Stack
                    | ZoneRef::NotBattlefield
                    | ZoneRef::BattlefieldOrCommand => {}
                }
            }
            out
        }
    }
}
