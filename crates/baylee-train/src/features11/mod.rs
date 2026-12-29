//! Encoder 11: Encoder 10 with what a net needs to keep its removal off its
//! own board and its opponent-only spells off its own permanents.
//!
//! Encoder 7 packs hexproof and shroud into one column and has no column for
//! which seat a permanent's controller sits with. Every Encoder 10 input is
//! kept, in place, and the rows grow at the end:
//!
//! * **Entities** gain [`ENTITY_EXTRA11`] columns from [`ENTITY_FEAT_WIDTH7`]:
//!   the controller and the owner as a teammate of the viewer, whether the
//!   viewer could target the object at all ([`UNTARGETABLE_COLUMN`]), and one
//!   column per keyword of [`KEYWORD_COLUMNS`], read from the projected
//!   keywords of a public object (so a granted hexproof is there) or the
//!   printed ones of a card the view shows no object for.
//! * **Priority candidates** that cast a spell or activate an ability with a
//!   target gain [`CAND_EXTRA11`] columns from [`CAND_FEAT_WIDTH7`]: that the
//!   count was read, the side the effect wants, and how many targets the
//!   view shows legal on each side of the table, so "only my own permanents
//!   are legal" can be seen before the spell is cast.
//!
//! Every other row, and every extra column of a question that has none, is
//! zero. A zero-initialised Encoder 10 net reads Encoder 11 as Encoder 10.
//!
//! What the view cannot say is not guessed: ward, protection from anything
//! but black, and a player's own hexproof, shroud or protection are not in
//! [`PlayerView`], so the counts treat them as absent (see [`legal`]).
use std::collections::HashMap;

use baylee_cards_dsl::{AbilityDef, Effect, KeywordSet, TargetReq, TargetSpec};
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::{CardIndex, ObjectId, PlayerId};
use baylee_core::types::{TargetSide, TypeSet};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::target_side::{aura_side, counted_side};
use baylee_view::{ObjectStatus, PlayerView, PublicObject};

use crate::carddsl::UNKNOWN_CARD;
use crate::features4::{
    Candidate4, EncodedCandidates4, EncodedState4, MAX_SEATS, SeatKnowledge4, pack_object_id,
    public_object_matches_basic_filter, rel_seat,
};
use crate::features7::{CAND_FEAT_WIDTH7, ENTITY_FEAT_WIDTH7};

/// Explicit observation contract. Existing defaults remain 7.
pub const ENCODER_VERSION11: u32 = 11;

/// The keywords that get a column each, in column order. Frozen: a column
/// never changes meaning, and a keyword is only ever appended.
///
/// Targeting and survival first, then combat and evasion, then what a
/// creature does without being asked. `PROTECTION_BLACK` is the only
/// protection the view carries as a bit.
pub const KEYWORD_COLUMNS: [KeywordSet; 38] = [
    KeywordSet::HEXPROOF,
    KeywordSet::SHROUD,
    KeywordSet::PROTECTION_BLACK,
    KeywordSet::INDESTRUCTIBLE,
    KeywordSet::UNCOUNTERABLE,
    KeywordSet::SPLIT_SECOND,
    KeywordSet::FLYING,
    KeywordSet::FIRST_STRIKE,
    KeywordSet::DOUBLE_STRIKE,
    KeywordSet::DEATHTOUCH,
    KeywordSet::HASTE,
    KeywordSet::LIFELINK,
    KeywordSet::MENACE,
    KeywordSet::REACH,
    KeywordSet::TRAMPLE,
    KeywordSet::VIGILANCE,
    KeywordSet::DEFENDER,
    KeywordSet::FLASH,
    KeywordSet::FEAR,
    KeywordSet::INTIMIDATE,
    KeywordSet::SHADOW,
    KeywordSet::HORSEMANSHIP,
    KeywordSet::INFECT,
    KeywordSet::WITHER,
    KeywordSet::PERSIST,
    KeywordSet::UNDYING,
    KeywordSet::PROWESS,
    KeywordSet::SKULK,
    KeywordSet::UNBLOCKABLE,
    KeywordSet::CANT_BLOCK,
    KeywordSet::CANT_ATTACK,
    KeywordSet::PLAINSWALK,
    KeywordSet::ISLANDWALK,
    KeywordSet::SWAMPWALK,
    KeywordSet::MOUNTAINWALK,
    KeywordSet::FORESTWALK,
    KeywordSet::DECAYED,
    KeywordSet::PHASING,
];

/// Entity column of "the controller is a teammate of the viewer".
pub const CONTROLLER_TEAMMATE_COLUMN: usize = ENTITY_FEAT_WIDTH7;
/// Entity column of "the owner is a teammate of the viewer".
pub const OWNER_TEAMMATE_COLUMN: usize = ENTITY_FEAT_WIDTH7 + 1;
/// Entity column of "the viewer cannot target this object": shroud, or
/// hexproof under a controller who is neither the viewer nor a teammate.
pub const UNTARGETABLE_COLUMN: usize = ENTITY_FEAT_WIDTH7 + 2;
/// Entity column of the first of [`KEYWORD_COLUMNS`].
pub const KEYWORD_COLUMN_START: usize = ENTITY_FEAT_WIDTH7 + 3;
/// Columns added to every entity row.
pub const ENTITY_EXTRA11: usize = 3 + KEYWORD_COLUMNS.len();
/// Per-entity numeric feature width in Encoder 11.
pub const ENTITY_FEAT_WIDTH11: usize = ENTITY_FEAT_WIDTH7 + ENTITY_EXTRA11;

/// Candidate column: `1` where the candidate needs a target and the view
/// could be read for the legal ones.
pub const READ_COLUMN: usize = CAND_FEAT_WIDTH7;
/// Candidate column: the side the effect wants, `+1` the other side of the
/// table (harmful), `-1` this seat's own side (helpful), `0` where its rules
/// do not say. Signed as Encoder 10's target slot is not: here the sign names
/// the side, so a harmful spell reads the same whoever holds it.
pub const SIDE_COLUMN: usize = CAND_FEAT_WIDTH7 + 1;
/// Candidate column: legal targets of this seat (its permanents, itself).
pub const OWN_COLUMN: usize = CAND_FEAT_WIDTH7 + 2;
/// Candidate column: legal targets of this seat's teammates.
pub const TEAMMATE_COLUMN: usize = CAND_FEAT_WIDTH7 + 3;
/// Candidate column: legal targets of this seat's opponents.
pub const OPPONENT_COLUMN: usize = CAND_FEAT_WIDTH7 + 4;
/// Columns added to every candidate row.
pub const CAND_EXTRA11: usize = 5;
/// Per-candidate numeric feature width in Encoder 11.
pub const CAND_FEAT_WIDTH11: usize = CAND_FEAT_WIDTH7 + CAND_EXTRA11;

/// Legal targets per side are counted up to here.
const COUNT_CAP: f32 = 8.0;

fn flag(on: bool) -> f32 {
    f32::from(u8::from(on))
}

/// Whether a 0 or 1 feature flag is set; the flags are written as exactly 0 or 1.
fn flag_set(flag: f32) -> bool {
    flag > 0.5
}

fn counted(n: usize) -> f32 {
    // Saturating: any count past `u16::MAX` is far beyond `COUNT_CAP` and clamps to 1.
    (f32::from(u16::try_from(n).unwrap_or(u16::MAX)) / COUNT_CAP).clamp(0.0, 1.0)
}

/// Where an object stands against the viewing seat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Standing {
    Own,
    Teammate,
    Opponent,
}

fn standing_of(state: &EncodedState4, view: &PlayerView, seat: PlayerId) -> Standing {
    let rel = rel_seat(view.seat, Some(seat), view.seats.len().clamp(1, MAX_SEATS));
    if rel == 0 {
        Standing::Own
    } else if state.seat_feat.get(rel).is_some_and(|f| flag_set(f[2])) {
        Standing::Teammate
    } else {
        Standing::Opponent
    }
}

/// The keywords of a card the view shows no object for: its printed ones.
fn printed_keywords(card: u32, face: u8) -> u128 {
    if card == UNKNOWN_CARD {
        return 0;
    }
    let Some(def) = crate::card_revision::card(CardIndex::new(card)) else {
        return 0;
    };
    let face = def
        .faces
        .get(usize::from(face))
        .or_else(|| def.faces.first());
    face.map_or(def.keywords, |face| def.keywords.union(face.keywords))
        .bits()
}

/// Whether a permanent or spell with `bits` under `controller` is out of
/// reach of `actor`'s targets: shroud, or hexproof against an opponent. Both
/// are only ever read off the projected keywords.
fn shielded(bits: u128, standing: Standing) -> bool {
    bits & KeywordSet::SHROUD.bits() != 0
        || (bits & KeywordSet::HEXPROOF.bits() != 0 && standing == Standing::Opponent)
}

/// Encoder 10's state with the Encoder 11 columns on every entity row.
#[must_use]
pub fn encode_state11(
    view: &PlayerView,
    pending: Option<&Pending>,
    knowledge: Option<&SeatKnowledge4>,
    teams: &[Option<u8>],
) -> EncodedState4 {
    let state = crate::features7::encode_state7(view, pending, knowledge, teams);
    extend_state11(view, state)
}

/// G3 inference only. Callers must still enumerate individual actions from the
/// original view, including every legal target in a repeated stack run.
#[cfg(feature = "onnx")]
pub(crate) fn encode_stack11(
    view: &PlayerView,
    pending: Option<&Pending>,
    knowledge: Option<&SeatKnowledge4>,
    teams: &[Option<u8>],
) -> anyhow::Result<EncodedState4> {
    let state = crate::features7::state::encode_stack7(view, pending, knowledge, teams)?;
    Ok(extend_state11(view, state))
}

fn extend_state11(view: &PlayerView, mut state: EncodedState4) -> EncodedState4 {
    let objects: HashMap<u64, &PublicObject> = view
        .battlefield
        .iter()
        .chain(&view.stack)
        .chain(view.graveyards.iter().flatten())
        .chain(view.exile.iter().flatten())
        .chain(view.command.iter().flatten())
        .chain(&view.looking_at)
        .chain(&view.library_tops)
        .map(|o| (pack_object_id(o.id), o))
        .collect();
    let seat_count = view.seats.len().clamp(1, MAX_SEATS);
    for i in 0..state.entity_feat.len() {
        let public = objects.get(&state.entity_object_ids[i]).copied();
        let rel_controller = usize::from(state.entity_rel_controller[i]);
        let rel_owner = public.map_or(rel_controller, |o| {
            rel_seat(view.seat, Some(o.owner), seat_count)
        });
        let bits = public.map_or_else(
            || printed_keywords(state.entity_card_ids[i], state.entity_face_ids[i]),
            |o| o.keywords,
        );
        let standing = if rel_controller == 0 {
            Standing::Own
        } else if teammate_row(&state.seat_feat, rel_controller) {
            Standing::Teammate
        } else {
            Standing::Opponent
        };
        let row = &mut state.entity_feat[i];
        row.resize(ENTITY_FEAT_WIDTH11, 0.0);
        row[CONTROLLER_TEAMMATE_COLUMN] = flag(teammate_row(&state.seat_feat, rel_controller));
        row[OWNER_TEAMMATE_COLUMN] = flag(teammate_row(&state.seat_feat, rel_owner));
        row[UNTARGETABLE_COLUMN] = flag(public.is_some() && shielded(bits, standing));
        for (column, keyword) in KEYWORD_COLUMNS.iter().enumerate() {
            row[KEYWORD_COLUMN_START + column] = flag(bits & keyword.bits() != 0);
        }
    }
    state
}

fn teammate_row(seat_feat: &[Vec<f32>], rel: usize) -> bool {
    rel < MAX_SEATS && rel != 0 && seat_feat.get(rel).is_some_and(|f| flag_set(f[2]))
}

/// What a spell or ability with a target asks for, read off its card.
struct Asking {
    side: Option<TargetSide>,
    spec: TargetSpec,
}

fn requirement(ability: &AbilityDef) -> Option<(&'static [Effect], Option<TargetReq>)> {
    match ability {
        AbilityDef::Spell {
            effects, targets, ..
        }
        | AbilityDef::Activated {
            effects, targets, ..
        }
        | AbilityDef::ActivatedConditional {
            effects, targets, ..
        }
        | AbilityDef::Loyalty {
            effects, targets, ..
        } => Some((effects, *targets)),
        _ => None,
    }
}

/// The first target clause of `ability`, and the side its effects want.
fn asking(abilities: &'static [AbilityDef], ability: &AbilityDef) -> Option<Asking> {
    let (effects, targets) = requirement(ability)?;
    if let [Effect::AttachSelf { target }] = effects {
        return Some(Asking {
            side: aura_side(abilities),
            spec: *target,
        });
    }
    Some(Asking {
        side: counted_side(effects, 0),
        spec: targets?.spec,
    })
}

/// Legal targets of one clause on each side of the table, as the view shows
/// them: players that have not lost, and objects whose filter the view can
/// read, taken out of reach by shroud, by hexproof against an opponent, and by
/// protection from black against a black source. Ward, protection from any
/// other quality and a player's own hexproof are not in the view and do not
/// count against a target; a filter beyond [`public_object_matches_basic_filter`]
/// matches everything.
mod legal {
    #[allow(
        clippy::wildcard_imports,
        reason = "the parent module's whole vocabulary"
    )]
    use super::*;

    #[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
    pub struct Count {
        pub own: usize,
        pub teammate: usize,
        pub opponent: usize,
    }

    impl Count {
        fn add(&mut self, standing: Standing) {
            match standing {
                Standing::Own => self.own += 1,
                Standing::Teammate => self.teammate += 1,
                Standing::Opponent => self.opponent += 1,
            }
        }
    }

    pub struct Source {
        pub colors: ColorSet,
    }

    fn reachable(object: &PublicObject, standing: Standing, source: &Source) -> bool {
        !shielded(object.keywords, standing)
            && (object.keywords & KeywordSet::PROTECTION_BLACK.bits() == 0
                || !source.colors.contains(Color::Black))
            && !object.status.contains(ObjectStatus::PHASED_OUT)
    }

    /// `None` where the clause is not one this reads.
    pub fn count(
        state: &EncodedState4,
        view: &PlayerView,
        spec: TargetSpec,
        source: &Source,
    ) -> Option<Count> {
        let mut count = Count::default();
        let permanents = |count: &mut Count,
                          filter: Option<&baylee_cards_dsl::Filter>,
                          types: Option<TypeSet>| {
            for object in &view.battlefield {
                let standing = standing_of(state, view, object.controller);
                if types.is_none_or(|t| object.types.intersects(t))
                    && filter
                        .is_none_or(|f| public_object_matches_basic_filter(view.seat, object, f))
                    && reachable(object, standing, source)
                {
                    count.add(standing);
                }
            }
        };
        let players = |count: &mut Count, opponents_only: bool| {
            for seat in &view.seats {
                if seat.has_lost() {
                    continue;
                }
                let standing = standing_of(state, view, seat.player);
                if !opponents_only || standing == Standing::Opponent {
                    count.add(standing);
                }
            }
        };
        match spec {
            TargetSpec::Object(filter) => permanents(&mut count, Some(filter), None),
            TargetSpec::AnyPlayer => players(&mut count, false),
            TargetSpec::AnyOpponent => players(&mut count, true),
            TargetSpec::OpponentOrObject(filter) => {
                players(&mut count, true);
                permanents(&mut count, Some(filter), None);
            }
            TargetSpec::PlayerOrObject(filter) => {
                players(&mut count, false);
                permanents(&mut count, Some(filter), None);
            }
            TargetSpec::AnyTarget => {
                players(&mut count, false);
                permanents(
                    &mut count,
                    None,
                    Some(
                        TypeSet::CREATURE
                            .union(TypeSet::PLANESWALKER)
                            .union(TypeSet::BATTLE),
                    ),
                );
            }
            TargetSpec::Spell(filter) => {
                for object in &view.stack {
                    let standing = standing_of(state, view, object.controller);
                    if object.stack_item == Some(baylee_view::StackItem::Spell)
                        && public_object_matches_basic_filter(view.seat, object, filter)
                        && reachable(object, standing, source)
                    {
                        count.add(standing);
                    }
                }
            }
            _ => return None,
        }
        Some(count)
    }
}

/// The Priority candidate's card and, for an ability, its index.
fn priority_asking(
    state: &EncodedState4,
    view: &PlayerView,
    candidate: &Candidate4,
) -> Option<(Asking, legal::Source)> {
    let entity = usize::try_from(candidate.entity_idx).ok()?;
    let card = *state.entity_card_ids.get(entity)?;
    if card == UNKNOWN_CARD {
        return None;
    }
    let def = crate::card_revision::card(CardIndex::new(card))?;
    let face = usize::from(*state.entity_face_ids.get(entity)?);
    let abilities = def.abilities_for_face(face);
    let (ability, id): (&AbilityDef, ObjectId) = match candidate.action.as_ref()? {
        PlayerAction::CastSpell { card } => (
            abilities
                .iter()
                .find(|a| matches!(a, AbilityDef::Spell { .. }))?,
            *card,
        ),
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        } => (
            abilities.get(usize::try_from(*ability_index).ok()?)?,
            *source,
        ),
        _ => return None,
    };
    let colors = view
        .hand
        .iter()
        .find(|h| h.id == id)
        .map(|h| h.colors)
        .or_else(|| view.object(id).map(|o| o.colors))
        .unwrap_or(ColorSet::EMPTY);
    Some((asking(abilities, ability)?, legal::Source { colors }))
}

/// Encoder 10's candidates with every row widened to Encoder 11's, and the
/// target reading on the Priority candidates that cast or activate with one.
#[must_use]
pub fn encode_candidates11(
    state: &EncodedState4,
    view: &PlayerView,
    pending: &Pending,
) -> EncodedCandidates4 {
    let mut out = crate::features10::encode_candidates10(state, view, pending);
    let at_priority = matches!(pending, Pending::Priority { .. });
    for candidate in &mut out.candidates {
        candidate.feat.resize(CAND_FEAT_WIDTH11, 0.0);
        if !at_priority {
            continue;
        }
        let Some((asking, source)) = priority_asking(state, view, candidate) else {
            continue;
        };
        candidate.feat[SIDE_COLUMN] = match asking.side {
            Some(TargetSide::Harmful) => 1.0,
            Some(TargetSide::Helpful) => -1.0,
            None => 0.0,
        };
        if let Some(count) = legal::count(state, view, asking.spec, &source) {
            candidate.feat[READ_COLUMN] = 1.0;
            candidate.feat[OWN_COLUMN] = counted(count.own);
            candidate.feat[TEAMMATE_COLUMN] = counted(count.teammate);
            candidate.feat[OPPONENT_COLUMN] = counted(count.opponent);
        }
    }
    out
}

#[cfg(test)]
mod tests;
