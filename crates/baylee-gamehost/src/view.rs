//! Building per-seat views (CR 400.2) from engine state.
//!
//! The wire types live in [`baylee_view`] so that clients do not have to link
//! the rules kernel. This module is the only place that translates engine
//! state into them, and it is where the hidden-information rules are enforced:
//! a seat sees public zones in full, its own hand, and only counts for hidden
//! zones belonging to anyone else.
//!
//! Characteristics are taken from the engine's **projected** values, not from
//! the printed card. A client cannot run the layer system, so an anthem, a
//! clone, or an animated land has to arrive already resolved.

use baylee_core::ids::{ObjectId, PlayerId, SeatSet};
use baylee_core::mana::{ManaCost, ManaPayment};
use baylee_engine::choice::Pending;
use baylee_engine::event::LossReason;
use baylee_engine::object::{GameObject, ObjectKind};
use baylee_engine::state::GameState;
use baylee_engine::turn::{DayNight as EngineDayNight, Phase as EnginePhase, Step as EngineStep};
use baylee_engine::zone::{Zone, ZoneLocation};
use baylee_view::{
    AttackerView, BlockerView, CardIdentity, CombatView, CommanderDamage, CommanderView,
    CounterKind, DayNight, GameStatic, HandObject, HouseAnswer, LossCause, Phase, PlayerView,
    PolicyAct, SeatView, Step,
};

pub use baylee_view as wire;

mod administrator;
mod object;
mod stack;
mod zones;

pub(crate) use administrator::administrator_view;
use object::{ViewBoard, exact_object_view_with_access, public_object, target_objects};
pub(crate) use stack::rules_face;
pub(crate) use stack::stack_item;
pub(crate) use zones::show_the_cast;
use zones::{looking_at, mana_pool, per_seat_zone, zone};

/// Translates the engine's phase into the wire enum.
pub(crate) const fn phase(p: EnginePhase) -> Phase {
    match p {
        EnginePhase::Beginning => Phase::Beginning,
        EnginePhase::FirstMain => Phase::FirstMain,
        EnginePhase::Combat => Phase::Combat,
        EnginePhase::SecondMain => Phase::SecondMain,
        EnginePhase::Ending => Phase::Ending,
    }
}

/// Translates the engine's reason a seat lost into the wire enum.
pub(crate) const fn loss_cause(reason: LossReason) -> LossCause {
    match reason {
        LossReason::Life => LossCause::Life,
        LossReason::EmptyDraw => LossCause::EmptyDraw,
        LossReason::Poison => LossCause::Poison,
        LossReason::CommanderDamage => LossCause::CommanderDamage,
        LossReason::Conceded => LossCause::Conceded,
        LossReason::Effect => LossCause::Effect,
        LossReason::Emperor => LossCause::Emperor,
    }
}

/// Translates the engine's day/night designation into the wire enum.
pub(crate) const fn day_night(d: EngineDayNight) -> DayNight {
    match d {
        EngineDayNight::Day => DayNight::Day,
        EngineDayNight::Night => DayNight::Night,
    }
}

/// Translates the engine's step into the wire enum.
pub(crate) const fn step(s: EngineStep) -> Step {
    match s {
        EngineStep::Untap => Step::Untap,
        EngineStep::Upkeep => Step::Upkeep,
        EngineStep::Draw => Step::Draw,
        EngineStep::Main => Step::Main,
        EngineStep::CombatBegin => Step::CombatBegin,
        EngineStep::DeclareAttackers => Step::DeclareAttackers,
        EngineStep::DeclareBlockers => Step::DeclareBlockers,
        EngineStep::CombatDamageFirst => Step::CombatDamageFirst,
        EngineStep::CombatDamage => Step::CombatDamage,
        EngineStep::CombatEnd => Step::CombatEnd,
        EngineStep::End => Step::End,
        EngineStep::Cleanup => Step::Cleanup,
    }
}

/// Translates a counter kind into the wire enum.
pub(crate) const fn counter(kind: baylee_cards_dsl::CounterKind) -> CounterKind {
    use baylee_cards_dsl::CounterKind as K;
    match kind {
        K::Plus { power, toughness } => CounterKind::Plus { power, toughness },
        K::Minus { power, toughness } => CounterKind::Minus { power, toughness },
        K::Loyalty => CounterKind::Loyalty,
        K::Lore => CounterKind::Lore,
        K::Time => CounterKind::Time,
        K::Charge => CounterKind::Charge,
        K::Poison => CounterKind::Poison,
        K::Energy => CounterKind::Energy,
        K::Rad => CounterKind::Rad,
        K::Lifelink => CounterKind::Lifelink,
        K::Deathtouch => CounterKind::Deathtouch,
        K::Level => CounterKind::Level,
        K::Flying => CounterKind::Flying,
        K::Shadow => CounterKind::Shadow,
        K::Indestructible => CounterKind::Indestructible,
        K::Hone => CounterKind::Hone,
        K::Stun => CounterKind::Stun,
        K::Finality => CounterKind::Finality,
        K::Bore => CounterKind::Bore,
        K::Shield => CounterKind::Shield,
        K::Defense => CounterKind::Defense,
        K::FirstStrike => CounterKind::FirstStrike,
        K::DoubleStrike => CounterKind::DoubleStrike,
        K::Haste => CounterKind::Haste,
        K::Hexproof => CounterKind::Hexproof,
        K::Menace => CounterKind::Menace,
        K::Reach => CounterKind::Reach,
        K::Trample => CounterKind::Trample,
        K::Vigilance => CounterKind::Vigilance,
        K::Custom(id) => CounterKind::Custom(id as u32),
    }
}

/// Whether `seat` is entitled to know what card backs `obj`.
///
/// Face-down permanents are the one case where two seats looking at the same
/// battlefield legitimately see different things (CR 708.5): the controller
/// knows what they played, everyone else sees a blank. Returning `None` for
/// the card identity — rather than sending it and trusting the client to hide
/// it — is what makes the leak unrepresentable.
pub(crate) fn may_know_card(obj: &GameObject, seat: PlayerId) -> bool {
    !obj.status
        .contains(baylee_engine::object::Status::FACE_DOWN)
        || if obj.zone == baylee_engine::zone::Zone::Exile {
            obj.may_look_at_exile(seat)
        } else {
            obj.controller == seat
        }
}

/// Whether `id` is one of the table's commanders (CR 903.3).
fn is_commander(state: &GameState, id: ObjectId) -> bool {
    state.object(id).is_some_and(|o| state.holds_commander(o))
}

/// One of a seat's commanders, as the whole table may see it.
///
/// The identity is not filtered per seat the way a battlefield object's is:
/// a commander is designated openly before the first turn (CR 903.3), so
/// every seat has already seen this card in the command zone and knowing it
/// again — in a hand, after declining CR 903.9b — reveals nothing new.
fn commander_view(state: &GameState, c: &baylee_engine::state::Commander) -> CommanderView {
    let obj = state.object(c.object);
    CommanderView {
        object: c.object,
        card: obj.and_then(|o| {
            o.card.map(|card| CardIdentity {
                index: card.index,
                print: card.print,
                face: o.face_index,
            })
        }),
        name: obj.map_or_else(String::new, |o| {
            state.names.get(o.characteristics().name).to_string()
        }),
        casts: c.casts,
    }
}

/// Actual face name, used only after the caller has checked inspection rights.
pub(crate) fn known_name(obj: &GameObject) -> baylee_core::ids::NameRef {
    if obj.zone == baylee_engine::zone::Zone::Exile
        && obj
            .status
            .contains(baylee_engine::object::Status::FACE_DOWN)
    {
        obj.original_base
            .as_ref()
            .map_or(obj.characteristics().name, |base| base.name)
    } else {
        obj.characteristics().name
    }
}

/// Both names of a split card off the stack, "Fire // Ice": there it has
/// two (CR 709.4a), where the engine's object carries its left half's alone
/// (`Characteristics::of_card`). `None` for every other object, for a split
/// card on the stack, which is the half cast (CR 709.3b), and for a Room on
/// the battlefield while either door is locked (CR 709.5). Read only after the
/// caller has checked inspection rights.
pub(crate) fn split_name(state: &GameState, obj: &GameObject) -> Option<String> {
    split_whole(state, obj, known_name(obj))
}

/// [`split_name`] of an object whose left half, or only name, is `name`.
fn split_whole(
    state: &GameState,
    obj: &GameObject,
    name: baylee_core::ids::NameRef,
) -> Option<String> {
    if obj.zone == baylee_engine::zone::Zone::Stack
        || (obj.doors.is_room() && (!obj.doors.is_unlocked(0) || !obj.doors.is_unlocked(1)))
    {
        return None;
    }
    let def = obj
        .card
        .and_then(|card| baylee_cards::by_index(card.index))
        .filter(|def| def.is_split_spell_card())?;
    let [left, right] = def.faces else {
        return None;
    };
    (state.names.get(name) == left.name).then(|| format!("{} // {}", left.name, right.name))
}

/// The name an object is known by, its whole name for a split card off the
/// stack ([`split_name`]). Read only after the caller has checked
/// inspection rights.
pub(crate) fn known_text(state: &GameState, obj: &GameObject) -> String {
    split_name(state, obj).unwrap_or_else(|| state.names.get(known_name(obj)).to_string())
}

/// The public name of an object as `seat` may know it.
fn public_name(state: &GameState, obj: &GameObject, seat: PlayerId) -> baylee_view::SharedName {
    if let Some((dungeon, room)) = state.players.iter().find_map(|player| {
        player
            .dungeon
            .filter(|(_, source)| *source == obj.id)
            .map(|(dungeon, _)| (dungeon, player.dungeon_room))
    }) {
        return format!(
            "{} — {}",
            dungeon.name(),
            dungeon.rooms()[usize::from(room - 1)]
        )
        .into();
    }
    if !may_know_card(obj, seat) {
        return "Face-down".into();
    }
    match split_name(state, obj) {
        Some(whole) => whole.into(),
        None => state.names.shared(known_name(obj)).into(),
    }
}

/// A planeswalker's loyalty as it stands, not as it is printed.
///
/// `Characteristics::loyalty` is the number on the card and never moves;
/// CR 306.5c says the loyalty of a planeswalker on the battlefield is the
/// number of loyalty counters on it, which is what CR 306.5b puts there as it
/// enters and what the engine's own state-based check reads when it puts one
/// at zero into a graveyard. Sending the printed number meant a client drew a
/// walker at its starting loyalty for the whole game: it ticked up, was
/// attacked down and died, and the plate never moved.
///
/// Off the battlefield the printed number is the right answer and there are no
/// counters to read, so the object's kind decides. A face that prints no
/// loyalty stays `None` either way — the field says "this is a planeswalker's
/// plate", and a permanent carrying loyalty counters without being one is
/// `CounterEntry` business, not this.
fn loyalty_now(obj: &GameObject, printed: Option<u16>) -> Option<u16> {
    let printed = printed?;
    if obj.kind == ObjectKind::Permanent {
        Some(obj.counters.get(baylee_cards_dsl::CounterKind::Loyalty))
    } else {
        Some(printed)
    }
}

/// What `seat` would pay to cast `obj` from its own graveyard, if it may:
/// [`PublicObject::flashback`].
///
/// The same facts `casting::can_cast` asks before it lets the card off the
/// graveyard, so the view never says "castable" of a card the engine would
/// refuse for being somewhere else. The price is what the cast charges: a
/// printed flashback's own cost (CR 702.34a), or for a granted one the
/// card's mana cost. A permanent card that Muldrotha or Wrenn's emblem lets
/// the seat cast from there is priced at its own mana cost too. Escape last
/// (CR 702.138a): its mana, once the graveyard holds the other cards it
/// exiles, counted off the list the cast wizard asks from.
fn graveyard_price(
    state: &GameState,
    id: ObjectId,
    obj: &GameObject,
    seat: PlayerId,
    mana_cost: ManaCost,
) -> Option<ManaCost> {
    if obj.zone != Zone::Graveyard || obj.zone_owner != Some(seat) {
        return None;
    }
    let face = obj
        .card
        .and_then(|c| baylee_cards::by_index(c.index))
        .map(|def| &def.faces[0]);
    face.and_then(|f| {
        f.flashback
            .filter(|_| baylee_engine::casting::flashback_parts_payable(state, seat, id, f))
    })
    .or_else(|| {
        face.filter(|f| {
            f.jump_start
                && !state
                    .zones
                    .list(baylee_engine::zone::ZoneLocation::Hand(seat))
                    .is_empty()
        })
        .map(|_| mana_cost)
    })
    .or_else(|| {
        (baylee_engine::casting::flashback_granted(state, id)
            || baylee_engine::casting::graveyard_cast_permission(state, seat, obj).is_some())
        .then_some(mana_cost)
    })
    .or_else(|| {
        face.and_then(|face| face.escape)
            .filter(|escape| {
                baylee_engine::casting::escape_exile_options(state, seat, id).len()
                    >= usize::from(escape.exile)
            })
            .map(|escape| escape.cost)
    })
}

/// Projects one object into its public form for `seat`.
fn damage_sources(
    state: &GameState,
    seat: PlayerId,
    pending: Option<&Pending>,
    ctx: &SeatContext,
    references: &mut Option<object::SourceReferences>,
) -> Vec<baylee_view::DamageSourceView> {
    let Some(Pending::ChooseDamageSource {
        player, options, ..
    }) = pending
    else {
        return Vec::new();
    };
    if *player != seat && ctx.awaiting != Some(seat) {
        return Vec::new();
    }
    if options.is_empty() {
        return Vec::new();
    }
    let refs = references.get_or_insert_with(|| state.stack_source_references());
    options
        .iter()
        .filter_map(|&source| {
            exact_object_view_with_access(state, seat, source, ctx.controlled_players, refs)
        })
        .collect()
}

/// The payment a CR 605.3a window is open for, in the shape the view carries.
///
/// One conversion, in one place, for the same reason `granted_activated` is
/// one lookup: an offer and a projection that disagreed about what a seat
/// owes would be a window the player is told to use and a price the engine
/// does not charge. Every caller of [`player_view`] that has an `Engine` in
/// hand passes this.
///
/// Includes colored debts such as Pact of Negation's {3}{U}{U}; the client
/// must plan for the actual symbols, not just the total amount.
#[must_use]
pub fn owed_payment<
    L: baylee_engine::state::CardLookup,
    D: baylee_engine::engine::LoopDetection,
>(
    engine: &baylee_engine::engine::Engine<L, D>,
) -> Option<ManaPayment> {
    engine.payment_window().map(|(_, cost)| cost)
}

/// The seats still deciding their opening mulligan, for
/// [`SeatContext::deciding`]: every seat the engine is waiting on whose own
/// question is a `Mulligan` or a `MulliganBottom`.
///
/// Neither question exists outside the window, so this is empty from turn 1
/// on and doubles as the answer to whether the window is open.
#[must_use]
pub fn deciding<L: baylee_engine::state::CardLookup, D: baylee_engine::engine::LoopDetection>(
    engine: &baylee_engine::engine::Engine<L, D>,
) -> SeatSet {
    engine
        .awaited()
        .iter()
        .filter(|seat| {
            matches!(
                engine.pending_for(*seat),
                Some(Pending::Mulligan { .. } | Pending::MulliganBottom { .. })
            )
        })
        .collect()
}

/// Every player whose decisions another makes now, as every seat and
/// spectator is told it ([`baylee_view::PlayerView::controls`]).
#[must_use]
pub fn player_controls<
    L: baylee_engine::state::CardLookup,
    D: baylee_engine::engine::LoopDetection,
>(
    engine: &baylee_engine::engine::Engine<L, D>,
) -> Vec<baylee_view::PlayerControl> {
    engine
        .player_controls()
        .into_iter()
        .map(|(player, controller, source)| baylee_view::PlayerControl {
            player,
            controller,
            source,
        })
        .collect()
}

/// Who `seat`'s view says the table is waiting for, for
/// [`SeatContext::awaiting`].
///
/// From turn 1 on, the one seat [`Engine::pending`] is addressed to, the same
/// in every view. During the opening mulligans every seat is asked at once,
/// so it is `seat` itself while it is still deciding and nobody once it has
/// kept: each view names the one question its own seat can answer.
///
/// [`Engine::pending`]: baylee_engine::engine::Engine::pending
#[must_use]
pub fn awaiting_for<
    L: baylee_engine::state::CardLookup,
    D: baylee_engine::engine::LoopDetection,
>(
    engine: &baylee_engine::engine::Engine<L, D>,
    seat: PlayerId,
) -> Option<PlayerId> {
    let deciding = deciding(engine);
    if deciding.is_empty() {
        engine.decision_actor()
    } else {
        deciding.contains(seat).then_some(seat)
    }
}

/// Resource owner of this view's question. Simultaneous opening decisions
/// belong to each asked seat; afterwards the one global question may be
/// answered by a different player controlling its resource owner.
#[must_use]
pub fn decision_player_for<
    L: baylee_engine::state::CardLookup,
    D: baylee_engine::engine::LoopDetection,
>(
    engine: &baylee_engine::engine::Engine<L, D>,
    seat: PlayerId,
) -> Option<PlayerId> {
    if deciding(engine).is_empty() {
        engine.pending().asked()
    } else {
        engine.pending_for(seat).and_then(Pending::asked)
    }
}

/// What a per-seat view needs that the [`GameState`] cannot supply.
///
/// Four facts live on the `Engine` and not in the state it hands out — who
/// the table is waiting for, who is still deciding a mulligan, whether this
/// seat's own standing order is withholding its priority, and what it owes
/// inside a payment window — so each of them has to be carried across. The
/// first three travelled as positional arguments until the fourth was
/// proposed, at which point `player_view` would have taken eight and stopped
/// compiling: clippy's `too_many_arguments` allows seven, and this workspace
/// builds with `-D warnings`.
///
/// A struct rather than an `#[allow]`, because the argument list had a
/// failure the limit is only a proxy for. Every call site passes these
/// positionally, and two `Option`s of different types can be swapped in
/// silence by a rebase; a field is set by **name** and cannot be. That is a
/// type where the convention was.
///
/// [`Default`] is derived for the tests, which are most of the call sites and
/// genuinely do not care about any of this. **Production callers build it
/// exhaustively** and must keep doing so: a `..Default::default()` tail turns
/// the next field added here into a silent `None` at every site carrying it,
/// compiling everywhere and read nowhere. `session.rs` and `harness.rs` are
/// the two that should go red when the next field arrives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeatContext<'a> {
    /// Who decides for whom right now, public to every seat (CR 724). Pass
    /// [`player_controls`].
    pub controls: &'a [baylee_view::PlayerControl],
    /// All privately inspected cards, including ineligible picks. Visible
    /// only to the current choice's resource player and controlling actor.
    pub inspected_cards: &'a [ObjectId],
    /// The resource owner of the current decision, even when another player answers.
    pub decision_player: Option<PlayerId>,
    /// Other players whose private information this viewer may inspect (CR 724.4).
    pub controlled_players: SeatSet,
    /// Libraries whose changed top must stay hidden until announcement ends (CR 401.5).
    pub library_reveal_blocked: SeatSet,
    /// The seat the table is waiting for, as this seat's view tells it. Pass
    /// [`awaiting_for`], which is per seat during the opening mulligans.
    pub awaiting: Option<PlayerId>,
    /// The seats still deciding their opening mulligan. Pass [`deciding`].
    pub deciding: SeatSet,
    /// Whether *this* seat's standing order is currently withholding its own
    /// priority. Pass `engine.automation(seat).hold.suppresses()`.
    pub held: bool,
    /// What the awaited seat owes inside a CR 605.3a payment window. Pass
    /// [`owed_payment`].
    pub owed: Option<ManaPayment>,
    /// How long the awaited seat has left to answer, in milliseconds. Pass
    /// [`Session::decision_remaining_ms`](crate::Session::decision_remaining_ms).
    ///
    /// The odd one out in this struct, and deliberately so. Its neighbours
    /// are read off the `Engine` by whoever builds the context;
    /// this one cannot be, because **this crate is forbidden a wall clock** —
    /// a session that timed itself would replay differently on every machine.
    /// So it is measured outside and handed in.
    ///
    /// That also makes it the one field here that must not reach a rules
    /// decision. A view sent to a socket carries it; a view built for an
    /// agent to answer from leaves it `None`, because elapsed machine time is
    /// not an authorized input to a decision and an agent that read it would
    /// play the same position differently on a slow machine. Same invariant
    /// as #87 and the same reason.
    pub decision_remaining_ms: Option<u32>,
    /// Per seat, in seat order, what its own per-ability policies answered
    /// for it since it last answered by hand (#234). Pass the host's window
    /// ([`Session`](crate::Session) keeps it), or `&[]`.
    ///
    /// The whole table rather than this seat's row, and the second odd one
    /// out: like `house_answered`, only the host knows it. The view picks the
    /// seat's own row, so no other seat's reaches it
    /// ([`PlayerView::policy_acts`]).
    pub policy_acts: &'a [Vec<PolicyAct>],
    /// The ballots of the vote in progress. Pass `engine.ballots()`. Public:
    /// every seat's view carries them all ([`PlayerView::ballots`]).
    pub ballots: &'a [baylee_engine::resolve::Ballot],
    /// Earlier APNAP choices held for simultaneous actions while later players
    /// decide (CR 101.4). Pass `&engine.held_choices()`. Public: every seat's
    /// view carries them all ([`PlayerView::held_choices`]).
    pub held_choices: &'a [baylee_engine::resolve::HeldChoice],
}

/// The vote in progress as a view tells it: every ballot, to every seat and
/// a spectator alike, since each was announced as it was cast (CR 608.2d).
#[must_use]
pub fn ballot_views(ballots: &[baylee_engine::resolve::Ballot]) -> Vec<baylee_view::Ballot> {
    ballots
        .iter()
        .map(|ballot| baylee_view::Ballot {
            voter: ballot.voter,
            choice: ballot.choice,
        })
        .collect()
}

/// Translates the engine's simultaneous-choice action into the wire enum.
#[must_use]
pub const fn choice_action_view(
    action: baylee_engine::event::ChosenAction,
) -> baylee_view::ChosenAction {
    use baylee_engine::event::ChosenAction as E;
    match action {
        E::Sacrifice => baylee_view::ChosenAction::Sacrifice,
        E::Discard => baylee_view::ChosenAction::Discard,
        E::Destroy => baylee_view::ChosenAction::Destroy,
        E::ReturnToHand => baylee_view::ChosenAction::ReturnToHand,
        E::ChangeControl => baylee_view::ChosenAction::ChangeControl,
    }
}

/// Earlier APNAP choices held for simultaneous actions, as every seat and
/// spectator may see them (CR 101.4b, CR 101.4d).
#[must_use]
pub fn held_choice_views(
    choices: &[baylee_engine::resolve::HeldChoice],
) -> Vec<baylee_view::HeldChoice> {
    choices
        .iter()
        .map(|choice| baylee_view::HeldChoice {
            player: choice.player,
            object: choice.object,
            action: choice_action_view(choice.action),
        })
        .collect()
}

/// This seat's own hand, which is the one hand a view spells out.
///
/// Lifted out of [`player_view`] only for its length; it is the same walk it
/// always was. Every *other* seat's hand is a count, and that asymmetry is
/// the point — see the crate docs on hidden information.
pub(crate) fn own_hand(state: &GameState, seat: PlayerId) -> Vec<HandObject> {
    hand_matching(state, seat, |_| true)
}

fn hand_matching(
    state: &GameState,
    seat: PlayerId,
    include: impl Fn(ObjectId) -> bool,
) -> Vec<HandObject> {
    state
        .zones
        .list(ZoneLocation::Hand(seat))
        .iter()
        .filter(|id| include(**id))
        .filter_map(|id| {
            let obj = state.object(*id)?;
            let card = obj.card?;
            let chars = obj.characteristics();
            Some(HandObject {
                id: *id,
                card: CardIdentity {
                    index: card.index,
                    print: card.print,
                    face: obj.face_index,
                },
                name: split_name(state, obj)
                    .unwrap_or_else(|| state.names.get(chars.name).to_string()),
                mana_value: chars.mana_value(),
                colors: chars.colors,
                types: chars.types,
                commander: is_commander(state, *id),
            })
        })
        .collect()
}

/// The combat in progress, public to every seat: who attacks whom, who
/// blocks what, and which attackers are banded (CR 702.22c).
fn combat_view(state: &GameState) -> CombatView {
    CombatView {
        attackers: state
            .combat
            .attackers()
            .iter()
            .map(|a| AttackerView {
                creature: a.creature,
                defending: a.defending,
                blocked: a.blocked,
            })
            .collect(),
        blockers: state
            .combat
            .blockers
            .iter()
            .map(|b| BlockerView {
                blocker: b.blocker,
                attacker: b.attacker,
            })
            .collect(),
        bands: state.combat.bands(),
    }
}

/// Derive permission from published facts only. Seats that have left
/// still occupy a place, even when nobody knows which one.
pub(crate) fn team_table(state: &GameState) -> Option<baylee_view::TeamTable> {
    let settings = state.hidden_teams()?;
    let mut table = baylee_view::TeamTable {
        top_cards: settings.top_cards,
        ..Default::default()
    };
    table.sizes[..settings.sizes.len()].copy_from_slice(&settings.sizes);
    let mut open = table.sizes;
    for seat in &state.players {
        if let Some(team) = state.revealed_team(seat.id) {
            table.revealed[usize::from(seat.id.get())] = Some(team);
            open[usize::from(team - 1)] -= 1;
        }
    }
    if state.game_end.is_none() {
        let mut available = (1_u8..)
            .zip(open)
            .filter_map(|(team, n)| (n > 0).then_some(team));
        let only = available.next().filter(|_| available.next().is_none());
        let sharing = |p| table.team(p).or(only);
        let mut permissions = [baylee_core::ids::SeatSet::new(); 8];
        for player in state.players.iter().filter(|p| !p.has_lost()) {
            if let Some(team) = sharing(player.id) {
                permissions[usize::from(player.id.get())] = state
                    .players
                    .iter()
                    .filter(|p| !p.has_lost() && p.id != player.id && sharing(p.id) == Some(team))
                    .map(|p| p.id)
                    .collect();
            }
        }
        table.sharing = permissions;
    }
    Some(table)
}

/// The same public information goes to players, spectators and records.
pub(crate) fn table_facts(state: &GameState) -> Option<baylee_view::TableFacts> {
    use baylee_core::preset::GameType;
    if !state.has_variant() {
        return None;
    }
    let roles = state.traitor_table();
    let archenemy = state.archenemy().map(|boss| baylee_view::ArchenemyTable {
        boss,
        active_members: state.turn_members(state.turn.active).collect(),
        primary: state.turn.active,
        ally_primary: state
            .players
            .iter()
            .find(|p| p.id != boss && !p.has_lost())
            .map(|p| p.id),
    });
    let emperor = state
        .emperor_drawn()
        .map(|drawn| baylee_view::EmperorTable {
            limited: state.limits_range(),
            choosing_defender: state.choosing_defender(),
            reach: [0, 1, 2, 3, 4, 5].map(|i| {
                let seat = PlayerId::new(i);
                state
                    .players
                    .iter()
                    .filter(|s| {
                        !state.has_left(seat) && !state.has_left(s.id) && state.in_range(seat, s.id)
                    })
                    .map(|s| s.id)
                    .collect()
            }),
            adjacent: [0, 1, 2, 3, 4, 5].map(|i| state.defender_candidates(PlayerId::new(i))),
            defender: state.selected_defender(),
            drawn,
        });
    let winner = state.game_end.and_then(|end| end.winner);
    Some(baylee_view::TableFacts {
        division: team_table(state),
        archenemy,
        game_type: if archenemy.is_some() {
            GameType::Archenemy
        } else if emperor.is_some() {
            GameType::Emperor
        } else if state.hidden_teams().is_some() {
            GameType::HiddenTeams
        } else if roles.is_some() {
            GameType::Traitor
        } else {
            GameType::Star
        },
        roles,
        winners: state
            .players
            .iter()
            .filter(|s| winner.is_some_and(|v| v.includes(s.id, s.team)))
            .map(|s| s.id)
            .collect(),
        final_traitor: state.final_traitor(),
        emperor,
    })
}

/// Builds the hidden-information-filtered view of `state` for `seat`.
///
/// `ctx` carries the facts that are on the `Engine` rather than in the
/// state; see [`SeatContext`].
///
/// `house_answered` is per seat, in seat order: who answered that seat's most
/// recent decision in its place ([`SeatView::house_answered`]). It is neither
/// state nor on the `Engine`; only the host knows who produced an answer, so
/// a host passes what it recorded and anything else passes `&[]`. A seat the
/// slice does not reach reads `None`.
///
/// `pending` is the outstanding choice, and it is here for one reason:
/// [`PlayerView::looking_at`]. A tutor, a scry and a revealed hand all ask a
/// seat about objects that are in no zone the view carries, so the choice
/// itself is what decides which hidden objects this seat may see. Pass `None`
/// and the view is exactly what it was before — nothing else reads it.
#[must_use]
pub fn player_view(
    state: &GameState,
    seat: PlayerId,
    seq: u64,
    pending: Option<&Pending>,
    ctx: &SeatContext,
    house_answered: &[Option<HouseAnswer>],
) -> PlayerView {
    let mut references = None;
    let board = ViewBoard::new(state);
    // Whose timing the view tells: the player this seat is deciding for, a
    // controlled player under Mindslaver (CR 724.5), else the seat's own.
    let decider = if ctx.awaiting == Some(seat) {
        ctx.decision_player.unwrap_or(seat)
    } else {
        seat
    };
    PlayerView {
        table: table_facts(state),
        my_role: state.own_role(seat),
        decision_player: ctx.decision_player,
        controlled_hands: ctx
            .controlled_players
            .iter()
            .map(|player| baylee_view::SharedHand {
                public: false,
                player,
                cards: own_hand(state, player),
            })
            .collect(),
        seq,
        seat,
        turn: state.turn.number,
        phase: phase(state.turn.phase),
        step: step(state.turn.step),
        active: state.turn.active,
        active_partner: state.other_head(state.turn.active),
        awaiting: ctx.awaiting,
        deciding: ctx.deciding,
        decision_remaining_ms: ctx.decision_remaining_ms,
        clocks: Vec::new(),
        lost: Vec::new(),
        priority_held: ctx.held,
        policy_acts: ctx
            .policy_acts
            .get(seat.get() as usize)
            .cloned()
            .unwrap_or_default(),
        owed: ctx.owed,
        monarch: state.monarch,
        initiative: state.initiative,
        day_night: state.day_night.map(day_night),
        seats: seat_views(state, house_answered),
        hand: own_hand(state, seat),
        // Rules-revealed hands are public, including to agents. Optional
        // teammate sharing is added separately on the socket path.
        shared_hands: revealed_hands(state, Some(seat)),
        hand_shared_with: SeatSet::new(),
        hand_requests: SeatSet::new(),
        hand_requested: SeatSet::new(),
        battlefield: zone(
            &board,
            ZoneLocation::Battlefield,
            seat,
            ctx.controlled_players,
        ),
        stack: zone(&board, ZoneLocation::Stack, seat, ctx.controlled_players),
        graveyards: per_seat_zone(
            &board,
            ZoneLocation::Graveyard,
            seat,
            ctx.controlled_players,
        ),
        exile: per_seat_zone(&board, ZoneLocation::Exile, seat, ctx.controlled_players),
        command: per_seat_zone(&board, ZoneLocation::Command, seat, ctx.controlled_players),
        combat: combat_view(state),
        ballots: ballot_views(ctx.ballots),
        held_choices: held_choice_views(ctx.held_choices),
        looking_at: looking_at(&board, seat, pending, ctx),
        trigger_order: Vec::new(),
        damage_sources: damage_sources(state, seat, pending, ctx, &mut references),
        target_objects: target_objects(state, seat, pending, ctx, &mut references),
        library_tops: state
            .players
            .iter()
            .filter(|p| {
                baylee_engine::casting::library_top_visible_to(state, seat, p.id)
                    && !ctx.library_reveal_blocked.contains(p.id)
            })
            .filter_map(|p| state.zones.list(ZoneLocation::Library(p.id)).last())
            .filter_map(|id| public_object(&board, *id, seat))
            .collect(),
        // The same question `casting::timing_allows` asks before it refuses a
        // spell, asked once per view so the seat can be told before it spends
        // anything. It is the effect's *source* that travels, not a flag: the
        // client owes the player the card to point at.
        targeting: None,
        casting: None,
        announced_cast: None,
        announced_x: None,
        sorcery_lock: sorcery_lock(state, decider),
        sorceries_have_flash: sorceries_have_flash(state, decider),
        flash_types: flash_types(state, decider),
        controls: ctx.controls.to_vec(),
        foreign_targets: state
            .zones
            .list(ZoneLocation::Stack)
            .iter()
            .copied()
            .filter(|&id| state.targets_chosen_by_another(id))
            .collect(),
        divided: divisions(state),
    }
}

/// How each spell or ability on the stack divides its damage, as announced
/// (CR 601.2d, 603.3d): public, so every seat and spectator is told it
/// ([`PlayerView::divided`]). The engine keeps a division by its stack
/// object and names the targets by the handles a stack object's `targets`
/// read; an entry for an object no longer on the stack is not told.
pub(crate) fn divisions(state: &GameState) -> Vec<baylee_view::Division> {
    if state.divided.is_empty() {
        return Vec::new();
    }
    // An arena lookup per entry, not a scan of the stack: the cost stays
    // linear in the divisions however tall the stack grows.
    state
        .divided
        .iter()
        .filter(|(object, _)| state.object(*object).is_some_and(|o| o.zone == Zone::Stack))
        .map(|(object, shares)| baylee_view::Division {
            object: *object,
            shares: shares.clone(),
        })
        .collect()
}

/// The permanent whose effect makes `seat` cast spells only as sorceries
/// (`Modifier::OpponentsCastAsSorcery`), if there is one.
fn sorcery_lock(state: &GameState, seat: PlayerId) -> Option<ObjectId> {
    if !state.effects.may_change_cast_timing_or_lock() {
        return None;
    }
    state
        .effects
        .iter()
        .find(|fx| {
            matches!(
                fx.modifier,
                baylee_cards_dsl::Modifier::OpponentsCastAsSorcery
            ) && state.is_opponent(fx.controller, seat)
        })
        .and_then(|fx| fx.source)
}

/// The card types `seat` may cast as though they had flash by an effect it
/// controls (`Modifier::SpellsHaveFlash`: Alchemist's Refuge, Leyline of
/// Anticipation, Vivien, Champion of the Wilds), the same reading
/// `casting::timing_allows` makes. `None` there is every spell, so every
/// card type here.
fn flash_types(state: &GameState, seat: PlayerId) -> baylee_core::types::TypeSet {
    use baylee_core::types::TypeSet;
    if !state.effects.may_change_cast_timing_or_lock() {
        return TypeSet::EMPTY;
    }
    state
        .effects
        .iter()
        .filter(|fx| fx.controller == seat)
        .fold(TypeSet::EMPTY, |types, fx| match fx.modifier {
            baylee_cards_dsl::Modifier::SpellsHaveFlash(None) => TypeSet::CARD_TYPES
                .iter()
                .fold(types, |all, one| all.union(*one)),
            baylee_cards_dsl::Modifier::SpellsHaveFlash(Some(mask)) => types.union(mask),
            _ => types,
        })
}

/// Every seat's public numbers, alike in every view and the spectator's.
fn seat_views(state: &GameState, house_answered: &[Option<HouseAnswer>]) -> Vec<SeatView> {
    state
        .players
        .iter()
        .map(|p| SeatView {
            player: p.id,
            life: p.life,
            poison: p.poison,
            energy: p.energy,
            rad: p.rad,
            experience: p.experience,
            named_counters: p
                .named_counters
                .iter()
                .map(|(&id, &count)| baylee_view::CounterEntry {
                    kind: counter(baylee_cards_dsl::CounterKind::Custom(id)),
                    count,
                })
                .collect(),
            ring_temptations: p.ring_temptations,
            ring_bearer: p.ring_bearer,
            dungeons_completed: p.dungeons_completed,
            speed: p.speed,
            hand_count: state.zones.list(ZoneLocation::Hand(p.id)).len() as u32,
            no_max_hand_size: state.no_max_hand_size(p.id),
            library_count: state.zones.list(ZoneLocation::Library(p.id)).len() as u32,
            graveyard_count: state.zones.list(ZoneLocation::Graveyard(p.id)).len() as u32,
            loss: p.loss.map(loss_cause),
            house_answered: house_answered.get(p.id.get() as usize).copied().flatten(),
            mana_pool: mana_pool(state, p.id),
            commanders: state
                .commanders
                .get(p.id.get() as usize)
                .map_or_else(Vec::new, |list| {
                    list.iter().map(|c| commander_view(state, c)).collect()
                }),
            commander_damage: p
                .commander_damage
                .iter()
                .map(|&(source, amount)| CommanderDamage { source, amount })
                .collect(),
        })
        .collect()
}

/// The viewer a spectator's objects are built for: no seat at all.
///
/// Above [`SeatSet::MAX_SEAT`], so no [`SeatSet`] holds it and no player's
/// id equals it (`spectator_is_no_seat`). It enters exactly one place,
/// [`spectator_view`]'s zones, where a face-down object is known only to a
/// viewer that controls it; nobody controls anything as this id.
pub const SPECTATOR: PlayerId = PlayerId::new(u8::MAX);

/// The table as a spectator sees it (`docs/protocol/watching.md`
/// §"Spectators (protocol 26)").
///
/// Its own builder rather than [`player_view`] for some seat: the type has
/// no field a private hand, a question or a looked-at card could travel in, and
/// nothing here asks which seat is looking except the public-object walk,
/// which is asked for [`SPECTATOR`], a viewer who controls nothing and is in
/// no set. `awaiting` is the seat every other seat is told the table waits
/// for, and `library_reveal_blocked` holds a top back as it does for seats.
/// `ballots` is the vote in progress (`engine.ballots()`), public to a
/// spectator as to every seat.
#[must_use]
pub fn spectator_view(
    state: &GameState,
    seq: u64,
    awaiting: Option<PlayerId>,
    deciding: SeatSet,
    library_reveal_blocked: SeatSet,
    house_answered: &[Option<HouseAnswer>],
    ballots: &[baylee_engine::resolve::Ballot],
) -> baylee_view::SpectatorView {
    let nobody = SeatSet::new();
    let mut references = None;
    let board = ViewBoard::new(state);
    baylee_view::SpectatorView {
        table: table_facts(state),
        seq,
        turn: state.turn.number,
        phase: phase(state.turn.phase),
        step: step(state.turn.step),
        active: state.turn.active,
        active_partner: state.other_head(state.turn.active),
        awaiting,
        deciding,
        monarch: state.monarch,
        initiative: state.initiative,
        day_night: state.day_night.map(day_night),
        seats: seat_views(state, house_answered),
        battlefield: zone(&board, ZoneLocation::Battlefield, SPECTATOR, nobody),
        stack: zone(&board, ZoneLocation::Stack, SPECTATOR, nobody),
        graveyards: per_seat_zone(&board, ZoneLocation::Graveyard, SPECTATOR, nobody),
        exile: per_seat_zone(&board, ZoneLocation::Exile, SPECTATOR, nobody),
        command: per_seat_zone(&board, ZoneLocation::Command, SPECTATOR, nobody),
        combat: combat_view(state),
        revealed_hands: revealed_hands(state, None),
        ballots: ballot_views(ballots),
        // What only the engine knows; `Session::spectator_view` fills it in.
        held_choices: Vec::new(),
        controls: Vec::new(),
        target_objects: target_objects(
            state,
            SPECTATOR,
            None,
            &SeatContext::default(),
            &mut references,
        ),
        divided: divisions(state),
        library_tops: state
            .players
            .iter()
            .filter(|p| state.library_top_revealed(p.id) && !library_reveal_blocked.contains(p.id))
            .filter_map(|p| state.zones.list(ZoneLocation::Library(p.id)).last())
            .filter_map(|id| public_object(&board, *id, SPECTATOR))
            .collect(),
    }
}

/// Public continuous information, not a one-time reveal or a sharing setting.
fn revealed_hands(state: &GameState, exclude: Option<PlayerId>) -> Vec<baylee_view::SharedHand> {
    let whole_hands = state.hands_revealed();
    state
        .players
        .iter()
        .filter(|player| Some(player.id) != exclude && !state.has_left(player.id))
        .filter_map(|player| {
            let cards = hand_matching(state, player.id, |id| {
                whole_hands || state.hand_card_revealed(id)
            });
            (whole_hands || !cards.is_empty()).then_some(baylee_view::SharedHand {
                public: true,
                player: player.id,
                cards,
            })
        })
        .collect()
}

/// Adds full-hand permission without letting an individual public card mask it.
pub(crate) fn show_whole_hand(state: &GameState, view: &mut PlayerView, owner: PlayerId) {
    let hand = baylee_view::SharedHand {
        public: state.hand_revealed(owner),
        player: owner,
        cards: own_hand(state, owner),
    };
    if let Some(existing) = view.shared_hands.iter_mut().find(|h| h.player == owner) {
        *existing = hand;
    } else {
        view.shared_hands.push(hand);
    }
}

/// Adds a one-time snapshot of `owner`'s hand (`shown_ids`, sorted), showing
/// only those cards from the snapshot that are still in `owner`'s hand right
/// now (along with any publicly revealed cards in `owner`'s hand).
pub(crate) fn show_hand_snapshot(
    state: &GameState,
    view: &mut PlayerView,
    owner: PlayerId,
    shown_ids: &[ObjectId],
) {
    if state.hand_revealed(owner) {
        show_whole_hand(state, view, owner);
        return;
    }
    let cards = hand_matching(state, owner, |id| {
        state.hand_card_revealed(id) || shown_ids.binary_search(&id).is_ok()
    });
    if cards.is_empty() {
        return;
    }
    let hand = baylee_view::SharedHand {
        public: false,
        player: owner,
        cards,
    };
    if let Some(existing) = view.shared_hands.iter_mut().find(|h| h.player == owner) {
        *existing = hand;
    } else {
        view.shared_hands.push(hand);
    }
}

/// Teferi, Time Raveler's +1 for `seat`: its sorceries may be cast as though
/// they had flash. The same reading `casting::timing_allows` makes, an
/// effect the seat controls; an opponent's +1 is not this seat's.
fn sorceries_have_flash(state: &GameState, seat: PlayerId) -> bool {
    state.effects.may_change_cast_timing_or_lock()
        && state.effects.iter().any(|fx| {
            matches!(fx.modifier, baylee_cards_dsl::Modifier::SorceriesHaveFlash)
                && fx.controller == seat
        })
}

/// Reads the house rules' spelling of *no limit* into the view's.
///
/// `HouseRules` says it with zero and the view says it with `None`, and the
/// translation belongs here rather than at each reader: zero drawn on a seat
/// sheet is a table with no time at all, which is the opposite of what it
/// means.
const fn no_limit_is_none(secs: u32) -> Option<u32> {
    if secs == 0 { None } else { Some(secs) }
}

/// Builds the once-per-game static payload a client needs before it can render
/// anything: who sits where, and the print table its images are keyed by.
///
/// `shown` decides, entry by entry, whether this seat has earned the printing.
/// The table is shared by the whole game and deduplicated per card, so a seat
/// handed all of it would be handed the union of every deck at the table. An
/// entry the seat has not earned is `None` rather than absent: the index *is*
/// the [`PrintRef`](baylee_core::ids::PrintRef), and renumbering it would
/// change what every object in every view points at.
#[must_use]
pub fn game_static(
    game_id: String,
    your_seat: PlayerId,
    seats: Vec<baylee_view::SeatIdentity>,
    prints: &[baylee_core::preset::PrintInfo],
    shown: &[bool],
    house_rules: &baylee_core::preset::HouseRules,
) -> GameStatic {
    GameStatic {
        view_version: baylee_view::VIEW_VERSION,
        game_id,
        your_seat,
        seats,
        // A seat on the idle guard is shown no clock (owner, 02.12.2026).
        decision_secs: if house_rules.idle_guarded(your_seat.get()) {
            None
        } else {
            no_limit_is_none(house_rules.decision_timeout_secs)
        },
        reconnect_secs: no_limit_is_none(house_rules.reconnect_window_secs),
        table_seed: 0,
        prints: prints
            .iter()
            .enumerate()
            .map(|(i, p)| {
                shown
                    .get(i)
                    .copied()
                    .unwrap_or(false)
                    .then(|| print_entry(p))
            })
            .collect(),
    }
}

/// A printing as a client's print table holds it.
pub(crate) fn print_entry(p: &baylee_core::preset::PrintInfo) -> baylee_view::PrintEntry {
    baylee_view::PrintEntry {
        scryfall_id: p.scryfall_id.to_string(),
        lang: p.lang.clone(),
        finish: match p.finish {
            baylee_core::preset::Finish::Foil => baylee_view::Finish::Foil,
            baylee_core::preset::Finish::Etched => baylee_view::Finish::Etched,
            baylee_core::preset::Finish::Holographic => baylee_view::Finish::Holographic,
            baylee_core::preset::Finish::Glitter => baylee_view::Finish::Glitter,
            baylee_core::preset::Finish::Galaxy => baylee_view::Finish::Galaxy,
            baylee_core::preset::Finish::Normal => baylee_view::Finish::Normal,
        },
    }
}

/// The side a target question wants, read from the rules of the effect asking:
/// its selected mode's effects, or an Aura's statics on what it enchants. A clone
/// and the second of two target clauses have no side to read.
fn target_side(
    context: &baylee_engine::engine::DecisionContext<'_>,
) -> Option<baylee_core::types::TargetSide> {
    use baylee_engine::target_side::{aura_side, counted_side};
    if context.copying.is_some() || context.second_instance {
        return None;
    }
    if let [baylee_cards_dsl::Effect::AttachSelf { .. }] = context.effects {
        let printed = context.printed?;
        let def = baylee_cards::by_index(printed.card())?;
        let face = usize::from(printed.face());
        return def
            .faces
            .get(face)?
            .subtypes
            .contains(&baylee_core::generated::subtypes::enchantment::AURA)
            .then(|| aura_side(def.abilities_for_face(face)))
            .flatten();
    }
    // The nets read it, and those that play learned a pump by a number that is
    // not on the card as a question without a side.
    counted_side(context.effects, context.x)
}

/// What a trigger is about, if `seat` can see it now: it may have left for a
/// zone it cannot see, and then a row about it says whose it was and no more
/// (CR 400.2).
pub(crate) fn visible_event_object(
    state: &GameState,
    id: ObjectId,
    seat: PlayerId,
) -> Option<&GameObject> {
    state
        .object(id)
        .filter(|obj| zones::shown_elsewhere(obj, seat))
}

/// The triggers `seat` is being asked to order, in the order offered
/// ([`PlayerView::trigger_order`]). Only the seat that answers is told.
pub(crate) fn trigger_order<
    L: baylee_engine::state::CardLookup,
    D: baylee_engine::engine::LoopDetection,
>(
    engine: &baylee_engine::engine::Engine<L, D>,
    seat: PlayerId,
) -> Vec<baylee_view::OrderedTrigger> {
    if engine.decision_actor() != Some(seat) {
        return Vec::new();
    }
    let state = engine.state();
    let controlled = engine.controlled_players(seat);
    let read = |obj: &GameObject| {
        public_name(state, obj, zones::entitled_viewer(obj, seat, controlled)).to_string()
    };
    engine
        .queued_triggers()
        .into_iter()
        .map(|trigger| {
            let about = trigger
                .event_object
                .and_then(|id| visible_event_object(state, id, seat));
            baylee_view::OrderedTrigger {
                handle: trigger.handle,
                item: stack::ability_item(&trigger.list, trigger.loc),
                name: state.object(trigger.loc.source).map_or(trigger.name, read),
                twin: trigger.twin,
                about_object: about.map(|obj| obj.id),
                about_name: about.map(read),
                about_player: trigger.about_player,
                amount: trigger.amount,
                asks_targets: trigger.asks_targets,
                modal: trigger.modal,
            }
        })
        .collect()
}

/// Explains only the current chooser's decision; never another seat's hand.
pub(crate) fn targeting_context<
    L: baylee_engine::state::CardLookup,
    D: baylee_engine::engine::LoopDetection,
>(
    engine: &baylee_engine::engine::Engine<L, D>,
    seat: PlayerId,
) -> Option<baylee_view::TargetingContext> {
    if engine.decision_actor() != Some(seat)
        || !matches!(engine.pending(), Pending::ChooseTargets { .. })
    {
        return None;
    }
    let context = engine.decision_context();
    let id = context.source?;
    let state = engine.state();
    let object = state.object(id)?;
    let controlled = engine.controlled_players(seat);
    // The source as the seat's view shows it, or not at all where the view
    // does not (an opponent's hand, a library): its identity and its text
    // only where the seat may name it.
    let viewer = zones::entitled_viewer(object, seat, controlled);
    let cast = engine.cancellable_cast(seat) == Some(id) && zones::own_outside(object, seat);
    if !cast && !zones::shown_elsewhere(object, viewer) {
        return None;
    }
    let mut source = public_object(&ViewBoard::new(state), id, viewer)?;
    let named = cast || may_name(object, seat, controlled);
    match context.printed {
        Some(printed) if named && (cast || card_shown(state, printed.card(), seat, controlled)) => {
            source.rules = Some(rules_face(printed));
        }
        // The asking text is printed on a card the seat is not shown (the
        // grantor of a granted ability): no line of it.
        Some(_) => source.rules = None,
        None => {}
    }
    if let Some(token) = context
        .provenance
        .and_then(|origin| origin.origin)
        .and_then(baylee_engine::object::AbilityOrigin::token)
    {
        source.rules = None;
        source.token = Some(token.get() - 1)
            .filter(|&token| named && token_shown(state, token, seat, controlled));
    }
    let text = source.rules.and_then(|rules| {
        let face = usize::from(rules.face);
        let line = if let Some(mode) = context.mode {
            baylee_cards::lines::mode_line(rules.card, face, mode)
        } else if let Some(index) = context.ability_index {
            baylee_cards::lines::ability_line(rules.card, face, index).or_else(|| {
                if index != baylee_core::ids::AbilityRef::SYNTHETIC {
                    return None;
                }
                let text = baylee_cards::oracle::face(rules.card, face)?;
                let of = u8::try_from(baylee_core::oracle::sentence_count(text)).ok()?;
                if of == 1 {
                    return Some(baylee_cards::lines::AbilityLine { line: 0, of: 1 });
                }
                let mut matches = baylee_core::oracle::sentences(text)
                    .enumerate()
                    .filter(|(_, s)| {
                        let lower = s.to_ascii_lowercase();
                        lower.contains("when you do")
                            || (lower.contains("when a ") && lower.contains("this way"))
                            || (lower.contains("whenever ") && lower.contains("target"))
                    })
                    .filter_map(|(i, _)| u8::try_from(i).ok());
                let line = matches.next()?;
                matches
                    .next()
                    .is_none()
                    .then_some(baylee_cards::lines::AbilityLine { line, of })
            })
        } else {
            None
        }?;
        Some(baylee_view::StackText {
            face: rules.face,
            line: line.line,
            of: line.of,
        })
    });
    Some(baylee_view::TargetingContext {
        source,
        text,
        whole_spell: context.whole_spell,
        second: context.second_instance,
        batch_count: engine.target_batch_count(),
        side: target_side(&context),
    })
}

/// What `seat` is told its question is about ([`DecisionNote`]), or `None`
/// where the question explains itself or is not `seat`'s.
///
/// Only the seat that answers is told, and only of its own announcement or
/// a resolving object (`Engine::decision_note_for`). The note names which
/// card asks only where the seat may name the source ([`may_name`]: in a
/// zone its view shows, and not face down to it) and is shown every card
/// whose printed text the note points into ([`card_shown`]: the grantor of
/// a granted ability, the original of a copy). Otherwise the note keeps
/// the cast route, the X and the targets the seat has named itself, and
/// drops which card asks. So it tells the seat nothing its view does not.
///
/// [`DecisionNote`]: baylee_engine::engine::DecisionNote
pub fn decision_note<
    L: baylee_engine::state::CardLookup,
    D: baylee_engine::engine::LoopDetection,
>(
    engine: &baylee_engine::engine::Engine<L, D>,
    seat: PlayerId,
) -> Option<baylee_engine::engine::DecisionNote> {
    let note = engine.decision_note_for(seat)?;
    let note = as_shown(note, engine.state(), seat, engine.controlled_players(seat));
    (!note.is_empty()).then_some(note)
}

/// `note` as `seat` may be told it: whole where it may name the source and
/// is shown every card and token the note points into, and otherwise
/// without the asking card's identity.
fn as_shown(
    note: baylee_engine::engine::DecisionNote,
    state: &GameState,
    seat: PlayerId,
    controlled: baylee_core::ids::SeatSet,
) -> baylee_engine::engine::DecisionNote {
    let note = baylee_engine::engine::DecisionNote {
        tokens_instead: note
            .tokens_instead
            .map(|tokens| tokens.naming_only(|card| card_shown(state, card, seat, controlled))),
        ..note
    };
    let named = note
        .source
        .and_then(|id| state.object(id))
        .is_some_and(|object| may_name(object, seat, controlled))
        && note
            .printed
            .is_none_or(|(card, _)| card_shown(state, card, seat, controlled))
        && note
            .copy_mods
            .is_none_or(|(card, _, _)| card_shown(state, card, seat, controlled))
        && note
            .token
            .is_none_or(|token| token_shown(state, token, seat, controlled));
    if named { note } else { note.without_identity() }
}

/// Whether `seat` may be told which card `object` is: it lies in a zone the
/// seat's view shows, read as the player entitled to look for it (a player
/// the seat controls lends it their hand, CR 724.4), and it is not face
/// down to that player (CR 708.5). [`may_know_card`] alone answers only the
/// second: a card in an opponent's hand is face up.
fn may_name(object: &GameObject, seat: PlayerId, controlled: baylee_core::ids::SeatSet) -> bool {
    let viewer = zones::entitled_viewer(object, seat, controlled);
    zones::shown_elsewhere(object, viewer) && may_know_card(object, viewer)
}

/// Whether `seat` is shown a card printed as `card`: some object it may
/// name ([`may_name`]) is that card or carries its printed rules (a copy).
/// The text of a granted or copied ability is printed on another card than
/// the one that asks, and a note or a targeting context points into it only
/// where this holds.
fn card_shown(
    state: &GameState,
    card: baylee_core::ids::CardIndex,
    seat: PlayerId,
    controlled: baylee_core::ids::SeatSet,
) -> bool {
    state.arena.iter().any(|(_, object)| {
        (object.card.is_some_and(|printing| printing.index == card)
            || object
                .printed_face()
                .is_some_and(|face| face.card() == card))
            && may_name(object, seat, controlled)
    })
}

/// Whether `seat` is shown a token made from registry token `token` (the
/// numbering of [`baylee_view::PublicObject::token`]), as [`card_shown`]
/// for a card.
fn token_shown(
    state: &GameState,
    token: u16,
    seat: PlayerId,
    controlled: baylee_core::ids::SeatSet,
) -> bool {
    state.arena.iter().any(|(_, object)| {
        state
            .merged_top(object)
            .active_token()
            .map(baylee_cards::tokens::token_id)
            == Some(token)
            && may_name(object, seat, controlled)
    })
}

#[cfg(test)]
mod tests;
