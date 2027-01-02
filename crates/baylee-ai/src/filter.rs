//! Reading a card's [`Filter`] against a [`PlayerView`], for the questions a
//! seat may ask about its own board.
//!
//! The engine answers these with `eval::matches`, which takes a `GameState` —
//! the reference this crate is never given, and the seam that makes an AI
//! seat and a networked player see the same game. So the agent needs its own
//! reader, and it is here rather than in `baylee-view` or `baylee-client-core`
//! because it has one caller and `eval::matches` is the definition it mirrors:
//! a second general copy is a second place for those semantics to drift.
//!
//! **The answer is three-valued and that is the whole design.** `Some(true)`
//! and `Some(false)` mean the view could see the answer; `None` means it
//! could not, and a caller must fall back to what it would have done without
//! asking. A reader that returned `false` for "cannot see" would produce a
//! decision that looks considered and is not — the same fault the honest-stub
//! rule exists to prevent one level up, where an unread clause refuses the
//! card instead of shipping a wrong one.
//!
//! These variants are principled refusals rather than gaps to fill in later:
//!
//! - [`Filter::AttachedToBySource`] needs what the source is attached to
//!   *and* `GameState::ltb_attachments`, the record of what a permanent was
//!   wearing as it left the battlefield (CR 603.10a). The second half exists
//!   only in the engine, and answering from the first half alone would be
//!   right until the moment the rule is about.
//! - [`Filter::AttachedToSource`] is the same question from the other end,
//!   and is refused with it so the two directions cannot answer differently.
//! - [`Filter::SharesSubtypeWithCommander`] asks about every commander a seat
//!   has, wherever it is. The view shows the command zone and the
//!   battlefield; a commander in a hidden zone is a count. Answering from the
//!   visible ones would be a different question that agrees most of the time.
//! - [`Filter::CmcAtMostX`] is bounded by the X announced for the ability's
//!   source (CR 107.3a), which the engine keeps on the source object and no
//!   view carries. Answering `true` would let an agent plan a tutor for a
//!   card the search may not legally find, which is exactly the
//!   considered-looking wrong decision above. [`Filter::CmcExactlyX`] reads
//!   the same number. [`Filter::CmcAtMostColorsSpent`] and
//!   [`Filter::CmcAtMostSnowManaSpent`] are the same refusal for the same
//!   reason: their bound is what the source's payment spent, which the engine
//!   keeps on the source and no view carries.
//! - [`Filter::PowerLessThanSourcePower`] and
//!   [`Filter::ToughnessLessThanSourcePower`] compare with the source's
//!   power, and this reader is handed the candidate and not the source.
//!
//! - [`Filter::EnteredThisTurn`] is history rather than a characteristic: the
//!   engine keeps its own per-turn record of arrivals, and a view carries
//!   no such record. A seat can see that a permanent is on the
//!   battlefield and not when it got there, so there is nothing to read
//!   from — and guessing `true` would plan a pump for a creature the engine
//!   will refuse as a target.
//! - [`Filter::PutIntoGraveyardThisTurn`] is the same history for the
//!   graveyards: a view shows the cards there and not when they arrived.
//! - [`Filter::AttackedThisTurn`] is the same history for combat: a view
//!   shows who is attacking now, not who attacked earlier in the turn.
//! - [`Filter::ControlledSinceTurnBegan`] asks how long a permanent has
//!   been controlled, which a view does not say for anything that is not
//!   a creature, and says only through summoning sickness for one that is.
//!
//! [`Filter::HasWatermark`], [`Filter::SharesWatermarkWithSource`] and
//! [`Filter::UnCard`] require verified physical printing facts. The view
//! carries card identity, not those facts; looking up a reference printing
//! would answer a different question for an alternate printing.
//!
//! [`Filter::IsToken`] is another refusal, and only sometimes. The engine
//! asks `card.is_none()`, which in a view is three objects and not one: a
//! registry token, which says so through `token`; a permanent the seat may
//! not look at, which has no card because it is not entitled to one; and a
//! token that copies a card, which `resolve::tokens::create_token_copies`
//! leaves with **neither** field, because it inherits the original's empty
//! `token` and only its rules text is written back. The last two are
//! indistinguishable in a view and sit on opposite sides of the question, so
//! a token says `Some(true)`, a visible card says `Some(false)`, and the pair
//! that cannot be told apart says `None`.
//!
//! [`Filter::HasCounter`] is a gap and not a principle. A view carries every
//! counter, but as the wire kind, and the translation from the engine's kind
//! is `baylee-gamehost`'s, which this crate does not link. The one card that
//! asks it, The Reaper, King No More, asks it of a creature that died, which
//! is a trigger and never a choice an agent makes, so the reading waits for
//! the first card that targets by counters.
//!
//! One reading deliberately differs, because the view is the better source:
//! the zone is passed in rather than read off the object, because a view
//! sorts objects into zone lists instead of stamping each one. Everything
//! else is the engine's reading word for word, including the two that look
//! like they might not be: `ControlledByOpponent` is `HeuristicAgent::hostile`
//! because that is this crate's `GameState::is_opponent` — team-aware, and
//! the same answer — and `HasKeyword` is has-*any* rather than has-all,
//! because `KeywordSet::contains` is an intersection test.
//!
//! The module holds the reader and its first caller, [`HeuristicAgent::cast_mode`],
//! for the same reason it is not a general crate: a reader with no caller has
//! nothing measuring it.

use baylee_cards_dsl::{AbilityDef, Effect, Filter, PlayerRel, SpellMode, ZoneRef};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeDesc, CastModeKind};
use baylee_view::{ObjectStatus, PermanentMark, PlayerView, PublicObject, RulesFace, Step};

use crate::HeuristicAgent;

/// Three-valued `all`: one `false` settles it, otherwise an unknown wins.
fn all(parts: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut unknown = false;
    for part in parts {
        match part {
            Some(false) => return Some(false),
            None => unknown = true,
            Some(true) => {}
        }
    }
    (!unknown).then_some(true)
}

/// Three-valued `any`: one `true` settles it, otherwise an unknown wins.
fn any(parts: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut unknown = false;
    for part in parts {
        match part {
            Some(true) => return Some(true),
            None => unknown = true,
            Some(false) => {}
        }
    }
    (!unknown).then_some(false)
}

fn named_by_source(
    view: &PlayerView,
    object: &PublicObject,
    this: Option<ObjectId>,
) -> Option<bool> {
    let source = view.object(this?)?;
    let Some(chosen) = source.chosen_name else {
        return Some(false);
    };
    let face = baylee_cards::by_index(chosen.card)?
        .faces
        .get(usize::from(chosen.face))?;
    Some(object.name == face.name)
}

/// The type the source chose, read as `eval::matches` reads it: a source
/// that chose none matches nothing, and only a source the view does not show
/// is unknown. The chosen type is public, so a seat reads what a Cavern of
/// Souls' mana may pay for (CR 106.6).
fn of_chosen_type(
    view: &PlayerView,
    object: &PublicObject,
    this: Option<ObjectId>,
) -> Option<bool> {
    let source = view.object(this?)?;
    Some(
        source
            .chosen_subtype
            .is_some_and(|chosen| object.subtypes.contains(chosen)),
    )
}

/// The card type the source chose (Serra's Emissary, CR 205.2a), read as
/// `eval::matches` reads it (`PublicObject::chosen_card_type`).
fn of_chosen_card_type(
    view: &PlayerView,
    object: &PublicObject,
    this: Option<ObjectId>,
) -> Option<bool> {
    let source = view.object(this?)?;
    Some(
        source
            .chosen_card_type
            .is_some_and(|chosen| object.types.intersects(chosen)),
    )
}

/// The colour the source chose (`PublicObject::chosen_color`).
fn of_chosen_color(
    view: &PlayerView,
    object: &PublicObject,
    this: Option<ObjectId>,
) -> Option<bool> {
    use baylee_core::color::Color;
    use baylee_core::mana::ManaColor;
    let source = view.object(this?)?;
    let chosen = match source.chosen_color {
        Some(ManaColor::White) => Some(Color::White),
        Some(ManaColor::Blue) => Some(Color::Blue),
        Some(ManaColor::Black) => Some(Color::Black),
        Some(ManaColor::Red) => Some(Color::Red),
        Some(ManaColor::Green) => Some(Color::Green),
        Some(ManaColor::Colorless) | None => None,
    };
    Some(chosen.is_some_and(|c| object.colors.contains(c)))
}

/// Whether `object` shares its name with a face-up card exiled by `this`
/// (Extraplanar Lens, CR 607.2a; [`PublicObject::linked_exile`]). Face-down
/// objects have no name (CR 708.2) and never match.
fn same_name_as_linked_exile(
    view: &PlayerView,
    object: &PublicObject,
    this: Option<ObjectId>,
) -> Option<bool> {
    if object.status.is_face_down() || object.name.is_empty() {
        return Some(false);
    }
    let source = view.object(this?)?;
    let mut unknown = false;
    for &id in &source.linked_exile {
        let Some(exiled) = view.object(id) else {
            unknown = true;
            continue;
        };
        if !exiled.status.is_face_down() && !exiled.name.is_empty() && exiled.name == object.name {
            return Some(true);
        }
    }
    (!unknown).then_some(false)
}

/// Whether `object` shares a colour with a face-up card exiled by `this`
/// (Mourner's Shield, CR 607.2a; [`PublicObject::linked_exile`]).
fn shares_color_with_linked_exile(
    view: &PlayerView,
    object: &PublicObject,
    this: Option<ObjectId>,
) -> Option<bool> {
    if object.colors.is_colorless() {
        return Some(false);
    }
    let source = view.object(this?)?;
    let mut unknown = false;
    for &id in &source.linked_exile {
        let Some(exiled) = view.object(id) else {
            unknown = true;
            continue;
        };
        if exiled.colors.intersects(object.colors) {
            return Some(true);
        }
    }
    (!unknown).then_some(false)
}

fn banded_with_source(view: &PlayerView, object: ObjectId, source: ObjectId) -> bool {
    object != source
        && view
            .combat
            .bands
            .iter()
            .any(|band| band.contains(&source) && band.contains(&object))
}

impl HeuristicAgent {
    /// Whether `object`, seen in `zone`, matches `filter`.
    ///
    /// `this` is the object the filter is written on — the source of the
    /// ability — and is `None` where the caller does not have one, which
    /// makes `This` and `Another` unreadable rather than false.
    #[allow(clippy::too_many_lines)] // One arm per `Filter` variant, exhaustive on purpose.
    pub(crate) fn filter_matches(
        &self,
        filter: &Filter,
        view: &PlayerView,
        object: &PublicObject,
        zone: ZoneRef,
        this: Option<ObjectId>,
    ) -> Option<bool> {
        let recur = |f: &Filter| self.filter_matches(f, view, object, zone, this);
        // CR 109.5: "you" on an object refers to its current controller, or
        // the acting seat when the source is not a public object yet.
        let you = this
            .and_then(|id| view.object(id))
            .map_or(view.seat, |source| source.controller);
        match filter {
            Filter::Any => Some(true),
            Filter::This => this.map(|id| object.id == id),
            Filter::Another => this.map(|id| object.id != id),
            Filter::And(parts) => all(parts.iter().map(recur)),
            Filter::Or(parts) => any(parts.iter().map(recur)),
            Filter::Not(inner) => recur(inner).map(|answer| !answer),
            Filter::GreatestPowerOfItsController(inner) if zone == ZoneRef::Battlefield => {
                let mut greatest = recur(inner)?;
                for other in view.battlefield.iter().filter(|other| {
                    other.controller == object.controller && other.power > object.power
                }) {
                    greatest &= !self.filter_matches(inner, view, other, zone, this)?;
                }
                Some(greatest && object.power.is_some())
            }
            Filter::GreatestManaValueOfItsController(inner) if zone == ZoneRef::Battlefield => {
                let mut greatest = recur(inner)?;
                for other in view.battlefield.iter().filter(|other| {
                    other.controller == object.controller && other.mana_value > object.mana_value
                }) {
                    greatest &= !self.filter_matches(inner, view, other, zone, this)?;
                }
                Some(greatest)
            }
            Filter::HasType(t) => Some(object.types.intersects(*t)),
            Filter::LacksType(t) => Some(!object.types.intersects(*t)),
            Filter::HasSupertype(t) => Some(object.supertypes.contains(*t)),
            Filter::HasSubtype(s) => Some(object.subtypes.contains(*s)),
            Filter::HasColor(c) => Some(object.colors.intersects(*c)),
            Filter::IsColorless => Some(object.colors.is_colorless()),
            Filter::Monocolored => Some(object.colors.len() == 1),
            Filter::FaceDown => Some(object.status.contains(baylee_view::ObjectStatus::FACE_DOWN)),
            Filter::Suspected => Some(object.suspected),
            Filter::Monstrous => self.mark(object, PermanentMark::Monstrous),
            Filter::Renowned => self.mark(object, PermanentMark::Renowned),
            Filter::Saddled => self.mark(object, PermanentMark::Saddled),
            Filter::Solved => self.mark(object, PermanentMark::Solved),
            Filter::Goaded if !self.profile.plays(crate::AIProfile::GOADED_MARK) => None,
            Filter::Goaded => self.mark(object, PermanentMark::Goaded),
            // A designation of the battlefield; a card that left it was the
            // bearer in the engine's journal, which a view does not carry.
            Filter::RingBearer if !self.profile.plays(crate::AIProfile::RING_BEARER) => None,
            Filter::RingBearer => {
                (zone == ZoneRef::Battlefield).then(|| view.seat_of_ring_bearer(object.id).is_some())
            }
            Filter::Modified => {
                use baylee_core::generated::subtypes::{artifact::EQUIPMENT, enchantment::AURA};
                if zone != ZoneRef::Battlefield
                    || object.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                    || !object.types.contains(baylee_core::types::TypeSet::CREATURE)
                {
                    return Some(false);
                }
                if !object.counters.is_empty() {
                    return Some(true);
                }
                Some(view.battlefield.iter().any(|att| {
                    !att.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                        && att.attached_to == Some(object.id)
                        && (att.subtypes.contains(EQUIPMENT)
                            || (att.subtypes.contains(AURA) && att.controller == object.controller))
                }))
            }
            Filter::SharesCreatureTypeWith(Filter::This) => this.and_then(|id| {
                let src = view.object(id)?;
                Some(
                    object
                        .subtypes
                        .intersection(src.subtypes)
                        .intersects(baylee_core::types::SubtypeSet::ALL_CREATURE),
                )
            }),
            Filter::SameNameAsSource => this.and_then(|id| {
                let source = view.object(id)?;
                Some(!object.name.is_empty() && object.name == source.name)
            }),
            Filter::SharesColorWithSource => {
                this.and_then(|id| Some(object.colors.intersects(view.object(id)?.colors)))
            }
            Filter::SharesColorWithMostCommon(inner) => {
                let mut counts = [0_u32; 5];
                for other in view.battlefield.iter().filter(|other| {
                    !other.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                }) {
                    if self.filter_matches(inner, view, other, ZoneRef::Battlefield, this)? {
                        for color in baylee_core::color::Color::ALL {
                            if other.colors.contains(color) {
                                counts[color as usize] = counts[color as usize].saturating_add(1);
                            }
                        }
                    }
                }
                let most_common = counts.iter().copied().max().unwrap_or(0);
                Some(
                    most_common > 0
                        && baylee_core::color::Color::ALL.into_iter().any(|color| {
                            counts[color as usize] == most_common && object.colors.contains(color)
                        }),
                )
            }
            // CR 201.2 reads the name an object has now, which is what the
            // view already projects: a clone answers with what it copied,
            // and a face-down permanent has no name to answer with
            // (CR 708.2) rather than a name this seat may not see.
            Filter::Named(name) => Some(object.name == *name),
            Filter::NameOriginallyPrintedIn(expansion) => {
                Some(expansion.contains_name(&object.name))
            }
            Filter::NamedBySource => named_by_source(view, object, this),
            Filter::MatchesChosenTypeOfSource => of_chosen_type(view, object, this),
            Filter::OfSourceChosenCardType => self
                .profile
                .plays(crate::AIProfile::CHOSEN_AND_LINKED_FILTERS)
                .then(|| of_chosen_card_type(view, object, this))
                .flatten(),
            Filter::OfSourceChosenColor | Filter::ChosenColor => self
                .profile
                .plays(crate::AIProfile::CHOSEN_AND_LINKED_FILTERS)
                .then(|| of_chosen_color(view, object, this))
                .flatten(),
            Filter::SameNameAsLinkedExile => self
                .profile
                .plays(crate::AIProfile::CHOSEN_AND_LINKED_FILTERS)
                .then(|| same_name_as_linked_exile(view, object, this))
                .flatten(),
            Filter::SharesNameWithAnotherPermanent => Some(
                !object.status.is_face_down()
                    && !object.name.is_empty()
                    && view.battlefield.iter().any(|other| {
                        other.id != object.id
                            && !other.status.is_face_down()
                            && other.name == object.name
                    }),
            ),
            Filter::SharesNameWithPermanent(inner) => {
                if object.status.is_face_down() || object.name.is_empty() {
                    return Some(false);
                }
                let mut unknown = false;
                for other in view.battlefield.iter().filter(|other| {
                    !other.status.is_face_down() && other.name == object.name
                }) {
                    match self.filter_matches(inner, view, other, ZoneRef::Battlefield, this) {
                        Some(true) => return Some(true),
                        Some(false) => {}
                        None => unknown = true,
                    }
                }
                (!unknown).then_some(false)
            }
            Filter::SharesNameWithCardInGraveyard(inner) => {
                let mut unknown = false;
                for other in view.graveyards.iter().flatten().filter(|other| {
                    !object.name.is_empty() && other.name == object.name
                }) {
                    match self.filter_matches(inner, view, other, ZoneRef::Graveyard, this) {
                        Some(true) => return Some(true),
                        Some(false) => {}
                        None => unknown = true,
                    }
                }
                (!unknown).then_some(false)
            }
            Filter::SharesColorWithExiledWithSource => self
                .profile
                .plays(crate::AIProfile::CHOSEN_AND_LINKED_FILTERS)
                .then(|| shares_color_with_linked_exile(view, object, this))
                .flatten(),
            // Three cases, two of which the view cannot tell apart; the
            // header has the reason. `card` is asked second because a
            // registry token never carries one.
            Filter::IsToken => public_token_identity(object),
            Filter::ControlledByYou => Some(object.controller == you),
            Filter::ControlledByOpponent => Some(self.hostile(object.controller, you)),
            Filter::ControlledByActivePlayer => Some(object.controller == view.active),
            Filter::ControlledByDefendingPlayer => Some(
                view.phase == baylee_view::Phase::Combat && self.hostile(object.controller, view.active),
            ),
            Filter::OwnedByYou => Some(object.owner == you),
            Filter::Tapped => Some(object.status.contains(ObjectStatus::TAPPED)),
            Filter::Untapped => Some(!object.status.contains(ObjectStatus::TAPPED)),
            Filter::Attacking => Some(
                view.combat
                    .attackers
                    .iter()
                    .any(|attacker| attacker.creature == object.id),
            ),
            // CR 506.5: it attacks and nothing else does.
            Filter::AttackingAlone => Some(match view.combat.attackers.as_slice() {
                [only] => only.creature == object.id,
                _ => false,
            }),
            // Known as soon as one attached permanent answers yes, or all of
            // them no.
            Filter::HasAttached(inner) => view
                .battlefield
                .iter()
                .filter(|attached| attached.attached_to == Some(object.id))
                .map(|attached| {
                    self.filter_matches(inner, view, attached, ZoneRef::Battlefield, this)
                })
                .try_fold(false, |any, matches| match matches {
                    Some(true) => Err(()),
                    Some(false) => Ok(any),
                    None => Ok(true),
                })
                .map_or(Some(true), |unknown| (!unknown).then_some(false)),
            // CR 702.22c: the view names every attacking band.
            Filter::BandedWithSource => this.map(|id| banded_with_source(view, object.id, id)),
            Filter::Blocking => Some(
                view.combat
                    .blockers
                    .iter()
                    .any(|blocker| blocker.blocker == object.id),
            ),
            Filter::Blocked => Some(
                matches!(
                    view.step,
                    Step::DeclareBlockers
                        | Step::CombatDamageFirst
                        | Step::CombatDamage
                        | Step::CombatEnd
                ) && view
                    .combat
                    .attackers
                    .iter()
                    .any(|attacker| attacker.creature == object.id && attacker.blocked),
            ),
            Filter::Unblocked => Some(
                matches!(
                    view.step,
                    Step::DeclareBlockers
                        | Step::CombatDamageFirst
                        | Step::CombatDamage
                        | Step::CombatEnd
                ) && view
                    .combat
                    .attackers
                    .iter()
                    .any(|attacker| attacker.creature == object.id && !attacker.blocked),
            ),
            // The view names what every public object is attached to.
            Filter::IsAttached => {
                Some(object.attached_to.is_some() || object.attached_player().is_some())
            }
            // CR 700.6: historic means artifact, legendary, or Saga.
            Filter::Historic => Some(
                object.types.contains(baylee_core::types::TypeSet::ARTIFACT)
                    || object
                        .supertypes
                        .contains(baylee_core::types::SupertypeSet::LEGENDARY)
                    || object
                        .subtypes
                        .contains(baylee_core::generated::subtypes::enchantment::SAGA),
            ),
            Filter::AnyCountersAtLeast(min) => {
                let total: u32 = object
                    .counters
                    .iter()
                    .map(|entry| u32::from(entry.count))
                    .sum();
                Some(total >= u32::from(*min))
            }
            Filter::ControlledByEnchantedPlayer => {
                let source = view.object(this?)?;
                Some(source.attached_player() == Some(object.controller))
            }
            Filter::ControlledBy(rel) => player_rel_for_seat(self, view, object.controller, *rel, this),
            Filter::OwnedBy(rel) => player_rel_for_seat(self, view, object.owner, *rel, this),
            Filter::AttachedToPlayer(rel) => match object.attached_player() {
                Some(host) => player_rel_for_seat(self, view, host, *rel, this),
                None => Some(false),
            },
            Filter::AttackingYouOrYourPlaneswalker => {
                attacking_you_or_planeswalker(view, object.id, you, false)
            }
            Filter::DefendingPlayerIsYou => {
                attacking_you_or_planeswalker(view, object.id, you, true)
            }
            Filter::PairedWithSource => {
                let source = view.object(this?)?;
                Some(source.paired_with() == Some(object.id))
            }
            // `KeywordSet::contains` is an intersection test, so this is
            // has-*any* rather than has-all whatever a filter names.
            Filter::HasKeyword(k) => Some(object.keywords & k.bits() != 0),
            Filter::CmcAtMost(n) => Some(object.mana_value <= *n),
            Filter::ManaValueParity { odd } => Some((object.mana_value % 2 == 1) == *odd),
            Filter::CmcAtLeast(n) => Some(object.mana_value >= *n),
            Filter::Suspended => Some(object.suspended),
            // The printed cost of the face up: no effect here changes a mana
            // cost the view would have to show.
            Filter::ColorInManaCost(color) => object.card.and_then(|card| {
                let face = baylee_cards::by_index(card.index)?
                    .faces
                    .get(usize::from(card.face))?;
                let of_it = baylee_core::color::ColorSet::from_slice(&[*color]);
                Some(
                    face.mana_cost
                        .symbols()
                        .any(|symbol| symbol.colors().intersects(of_it)),
                )
            }),
            Filter::ManaCostIs(cost) => object.card.and_then(|card| {
                baylee_cards::by_index(card.index)?
                    .faces
                    .get(usize::from(card.face))
                    .map(|face| face.mana_cost == **cost)
            }),
            Filter::XInManaCost => object.card.and_then(|card| {
                baylee_cards::by_index(card.index)?
                    .faces
                    .get(usize::from(card.face))
                    .map(|face| face.mana_cost.has_variable())
            }),
            Filter::ToughnessAtMost(n) => Some(object.toughness.is_some_and(|t| t <= *n)),
            Filter::ToughnessAtLeast(n) => Some(object.toughness.is_some_and(|t| t >= *n)),
            Filter::PowerAtLeast(n) => Some(object.power.is_some_and(|p| p >= *n)),
            Filter::PowerAtMost(n) => Some(object.power.is_some_and(|p| p <= *n)),
            Filter::IsCommander => Some(object.commander),
            Filter::WarpedInExile => Some(zone == ZoneRef::Exile && object.warped),
            Filter::Prepared => Some(object.prepared_spell.is_some()),
            Filter::InZone(want) => Some(match *want {
                ZoneRef::BattlefieldOrCommand => {
                    matches!(zone, ZoneRef::Battlefield | ZoneRef::Command | ZoneRef::BattlefieldOrCommand)
                }
                ZoneRef::NotBattlefield => zone != ZoneRef::Battlefield,
                exact => zone == exact,
            }),
            // The view lists every instance's targets and every player on a
            // stack object, which is the count CR 115.9a asks for.
            Filter::WithSingleTarget => {
                Some(zone == ZoneRef::Stack && object.targets.len() == 1)
            }
            Filter::HasAnyCounter => Some(object.counters.iter().any(|entry| entry.count > 0)),
            Filter::Enchanted => {
                use baylee_core::generated::subtypes::enchantment::AURA;
                Some(
                    zone == ZoneRef::Battlefield
                        && !object.status.contains(ObjectStatus::PHASED_OUT)
                        && view.battlefield.iter().any(|att| {
                            !att.status.contains(ObjectStatus::PHASED_OUT)
                                && att.attached_to == Some(object.id)
                                && att.subtypes.contains(AURA)
                        }),
                )
            }
            Filter::Equipped => {
                use baylee_core::generated::subtypes::artifact::EQUIPMENT;
                Some(
                    zone == ZoneRef::Battlefield
                        && !object.status.contains(ObjectStatus::PHASED_OUT)
                        && view.battlefield.iter().any(|att| {
                            !att.status.contains(ObjectStatus::PHASED_OUT)
                                && att.attached_to == Some(object.id)
                                && att.subtypes.contains(EQUIPMENT)
                        }),
                )
            }
            // The ones the view cannot answer. Named in this module's own
            // documentation with the reason each one is a refusal and not an
            // omission; a caller gets `None` and falls back.
            // Ability removal and granted mana abilities require engine evaluation.
            Filter::OwnedBySourceOwner
            | Filter::HasWatermark
            | Filter::SharesWatermarkWithSource
            | Filter::UnCard
            | Filter::Kicked
            | Filter::PreparedSpell
            | Filter::CastUsingTeamwork
            | Filter::CastFromHand
            | Filter::WasCast
            | Filter::WasCastByYou
            | Filter::CastFromZone(_)
            | Filter::CastForFlashback
            | Filter::CastForDash
            | Filter::ManaFromSpentAtLeast(..)
            | Filter::ManaSpentToCast(..)
            | Filter::ManaSpentBelowItsManaValue
            | Filter::HauntedBySource
            | Filter::LastResolved
            | Filter::HasManaAbility
            | Filter::WithAbility(_)
            | Filter::PowerAgainstToughness(_)
            | Filter::PowerPlusToughnessAtMost(_)
            | Filter::HasNonManaActivatedAbility
            | Filter::AttachedToBySource
            | Filter::AttachedToSource
            | Filter::CmcAtMostX
            | Filter::CmcExactlyX
            | Filter::CmcAtMostColorsSpent
            | Filter::ByGift { .. }
            | Filter::ByOptionalCost { .. }
        | Filter::CmcAtMostSnowManaSpent
            | Filter::SameManaValueAsSource
            | Filter::AttackingYou
            | Filter::PowerAtMostSourcePower
            | Filter::PowerLessThanSourcePower
            | Filter::ToughnessLessThanSourcePower
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::SurveilledByYouThisTurn
            | Filter::YouPutCounterOnThisTurn(_)
            | Filter::BasePower(..)
            | Filter::BaseToughness(..)
            | Filter::PowerAgainstBase(_)
            | Filter::ControlledByYourTeam
            | Filter::ControlledByPlayerWhoChoseMode(_)
            | Filter::CreatedBySource
            | Filter::AttachedHostOfRemembered
            | Filter::BlockedByRemembered
            | Filter::AttackedThisTurn
            | Filter::ControlledSinceTurnBegan
            | Filter::SharesSubtypeWithCommander
            // Not one of those: a gap, and the header says why.
            | Filter::CountersAtLeast(_, _)
        | Filter::HasCounter(_)
        | Filter::HasCounters(_)
        | Filter::NotTargetedByAnotherNamed(_)
        | Filter::HasAdventure
        | Filter::HasOmen
        | Filter::HasMorph
        | Filter::DoubleFaced
        | Filter::CanTransform
        | Filter::Flipped
        | Filter::ActivatedAbilityFrom(_)
        | Filter::AbilityFrom(_)
        | Filter::TriggeredAbilityFrom(_)
        | Filter::LoyaltyAbility
        | Filter::TargetsPermanentYouControl
        | Filter::TargetsYouControl(_)
        | Filter::HasRampage
        | Filter::HasToxic
        | Filter::Emerged
        | Filter::HasDealtDamage
        | Filter::HasCumulativeUpkeep
        | Filter::BlockingSource
        | Filter::SpellTargetingAffected
        | Filter::BlockedBySource
        // The resolution's reference object, this turn's blocks and damage,
        // and what an Aura is attached to are not in a view.
        | Filter::Reference
        | Filter::BlockingReference
        | Filter::BlockedByReferenceThisTurn
        | Filter::BlockedReferenceThisTurn
        | Filter::BlockedThisTurnBy(_)
        | Filter::AttachedTo(_)
        | Filter::SharesTypeWithReference(_)
        // Pairwise target context is not available to this filter reader.
        | Filter::SharesCreatureTypeWithOtherTarget
        | Filter::DealtDamageToSourceThisTurn
        | Filter::DealtDamageBySourceThisTurn
        | Filter::BlockedByReference
        | Filter::HasDealtDamageThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageToPlayerThisTurn(_)
        | Filter::Transformed
        | Filter::BlockedThisTurn
        | Filter::AttackedDuringControllersLastTurn
        | Filter::TwiceCmcExactlyX
        | Filter::CouldHaveAttackedThisTurn
        | Filter::ControllerControls(_)
        | Filter::TappedToPayForSourceThisTurn
        // A colour compared across the board is a gap like the reference
        // family.
        | Filter::SharesAColorWith(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::CmcEqualsCountersOnSource(_)
        | Filter::NotControlledByReferenceController
        | Filter::LowestManaValueOnBattlefield(_)
        | Filter::GreatestPowerOfItsController(_)
        | Filter::GreatestManaValueOfItsController(_)
        | Filter::CmcEqualsYourUnspentMana
        | Filter::ControlledByChooser
        | Filter::CmcAtMostAmount(_)
        | Filter::CmcEqualsAmount(_)
        | Filter::PowerAtMostAmount(_)
        | Filter::PowerAtLeastAmount(_)
        | Filter::PowerEqualsAmount(_)
        | Filter::ToughnessEqualsAmount(_)
        | Filter::ToughnessAtMostAmount(_)
        | Filter::ToughnessAtLeastAmount(_)
        | Filter::CmcEqualsChosenNumber
        | Filter::PowerEqualsChosenNumber
        | Filter::ToughnessEqualsChosenNumber
        | Filter::IsRemembered
        | Filter::NotRemembered
        | Filter::SharesCardTypeWithRemembered
        | Filter::SharesNameWithRemembered
        | Filter::SharesCardTypeWithReference
        | Filter::SharesNameWithReference
        | Filter::PowerAtMostReference
        | Filter::CastForBlitz
        | Filter::FirstMatchingSpellThisTurn(_)
        | Filter::NthMatchingSpellThisTurn(..)
        // Asked of an attack as it is declared, never of a target.
        | Filter::AttackingDefender(_)
        | Filter::ExertedThisTurn
        | Filter::ControllerIs(_)
        | Filter::CmcAtMostItsControllers(_)
        | Filter::TargetsYou
        | Filter::EnteredCurrentZoneThisTurn(_)
        | Filter::ExiledByYou => None,
        }
    }

    /// Whether any permanent one of `controllers` controls matches `filter`.
    ///
    /// The battlefield and not a zone parameter, because all three callers
    /// below are printed sentences about permanents — "each opponent
    /// sacrifices a creature", "destroy all creatures".
    ///
    /// `None` keeps its meaning: it says the question could not be read of at
    /// least one candidate, so "nothing matched" is not established. A single
    /// readable match still answers `Some(true)`, because one is all the
    /// question asks for.
    fn battlefield_has(
        &self,
        filter: &Filter,
        view: &PlayerView,
        controllers: &[PlayerId],
        this: Option<ObjectId>,
    ) -> Option<bool> {
        any(view
            .battlefield
            .iter()
            .filter(|object| controllers.contains(&object.controller))
            .map(|object| self.filter_matches(filter, view, object, ZoneRef::Battlefield, this)))
    }

    /// Which cast option to take.
    ///
    /// The old answer was "the `Normal` option, else the first one", and for
    /// a card that has a normal cast it stays that — overload and its
    /// friends print a mode that costs more than the card does, and choosing
    /// it because it is a mode would be a worse answer than the one this
    /// replaces. The one exception is an alternative cost that costs nothing
    /// at all (Deadly Rollick while you control your commander): the same
    /// spell, free. A pitch or an evoke costs a card or the creature, and
    /// keeps the printed cost when it can be paid. What is decided here is the case where choosing a mode is
    /// the only way to cast the spell (CR 700.2a) or the ability is a modal
    /// trigger (CR 603.3c): there is no `Normal` option, and the first
    /// printed mode was taken whatever the table looked like.
    ///
    /// The engine has already dropped every mode that cannot find its
    /// targets, so what is left to read is the mode that targets nothing and
    /// reaches nothing anyway — "each opponent sacrifices a creature" against
    /// opponents who control none. A mode that reaches something beats one
    /// that reaches nothing, a mode nobody could read sits between them, and
    /// the printed order breaks every tie, which is what keeps a table this
    /// crate cannot read answering exactly as it did before.
    pub(crate) fn cast_mode(
        &self,
        view: &PlayerView,
        object: ObjectId,
        options: &[CastModeDesc],
        effects: &[Effect],
    ) -> usize {
        // Not a cast at all: where a resolved spell goes (CR 616.1e).
        if let Some(ending) = crate::endings::own(view, object, options) {
            return ending;
        }
        if options
            .iter()
            .any(|option| matches!(option.kind, CastModeKind::VoteOption(_)))
        {
            return self.vote_option_mode(view, object, options);
        }
        // A free alternative beats paying for the same spell. The engine
        // offers `Normal` only when the pool already covers it, so taking it
        // spent floating mana on a Deadly Rollick that was free.
        if let Some(free) = options.iter().position(|option| match option.kind {
            CastModeKind::Alternative(i) => {
                option.cost == ManaCost::ZERO && Self::no_other_part(view, object, i)
            }
            _ => false,
        }) {
            return free;
        }
        // Conditional turn-state discounts (spectacle, surge, prowl) with no
        // non-mana drawback beat or tie `Normal` while unlocking cast bonuses.
        let normal_cmc = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Normal))
            .map(|o| o.cost.cmc());
        if let Some(cmc) = normal_cmc
            && let Some(cheaper_perm) = options
                .iter()
                .enumerate()
                .filter(|(_, o)| {
                    matches!(o.kind, CastModeKind::Permission(_)) && o.cost.cmc() < cmc
                })
                .min_by_key(|&(pos, o)| (o.cost.cmc(), pos))
                .map(|(pos, _)| pos)
        {
            return cheaper_perm;
        }
        if let Some(bonus_alt) = options.iter().position(|option| match option.kind {
            CastModeKind::Alternative(i) => {
                Self::is_upside_turn_alt(view, object, i)
                    && normal_cmc.is_none_or(|cmc| option.cost.cmc() <= cmc)
            }
            _ => false,
        }) {
            return bonus_alt;
        }
        if let Some(opt_pos) = options
            .iter()
            .position(|option| matches!(option.kind, CastModeKind::OptionalCost))
            && crate::policy::optional_option_payable_and_worth(view, object, options[opt_pos].cost)
        {
            return opt_pos;
        }
        if let Some(normal) = options
            .iter()
            .position(|option| matches!(option.kind, CastModeKind::Normal))
        {
            return normal;
        }
        if let Some(room_choice) = self.undercity_room_mode(view, options) {
            return room_choice;
        }
        let sets = options
            .iter()
            .any(|option| matches!(option.kind, CastModeKind::Modes(_)));
        let modes = Self::modal_modes(view, object)
            .or_else(|| sets.then(|| Self::several_modes(view, object)).flatten());
        let Some(modes) = modes else {
            return self.choose_inline_mode(view, object, options, effects);
        };
        if sets {
            return self.cast_modes(view, object, modes, options);
        }
        if options
            .iter()
            .any(|option| matches!(option.kind, CastModeKind::RepeatedModes(_)))
        {
            return self.cast_repeated_modes(view, object, modes, options);
        }
        options
            .iter()
            .enumerate()
            .filter_map(|(position, option)| match option.kind {
                CastModeKind::Mode(mode) => Some((position, modes.get(mode)?)),
                _ => None,
            })
            .max_by_key(|(position, mode)| {
                let reach = match self.mode_reaches(view, mode, object) {
                    Some(true) => 2,
                    None => 1,
                    Some(false) => 0,
                };
                let worth = if reach == 2 {
                    self.mode_worth(view, mode, object)
                } else {
                    0
                };
                (reach, worth, std::cmp::Reverse(*position))
            })
            .map_or(0, |(position, _)| position)
    }

    /// Chooses the highest-scoring Undercity room when the cast-mode menu is
    /// venturing into the Undercity (`CR 309.4c`).
    pub(crate) fn choose_counter_kind(
        &self,
        view: &PlayerView,
        choices: &[baylee_cards_dsl::CounterKind],
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> baylee_cards_dsl::CounterKind {
        choices
            .iter()
            .copied()
            .enumerate()
            .max_by_key(|&(pos, kind)| {
                (
                    self.counter_kind_score(view, kind, context),
                    std::cmp::Reverse(pos),
                )
            })
            .map_or_else(
                || {
                    choices
                        .first()
                        .copied()
                        .expect("counter choice has options")
                },
                |(_, kind)| kind,
            )
    }

    pub(crate) fn counter_kind_score(
        &self,
        view: &PlayerView,
        kind: baylee_cards_dsl::CounterKind,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> i64 {
        use baylee_cards_dsl::CounterKind as K;
        let stack_top = view.stack.last();
        let mut obj_targets = Vec::new();
        let mut player_targets = Vec::new();
        if let Some(top) = stack_top {
            for t in &top.targets {
                match *t {
                    baylee_view::TargetRef::Object(r) => {
                        if let Some(obj) = view.object(r.object) {
                            obj_targets.push(obj);
                        }
                    }
                    baylee_view::TargetRef::Player(p) => player_targets.push(p),
                }
            }
        }
        if obj_targets.is_empty()
            && player_targets.is_empty()
            && let Some(src) = context.source.and_then(|id| view.object(id))
        {
            obj_targets.push(src);
        }
        if !obj_targets.is_empty() {
            return obj_targets
                .into_iter()
                .map(|obj| {
                    let hostile = self.hostile(obj.controller, view.seat);
                    let sign = if hostile { -1 } else { 1 };
                    if kind == K::Lifelink
                        && (obj.keywords & baylee_cards_dsl::KeywordSet::LIFELINK.bits()) != 0
                    {
                        return 0;
                    }
                    self.counters(view, obj, kind, 1).unwrap_or(match kind {
                        K::Shield => sign * 100,
                        K::Defense => sign * 40,
                        _ => 0,
                    })
                })
                .sum();
        }
        let sign = if player_targets.iter().any(|p| self.hostile(*p, view.seat)) {
            -1
        } else {
            1
        };
        sign * match kind {
            K::Plus { power, toughness } => i64::from(power) * 110 + i64::from(toughness) * 30,
            K::Minus { power, toughness } => -(i64::from(power) * 80 + i64::from(toughness) * 80),
            K::Indestructible | K::DoubleStrike => 120,
            K::Shield | K::Hexproof => 100,
            K::Flying | K::Deathtouch | K::FirstStrike | K::Shadow => 80,
            K::Hone => 70,
            K::Menace | K::Trample | K::Vigilance => 65,
            K::Haste | K::Reach => 50,
            K::Lifelink | K::Energy | K::Charge | K::Level | K::Loyalty | K::Defense => 40,
            K::Finality => -40,
            K::Poison | K::Rad => -50,
            K::Stun => -60,
            K::Time | K::Lore | K::Bore | K::Custom(_) => 0,
        }
    }

    fn undercity_room_mode(&self, view: &PlayerView, options: &[CastModeDesc]) -> Option<usize> {
        options
            .first()
            .is_some_and(|option| {
                matches!(
                    option.kind,
                    CastModeKind::DungeonRoom {
                        dungeon: baylee_core::dungeon::Dungeon::Undercity,
                        ..
                    }
                )
            })
            .then(|| {
                options
                    .iter()
                    .enumerate()
                    .filter_map(|(position, option)| match option.kind {
                        CastModeKind::DungeonRoom {
                            dungeon: baylee_core::dungeon::Dungeon::Undercity,
                            room,
                        } => Some((position, self.undercity_room_score(view, room))),
                        _ => None,
                    })
                    .max_by_key(|&(position, score)| (score, std::cmp::Reverse(position)))
                    .map_or(0, |(position, _)| position)
            })
    }

    /// Which set of modes to cast a spell that chooses several with
    /// (Farewell, a spree card), by the same reading as one mode: a set with
    /// a mode that reaches nothing is paid for and does nothing, so it loses
    /// to every set without one; among those, the one reaching the most
    /// wins; and a mode nobody could read is not bought for its own sake,
    /// because the earlier set — the smaller one, the engine offers them by
    /// their bits — breaks the tie.
    fn cast_modes(
        &self,
        view: &PlayerView,
        object: ObjectId,
        modes: &[SpellMode],
        options: &[CastModeDesc],
    ) -> usize {
        options
            .iter()
            .enumerate()
            .filter_map(|(position, option)| match option.kind {
                CastModeKind::Modes(set) => Some((position, set)),
                // Beside the sets of a kicked or entwined spell: that mode
                // alone, and offered before them, so it wins a tie.
                CastModeKind::Mode(mode) if mode < 8 => Some((position, 1 << mode)),
                _ => None,
            })
            .max_by_key(|&(position, set)| {
                let reaches: Vec<Option<bool>> = modes
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| set & (1 << i) != 0)
                    .map(|(_, mode)| self.mode_reaches(view, mode, object))
                    .collect();
                let idle = reaches.contains(&Some(false));
                let reached = reaches.iter().filter(|r| **r == Some(true)).count();
                // No mode at all is worth less than one nobody could read.
                (!idle, set != 0, reached, std::cmp::Reverse(position))
            })
            .map_or(0, |(position, _)| position)
    }

    /// Which combination of repeating modes (`CR 700.2d`, e.g. Confluence
    /// spells) to cast: rejects sets with an idle mode, over-drawn library,
    /// or redundant single-shot removal/counter repetitions beyond available
    /// hostile targets, then prefers more productive occurrences and higher
    /// total worth.
    fn cast_repeated_modes(
        &self,
        view: &PlayerView,
        object: ObjectId,
        modes: &[SpellMode],
        options: &[CastModeDesc],
    ) -> usize {
        let lib = view.seat(view.seat).map_or(u32::MAX, |s| s.library_count);
        options
            .iter()
            .enumerate()
            .filter_map(|(position, option)| match option.kind {
                CastModeKind::RepeatedModes(packed) => Some((position, packed)),
                _ => None,
            })
            .max_by_key(|&(position, packed)| {
                let mut idle = false;
                let mut reached = 0usize;
                let mut worth = 0i64;
                let mut total_draws = 0u32;
                for (i, mode) in modes.iter().enumerate() {
                    let count = u32::from(baylee_engine::casting::mode_multiplicity(packed, i));
                    if count == 0 {
                        continue;
                    }
                    total_draws = total_draws.saturating_add(
                        count.saturating_mul(crate::optional::self_draws(view, mode.effects, 0)),
                    );
                    let r = self.mode_reaches(view, mode, object);
                    if r == Some(false) {
                        idle = true;
                        continue;
                    }
                    let m = crate::tactics::meaning(mode.effects, 0);
                    let cap = if m.counter {
                        u32::try_from(
                            view.stack
                                .iter()
                                .filter(|o| self.hostile(o.controller, view.seat))
                                .count(),
                        )
                        .unwrap_or(u32::MAX)
                    } else if m.removal
                        || mode
                            .effects
                            .iter()
                            .any(|e| matches!(e, Effect::ReturnToHand { .. }))
                    {
                        u32::try_from(
                            view.battlefield
                                .iter()
                                .filter(|o| {
                                    self.hostile(o.controller, view.seat)
                                        && !o.types.contains(baylee_core::types::TypeSet::LAND)
                                })
                                .count(),
                        )
                        .unwrap_or(u32::MAX)
                    } else {
                        count
                    };
                    if count > cap {
                        idle = true;
                    }
                    let useful = count.min(cap);
                    let w = self.mode_worth(view, mode, object);
                    if r == Some(true) || w > 0 {
                        // Modes worth pawprints count by them (CR 700.2i).
                        reached += usize::try_from(useful).unwrap_or(0)
                            * usize::from(mode.pawprints.max(1));
                    }
                    worth = worth.saturating_add(i64::from(useful).saturating_mul(w));
                }
                if total_draws > 0 && lib <= total_draws {
                    idle = true;
                }
                (!idle, reached, worth, std::cmp::Reverse(position))
            })
            .map_or(0, |(position, _)| position)
    }

    /// Board-aware room valuation for `Dungeon::Undercity` (`CR 309.4c`).
    fn undercity_room_score(&self, view: &PlayerView, room: u8) -> i64 {
        let me = view.seat;
        let friendly_creature = view.battlefield.iter().any(|o| {
            !self.hostile(o.controller, me)
                && o.types.contains(baylee_core::types::TypeSet::CREATURE)
        });
        let hostile_creature = view.battlefield.iter().any(|o| {
            self.hostile(o.controller, me)
                && o.types.contains(baylee_core::types::TypeSet::CREATURE)
        });
        let hostile_seats = view
            .seats
            .iter()
            .filter(|s| !s.has_lost() && self.hostile(s.player, me))
            .count();
        let lethal_trap = view
            .seats
            .iter()
            .any(|s| !s.has_lost() && self.hostile(s.player, me) && s.life <= 5);
        match room {
            // Forge ("Put two +1/+1 counters on target creature."): avoid
            // being forced to put counters on an opponent's creature!
            1 => {
                if friendly_creature {
                    420
                } else if hostile_creature {
                    -420
                } else {
                    0
                }
            }
            // Lost Well ("Scry 2.").
            2 => 180,
            // Trap! ("Target player loses 5 life.").
            3 => {
                if lethal_trap {
                    10_000
                } else if hostile_seats > 0 {
                    300
                } else {
                    -500
                }
            }
            // Arena ("Goad target creature."): shines in multiplayer against hostile creatures.
            4 => {
                if hostile_seats >= 2 && hostile_creature {
                    260
                } else if hostile_creature {
                    120
                } else {
                    -260
                }
            }
            // Stash ("Create a Treasure token.").
            5 => 220,
            // Archives ("Draw a card.").
            6 => 360,
            // Catacombs ("Create a 4/1 black Skeleton creature token with menace.").
            7 => 400,
            _ => 100,
        }
    }

    /// Whether the card's alternative cost `index` asks for nothing beside
    /// its mana: no life, no card, no sacrifice.
    fn no_other_part(view: &PlayerView, object: ObjectId, index: usize) -> bool {
        view.hand
            .iter()
            .find(|c| c.id == object)
            .map(|c| c.card)
            .or_else(|| view.object(object).and_then(|o| o.card))
            .and_then(crate::policy::face)
            .is_some_and(|face| {
                face.alternative_costs
                    .get(index)
                    .map_or(index >= face.alternative_costs.len(), |alt| {
                        alt.cost.parts.is_empty()
                    })
            })
    }

    /// Whether alternative cost `index` is a pure-upside mana-only conditional
    /// cost (spectacle, surge, prowl) with no non-mana sacrifice/discard/life.
    fn is_upside_turn_alt(view: &PlayerView, object: ObjectId, index: usize) -> bool {
        view.hand
            .iter()
            .find(|c| c.id == object)
            .map(|c| c.card)
            .or_else(|| view.object(object).and_then(|o| o.card))
            .and_then(crate::policy::face)
            .is_some_and(|face| {
                face.alternative_costs
                    .get(index)
                    .map_or(index >= face.alternative_costs.len(), |alt| {
                        alt.cost.parts.is_empty()
                            && matches!(
                                alt.condition,
                                baylee_cards_dsl::AltCondition::If(
                                    baylee_cards_dsl::Condition::OpponentLostLifeThisTurn
                                        | baylee_cards_dsl::Condition::Surge
                                        | baylee_cards_dsl::Condition::Prowl
                                        | baylee_cards_dsl::Condition::DealtCombatDamageToPlayerByAssassinOrCommanderThisTurn
                                )
                            )
                    })
            })
    }

    /// The printed modes the question is about, or `None` when they cannot be
    /// named from the view.
    ///
    /// The question names no ability. A modal trigger asks through the
    /// permanent and its mode number, and which of the permanent's abilities
    /// is on the stack lives in the engine's trigger queue — so a face with
    /// two modal abilities is two mode lists and one number.
    ///
    /// The rule is therefore not "at most one modal ability" but **at most
    /// one list**: naming a shared list is unambiguous however its trigger
    /// arrived. Derevi now uses a resolution-time choice rather than a modal
    /// trigger, so it no longer supplies a shared-list example in the pool.
    /// Two *different* lists is the ambiguity, it is refused, and
    /// `no_pool_face_states_two_mode_lists` (`baylee-gamehost`'s
    /// `tests/ai_coverage_guards.rs`) holds the pool to it.
    ///
    /// Which makes the refusal **unreachable rather than untested**, and it
    /// is worth saying so here because an injection sweep cannot tell the two
    /// apart: delete the `found.all(…)` comparison and the whole suite stays
    /// green, because no card reaches it and none can — the lookup goes
    /// through `baylee_cards::by_index`, so there is no synthetic card to
    /// build one with either. The day that lint goes red is the day this
    /// branch starts running, and the lint is the test that says so.
    fn vote_option_mode(
        &self,
        view: &PlayerView,
        object: ObjectId,
        options: &[CastModeDesc],
    ) -> usize {
        let Some(rules) = view
            .hand
            .iter()
            .find(|held| held.id == object)
            .map(|held| RulesFace::from(held.card))
            .or_else(|| view.object(object).and_then(|seen| seen.rules))
        else {
            return 0;
        };
        let Some(def) = baylee_cards::by_index(rules.card) else {
            return 0;
        };
        let mut vote_list: Option<&'static [baylee_cards_dsl::VoteOption]> = None;
        for ability in def.abilities_for_face(usize::from(rules.face)) {
            let effects = match ability {
                AbilityDef::Spell { effects, .. }
                | AbilityDef::Triggered { effects, .. }
                | AbilityDef::Activated { effects, .. }
                | AbilityDef::ActivatedConditional { effects, .. }
                | AbilityDef::Loyalty { effects, .. } => *effects,
                _ => &[],
            };
            baylee_cards_dsl::Effect::walk(effects, &mut 0, &mut |effect| {
                if let Effect::Vote { options: opts, .. } = effect
                    && vote_list.is_none()
                {
                    vote_list = Some(opts);
                }
            });
        }
        let Some(vote_opts) = vote_list else {
            return 0;
        };
        let is_controller = view
            .object(object)
            .is_none_or(|seen| seen.controller == view.seat);
        options
            .iter()
            .enumerate()
            .filter_map(|(position, option)| match option.kind {
                CastModeKind::VoteOption(idx) => Some((position, vote_opts.get(usize::from(idx))?)),
                _ => None,
            })
            .max_by_key(|(position, vote_opt)| {
                let synth_mode = SpellMode {
                    effects: vote_opt.effects,
                    targets: None,
                    second_targets: None,
                    cost_override: None,
                    additional_cost: None,
                    escalate: false,
                    pawprints: 0,
                };
                let worth = self.mode_worth(view, &synth_mode, object);
                let signed = if is_controller {
                    worth
                } else {
                    worth.saturating_neg()
                };
                (signed, std::cmp::Reverse(*position))
            })
            .map_or(0, |(position, _)| position)
    }

    pub(crate) fn modal_modes(view: &PlayerView, object: ObjectId) -> Option<&'static [SpellMode]> {
        // A card in hand is only ever itself; an object anywhere else may be
        // a copy, whose modes are the copied card's (CR 707.2).
        let rules = view
            .hand
            .iter()
            .find(|held| held.id == object)
            .map(|held| RulesFace::from(held.card))
            .or_else(|| view.object(object).and_then(|seen| seen.rules))?;
        let mut found = baylee_cards::by_index(rules.card)?
            .abilities_for_face(usize::from(rules.face))
            .iter()
            .filter_map(|ability| match ability {
                AbilityDef::ModalSpell { modes, .. }
                | AbilityDef::Modal { modes, .. }
                | AbilityDef::ModalTriggered { modes, .. }
                | AbilityDef::ModalActivated { modes, .. } => Some(*modes),
                _ => None,
            });
        let only = found.next()?;
        found.all(|other| std::ptr::eq(other, only)).then_some(only)
    }

    /// The modes of the triggered ability that asks which of them to choose,
    /// where [`Self::modal_modes`] finds more than one list: "enters or
    /// attacks" is two abilities that print the same modes.
    fn several_modes(view: &PlayerView, object: ObjectId) -> Option<&'static [SpellMode]> {
        let rules = view.object(object)?.rules?;
        let mut found = baylee_cards::by_index(rules.card)?
            .abilities_for_face(usize::from(rules.face))
            .iter()
            .filter_map(AbilityDef::several_trigger_modes)
            .map(|(modes, _)| modes);
        let first = found.next()?;
        found.all(|other| other == first).then_some(first)
    }

    /// Extracts inline `ChooseOne` / `ChooseOneRestricted` choices from the
    /// resolving `effects` slice, falling back to `object`'s printed face.
    pub(crate) fn inline_choices(
        view: &PlayerView,
        object: ObjectId,
        effects: &[Effect],
    ) -> Option<&'static [Effect]> {
        fn find_in(effects: &[Effect]) -> Option<&'static [Effect]> {
            for effect in effects {
                match effect {
                    Effect::ChooseOne { choices } | Effect::ChooseOneRestricted { choices, .. } => {
                        return Some(choices);
                    }
                    _ => {
                        let (a, b) = effect.branches();
                        if let Some(found) = find_in(a).or_else(|| find_in(b)) {
                            return Some(found);
                        }
                    }
                }
            }
            None
        }
        if let Some(found) = find_in(effects) {
            return Some(found);
        }
        let rules = view
            .hand
            .iter()
            .find(|held| held.id == object)
            .map(|held| RulesFace::from(held.card))
            .or_else(|| view.object(object).and_then(|seen| seen.rules))?;
        let mut found = baylee_cards::by_index(rules.card)?
            .abilities_for_face(usize::from(rules.face))
            .iter()
            .filter_map(|ability| {
                let slice = match ability {
                    AbilityDef::Spell { effects, .. }
                    | AbilityDef::Activated { effects, .. }
                    | AbilityDef::ActivatedConditional { effects, .. }
                    | AbilityDef::Triggered { effects, .. }
                    | AbilityDef::SagaChapter { effects, .. }
                    | AbilityDef::Loyalty { effects, .. } => *effects,
                    _ => return None,
                };
                find_in(slice)
            });
        let only = found.next()?;
        found.all(|other| std::ptr::eq(other, only)).then_some(only)
    }

    /// Whether an inline effect causes its resolving controller to lose the game.
    pub(crate) fn effect_causes_self_loss(effect: &Effect) -> bool {
        match effect {
            Effect::LoseGame => true,
            Effect::Sequence(parts) => parts.iter().any(Self::effect_causes_self_loss),
            _ => false,
        }
    }

    fn choose_inline_mode(
        &self,
        view: &PlayerView,
        object: ObjectId,
        options: &[CastModeDesc],
        effects: &[Effect],
    ) -> usize {
        let Some(choices) = Self::inline_choices(view, object, effects) else {
            return self.faced_mode(view, object, options, effects).unwrap_or(0);
        };
        options
            .iter()
            .enumerate()
            .filter_map(|(position, option)| match option.kind {
                CastModeKind::Mode(orig_idx) => Some((position, choices.get(orig_idx)?)),
                _ => None,
            })
            .max_by_key(|&(position, effect)| {
                if Self::effect_causes_self_loss(effect) {
                    return (-1_i8, -1_000_000_i64, std::cmp::Reverse(position));
                }
                let slice = std::slice::from_ref(effect);
                let reach = match self.effects_reach(view, slice, object) {
                    Some(true) => 2_i8,
                    None => 1_i8,
                    Some(false) => 0_i8,
                };
                let worth = self
                    .aimed_worth(view, crate::worth::Origin::of(view, object), slice, None, 0)
                    .map_or_else(
                        || self.untargeted_effects_worth(view, slice, object),
                        |(w, _)| w,
                    );
                (reach, worth, std::cmp::Reverse(position))
            })
            .map_or(0, |(position, _)| position)
    }

    fn untargeted_effects_worth(
        &self,
        view: &PlayerView,
        effects: &[Effect],
        this: ObjectId,
    ) -> i64 {
        effects
            .iter()
            .map(|effect| match effect {
                Effect::SacrificeFilter { who, filter } => self
                    .seats(*who, view)
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|seat| {
                        let loss = view
                            .battlefield_of(seat)
                            .filter(|o| {
                                self.filter_matches(
                                    filter,
                                    view,
                                    o,
                                    ZoneRef::Battlefield,
                                    Some(this),
                                ) == Some(true)
                            })
                            .map(|o| Self::permanent_worth(view, o))
                            .min()?;
                        Some(if self.hostile(seat, view.seat) {
                            loss
                        } else {
                            -loss
                        })
                    })
                    .sum(),
                _ => 0,
            })
            .sum()
    }

    /// Whether a mode reaches anything at all.
    ///
    /// A mode that needs a target is never asked: the engine offers a modal
    /// option only once it has proven that mode's targets can be chosen —
    /// "if one of the modes would be illegal (due to an inability to choose
    /// legal targets, for example), that mode can't be chosen", CR 700.2a for
    /// a spell and CR 700.2b for a trigger — so re-deciding it
    /// from a view could only contradict an answer already given with the
    /// whole game state. "Up to one target" is offered with nothing to point
    /// at, so it falls through to the effects like an untargeted mode.
    fn mode_reaches(&self, view: &PlayerView, mode: &SpellMode, this: ObjectId) -> Option<bool> {
        let draws = crate::optional::self_draws(view, mode.effects, 0);
        if draws > 0
            && view
                .seat(view.seat)
                .is_some_and(|s| s.library_count <= draws)
        {
            return Some(false);
        }
        if [mode.targets, mode.second_targets]
            .into_iter()
            .flatten()
            .any(|req| req.min >= 1)
        {
            if mode.second_targets.is_none()
                && let Some((worth, _)) = self.aimed_worth(
                    view,
                    crate::worth::Origin::of(view, this),
                    mode.effects,
                    mode.targets.as_ref(),
                    0,
                )
            {
                return Some(worth > 0);
            }
            return Some(!self.mode_aims_only_wrong(view, this, mode));
        }
        self.effects_reach(view, mode.effects, this)
    }

    /// How much a reachable mode is worth on this board, for breaking ties
    /// between modes that both reach something.
    pub(crate) fn mode_worth(&self, view: &PlayerView, mode: &SpellMode, this: ObjectId) -> i64 {
        if mode.second_targets.is_none()
            && let Some((worth, _)) = self.aimed_worth(
                view,
                crate::worth::Origin::of(view, this),
                mode.effects,
                mode.targets.as_ref(),
                0,
            )
        {
            return worth;
        }
        self.untargeted_effects_worth(view, mode.effects, this)
    }

    /// Which seats a [`PlayerRel`] names, from the view alone.
    ///
    /// `eval::players`' reading, including its `has_lost` filter — a seat
    /// that has lost controls nothing, so counting it would find an effect
    /// somewhere to land that it has nowhere to land. The three relations that
    /// resolve against a spell rather than against the table are `None` there
    /// and are `None` here: only a resolution knows who was chosen, who
    /// controls the target or who controls the event's object, and answering
    /// "nobody" reads exactly like "no seat matched".
    pub(crate) fn seats(&self, rel: PlayerRel, view: &PlayerView) -> Option<Vec<PlayerId>> {
        let every = || {
            view.seats
                .iter()
                .filter(|seat| !seat.has_lost())
                .map(|seat| seat.player)
        };
        Some(match rel {
            PlayerRel::You => vec![view.seat],
            PlayerRel::EachPlayer => every().collect(),
            PlayerRel::ActivePlayer => every().filter(|p| *p == view.active).collect(),
            PlayerRel::NonactivePlayers => every().filter(|p| !view.is_active(*p)).collect(),
            // The one seat with strictly the most life, as the view shows
            // every seat's life; nobody on a tie.
            PlayerRel::MostLife => {
                let alive: Vec<_> = view.seats.iter().filter(|s| !s.has_lost()).collect();
                let best = alive.iter().map(|s| s.life).max();
                let top: Vec<PlayerId> = alive
                    .iter()
                    .filter(|s| Some(s.life) == best)
                    .map(|s| s.player)
                    .collect();
                if top.len() == 1 { top } else { Vec::new() }
            }
            // One opponent or all of them is the same question for
            // reachability: either way the effect has somewhere to land.
            PlayerRel::Opponent | PlayerRel::EachOpponent => {
                every().filter(|p| self.hostile(*p, view.seat)).collect()
            }
            PlayerRel::EachOtherPlayer => every().filter(|p| *p != view.seat).collect(),
            PlayerRel::MostLifeOrTied => {
                let alive: Vec<_> = view.seats.iter().filter(|s| !s.has_lost()).collect();
                let best = alive.iter().map(|s| s.life).max();
                alive
                    .iter()
                    .filter(|s| Some(s.life) == best)
                    .map(|s| s.player)
                    .collect()
            }
            PlayerRel::LeastLifeOrTied => {
                let alive: Vec<_> = view.seats.iter().filter(|s| !s.has_lost()).collect();
                let least = alive.iter().map(|s| s.life).min();
                alive
                    .iter()
                    .filter(|s| Some(s.life) == least)
                    .map(|s| s.player)
                    .collect()
            }
            PlayerRel::Chosen
            | PlayerRel::Recipient
            | PlayerRel::GiftRecipient
            | PlayerRel::DefendingPlayer
            | PlayerRel::OwnerOfEvent
            | PlayerRel::OwnerOfTarget
            | PlayerRel::ControllerOfTarget
            | PlayerRel::TargetPlayerOrController
            | PlayerRel::FirstTargetPlayerOrController
            | PlayerRel::SecondTargetPlayerOrController
            | PlayerRel::ThirdTargetPlayerOrController
            | PlayerRel::RememberedController
            | PlayerRel::RememberedOwner
            | PlayerRel::RememberedPlayer
            | PlayerRel::RememberedOpponent
            | PlayerRel::UnrememberedPlayer
            | PlayerRel::ControllerOfEvent
            | PlayerRel::DamagedPlayer
            | PlayerRel::EventPlayer
            | PlayerRel::OwnerOfSource
            | PlayerRel::ControllerOfAttached
            | PlayerRel::EnchantedPlayer
            | PlayerRel::OtherOpponents
            | PlayerRel::ChosenBySource
            | PlayerRel::SecondChosenBySource
            | PlayerRel::YouAndTargetOpponent
            | PlayerRel::PlayerToYourRight => {
                return None;
            }
        })
    }

    /// Whether an untargeted effect list reaches anything on the board.
    ///
    /// The point of the question is a mode nobody can answer: "each opponent
    /// sacrifices a creature" against a table with no creature on it does
    /// nothing, and the printed order of the modes says nothing about which
    /// one does. `None` where the shape is not one of the three read here, so
    /// a caller keeps its old answer rather than acting on a silent no.
    pub(crate) fn effects_reach(
        &self,
        view: &PlayerView,
        effects: &[Effect],
        this: ObjectId,
    ) -> Option<bool> {
        let everyone: Vec<PlayerId> = view
            .seats
            .iter()
            .filter(|seat| !seat.has_lost())
            .map(|seat| seat.player)
            .collect();
        any(effects.iter().map(|effect| match effect {
            Effect::SacrificeAmountForPlayers {
                who,
                filter,
                amount,
            } => match amount {
                baylee_cards_dsl::Amount::Fixed(0) => Some(false),
                baylee_cards_dsl::Amount::Fixed(_) => {
                    self.battlefield_has(filter, view, &self.seats(*who, view)?, Some(this))
                }
                // A populated board alone cannot prove a computed count positive.
                _ => None,
            },
            Effect::SacrificeFilter { who, filter }
            | Effect::SacrificeAnyNumber { who, filter }
            | Effect::DestroyChosenForPlayers { who, filter }
            | Effect::TapAllOf { who, filter } => {
                self.battlefield_has(filter, view, &self.seats(*who, view)?, Some(this))
            }
            Effect::DestroyLandsWithoutCreatureRegeneration => {
                self.battlefield_has(&Filter::LAND, view, &everyone, Some(this))
            }
            Effect::DestroyAll { filter, .. }
            | Effect::ExileAll { filter, .. }
            | Effect::PutAllInLibrary { filter, .. }
            | Effect::TapAll { filter }
            | Effect::ToggleTapAll { filter }
            | Effect::DealDamageEach { filter, .. } => {
                self.battlefield_has(filter, view, &everyone, Some(this))
            }
            Effect::ChooseYoursThen { filter, .. } => {
                self.battlefield_has(filter, view, &[view.seat], Some(this))
            }
            _ => None,
        }))
    }
}

/// A registered token is known; an anonymous copy's public identity is not.
pub(crate) fn public_token_identity(object: &PublicObject) -> Option<bool> {
    if object
        .status
        .contains(baylee_view::ObjectStatus::MELDED_CARD)
    {
        return Some(false);
    }
    if object.status.contains(baylee_view::ObjectStatus::TOKEN) {
        return Some(true);
    }
    match (object.token, object.card) {
        (Some(_), _) => Some(true),
        (None, Some(_)) => Some(false),
        (None, None) => None,
    }
}

fn player_rel_for_seat(
    agent: &HeuristicAgent,
    view: &PlayerView,
    seat: baylee_core::ids::PlayerId,
    rel: PlayerRel,
    this: Option<ObjectId>,
) -> Option<bool> {
    match rel {
        PlayerRel::You => Some(seat == view.seat),
        PlayerRel::Opponent | PlayerRel::EachOpponent => Some(agent.hostile(seat, view.seat)),
        PlayerRel::ActivePlayer => Some(seat == view.active),
        PlayerRel::NonactivePlayers => Some(!view.is_active(seat)),
        PlayerRel::EachPlayer => Some(true),
        PlayerRel::EachOtherPlayer => Some(seat != view.seat),
        PlayerRel::EnchantedPlayer => {
            let source = view.object(this?)?;
            Some(source.attached_player() == Some(seat))
        }
        _ => None,
    }
}

fn attacking_you_or_planeswalker(
    view: &PlayerView,
    creature: ObjectId,
    you: baylee_core::ids::PlayerId,
    allow_battle_unknown: bool,
) -> Option<bool> {
    let mut unknown = false;
    for attacker in view
        .combat
        .attackers
        .iter()
        .filter(|a| a.creature == creature)
    {
        match attacker.defending {
            baylee_core::ids::Defender::Player(p) if p == you => return Some(true),
            baylee_core::ids::Defender::Planeswalker(pw) => {
                match view.battlefield.iter().find(|o| o.id == pw) {
                    Some(o) if o.controller == you => return Some(true),
                    Some(_) => {}
                    None => unknown = true,
                }
            }
            baylee_core::ids::Defender::Battle(_) if allow_battle_unknown => unknown = true,
            _ => {}
        }
    }
    (!unknown).then_some(false)
}

#[cfg(test)]
mod tests {
    use super::{all, any};

    /// One `false` settles it — including after an unknown, which is the
    /// half a "have I seen an unknown yet" flag gets wrong. A reader that
    /// answered `false` for "cannot see" would produce a confident wrong
    /// decision instead of a fallback, so the unknown only wins where
    /// nothing else has.
    #[test]
    fn all_is_three_valued_and_a_false_outranks_an_unknown() {
        assert_eq!(all([].into_iter()), Some(true), "nothing to refuse it");
        assert_eq!(all([Some(true), Some(true)].into_iter()), Some(true));
        assert_eq!(all([Some(true), None].into_iter()), None);
        assert_eq!(
            all([None, Some(false)].into_iter()),
            Some(false),
            "the unknown is not latched past a later false"
        );
        assert_eq!(all([Some(false), None].into_iter()), Some(false));
        assert_eq!(all([None, None].into_iter()), None);
    }

    /// The mirror: one `true` settles it, and an unknown beats a list of
    /// falses because the view could not see whether one of them was the
    /// one that matched.
    #[test]
    fn any_is_three_valued_and_a_true_outranks_an_unknown() {
        assert_eq!(any([].into_iter()), Some(false), "nothing to satisfy it");
        assert_eq!(any([Some(false), Some(false)].into_iter()), Some(false));
        assert_eq!(any([Some(false), None].into_iter()), None);
        assert_eq!(any([None, Some(true)].into_iter()), Some(true));
        assert_eq!(any([Some(true), None].into_iter()), Some(true));
        assert_eq!(any([None, None].into_iter()), None);
    }

    /// Both settle on the spot rather than reading the rest, which is what
    /// makes them safe over an iterator whose later parts are expensive —
    /// every caller builds these from `filter_matches` on each member of a
    /// filter list. An iterator that panics after the deciding element
    /// proves it without asserting on a count nobody keeps.
    #[test]
    fn a_settled_answer_reads_no_further() {
        let decided = [Some(false)]
            .into_iter()
            .chain(std::iter::from_fn(|| panic!("read past the answer")));
        assert_eq!(all(decided), Some(false));

        let decided = [Some(true)]
            .into_iter()
            .chain(std::iter::from_fn(|| panic!("read past the answer")));
        assert_eq!(any(decided), Some(true));
    }
}
