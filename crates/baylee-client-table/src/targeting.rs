//! Whether a spell in hand has anything to point at.
//!
//! The engine answers this properly — a spell with no legal target is not
//! offered in `LegalActions::castable` at all (CR 601.2c) — and that answer
//! is made with the mana already floating. [`crate::reachable`] is the other
//! half of the client's hand and asks the question a turn earlier, before any
//! land is tapped, which is exactly where the engine has nothing to say.
//!
//! It had nothing to say here either, and the hazard is named in `reachable`'s
//! own doc comment: *taking the offer taps the lands **first**, and the engine
//! then refuses the cast, which spends the turn's mana on nothing.* So a
//! Swords to Plowshares whose only creature had been exiled lit up, took the
//! click, tapped the lands, and left the card in hand with the mana gone.
//!
//! # Prove the absence, never assume it
//!
//! **Withhold the offer only when this client can positively prove that no
//! legal target exists; offer whenever it cannot tell.** That asymmetry is
//! the whole design and is easy to "simplify" away into a symmetric check, so
//! it is written here as a sentence rather than left in the shape of the code.
//!
//! [`crate::castmodes::parts_payable`] is the nearest neighbour and takes the
//! **opposite** default — anything it cannot answer from the view is refused
//! — and the difference is the consequence rather than a preference. A
//! refused alternative cost costs nothing: the card falls back to the price
//! printed on it. A refused cast darkens the card, and a card that is dark
//! for a reason the player cannot see is the whole of the fault this client
//! was already reported for once. Trading that for this one would be a poor
//! bargain, so an unreadable filter here means *offer it* and let the engine
//! be the authority it already is.
//!
//! # What it can prove
//!
//! The population is measured rather than written down here, by
//! `tests::the_pools_targets_are_a_population_this_client_can_read`. Three
//! frozen numbers stood in this paragraph until a card batch moved the pool
//! under them inside a week — and one of them was answering a narrower
//! question than the sentence around it claimed.
//!
//! **Two sentences that differ by exactly one condition, and only the second
//! is the feature.** *This filter is readable* asks whether every arm of
//! [`matches`] can read the filter tree. *This spell can be proved targetable
//! or not* asks that **and** that [`legal_targets`] has an arm for the spec.
//! Reanimate sat in the first set and outside the second for as long as
//! `CardInGraveyard` fell to the wildcard: `Filter::CREATURE` is trivially
//! readable and the spec had no arm at all. Measuring the first while
//! claiming the second is how "the population is closed" survived being
//! written down, so the test reports both and the prose names which is which.
//!
//! Every target-requiring spell ability lands in one of three buckets.
//! **Provable** — the spec has an arm and every filter arm reads.
//! **Never targetless** — the spec names a player, or names something the
//! spell already holds, so the proof is refused by construction rather than
//! by a gap. **Blind** — a spec or a filter arm this client cannot read,
//! which is offered rather than withheld, per the rule above. The test puts
//! a floor under the whole population and exact membership of the blind bucket,
//! and names the blind ones so a failure is actionable without a debugger.
//!
//! # Why it is here and not in `baylee-client-core`
//!
//! The same seam [`crate::manasources`] sits on. Reading a `TargetSpec` takes
//! the compiled card registry and a `Filter` takes `baylee-cards-dsl`, and
//! `baylee-client-core` deliberately links neither.

use baylee_cards_dsl::{AbilityDef, Filter, KeywordSet, PlayerRel, TargetSpec};
use baylee_core::ids::PlayerId;
use baylee_view::{CardIdentity, PermanentMark, PlayerView, PublicObject, StackItem};

/// The "you" of a card's text: the player who would cast it, which is the
/// deciding player and not always this seat. While this seat makes another
/// player's decisions (CR 723.5, Mindslaver) that player casts the spell, so
/// "creature you control" is that player's and "an opponent" may be this
/// seat; reading `view.seat` there withheld a removal spell aimed at this
/// seat's own creatures, which the controlled player may legally cast.
fn you(view: &PlayerView) -> PlayerId {
    baylee_client_core::decision::resource_player(view)
}

/// Whether this client can **prove** the card has no legal target.
///
/// `false` is the answer for everything it cannot read, which includes every
/// card that needs no target at all — so a caller may ask it about any card
/// in hand without first deciding whether the question applies.
///
/// It takes the card and not the hand object because the card is all it
/// reads, and the hand is not the only place a spell is cast from: a
/// graveyard card with flashback is asked the same question (#242).
#[must_use]
pub fn provably_targetless(view: &PlayerView, card: CardIdentity) -> bool {
    provably_targetless_from(view, card, None)
}

/// [`provably_targetless`] when the specific object `source` being proposed is
/// known: `source` leaves its origin zone onto the stack in CR 601.2a before
/// targets are chosen in CR 601.2c and cannot target itself (CR 115.5), so a
/// graveyard card with flashback such as Coffin Purge does not count itself as
/// a legal target in its own graveyard.
#[must_use]
pub fn provably_targetless_from(
    view: &PlayerView,
    card: CardIdentity,
    source: Option<baylee_core::ids::ObjectId>,
) -> bool {
    if let Some(req) = baylee_cards::by_index(card.index)
        .and_then(|def| def.faces.get(card.face as usize))
        .and_then(|face| face.kicked_targets)
        && requirement_possible_from(view, req, source)
    {
        return false;
    }
    ordinary_targetless_from(view, card, source)
}

/// Whether the view holds enough legal targets for `req`'s minimum, or cannot say.
pub fn requirement_possible(view: &PlayerView, req: baylee_cards_dsl::TargetReq) -> bool {
    requirement_possible_from(view, req, None)
}

fn requirement_possible_from(
    view: &PlayerView,
    req: baylee_cards_dsl::TargetReq,
    source: Option<baylee_core::ids::ObjectId>,
) -> bool {
    legal_targets_from(view, &req.spec, source).is_none_or(|count| count >= usize::from(req.min))
}

/// Whether `card`, as the face that is up, is a spell whose required targets the view cannot fill.
pub fn ordinary_targetless(view: &PlayerView, card: CardIdentity) -> bool {
    ordinary_targetless_from(view, card, None)
}

fn ordinary_targetless_from(
    view: &PlayerView,
    card: CardIdentity,
    source: Option<baylee_core::ids::ObjectId>,
) -> bool {
    let Some(def) = baylee_cards::by_index(card.index) else {
        return false;
    };
    // The face that is up, the same one `manasources::hand_cost` prices: an
    // adventure or an MDFC in hand is cast as what it is showing, and the
    // other face's targets are a different card's.
    let abilities = def.abilities_for_face(card.face as usize);
    let mut asked = false;
    for ability in abilities {
        // `ModalSpell` is deliberately not here. A modal spell is castable if
        // *any* mode is, so proving it targetless means proving every mode
        // targetless, and one unreadable mode would have to abandon the whole
        // proof — the honest answer until a card in this pool needs it.
        let AbilityDef::Spell {
            targets: Some(req), ..
        } = ability
        else {
            continue;
        };
        // "Up to one target" is cast with none (CR 601.2c), so a spell that
        // may decline is never the card this is looking for.
        if req.min == 0 {
            continue;
        }
        asked = true;
        match legal_targets_from(view, &req.spec, source) {
            // Not enough distinct objects to fill the minimum, which is the
            // count CR 601.2c holds the cast to rather than the maximum.
            Some(found) if found < usize::from(req.min) => {}
            _ => return false,
        }
    }
    asked
}

/// How many legal targets this spec has, or `None` where the view cannot say.
#[cfg(test)]
fn legal_targets(view: &PlayerView, spec: &TargetSpec) -> Option<usize> {
    legal_targets_from(view, spec, None)
}

/// How many legal targets this spec has excluding `source`, or `None` where
/// the view cannot say.
///
/// The player specs answer `None` and not a number, which reads oddly and is
/// the point: a player is always there, so a spell pointing at one can never
/// be the targetless case and the proof is refused rather than computed.
#[allow(clippy::too_many_lines)] // One arm per kind of target.
fn legal_targets_from(
    view: &PlayerView,
    spec: &TargetSpec,
    source: Option<baylee_core::ids::ObjectId>,
) -> Option<usize> {
    // The view names no teams, so a teammate counts as an opponent here:
    // one target too many offers the spell, one too few would withhold it.
    let (among, filter) = candidates(view, spec, &|_, _| false)?;
    count(view, among.into_iter(), filter, source)
}

/// Every object that is a legal target for `spec` once `x` is announced, as
/// far as the view shows it (CR 601.2b, CR 601.2c).
///
/// The light a player dials X by ([`crate::xpreview`]) and never a reason to
/// withhold anything: what cannot be read is left unlit, and the engine's own
/// offer answers it the moment X is announced. Shroud and an opponent's
/// hexproof are read here, as the house AI reads them for the same question;
/// protection is the engine's to know. `friends` tells two players of one
/// team, whose graveyards and permanents are no opponent's (CR 102.3).
///
/// A filter that reads no X has none: the number on the dial decides nothing
/// about it.
pub(crate) fn targets_at_x(
    view: &PlayerView,
    spec: &TargetSpec,
    source: baylee_core::ids::ObjectId,
    x: u32,
    friends: &dyn Fn(PlayerId, PlayerId) -> bool,
) -> Vec<baylee_core::ids::ObjectId> {
    let Some((among, filter)) = candidates(view, spec, friends) else {
        return Vec::new();
    };
    if !baylee_engine::eval::reads_announced_x(filter) {
        return Vec::new();
    }
    let barred = |candidate: &PublicObject| {
        view.battlefield.iter().any(|o| o.id == candidate.id)
            && (candidate
                .status
                .contains(baylee_view::ObjectStatus::PHASED_OUT)
                || candidate.keywords & KeywordSet::SHROUD.bits() != 0
                || candidate.keywords & KeywordSet::HEXPROOF.bits() != 0
                    && !friends(candidate.controller, you(view)))
    };
    among
        .into_iter()
        .filter(|candidate| {
            candidate.id != source
                && matches_at(view, candidate, filter, Walk::at(x)) == Some(true)
                && !barred(candidate)
        })
        .map(|candidate| candidate.id)
        .collect()
}

/// The objects `spec` looks among and the filter it asks of each, or `None`
/// where the view cannot say which objects those are. `friends` tells
/// teammates apart, whom the view does not name.
fn candidates<'v>(
    view: &'v PlayerView,
    spec: &TargetSpec,
    friends: &dyn Fn(PlayerId, PlayerId) -> bool,
) -> Option<(Vec<&'v PublicObject>, &'static Filter)> {
    let opposes = |player: PlayerId| player != you(view) && !friends(player, you(view));
    let spells = || {
        view.stack
            .iter()
            .filter(|o| matches!(o.stack_item, Some(StackItem::Spell)))
    };
    Some(match spec {
        // "Battlefield, or stack for spells" — and the battlefield is the
        // half a spell in hand is pointed at. A permanent spell already on
        // the stack is somebody else's problem and is counted by `Spell`.
        TargetSpec::Object(filter) => (view.battlefield.iter().collect(), *filter),
        // One per opponent, and an ally's permanent is none of them.
        TargetSpec::ObjectOfEachOpponent(filter) => (
            view.battlefield
                .iter()
                .filter(|o| opposes(o.controller))
                .collect(),
            *filter,
        ),
        // The stack holds both kinds and these three specs want different
        // halves of it, which `PublicObject::stack_item` is the field to ask.
        // Counting the whole stack for all three would over-count and so err
        // in the safe direction — but "a counterspell has a target" and
        // "there is an ability on the stack" are different sentences, and a
        // reading that conflates them is one nobody can later trust.
        TargetSpec::Spell(filter) => (spells().collect(), *filter),
        TargetSpec::AbilityOnStack(filter) => (
            view.stack
                .iter()
                .filter(|o| matches!(o.stack_item, Some(StackItem::Ability { .. })))
                .collect(),
            *filter,
        ),
        TargetSpec::SpellOrAbility(filter) => (view.stack.iter().collect(), *filter),
        // "Target spell or permanent": the spell half of the stack, as the
        // engine offers it (abilities on the stack aren't spells, CR 113.9).
        TargetSpec::StackOrBattlefield(filter) => {
            (spells().chain(view.battlefield.iter()).collect(), *filter)
        }
        TargetSpec::PermanentOrSuspended(filter) => {
            let suspended = view.exile.iter().flatten().filter(|o| o.suspended);
            (view.battlefield.iter().chain(suspended).collect(), *filter)
        }
        // A graveyard is a public zone (CR 400.3), so the view carries every
        // card in one and this is answerable — it simply was not answered.
        // Which piles the spell may look in is what the printed `PlayerRel`
        // says, and two of them cannot be settled here: `ControllerOfTarget`
        // names the controller of a target this spell has not chosen, and
        // `ControllerOfEvent` an event that has not happened. Both refuse to
        // the safe direction, like every other question this view cannot
        // close. `Chosen` can be: it is "from a single graveyard", whichever
        // the player names as the targets are chosen, so any graveyard
        // holding a card is enough.
        //
        // `Opponent` is folded in with `EachOpponent` rather than resolved:
        // heads-up they are the same pile, and in multiplayer the union is
        // still the right set to prove emptiness over, because no choice of
        // opponent can find a card that is in nobody's graveyard.
        TargetSpec::CardInGraveyard(filter, rel) => {
            let mine = usize::from(you(view).get());
            let piles: Vec<&PublicObject> = match rel {
                PlayerRel::You => view.graveyards.get(mine).into_iter().flatten().collect(),
                PlayerRel::EachPlayer | PlayerRel::Chosen => {
                    view.graveyards.iter().flatten().collect()
                }
                PlayerRel::Opponent | PlayerRel::EachOpponent => view
                    .graveyards
                    .iter()
                    .zip(0_u8..)
                    .filter(|(_, seat)| opposes(PlayerId::new(*seat)))
                    .flat_map(|(pile, _)| pile)
                    .collect(),
                PlayerRel::ActivePlayer => std::iter::once(view.active)
                    .chain(view.active_partner)
                    .chain(
                        view.archenemy()
                            .into_iter()
                            .flat_map(|t| t.active_members.iter())
                            .filter(|p| *p != view.active),
                    )
                    .filter_map(|p| view.graveyards.get(usize::from(p.get())))
                    .flatten()
                    .collect(),
                PlayerRel::NonactivePlayers => view
                    .graveyards
                    .iter()
                    .zip(0_u8..)
                    .filter(|(_, seat)| !view.is_active(PlayerId::new(*seat)))
                    .flat_map(|(pile, _)| pile)
                    .collect(),
                // Whose the enchanted permanent is, the view could say only
                // for a spell already attached to something, and a spell
                // choosing targets is not.
                PlayerRel::OwnerOfSource
                | PlayerRel::MostLife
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
                | PlayerRel::ControllerOfAttached
                | PlayerRel::EnchantedPlayer
                | PlayerRel::DamagedPlayer
                | PlayerRel::EventPlayer
                | PlayerRel::Recipient
                | PlayerRel::GiftRecipient
                | PlayerRel::EachOtherPlayer
                | PlayerRel::OwnerOfEvent
                | PlayerRel::OwnerOfTarget
                | PlayerRel::MostLifeOrTied
                | PlayerRel::LeastLifeOrTied
                | PlayerRel::DefendingPlayer
                | PlayerRel::OtherOpponents
                | PlayerRel::ChosenBySource
                | PlayerRel::SecondChosenBySource
                | PlayerRel::YouAndTargetOpponent
                | PlayerRel::PlayerToYourRight => {
                    return None;
                }
            };
            (piles, *filter)
        }
        // Every other spec: the four that name a player, and the two that
        // name something the spell already holds. A refusal here is the safe
        // direction by construction.
        _ => return None,
    })
}

const MAX_FILTER_DEPTH: u8 = 8;

/// What a filter walk carries down with it: how deep it is, and what it may
/// say about the X of the spell that is looking for a target.
#[derive(Clone, Copy)]
struct Walk {
    depth: u8,
    x: AnnouncedX,
    /// A count of what stands on the table now, not a proof that nothing
    /// does: a visible permanent this client cannot name (a copy's token) is
    /// read by the characteristics the view gives it.
    counts: bool,
}

/// The X of the spell a filter is read for (CR 107.3a).
#[derive(Clone, Copy, PartialEq, Eq)]
enum AnnouncedX {
    /// Nobody said whose X it would be: a leaf that reads one stays unread.
    Unread,
    /// Not announced yet. X is announced (CR 601.2b) before targets are
    /// chosen (CR 601.2c), so before the cast "is there a target" can only
    /// mean "is there one for some X", which is what the engine's own offer
    /// asks (`baylee_engine::eval::matches_for_some_x`).
    Open,
    /// This X.
    At(u32),
}

impl AnnouncedX {
    /// A leaf comparing against X: `at` for the X announced, yes while any X
    /// may still be, unread where there is no X to speak of.
    fn reads(self, at: impl Fn(u32) -> bool) -> Option<bool> {
        match self {
            Self::Unread => None,
            Self::Open => Some(true),
            Self::At(x) => Some(at(x)),
        }
    }
}

impl Walk {
    /// [`matches`]: a filter asked about a cost or a source, where no X is.
    const STRICT: Self = Self {
        depth: 0,
        x: AnnouncedX::Unread,
        counts: false,
    };
    /// An amount counted for the preview and the memory ([`count_now`]).
    const COUNTING: Self = Self {
        counts: true,
        ..Self::STRICT
    };
    /// A target asked for before the spell is cast.
    const BEFORE_X: Self = Self {
        depth: 0,
        x: AnnouncedX::Open,
        counts: false,
    };

    /// A target asked for with this X announced.
    const fn at(x: u32) -> Self {
        Self {
            depth: 0,
            x: AnnouncedX::At(x),
            counts: false,
        }
    }

    const fn deeper(self) -> Self {
        Self {
            depth: self.depth + 1,
            ..self
        }
    }

    /// Whether X is still open and `filter` reads it, the case where the
    /// engine's pre-announcement probe answers without the number.
    fn open_for(self, filter: &Filter) -> bool {
        self.x == AnnouncedX::Open && baylee_engine::eval::reads_announced_x(filter)
    }
}

/// Counts the objects a filter matches, or `None` if any of them is a
/// question this view cannot answer.
///
/// One unreadable candidate abandons the whole count, because the claim being
/// built is a *negative*: "none of these matches" is only true if every one of
/// them was actually looked at.
fn count<'a>(
    view: &PlayerView,
    objects: impl Iterator<Item = &'a PublicObject>,
    filter: &Filter,
    source: Option<baylee_core::ids::ObjectId>,
) -> Option<usize> {
    count_at(view, objects, filter, source, Walk::BEFORE_X)
}

fn count_at<'a>(
    view: &PlayerView,
    objects: impl Iterator<Item = &'a PublicObject>,
    filter: &Filter,
    source: Option<baylee_core::ids::ObjectId>,
    walk: Walk,
) -> Option<usize> {
    let mut found = 0;
    for object in objects {
        if source == Some(object.id) {
            continue;
        }
        if matches_at(view, object, filter, walk)? {
            found += 1;
        }
    }
    Some(found)
}

/// An amount as the public view counts it now, for the player who decides;
/// `None` for one it cannot count.
#[must_use]
pub fn count_now(view: &PlayerView, amount: &baylee_cards_dsl::Amount) -> Option<i64> {
    eval_amount_at(view, amount, Walk::COUNTING).map(i64::from)
}

fn eval_amount_at(view: &PlayerView, amt: &baylee_cards_dsl::Amount, walk: Walk) -> Option<i32> {
    use baylee_cards_dsl::Amount as A;
    if walk.depth >= MAX_FILTER_DEPTH {
        return None;
    }
    match amt {
        A::Fixed(n) => i32::try_from(*n).ok(),
        A::X => match walk.x {
            AnnouncedX::At(x) => i32::try_from(x).ok(),
            AnnouncedX::Unread | AnnouncedX::Open => None,
        },
        A::NegXFixed(n) => i32::try_from(*n).ok().and_then(i32::checked_neg),
        A::Negated(inner) => eval_amount_at(view, inner, walk.deeper()).and_then(i32::checked_neg),
        A::LifeTotal(rel) => {
            let player = match rel {
                PlayerRel::You => you(view),
                PlayerRel::ActivePlayer => view.active,
                _ => return None,
            };
            Some(view.seat(player)?.life.max(0))
        }
        A::CountOf { filter, zone } => i32::try_from(count_of(view, filter, *zone, walk)?).ok(),
        A::Sum { left, right } => eval_amount_at(view, left, walk.deeper())?
            .checked_add(eval_amount_at(view, right, walk.deeper())?),
        A::Difference { left, right } => Some(
            eval_amount_at(view, left, walk.deeper())?
                .checked_sub(eval_amount_at(view, right, walk.deeper())?)?
                .max(0),
        ),
        A::Times { base, factor } => {
            eval_amount_at(view, base, walk.deeper())?.checked_mul(i32::try_from(*factor).ok()?)
        }
        A::GreatestPowerAmong(filter) => greatest_among(view, filter, walk, |o| o.power),
        A::GreatestToughnessAmong(filter) => greatest_among(view, filter, walk, |o| o.toughness),
        _ => None,
    }
}

/// The greatest `stat` among the permanents `filter` takes; one without that
/// characteristic is passed over.
fn greatest_among(
    view: &PlayerView,
    filter: &Filter,
    walk: Walk,
    stat: impl Fn(&PublicObject) -> Option<i16>,
) -> Option<i32> {
    if filter_reaches_other_zones(filter) {
        return None;
    }
    let mut greatest: Option<i32> = None;
    for object in &view.battlefield {
        if object
            .status
            .contains(baylee_view::ObjectStatus::PHASED_OUT)
        {
            continue;
        }
        if matches_at(view, object, filter, walk.deeper())? {
            let Some(value) = stat(object) else {
                continue;
            };
            let value = i32::from(value);
            greatest = Some(greatest.map_or(value, |cur| cur.max(value)));
        }
    }
    // Below zero a comparison uses the number as it is and a result is 0
    // (CR 107.1b), and which one the engine compares with turns on the game's
    // rules revision (6), which no view names.
    match greatest.unwrap_or(0) {
        below if below < 0 => None,
        greatest => Some(greatest),
    }
}

/// How many objects of a zone match, where the zone is in the view.
fn count_of(
    view: &PlayerView,
    filter: &Filter,
    zone: baylee_cards_dsl::ZoneSel,
    walk: Walk,
) -> Option<usize> {
    use baylee_cards_dsl::ZoneSel;
    match zone {
        // What is phased out is treated as though it did not exist
        // (CR 702.26b).
        ZoneSel::Battlefield => {
            let there = view
                .battlefield
                .iter()
                .filter(|o| !o.status.contains(baylee_view::ObjectStatus::PHASED_OUT));
            count_at(view, there, filter, None, walk.deeper())
        }
        ZoneSel::GraveyardYou | ZoneSel::GraveyardOf(PlayerRel::You) => {
            let mine = usize::from(you(view).get());
            count_at(
                view,
                view.graveyards.get(mine)?.iter(),
                filter,
                None,
                walk.deeper(),
            )
        }
        ZoneSel::GraveyardOpponents
        | ZoneSel::GraveyardOf(PlayerRel::Opponent | PlayerRel::EachOpponent)
            if view.seats.len() == 2 =>
        {
            let mine = usize::from(you(view).get());
            let piles = view
                .graveyards
                .iter()
                .enumerate()
                .filter(|(seat, _)| *seat != mine)
                .flat_map(|(_, pile)| pile);
            count_at(view, piles, filter, None, walk.deeper())
        }
        ZoneSel::GraveyardAll | ZoneSel::GraveyardOf(PlayerRel::EachPlayer) => count_at(
            view,
            view.graveyards.iter().flatten(),
            filter,
            None,
            walk.deeper(),
        ),
        _ => None,
    }
}

fn filter_reaches_other_zones(filter: &Filter) -> bool {
    match filter {
        Filter::InZone(zone) => !matches!(zone, baylee_cards_dsl::ZoneRef::Battlefield),
        Filter::ExiledByYou => true,
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(filter_reaches_other_zones),
        Filter::ByGift { ordinary, promised } => {
            filter_reaches_other_zones(ordinary) || filter_reaches_other_zones(promised)
        }
        Filter::ByOptionalCost { ordinary, paid } => {
            filter_reaches_other_zones(ordinary) || filter_reaches_other_zones(paid)
        }
        Filter::Not(inner) | Filter::AttachedTo(inner) | Filter::HasAttached(inner) => {
            filter_reaches_other_zones(inner)
        }
        _ => false,
    }
}

/// Whether the filter asks for something the player who decides controls and
/// this is somebody else's, which is known of a face-down permanent too.
fn refused_by_controller(view: &PlayerView, object: &PublicObject, filter: &Filter) -> bool {
    match filter {
        Filter::And(parts) => parts
            .iter()
            .any(|part| refused_by_controller(view, object, part)),
        Filter::ControlledByYou => object.controller != you(view),
        _ => false,
    }
}

fn is_blocked(view: &PlayerView, object: baylee_core::ids::ObjectId) -> bool {
    matches!(
        view.step,
        baylee_view::Step::DeclareBlockers
            | baylee_view::Step::CombatDamageFirst
            | baylee_view::Step::CombatDamage
            | baylee_view::Step::CombatEnd
    ) && view
        .combat
        .attackers
        .iter()
        .any(|attacker| attacker.creature == object && attacker.blocked)
}

fn is_unblocked(view: &PlayerView, object: baylee_core::ids::ObjectId) -> bool {
    matches!(
        view.step,
        baylee_view::Step::DeclareBlockers
            | baylee_view::Step::CombatDamageFirst
            | baylee_view::Step::CombatDamage
            | baylee_view::Step::CombatEnd
    ) && view
        .combat
        .attackers
        .iter()
        .any(|attacker| attacker.creature == object && !attacker.blocked)
}

/// Evaluates a [`Filter`] against one object in a view.
///
/// A mirror of `baylee_engine::eval::matches_projected` and held to the
/// stricter rule that mirror is always held to here: the engine may answer
/// from the `GameState`, and anything this cannot answer from the **view**
/// answers `None`. Every arm is named for the reason the engine's own version
/// names them, so a new [`Filter`] variant has to be looked at here too
/// rather than falling into a wildcard and being quietly declared absent.
#[allow(clippy::too_many_lines)] // One arm per `Filter` variant, exhaustive on purpose.
pub fn matches(view: &PlayerView, object: &PublicObject, filter: &Filter) -> Option<bool> {
    matches_at(view, object, filter, Walk::STRICT)
}

/// Whether one of several alternatives holds. One that does is enough,
/// whatever the others are; one that cannot be read leaves the answer open
/// only while none does.
fn any_of(alternatives: impl IntoIterator<Item = Option<bool>>) -> Option<bool> {
    let mut unread = false;
    for alternative in alternatives {
        match alternative {
            Some(true) => return Some(true),
            Some(false) => {}
            None => unread = true,
        }
    }
    (!unread).then_some(false)
}

#[allow(clippy::too_many_lines)] // One arm per `Filter` variant, exhaustive on purpose.
fn matches_at(
    view: &PlayerView,
    object: &PublicObject,
    filter: &Filter,
    walk: Walk,
) -> Option<bool> {
    if walk.depth >= MAX_FILTER_DEPTH {
        return None;
    }
    // Neither a card nor a registry token, which is **two** kinds of object
    // and the reason this is a bail rather than a reading. A face-down
    // permanent is one: it has no characteristics in the view worth reading,
    // and it is a 2/2 creature and a perfectly legal target for "target
    // creature" (CR 708.2), so trusting its empty fields would conclude "no
    // match" about the object most likely to be one. A token a copy effect
    // made is the other (`PublicObject::token` is `None` for those as well) —
    // an ordinary visible permanent this simply declines to reason about.
    //
    // Only the first is a hazard; the second costs coverage. Both answer
    // `None`, because the proof being built is a negative and the safe
    // direction of a refusal here is to offer the spell. Its controller is
    // public either way.
    let seen = walk.counts && !object.status.is_face_down();
    if object.card.is_none() && object.token.is_none() && !seen {
        return refused_by_controller(view, object, filter).then_some(false);
    }
    Some(match filter {
        // `Another` is `Any` here and not by coincidence: both are asked
        // *about a spell still in hand*, so the source is in no zone this
        // walks and no candidate can be it. `This` is the same fact from the
        // other side — nothing on the battlefield or the stack is the card
        // being cast, so the one filter that would name it matches nothing.
        Filter::Any | Filter::Another => true,
        Filter::This => false,
        Filter::And(parts) => {
            for part in *parts {
                if !matches_at(view, object, part, walk.deeper())? {
                    return Some(false);
                }
            }
            true
        }
        Filter::Or(parts) => {
            return any_of(
                parts
                    .iter()
                    .map(|part| matches_at(view, object, part, walk.deeper())),
            );
        }
        // Before announcement either choice can supply a legal target.
        // After announcement the engine supplies the exact target offer.
        Filter::ByGift { ordinary, promised } => {
            return any_of(
                [ordinary, promised]
                    .into_iter()
                    .map(|part| matches_at(view, object, part, walk.deeper())),
            );
        }
        Filter::ByOptionalCost { ordinary, paid } => {
            return any_of(
                [ordinary, paid]
                    .into_iter()
                    .map(|part| matches_at(view, object, part, walk.deeper())),
            );
        }
        // The engine offers a negated X without asking which X, so this does.
        Filter::Not(f) if walk.open_for(f) => true,
        Filter::Not(f) => !matches_at(view, object, f, walk.deeper())?,
        Filter::HasType(t) => object.types.intersects(*t),
        Filter::LacksType(t) => !object.types.intersects(*t),
        Filter::HasSupertype(t) => object.supertypes.contains(*t),
        Filter::HasSubtype(s) => object.subtypes.contains(*s),
        Filter::HasColor(c) => object.colors.intersects(*c),
        Filter::IsColorless => object.colors.is_colorless(),
        Filter::Monocolored => object.colors.len() == 1,
        Filter::IsCommander => object.commander,
        // CR 201.2 reads the name an object has *now*, which is the one
        // thing this walk gets for free: `PublicObject::name` is projected,
        // so a clone answers with what it copied. A face-down permanent
        // never reaches here — the bail above refuses anything with neither
        // a card nor a token, which is the same seat-entitlement question
        // wearing a different shape.
        //
        // This arm was missing from the day `Filter::Named` was added
        // (71417653) and nothing said so: `cargo dev gate rules` excludes
        // `baylee-client`, so a new variant on a public enum breaks the one
        // crate the rules gate cannot see and leaves it green. The sibling
        // reader in `baylee-ai` was taught in the same commit; this one was
        // not, and only a `--workspace` build was ever going to say it.
        Filter::Named(name) => object.name == *name,
        Filter::NameOriginallyPrintedIn(expansion) => expansion.contains_name(&object.name),
        // The engine reads `card.is_none()` and a view must not: `card` is
        // also `None` for a permanent this seat is not entitled to look at,
        // which is a different fact wearing the same shape. `token` is the
        // field the view carries for exactly this question — and the
        // face-down bail above is what keeps the two apart.
        Filter::IsToken => object.status.contains(baylee_view::ObjectStatus::TOKEN) || (object.token.is_some() && !object.status.contains(baylee_view::ObjectStatus::MELDED_CARD)),
        Filter::WithSingleTarget => object.stack_item.is_some() && object.targets.len() == 1,
        Filter::TargetsPermanentYouControl => {
            return targets_permanent_you_control(view, object);
        }
        Filter::TargetsYouControl(filter) => {
            return targets_you_control_matching(view, object, filter);
        }
        Filter::SharesNameWithPermanent(inner) => {
            return any_of(
                view.battlefield
                    .iter()
                    .filter(|other| !other.name.is_empty() && other.name == object.name)
                    .map(|other| matches_at(view, other, inner, walk.deeper())),
            );
        }
        Filter::SharesNameWithCardInGraveyard(inner) => {
            return any_of(
                view.graveyards
                    .iter()
                    .flatten()
                    .filter(|other| !other.name.is_empty() && other.name == object.name)
                    .map(|other| matches_at(view, other, inner, walk.deeper())),
            );
        }
        Filter::HasKeyword(keywords) => {
            // `KeywordSet::contains` means ANY requested bit, not all bits.
            let present = object.keywords & keywords.bits();
            // Gamehost adds rider-derived "can't be countered" on the stack.
            // That bit alone cannot prove the characteristic the engine's
            // HasKeyword reads, and must remain unknown under negation too.
            if object.stack_item.is_some() && present == KeywordSet::UNCOUNTERABLE.bits() {
                return None;
            }
            present != 0
        }
        Filter::ControlledByYou => object.controller == you(view),
        // Exact at a duel and refused above it. The engine asks
        // `state.is_opponent`, which knows about teams; a `PlayerView` does
        // not — `SeatIdentity::team` rides in `GameStatic` and never here —
        // so at three seats or more a teammate's creature and an opponent's
        // are the same shape from this side. "Not me" is *not* a safe
        // approximation for it either, because a `Not` around this arm turns
        // an over-count into an under-count and the proof being built is a
        // negative. With exactly two seats there is no third answer.
        Filter::ControlledByActivePlayer => view.is_active(object.controller),
        // The active player's opponents during combat (CR 506.2), refused
        // above a duel for the reason `ControlledByOpponent` gives.
        Filter::ControlledByDefendingPlayer => {
            let opponent = duel_opponent(view, object, view.active)?;
            view.phase == baylee_view::Phase::Combat && opponent
        }
        Filter::ControlledByOpponent => duel_opponent(view, object, you(view))?,
        Filter::OwnedByYou => object.owner == you(view),
        Filter::Tapped => object.status.is_tapped(),
        Filter::Untapped => !object.status.is_tapped(),
        Filter::Attacking => view
            .combat
            .attackers
            .iter()
            .any(|attacker| attacker.creature == object.id),
        // CR 506.5: it attacks and nothing else does.
        Filter::AttackingAlone => matches!(
            view.combat.attackers.as_slice(),
            [only] if only.creature == object.id
        ),
        Filter::Blocking => view
            .combat
            .blockers
            .iter()
            .any(|blocker| blocker.blocker == object.id),
        Filter::Blocked => is_blocked(view, object.id),
        Filter::Unblocked => is_unblocked(view, object.id),
        // The view names what every public object is attached to.
        Filter::IsAttached => object.attached_to.is_some() || object.attached_player().is_some(),
        // CR 700.6: historic means artifact, legendary, or Saga.
        Filter::Historic => {
            object.types.contains(baylee_core::types::TypeSet::ARTIFACT)
                || object
                    .supertypes
                    .contains(baylee_core::types::SupertypeSet::LEGENDARY)
                || object
                    .subtypes
                    .contains(baylee_core::generated::subtypes::enchantment::SAGA)
        }
        Filter::AnyCountersAtLeast(min) => {
            let total: u32 = object
                .counters
                .iter()
                .map(|entry| u32::from(entry.count))
                .sum();
            total >= u32::from(*min)
        }
        Filter::Modified => {
            use baylee_core::generated::subtypes::{artifact::EQUIPMENT, enchantment::AURA};
            if !view.battlefield.iter().any(|b| b.id == object.id)
                || object.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                || !object.types.contains(baylee_core::types::TypeSet::CREATURE)
            {
                return Some(false);
            }
            if !object.counters.is_empty() {
                return Some(true);
            }
            view.battlefield.iter().any(|att| {
                !att.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                    && att.attached_to == Some(object.id)
                    && (att.subtypes.contains(EQUIPMENT)
                        || (att.subtypes.contains(AURA) && att.controller == object.controller))
            })
        }
        Filter::AttachedTo(inner) => {
            let Some(host) = object.attached_to else {
                return Some(false);
            };
            // Missing or hidden hosts are unknown, never proof that a cast
            // lacks a target. Only the host's public projection is read.
            return matches(view, view.object(host)?, inner);
        }
        Filter::HasAttached(inner) => {
            return any_of(
                view.battlefield
                    .iter()
                    .filter(|attached| attached.attached_to == Some(object.id))
                    .map(|attached| matches(view, attached, inner)),
            );
        }
        Filter::ColorInManaCost(color) => {
            let of_it = baylee_core::color::ColorSet::from_slice(&[*color]);
            object.card.is_none_or(|card| {
                baylee_cards::by_index(card.index)
                    .and_then(|def| def.faces.get(usize::from(card.face)))
                    .is_none_or(|face| {
                        face.mana_cost
                            .symbols()
                            .any(|symbol| symbol.colors().intersects(of_it))
                    })
            })
        }
        Filter::CmcAtMost(n) => object.mana_value <= *n,
        Filter::ManaValueParity { odd } => (object.mana_value % 2 == 1) == *odd,
        Filter::CmcAtLeast(n) => object.mana_value >= *n,
        // The view marks a suspended card in exile (CR 702.62b).
        Filter::Suspended => object.suspended,
        Filter::ManaCostIs(cost) => object.card.is_none_or(|card| {
            baylee_cards::by_index(card.index)
                .and_then(|def| def.faces.get(usize::from(card.face)))
                .is_none_or(|face| face.mana_cost == **cost)
        }),
        Filter::XInManaCost => object.card.is_none_or(|card| {
            baylee_cards::by_index(card.index)
                .and_then(|def| def.faces.get(usize::from(card.face)))
                .is_none_or(|face| face.mana_cost.has_variable())
        }),
        Filter::ToughnessAtMost(n) => object.toughness.is_some_and(|t| t <= *n),
        Filter::ToughnessAtLeast(n) => object.toughness.is_some_and(|t| t >= *n),
        // The view carries the *projected* power, which is the number the
        // engine compares and the number the player is looking at.
        Filter::PowerAtLeast(n) => object.power.is_some_and(|p| p >= *n),
        Filter::PowerAtMost(n) => object.power.is_some_and(|p| p <= *n),
        Filter::PowerPlusToughnessAtMost(n) => object
            .power
            .zip(object.toughness)
            .is_some_and(|(p, t)| p.saturating_add(t) <= *n),
        // Against the X of the spell looking for a target, before or after it
        // is announced. The arms are `eval::matches_for_x`'s, one for one.
        Filter::CmcAtMostX => walk.x.reads(|x| object.mana_value <= x)?,
        Filter::CmcExactlyX => walk.x.reads(|x| object.mana_value == x)?,
        Filter::TwiceCmcExactlyX => {
            walk.x.reads(|x| object.mana_value.saturating_mul(2) == x)?
        }
        Filter::PowerAtMostAmount(_)
        | Filter::PowerAtLeastAmount(_)
        | Filter::PowerEqualsAmount(_)
            if walk.open_for(filter) =>
        {
            object.power.is_some()
        }
        Filter::ToughnessAtMostAmount(_)
        | Filter::ToughnessAtLeastAmount(_)
        | Filter::ToughnessEqualsAmount(_)
            if walk.open_for(filter) =>
        {
            object.toughness.is_some()
        }
        Filter::CmcAtMostAmount(_) | Filter::CmcEqualsAmount(_) if walk.open_for(filter) => true,
        Filter::ActivatedAbilityFrom(of) => return stack_ability::activated_from(object, of),
        Filter::TriggeredAbilityFrom(of) => return stack_ability::triggered_from(object, of),
        // Source-relative choices require a spell already cast; this
        // preflight has no source context.
        // Continuous ability removal and grants are evaluated by the engine.
        // Card identity cannot establish verified physical printing facts.
        Filter::OwnedBySourceOwner
        | Filter::HasWatermark
        | Filter::SharesWatermarkWithSource
        | Filter::UnCard
        | Filter::HasManaAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::WithAbility(_)
        | Filter::PowerAgainstToughness(_)
        // This preflight has no resolving source or its chosen name.
        | Filter::NamedBySource
        | Filter::MatchesChosenTypeOfSource
        | Filter::SharesSubtypeWithCommander
        | Filter::AttachedToBySource
        | Filter::AttachedToSource
        // Bounded by what the source's payment spent, which no view carries
        // either.
        | Filter::CmcAtMostColorsSpent
        // Against the source's power, and the source here is a card that
        // has not been cast.
        | Filter::AttackingYou
        | Filter::PowerAtMostSourcePower
        | Filter::PowerLessThanSourcePower
        | Filter::ToughnessLessThanSourcePower
        // When a permanent arrived is history, and a view carries no
        // journal — the same refusal as the rest of this list.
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
        // Which creatures attacked, and since when a controller has held a
        // permanent, are history of the same kind.
        | Filter::AttackedThisTurn
        | Filter::ControlledSinceTurnBegan
        // Bands are relative to the filter's source, which this walk
        // never knows (`Filter::This` above answers false for the same
        // reason).
        | Filter::BandedWithSource
        | Filter::NotTargetedByAnotherNamed(_)
        // The engine's counter kind against the view's wire kind, and the
        // translation is gamehost's; `baylee-ai` refuses it for that reason.
        | Filter::CountersAtLeast(_, _)
        | Filter::HasCounter(_)
        | Filter::HasCounters(_)
        | Filter::ControlledByEnchantedPlayer
        | Filter::PairedWithSource
        | Filter::HasAdventure
        | Filter::HasOmen
        | Filter::HasMorph
        | Filter::DoubleFaced
        | Filter::CanTransform
        | Filter::Flipped
        // A triggered ability on the stack names no source incarnation a
        // filter could be held against.
        | Filter::AbilityFrom(_)
        | Filter::LoyaltyAbility
        | Filter::HasRampage
        | Filter::HasToxic
        | Filter::Emerged
        | Filter::HasDealtDamage
        | Filter::HasCumulativeUpkeep
        | Filter::BlockingSource
        | Filter::BlockedBySource
        | Filter::SpellTargetingAffected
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
        // Relative to a resolution's reference object, this turn's blocks
        // and damage, or a colour chosen or compared across
        // the board: nothing a target probe from the view can close.
        | Filter::Reference
        | Filter::BlockingReference
        | Filter::BlockedByReferenceThisTurn
        | Filter::BlockedReferenceThisTurn
        | Filter::BlockedThisTurnBy(_)
        | Filter::SharesTypeWithReference(_)
        // This probe has no sequential target pair or the other target's
        // last battlefield characteristics. Leave the relation to the engine.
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
        | Filter::CouldHaveAttackedThisTurn
        | Filter::ControllerControls(_)
        | Filter::TappedToPayForSourceThisTurn
        | Filter::OfSourceChosenColor
        | Filter::ChosenColor
        | Filter::OfSourceChosenCardType
        | Filter::SharesAColorWith(_)
        | Filter::SharesColorWithMostCommon(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::CmcEqualsCountersOnSource(_)
        | Filter::NotControlledByReferenceController
        | Filter::LowestManaValueOnBattlefield(_)
        | Filter::GreatestPowerOfItsController(_)
        | Filter::GreatestManaValueOfItsController(_)
        | Filter::SameNameAsLinkedExile
        | Filter::SharesColorWithExiledWithSource
        | Filter::CmcAtMostSnowManaSpent
        | Filter::RingBearer
        | Filter::SameManaValueAsSource
        | Filter::SharesColorWithSource
        | Filter::SameNameAsSource
        | Filter::CmcEqualsYourUnspentMana
        | Filter::ControlledByChooser
        | Filter::CmcEqualsChosenNumber
        | Filter::PowerEqualsChosenNumber
        | Filter::ToughnessEqualsChosenNumber
        | Filter::IsRemembered
        | Filter::NotRemembered
        | Filter::SharesCardTypeWithRemembered
        | Filter::SharesNameWithRemembered
        // Reference card type, blitz origin, and turn cast counts are
        // engine/resolution context not readable from PlayerView alone.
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
        | Filter::ExiledByYou
        // Winnow asks this only while resolving, never while choosing a target.
        | Filter::SharesNameWithAnotherPermanent => return None,
        Filter::HasAnyCounter => object.counters.iter().any(|entry| entry.count > 0),
        Filter::Enchanted => {
            use baylee_core::generated::subtypes::enchantment::AURA;
            view.battlefield.iter().any(|b| b.id == object.id)
                && !object.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                && view.battlefield.iter().any(|att| {
                    !att.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                        && att.attached_to == Some(object.id)
                        && att.subtypes.contains(AURA)
                })
        }
        Filter::Equipped => {
            use baylee_core::generated::subtypes::artifact::EQUIPMENT;
            view.battlefield.iter().any(|b| b.id == object.id)
                && !object.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                && view.battlefield.iter().any(|att| {
                    !att.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                        && att.attached_to == Some(object.id)
                        && att.subtypes.contains(EQUIPMENT)
                })
        }
        Filter::CmcAtMostAmount(amt) => {
            let limit = eval_amount_at(view, amt, walk.deeper())?;
            limit >= 0 && u32::try_from(limit).is_ok_and(|l| object.mana_value <= l)
        }
        Filter::CmcEqualsAmount(amt) => {
            let target = eval_amount_at(view, amt, walk.deeper())?;
            u32::try_from(target).is_ok_and(|t| object.mana_value == t)
        }
        Filter::PowerAtMostAmount(amt) => {
            let max = eval_amount_at(view, amt, walk.deeper())?;
            object.power.is_some_and(|p| i32::from(p) <= max)
        }
        Filter::PowerAtLeastAmount(amt) => {
            let min = eval_amount_at(view, amt, walk.deeper())?;
            object.power.is_some_and(|p| i32::from(p) >= min)
        }
        Filter::PowerEqualsAmount(amt) => {
            let target = eval_amount_at(view, amt, walk.deeper())?;
            object.power.is_some_and(|p| i32::from(p) == target)
        }
        Filter::ToughnessEqualsAmount(amt) => {
            let target = eval_amount_at(view, amt, walk.deeper())?;
            object.toughness.is_some_and(|t| i32::from(t) == target)
        }
        Filter::ToughnessAtMostAmount(amt) => {
            let max = eval_amount_at(view, amt, walk.deeper())?;
            object.toughness.is_some_and(|t| i32::from(t) <= max)
        }
        Filter::ToughnessAtLeastAmount(amt) => {
            let min = eval_amount_at(view, amt, walk.deeper())?;
            object.toughness.is_some_and(|t| i32::from(t) >= min)
        }
        Filter::ControlledBy(rel) => player_rel_matches(view, object.controller, *rel)?,
        Filter::OwnedBy(rel) => player_rel_matches(view, object.owner, *rel)?,
        Filter::AttachedToPlayer(rel) => match object.attached_player() {
            Some(host) => player_rel_matches(view, host, *rel)?,
            None => false,
        },
        Filter::AttackingYouOrYourPlaneswalker => attacking_you_or_planeswalker(view, object.id, false)?,
        Filter::DefendingPlayerIsYou => attacking_you_or_planeswalker(view, object.id, true)?,
        Filter::FaceDown => object.status.contains(baylee_view::ObjectStatus::FACE_DOWN),
        Filter::WarpedInExile => object.warped,
        Filter::Prepared => object.prepared_spell.is_some(),
        Filter::Suspected => object.suspected,
        Filter::Monstrous => object.marks.has(PermanentMark::Monstrous),
        Filter::Renowned => object.marks.has(PermanentMark::Renowned),
        Filter::Saddled => object.marks.has(PermanentMark::Saddled),
        Filter::Solved => object.marks.has(PermanentMark::Solved),
        Filter::Goaded => object.marks.has(PermanentMark::Goaded),
        Filter::InZone(zone) => match zone {
            baylee_cards_dsl::ZoneRef::Battlefield => {
                view.battlefield.iter().any(|o| o.id == object.id)
            }
            baylee_cards_dsl::ZoneRef::Stack => view.stack.iter().any(|o| o.id == object.id),
            baylee_cards_dsl::ZoneRef::Graveyard => {
                view.graveyards.iter().flatten().any(|o| o.id == object.id)
            }
            baylee_cards_dsl::ZoneRef::Command => {
                view.command.iter().flatten().any(|o| o.id == object.id)
            }
            baylee_cards_dsl::ZoneRef::BattlefieldOrCommand => {
                view.battlefield.iter().any(|o| o.id == object.id)
                    || view.command.iter().flatten().any(|o| o.id == object.id)
            }
            // Face-down exile, hidden zones, and `NotBattlefield` (phased-out
            // permanents) stay unknown so the client never withholds a legal cast.
            baylee_cards_dsl::ZoneRef::Exile
            | baylee_cards_dsl::ZoneRef::NotBattlefield
            | baylee_cards_dsl::ZoneRef::Library
            | baylee_cards_dsl::ZoneRef::Hand => return None,
        },
    })
}

/// Read exact target incarnations, never a later permanent at the same handle.
fn targets_permanent_you_control(view: &PlayerView, object: &PublicObject) -> Option<bool> {
    let mut unknown = false;
    for target in &object.targets {
        let baylee_core::ids::TargetRef::Object(reference) = target else {
            continue;
        };
        let Some(target) = view.target_object(*reference) else {
            unknown = true;
            continue;
        };
        if !target.is_current || target.zone != baylee_view::LogZone::Battlefield {
            continue;
        }
        // Keep the same entitlement guard as the candidate-object reader.
        if target.card.is_none() && target.token.is_none() {
            unknown = true;
            continue;
        }
        if target.controller == you(view) {
            return Some(true);
        }
    }
    (!unknown).then_some(false)
}

/// Whether any current target is a visible permanent you control matching
/// `filter`. Unknown target identities keep the answer unknown rather than
/// letting the client withhold a cast the engine could still allow.
fn targets_you_control_matching(
    view: &PlayerView,
    object: &PublicObject,
    filter: &'static baylee_cards_dsl::Filter,
) -> Option<bool> {
    let mut unknown = false;
    for target in &object.targets {
        let baylee_core::ids::TargetRef::Object(reference) = target else {
            continue;
        };
        let Some(target) = view.target_object(*reference) else {
            unknown = true;
            continue;
        };
        if !target.is_current || target.zone != baylee_view::LogZone::Battlefield {
            continue;
        }
        if target.card.is_none() && target.token.is_none() {
            unknown = true;
            continue;
        }
        if target.controller == you(view) {
            let Some(target_object) = view.object(reference.object) else {
                unknown = true;
                continue;
            };
            match matches(view, target_object, filter) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => unknown = true,
            }
        }
    }
    (!unknown).then_some(false)
}

/// Public seat identities determine opposition only in a two-player game.
fn duel_opponent(view: &PlayerView, object: &PublicObject, player: PlayerId) -> Option<bool> {
    (view.seats.len() == 2).then_some(object.controller != player)
}

fn player_rel_matches(
    view: &PlayerView,
    seat: PlayerId,
    rel: baylee_cards_dsl::PlayerRel,
) -> Option<bool> {
    match rel {
        baylee_cards_dsl::PlayerRel::You => Some(seat == you(view)),
        baylee_cards_dsl::PlayerRel::Opponent | baylee_cards_dsl::PlayerRel::EachOpponent => {
            (view.seats.len() == 2).then_some(seat != you(view))
        }
        baylee_cards_dsl::PlayerRel::ActivePlayer => Some(view.is_active(seat)),
        baylee_cards_dsl::PlayerRel::EachPlayer => Some(true),
        baylee_cards_dsl::PlayerRel::EachOtherPlayer => Some(seat != you(view)),
        _ => None,
    }
}

/// Whether `creature` is attacking `you(view)` or a planeswalker `you(view)` controls.
///
/// If a targeted planeswalker departed mid-combat (missing from `view.battlefield`) or the
/// attacker defends a battle (whose protector is not directly tracked on `PublicObject`),
/// return `None` rather than guessing `last_known_controller` / battle protector.
fn attacking_you_or_planeswalker(
    view: &PlayerView,
    creature: baylee_core::ids::ObjectId,
    allow_battle_unknown: bool,
) -> Option<bool> {
    let me = you(view);
    let mut unknown = false;
    for attacker in view
        .combat
        .attackers
        .iter()
        .filter(|a| a.creature == creature)
    {
        match attacker.defending {
            baylee_core::ids::Defender::Player(p) if p == me => return Some(true),
            baylee_core::ids::Defender::Planeswalker(pw) => {
                match view.battlefield.iter().find(|o| o.id == pw) {
                    Some(o) if o.controller == me => return Some(true),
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

/// Whether `card` is a "choose one" spell whose modes at the printed price
/// all lack a legal target here while a mode with a price of its own (an
/// overload) remains — the engine then offers only that mode (CR 702.96a).
pub fn only_a_dearer_mode_is_left(
    view: &baylee_view::PlayerView,
    card: baylee_view::CardIdentity,
) -> bool {
    let Some(def) = baylee_cards::by_index(card.index) else {
        return false;
    };
    let Some((modes, _, _)) = def
        .abilities_for_face(usize::from(card.face))
        .iter()
        .find_map(baylee_cards_dsl::AbilityDef::modal_spell)
    else {
        return false;
    };
    let possible = |mode: &baylee_cards_dsl::SpellMode| {
        mode.targets
            .is_none_or(|req| requirement_possible(view, req))
    };
    modes.iter().any(|m| m.cost_override.is_some())
        && modes
            .iter()
            .filter(|m| m.cost_override.is_none())
            .all(|m| !possible(m))
}

mod stack_ability;

#[cfg(test)]
mod tests {
    mod attached;
    mod boundaries;
    mod population;
    mod public_filters;
    use super::*;
    use baylee_client_core::test_support::{ViewBuilder, printed};
    use baylee_core::ids::PrintRef;
    use baylee_core::types::TypeSet;
    use population::unreadable_leaf;

    /// A card as a hand holds it, named the way a player names it.
    ///
    /// Built from the registry rather than from `ViewBuilder::with_hand`,
    /// which numbers a card's `CardIndex` from its object slot — fine for a
    /// layout test and useless here, where the whole question is what the
    /// printed card says it targets.
    fn in_hand(name: &str) -> CardIdentity {
        let index =
            baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("`{name}` is in the pool"));
        CardIdentity {
            index,
            print: PrintRef::new(0),
            face: 0,
        }
    }

    /// The reported card, and the whole of #139 in one assertion: Swords to
    /// Plowshares is "destroy target creature" and there is no creature.
    #[test]
    fn a_removal_spell_with_nothing_to_remove_is_proved_targetless() {
        let view = ViewBuilder::new(2).build();
        assert!(provably_targetless(&view, in_hand("Swords to Plowshares")));
    }

    /// And one creature is enough to end the proof, whoever controls it —
    /// `Filter::CREATURE` names no controller, so an opponent's is a target.
    #[test]
    fn one_creature_anywhere_ends_the_proof() {
        for seat in [0, 1] {
            let view = ViewBuilder::new(2)
                .with_battlefield(seat, vec![printed(3, seat, "Grizzly Bears", 3)])
                .build();
            assert!(
                !provably_targetless(&view, in_hand("Swords to Plowshares")),
                "seat {seat}'s creature is a legal target"
            );
        }
    }

    #[test]
    fn gift_target_preview_accepts_either_choice_only_for_opposing_permanents() {
        let spell = in_hand("Into the Flood Maw");
        for (seat, name, targetless) in [
            (0, "Grizzly Bears", true),
            (0, "Sol Ring", true),
            (1, "Forest", true),
            (1, "Dryad Arbor", false),
            (1, "Sol Ring", false),
            (1, "Grizzly Bears", false),
        ] {
            let mut object = printed(3, seat, name, 3);
            object.types = baylee_cards::by_index(in_hand(name).index).unwrap().faces[0].types;
            let view = ViewBuilder::new(2)
                .with_battlefield(seat, vec![object])
                .build();
            assert_eq!(
                provably_targetless(&view, spell),
                targetless,
                "{seat} {name}"
            );
        }
    }

    /// A counterspell held over an empty stack is the same fault wearing a
    /// different spec, and it is the one a player meets most often — passing
    /// with a counter in hand is an ordinary thing to do.
    #[test]
    fn a_counterspell_over_an_empty_stack_is_proved_targetless() {
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![printed(3, 0, "Grizzly Bears", 3)])
            .build();
        assert!(
            provably_targetless(&view, in_hand("Counterspell")),
            "a creature on the table is not a spell on the stack"
        );
    }

    /// Mindslaver (CR 723.5): while this seat casts the controlled player's
    /// spells, "you" is that player. Its "creature you control" is theirs and
    /// "an opponent" includes this seat, so their removal may be aimed at
    /// this seat's creatures and their pump at their own, and no proof here
    /// withholds either. Its own question again, "you" is this seat.
    #[test]
    fn a_controlled_players_you_is_that_player() {
        let mine = printed(3, 0, "Grizzly Bears", 3);
        let theirs = printed(4, 1, "Grizzly Bears", 3);
        let mut view = ViewBuilder::new(2)
            .controlling(1, vec![])
            .with_battlefield(0, vec![mine.clone()])
            .with_battlefield(1, vec![theirs.clone()])
            .build();
        let read = |view: &PlayerView, id, filter: &Filter| {
            let object = view.battlefield.iter().find(|o| o.id == id).unwrap();
            matches(view, object, filter)
        };
        assert_eq!(read(&view, theirs.id, &Filter::ControlledByYou), Some(true));
        assert_eq!(read(&view, mine.id, &Filter::ControlledByYou), Some(false));
        assert_eq!(
            read(&view, mine.id, &Filter::ControlledByOpponent),
            Some(true)
        );
        assert_eq!(read(&view, theirs.id, &Filter::OwnedByYou), Some(true));
        view.decision_player = Some(view.seat);
        assert_eq!(read(&view, mine.id, &Filter::ControlledByYou), Some(true));
        assert_eq!(
            read(&view, theirs.id, &Filter::ControlledByOpponent),
            Some(true)
        );
    }

    /// A card that targets nothing is never proved, which is what lets a
    /// caller ask about every card in hand without sorting them first.
    #[test]
    fn a_card_that_needs_no_target_is_never_proved() {
        let view = ViewBuilder::new(2).build();
        assert!(!provably_targetless(&view, in_hand("Llanowar Elves")));
    }

    /// A permanent nobody may look at abandons the proof.
    ///
    /// The object is a **land** as far as the view can describe it, so a
    /// reader that trusted those fields would count no creature and prove the
    /// spell dead — while a face-down permanent is a 2/2 creature and a
    /// perfectly legal target (CR 708.2). The bail is the difference between
    /// reading a hidden object and reading *through* it.
    ///
    /// The same condition also catches a token a copy effect made, which is
    /// not hidden at all and merely goes unread. That is a cost and not a
    /// fault: both answers are a refusal to prove, and a refusal here means
    /// the spell is offered.
    #[test]
    fn a_permanent_this_seat_may_not_look_at_abandons_the_proof() {
        let mut hidden = printed(3, 1, "", 3);
        hidden.card = None;
        hidden.token = None;
        hidden.types = TypeSet::LAND;
        let view = ViewBuilder::new(2)
            .with_battlefield(1, vec![hidden])
            .build();
        assert!(!provably_targetless(&view, in_hand("Swords to Plowshares")));
    }

    /// #154, and the case that proves the sweep earns its keep: it found
    /// this, not a player.
    ///
    /// A graveyard is a public zone (CR 400.3) and the view carries every
    /// card in one, so "put target creature card from a graveyard onto the
    /// battlefield" is answerable. Until the `CardInGraveyard` arm existed it
    /// fell to the wildcard and was answered `false` — the client offered to
    /// tap lands for a Reanimate that the engine would refuse.
    #[test]
    fn a_reanimation_spell_over_empty_graveyards_is_proved_targetless() {
        let view = ViewBuilder::new(2).build();
        assert!(provably_targetless(&view, in_hand("Reanimate")));
    }

    /// The counter-proof, and it has to be here: an arm that returned
    /// `Some(0)` for every graveyard would pass the test above and break
    /// every reanimation spell in the game.
    #[test]
    fn one_creature_card_in_any_graveyard_ends_the_proof() {
        let view = ViewBuilder::new(2)
            .with_graveyard(1, vec![printed(4, 1, "Grizzly Bears", 4)])
            .build();
        assert!(!provably_targetless(&view, in_hand("Reanimate")));
    }

    /// "Target spell or nonland permanent an opponent controls" over an
    /// opponent's ability and an opponent's land: nothing to point at, as
    /// the engine offers it. An ability on the stack is no spell (CR 113.9),
    /// and counting the whole stack read it as one.
    #[test]
    fn an_ability_on_the_stack_is_no_spell_for_spell_or_permanent() {
        let mut ability = printed(5, 1, "Orcish Bowmasters", 5);
        ability.types = TypeSet::EMPTY;
        ability.stack_item = Some(StackItem::Ability {
            token: None,
            source: baylee_core::ids::ObjectId::new(4, 0),
            ability: None,
            rules: None,
            text: None,
        });
        let mut land = printed(3, 1, "Island", 3);
        land.types = TypeSet::LAND;
        let view = ViewBuilder::new(2)
            .with_battlefield(1, vec![land])
            .with_stack(vec![ability.clone()])
            .build();
        assert!(provably_targetless(&view, in_hand("Sink into Stupor")));

        // The counter-proof: the same object as a spell is a target.
        ability.stack_item = Some(StackItem::Spell);
        let view = PlayerView {
            stack: vec![ability],
            ..view
        };
        assert!(!provably_targetless(&view, in_hand("Sink into Stupor")));
    }

    /// CR 601.2a + CR 601.2c + CR 115.5: a graveyard card cast via flashback
    /// leaves its graveyard onto the stack before targets are chosen, so
    /// Coffin Purge as the only graveyard card cannot target itself.
    #[test]
    fn a_graveyard_spell_cannot_count_itself_as_its_own_target() {
        let purge = printed(7, 0, "Coffin Purge", 1);
        let purge_id = purge.id;
        let card = in_hand("Coffin Purge");
        let solo = ViewBuilder::new(2)
            .with_graveyard(0, vec![purge.clone()])
            .build();
        assert!(provably_targetless_from(&solo, card, Some(purge_id)));

        let bears = printed(8, 1, "Grizzly Bears", 2);
        let with_other = ViewBuilder::new(2)
            .with_graveyard(0, vec![purge])
            .with_graveyard(1, vec![bears])
            .build();
        assert!(!provably_targetless_from(&with_other, card, Some(purge_id)));
    }
}
