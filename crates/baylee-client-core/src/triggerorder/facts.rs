//! What a trigger will do, read off the ability the card compiled to: the
//! same script the engine runs, so no translation and no printing can make
//! it say something else, and nothing here reads anybody's hidden cards.
//!
//! The reading is deliberately partial. It knows the verbs that decide an
//! order, says nothing about the rest, and a rule with nothing to go on
//! leaves two triggers as they came. `pool_tests` keeps count of how much of
//! the pool it reads, so that a new verb going unread shows up as a number.

use baylee_cards::dsl::{
    AbilityDef, Filter, Trigger,
    effect::{Amount, Effect, PlayerRel, TargetSpec},
};
use baylee_cards_dsl::static_ability::ReplacementRule;
use baylee_core::ids::PlayerId;

use super::TriggerKey;

/// A change to one player's totals that is certain, if the trigger resolves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Change {
    /// Whose.
    pub who: PlayerId,
    /// What changes.
    pub what: Total,
}

/// What a [`Change`] does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Total {
    /// Life gained or lost, damage included.
    Life(i32),
    /// Poison counters.
    Poison(u32),
    /// Cards drawn: a library drawn past its end loses the game.
    Draws(u32),
    /// The player loses the game.
    Loses,
    /// The player wins the game.
    Wins,
}

/// Kinds of thing a trigger does, as a set.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Deeds(u16);

impl Deeds {
    /// Draws cards for the player.
    pub const DRAWS: Self = Self(1 << 0);
    /// Looks at or sorts the top of the library.
    pub const LOOKS: Self = Self(1 << 1);
    /// Shuffles the library.
    pub const SHUFFLES: Self = Self(1 << 2);
    /// Finds a card.
    pub const SEARCHES: Self = Self(1 << 3);
    /// Shows the player more: a card, a library's top, a search.
    pub const INFORMS: Self = Self(Self::DRAWS.0 | Self::LOOKS.0 | Self::SEARCHES.0);
    /// Asks the player something as it resolves.
    pub const ASKS: Self = Self(1 << 4);
    /// Takes something off the battlefield or out of a fight.
    pub const REMOVES: Self = Self(1 << 5);
    /// Makes a permanent bigger or better.
    pub const PUMPS: Self = Self(1 << 6);
    /// Takes its own source away.
    pub const LEAVES: Self = Self(1 << 7);
    /// Lets the player decline it as it resolves.
    pub const MAY: Self = Self(1 << 11);
    /// Costs an opponent life or poisons them.
    pub const HURTS_OPPONENT: Self = Self(1 << 8);
    /// Costs the player life.
    pub const HURTS_ME: Self = Self(1 << 9);
    /// Gains the player life.
    pub const HEALS_ME: Self = Self(1 << 10);

    /// Whether any of `other` is in this set.
    #[must_use]
    pub const fn has(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    const fn add(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

/// Things one trigger can make and another can count, as a set.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Stuff(u16);

impl Stuff {
    /// Counters on some other permanent.
    pub const COUNTERS: Self = Self(1 << 0);
    /// Permanents on the battlefield.
    pub const BOARD: Self = Self(1 << 1);
    /// Cards in a graveyard.
    pub const GRAVEYARD: Self = Self(1 << 2);
    /// Cards in hand.
    pub const HAND: Self = Self(1 << 3);
    /// The player's life total.
    pub const LIFE: Self = Self(1 << 4);
    /// Mana in the pool.
    pub const MANA: Self = Self(1 << 5);
    /// A creature's power.
    pub const POWER: Self = Self(1 << 6);
    /// What can be met across the table, whatever the sources.
    pub const ANYWHERE: Self = Self(
        Self::COUNTERS.0
            | Self::BOARD.0
            | Self::GRAVEYARD.0
            | Self::HAND.0
            | Self::LIFE.0
            | Self::MANA.0
            | Self::POWER.0,
    );
    /// Counters on the trigger's own source: met only by that source's others.
    pub const OWN_COUNTERS: Self = Self(1 << 7);

    /// Whether this makes something `reads` counts, within `scope`.
    #[must_use]
    pub const fn meets(self, reads: Self, scope: Self) -> bool {
        self.0 & reads.0 & scope.0 != 0
    }

    const fn add(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

/// What a trigger will do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// What is certain to happen to players' totals, in the order it happens.
    pub changes: Vec<Change>,
    /// What kind of thing it does, certain or not.
    pub deeds: Deeds,
    /// What it brings into being, for a later trigger to count.
    pub makes: Stuff,
    /// What it counts as it resolves.
    pub reads: Stuff,
}

impl Facts {
    /// Whether this says anything at all.
    #[must_use]
    pub fn known(&self) -> bool {
        *self != Self::default()
    }

    /// Adds what these followers do when this sets them off, and what those
    /// set off in turn, so a trigger is placed for all it brings about. What
    /// a follower does is never certain: its filter may not match, so it adds
    /// no [`Change`], and the game's end is claimed without it.
    #[must_use]
    pub fn with_followers(mut self, followers: &[Follower]) -> Self {
        for _ in followers {
            let before = (self.deeds, self.makes);
            for follower in followers {
                if follower.is_woken_by(&self) {
                    self.deeds.add(follower.facts.deeds);
                    self.makes.add(follower.facts.makes);
                }
            }
            if before == (self.deeds, self.makes) {
                break;
            }
        }
        self
    }
}

/// A trigger of a permanent on the battlefield that a waiting trigger would
/// set off: its effects go on the stack above whatever waits below, so where
/// the waiting trigger stands is where they happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Follower {
    /// What sets it off.
    wakes: Stuff,
    /// What it then does.
    facts: Facts,
}

impl Follower {
    /// Whether what a trigger does would set this one off.
    #[must_use]
    pub const fn is_woken_by(&self, facts: &Facts) -> bool {
        facts.makes.meets(self.wakes, Stuff::ANYWHERE)
    }
}

/// The follower this ability is, when something a trigger makes wakes it.
#[must_use]
pub fn follower(ability: &AbilityDef, reading: &Reading<'_>) -> Option<Follower> {
    let AbilityDef::Triggered { trigger, .. } = ability else {
        return None;
    };
    // An ability of two events ("whenever this creature enters or attacks") is
    // woken by each of them that a trigger can bring about.
    let mut wakes = Stuff::default();
    for event in trigger.events() {
        wakes.add(match event {
            Trigger::EntersBattlefield(_)
            | Trigger::EntersBattlefieldFromGraveyardOrCast(_)
            | Trigger::EntersFrom { .. } => Stuff::BOARD,
            Trigger::Draws(PlayerRel::You) => Stuff::HAND,
            Trigger::GainsLife(PlayerRel::You)
            | Trigger::LifeFirstTimeEachTurn {
                who: PlayerRel::You,
                loses: false,
            } => Stuff::LIFE,
            Trigger::CountersPlaced { .. }
            | Trigger::CountersPut { .. }
            | Trigger::EachCounterPut { .. }
            | Trigger::CountersPutTogether { .. } => Stuff::COUNTERS,
            // A card's own way there is told in the graveyard, not from here.
            Trigger::PutIntoGraveyard { filter, .. } if !matches!(filter, Filter::This) => {
                Stuff::GRAVEYARD
            }
            _ => Stuff::default(),
        });
    }
    if wakes == Stuff::default() {
        return None;
    }
    let facts = of_ability(ability, reading);
    facts.known().then_some(Follower { wakes, facts })
}

/// Who is who, for this one trigger.
#[derive(Clone, Copy, Debug)]
pub struct Reading<'a> {
    /// The trigger's controller, the player being asked.
    pub me: PlayerId,
    /// That player's side, still in the game: a team, and the player on it.
    /// Empty where there is none.
    pub allies: &'a [PlayerId],
    /// That player's opponents still in the game.
    pub opponents: &'a [PlayerId],
    /// The player its event names ("that land's controller").
    pub event_player: Option<PlayerId>,
    /// The amount its event carried ("that much").
    pub event_amount: Option<u32>,
}

/// Whom a damaging effect strikes, before any target is chosen: the question
/// comes first (CR 603.3b, 603.3d).
enum Struck {
    /// These players.
    Players(Vec<PlayerId>),
    /// A player or something else, whichever the target turns out to be.
    Open,
    /// A permanent.
    Object,
}

impl Reading<'_> {
    /// The players a relation names, when this trigger can say which.
    pub(super) fn players(&self, relation: PlayerRel) -> Vec<PlayerId> {
        let friends = self.allies.iter().filter(|ally| **ally != self.me);
        let others = friends.chain(self.opponents).copied();
        match relation {
            PlayerRel::You => vec![self.me],
            // The engine reads an unspecific opponent as all of them.
            PlayerRel::Opponent | PlayerRel::EachOpponent => self.opponents.to_vec(),
            PlayerRel::EachOtherPlayer => others.collect(),
            PlayerRel::EachPlayer => std::iter::once(self.me).chain(others).collect(),
            PlayerRel::ControllerOfEvent => self.event_player.into_iter().collect(),
            _ => Vec::new(),
        }
    }

    /// The one opponent, where there is only one to mean.
    fn only_opponent(&self) -> Vec<PlayerId> {
        match self.opponents {
            [only] => vec![*only],
            _ => Vec::new(),
        }
    }

    /// Whom a target strikes.
    fn struck(&self, target: TargetSpec) -> Struck {
        match target {
            TargetSpec::Player(relation) => Struck::Players(self.players(relation)),
            TargetSpec::AnyOpponent => Struck::Players(self.only_opponent()),
            TargetSpec::AnyPlayer
            | TargetSpec::PlayerWho(_)
            | TargetSpec::AnyTarget
            | TargetSpec::OpponentOrObject(_)
            | TargetSpec::PlayerOrObject(_) => Struck::Open,
            _ => Struck::Object,
        }
    }

    /// A number the trigger is sure of: printed, or the event's "that much".
    pub(super) const fn fixed(&self, amount: Amount) -> Option<u32> {
        match amount {
            Amount::Fixed(value) => Some(value),
            Amount::EventAmount => self.event_amount,
            _ => None,
        }
    }
}

/// The compiled ability a key names.
#[must_use]
pub fn ability(key: TriggerKey) -> Option<&'static AbilityDef> {
    match key {
        TriggerKey::Card(ability) => baylee_cards::by_index(ability.card)?
            .abilities
            .get(usize::try_from(ability.index).ok()?),
        TriggerKey::Token { token, index } => baylee_cards::tokens::by_token_id(token)?
            .abilities
            .get(usize::try_from(index).ok()?),
    }
}

/// What this ability will do, for this player.
#[must_use]
pub fn of_ability(ability: &AbilityDef, reading: &Reading<'_>) -> Facts {
    let mut facts = Facts::default();
    match ability {
        AbilityDef::Triggered { effects, .. } => read_list(effects, true, reading, &mut facts),
        // The modes are chosen as it goes on the stack, so nothing is certain.
        AbilityDef::ModalTriggered { modes, .. } => {
            for mode in *modes {
                read_list(mode.effects, false, reading, &mut facts);
            }
        }
        _ => {}
    }
    facts
}

/// Whether something is still decided as this ability resolves or goes on the
/// stack: a yes, a target, a mode, a payment, or its own "if" asked again
/// (CR 603.4). What [`of_ability`] lists for it then may not be all.
#[must_use]
pub fn leaves_open(ability: &AbilityDef, reading: &Reading<'_>) -> bool {
    match ability {
        AbilityDef::Triggered {
            targets, condition, ..
        } => {
            targets.is_some()
                || condition.is_some()
                || of_ability(ability, reading).deeds.has(Deeds::ASKS)
        }
        AbilityDef::ModalTriggered { .. } => true,
        _ => false,
    }
}

/// Whether [`of_ability`] says all this ability does: it only moves totals,
/// by numbers that are fixed, for players it names.
#[must_use]
pub fn says_it_all(ability: &AbilityDef, reading: &Reading<'_>) -> bool {
    let AbilityDef::Triggered { effects, .. } = ability else {
        return false;
    };
    !effects.is_empty() && !leaves_open(ability, reading) && only_totals(effects, reading)
}

fn only_totals(effects: &[Effect], reading: &Reading<'_>) -> bool {
    let named = |amount: Amount, who: PlayerRel| {
        reading.fixed(amount).is_some() && !reading.players(who).is_empty()
    };
    effects.iter().all(|effect| match *effect {
        Effect::GainLife { amount } | Effect::DrawCards { amount } => {
            reading.fixed(amount).is_some()
        }
        Effect::GainLifeFor { amount, who }
        | Effect::DrawCardsFor { amount, who }
        | Effect::Poison { amount, who } => named(amount, who),
        Effect::LoseLife { amount, target } => named(amount, target),
        Effect::DealDamage { amount, target } | Effect::GrantorDealsDamage { amount, target } => {
            reading.fixed(amount).is_some()
                && matches!(reading.struck(target), Struck::Players(struck) if !struck.is_empty())
        }
        Effect::Sequence(_) => {
            let (then, otherwise) = effect.branches();
            otherwise.is_empty() && only_totals(then, reading)
        }
        _ => false,
    })
}

/// Whether this event is about life, cards drawn or damage.
#[must_use]
pub fn watches_totals(trigger: &Trigger) -> bool {
    trigger.events().iter().any(|event| {
        matches!(
            event,
            Trigger::Draws(_)
                | Trigger::DrawsExceptFirst(_)
                | Trigger::NthCardDrawnInTurn { .. }
                | Trigger::DrawRevealed(_)
                | Trigger::GainsLife(_)
                | Trigger::LosesLife(_)
                | Trigger::LifeFirstTimeEachTurn { .. }
                | Trigger::LosesExactLifeTo { .. }
                | Trigger::State(_)
                | Trigger::PlayerDealtDamage(_)
                | Trigger::PlayerDealtNoncombatDamage(_)
                | Trigger::DealsDamage(_)
                | Trigger::DealsDamageToPlayer { .. }
                | Trigger::DealsDamageToOpponent(_)
                | Trigger::DealsNoncombatDamageToPlayer { .. }
                | Trigger::DealsExactDamageToPlayer { .. }
                | Trigger::DealsDamageOfExactly { .. }
                | Trigger::DamageAtOnce { .. }
                | Trigger::AtOnce { .. }
        )
    })
}

/// Whether this ability of a permanent in play could make the order of life
/// and cards matter: it watches them, or it changes how they happen.
#[must_use]
pub fn minds_totals(ability: &AbilityDef) -> bool {
    match ability {
        AbilityDef::Triggered { trigger, .. } | AbilityDef::ModalTriggered { trigger, .. } => {
            watches_totals(trigger)
        }
        AbilityDef::Replacement(rule) => !matches!(
            rule,
            ReplacementRule::EnterTapped(_)
                | ReplacementRule::EnterUntapped(_)
                | ReplacementRule::EnterTappedIf { .. }
                | ReplacementRule::EnterUntappedIf { .. }
                | ReplacementRule::DoubleTokenCreation { .. }
                | ReplacementRule::DoubleCounterPlacement { .. }
        ),
        _ => false,
    }
}

/// What a yes to this ability's "you may" does, for this player: the part
/// the question is about, which is certain once it is accepted. `None` for an
/// ability that asks no such thing.
#[must_use]
pub fn of_yes(ability: &AbilityDef, reading: &Reading<'_>) -> Option<Facts> {
    let mut facts = Facts::default();
    read_list(accepted(ability)?, true, reading, &mut facts);
    Some(facts)
}

/// Whether nobody can tell from the table what a yes to this ability costs a
/// player: there is no reading it, or it takes life by an amount or from a
/// player that it does not name.
#[must_use]
pub fn yes_is_uncounted(ability: &AbilityDef, reading: &Reading<'_>) -> bool {
    let Some((effects, facts)) = accepted(ability).zip(of_yes(ability, reading)) else {
        return true;
    };
    let counted = |mine: bool| {
        facts.changes.iter().any(|change| {
            (change.who == reading.me) == mine
                && matches!(
                    change.what,
                    Total::Life(..=-1) | Total::Poison(_) | Total::Loses
                )
        })
    };
    facts.deeds.has(Deeds::HURTS_ME) && !counted(true)
        || facts.deeds.has(Deeds::HURTS_OPPONENT) && !counted(false)
        || hurts_somebody(effects, reading)
}

/// What a yes sets off, where the ability asks for one exactly once: of two
/// questions nobody could say which one stands.
fn accepted(ability: &AbilityDef) -> Option<&[Effect]> {
    let AbilityDef::Triggered { effects, .. } = ability else {
        return None;
    };
    let mut asks = Vec::new();
    find_mays(effects, &mut asks);
    match asks[..] {
        [Effect::MayDo { effects } | Effect::MayDoOnceEachTurn { effects }] => Some(effects),
        _ => None,
    }
}

fn find_mays<'a>(effects: &'a [Effect], asks: &mut Vec<&'a Effect>) {
    for effect in effects {
        if matches!(
            effect,
            Effect::MayDo { .. }
                | Effect::MayDoFor { .. }
                | Effect::MayDoOnceEachTurn { .. }
                | Effect::RepeatProcess { optional: true, .. }
                | Effect::RepeatProcessFor { .. }
        ) {
            asks.push(effect);
        }
        let (then, otherwise) = effect.branches();
        find_mays(then, asks);
        find_mays(otherwise, asks);
    }
}

/// Whether a list takes life from a player it does not name before the
/// trigger resolves.
fn hurts_somebody(effects: &[Effect], reading: &Reading<'_>) -> bool {
    effects.iter().any(|effect| {
        let here = match *effect {
            Effect::LoseHalfLife { .. }
            | Effect::SetLifeTotal { .. }
            | Effect::ExchangeLifeTotals { .. }
            | Effect::DamagePermanentAndController { .. } => true,
            Effect::LoseLife { target, .. } => reading.players(target).is_empty(),
            Effect::DealDamage { target, .. } | Effect::GrantorDealsDamage { target, .. } => {
                match reading.struck(target) {
                    Struck::Players(struck) => struck.is_empty(),
                    Struck::Open => true,
                    Struck::Object => false,
                }
            }
            _ => false,
        };
        let (then, otherwise) = effect.branches();
        here || hurts_somebody(then, reading) || hurts_somebody(otherwise, reading)
    })
}

/// Reads a list. Only what stands on its own, or in a plain sequence, is
/// certain: a branch may not happen.
fn read_list(effects: &[Effect], certain: bool, reading: &Reading<'_>, facts: &mut Facts) {
    for effect in effects {
        read_one(effect, certain, reading, facts);
        let certain = certain && matches!(effect, Effect::Sequence(_) | Effect::EntersWith { .. });
        let (then, otherwise) = effect.branches();
        read_list(then, certain, reading, facts);
        read_list(otherwise, certain, reading, facts);
    }
}

/// What an amount counts as the trigger resolves.
const fn counted(amount: Amount) -> Stuff {
    match amount {
        Amount::CountersOnSource(..)
        | Amount::TotalCountersOnSource
        | Amount::DistinctCounterKindsOnSource => Stuff::OWN_COUNTERS,
        Amount::CountersOnYou(..) | Amount::EventCounters(..) | Amount::EventCountersTotal => {
            Stuff::COUNTERS
        }
        Amount::TotalCountersAmong { exclude_source, .. } => Stuff(
            Stuff::BOARD.0
                | Stuff::COUNTERS.0
                | if exclude_source {
                    0
                } else {
                    Stuff::OWN_COUNTERS.0
                },
        ),
        Amount::CountOf { .. }
        | Amount::ControlledCount { .. }
        | Amount::DistinctColorsAmong(..)
        | Amount::BasicLandTypesAmong(..)
        | Amount::SubtypesAmong { .. }
        | Amount::DevotionToManaColor
        | Amount::EnteredThisTurn { .. }
        | Amount::TokensCreatedThisTurn { .. }
        | Amount::LeftZoneThisTurn { .. }
        | Amount::PermanentsSacrificedThisTurn { .. }
        | Amount::CreaturesAttackedThisTurn { .. } => Stuff::BOARD,
        Amount::DistinctManaValuesInZone { zone, .. } => match zone {
            baylee_cards_dsl::ZoneSel::GraveyardYou
            | baylee_cards_dsl::ZoneSel::GraveyardOpponents
            | baylee_cards_dsl::ZoneSel::GraveyardAll
            | baylee_cards_dsl::ZoneSel::GraveyardOf(_) => Stuff::GRAVEYARD,
            baylee_cards_dsl::ZoneSel::HandYou
            | baylee_cards_dsl::ZoneSel::HandOf(_)
            | baylee_cards_dsl::ZoneSel::HandActivePlayer
            | baylee_cards_dsl::ZoneSel::HandChosen => Stuff::HAND,
            _ => Stuff::BOARD,
        },
        Amount::HandSize(..)
        | Amount::HighestOpponentHandSize
        | Amount::CardsDiscardedThisTurn(..) => Stuff::HAND,
        Amount::LifeTotal(..)
        | Amount::LifeLostThisTurn(..)
        | Amount::HighestLifeLostThisTurn(..)
        | Amount::PlayersWhoLostLifeThisTurn(..) => Stuff::LIFE,
        Amount::SourcePower | Amount::TargetPower | Amount::EventPower => Stuff::POWER,
        Amount::GreatestToughnessAmong(_) => Stuff(Stuff::BOARD.0 | Stuff::POWER.0),
        Amount::IfCondition {
            then, otherwise, ..
        } => Stuff(counted(*then).0 | counted(*otherwise).0),
        _ => Stuff(0),
    }
}

/// Life gained by these players.
fn gains(
    amount: Amount,
    who: &[PlayerId],
    certain: bool,
    reading: &Reading<'_>,
    facts: &mut Facts,
) {
    facts.reads.add(counted(amount));
    for &seat in who {
        if seat == reading.me {
            facts.deeds.add(Deeds::HEALS_ME);
            facts.makes.add(Stuff::LIFE);
        }
        if let (true, Some(life)) = (
            certain,
            reading.fixed(amount).and_then(|n| i32::try_from(n).ok()),
        ) {
            facts.changes.push(Change {
                who: seat,
                what: Total::Life(life),
            });
        }
    }
}

/// Life taken from these players, damage or loss alike.
fn costs(
    amount: Amount,
    who: &[PlayerId],
    certain: bool,
    reading: &Reading<'_>,
    facts: &mut Facts,
) {
    facts.reads.add(counted(amount));
    for &seat in who {
        facts.deeds.add(if seat == reading.me {
            Deeds::HURTS_ME
        } else {
            Deeds::HURTS_OPPONENT
        });
        if let (true, Some(life)) = (
            certain,
            reading.fixed(amount).and_then(|n| i32::try_from(n).ok()),
        ) {
            facts.changes.push(Change {
                who: seat,
                what: Total::Life(-life),
            });
        }
    }
}

/// Cards drawn by these players.
fn draws(
    amount: Amount,
    who: &[PlayerId],
    certain: bool,
    reading: &Reading<'_>,
    facts: &mut Facts,
) {
    facts.reads.add(counted(amount));
    for &seat in who {
        if seat == reading.me {
            facts.deeds.add(Deeds::DRAWS);
            facts.makes.add(Stuff::HAND);
        }
        if let (true, Some(cards)) = (certain, reading.fixed(amount)) {
            facts.changes.push(Change {
                who: seat,
                what: Total::Draws(cards),
            });
        }
    }
}

/// Whether a printed boost shrinks rather than grows.
const fn shrinks(power: Amount, toughness: Amount) -> bool {
    matches!(power, Amount::NegXFixed(_) | Amount::NegX)
        || matches!(toughness, Amount::NegXFixed(_) | Amount::NegX)
}

#[allow(clippy::too_many_lines)] // one arm per group of verbs; the table is the point
fn read_one(effect: &Effect, certain: bool, reading: &Reading<'_>, facts: &mut Facts) {
    match *effect {
        // The player's totals.
        Effect::GainLife { amount } => gains(amount, &[reading.me], certain, reading, facts),
        Effect::GainLifeFor { amount, who } => {
            gains(amount, &reading.players(who), certain, reading, facts);
        }
        Effect::LoseLife { amount, target } => {
            costs(amount, &reading.players(target), certain, reading, facts);
        }
        Effect::DealDamage { amount, target } | Effect::GrantorDealsDamage { amount, target } => {
            facts.reads.add(counted(amount));
            match reading.struck(target) {
                Struck::Players(struck) => costs(amount, &struck, certain, reading, facts),
                Struck::Open => {}
                Struck::Object => facts.deeds.add(Deeds::REMOVES),
            }
        }
        Effect::DamagePermanentAndController {
            permanent_amount,
            controller_amount,
            ..
        } => {
            facts.reads.add(counted(permanent_amount));
            facts.reads.add(counted(controller_amount));
            facts.deeds.add(Deeds::REMOVES);
        }
        Effect::Poison { who, amount } => {
            facts.reads.add(counted(amount));
            for seat in reading.players(who) {
                facts.deeds.add(if seat == reading.me {
                    Deeds::HURTS_ME
                } else {
                    Deeds::HURTS_OPPONENT
                });
                if let (true, Some(count)) = (certain, reading.fixed(amount)) {
                    facts.changes.push(Change {
                        who: seat,
                        what: Total::Poison(count),
                    });
                }
            }
        }
        Effect::WinGame if certain => facts.changes.push(Change {
            who: reading.me,
            what: Total::Wins,
        }),
        Effect::LoseGame if certain => facts.changes.push(Change {
            who: reading.me,
            what: Total::Loses,
        }),
        Effect::LoseHalfLife { .. }
        | Effect::SetLifeTotal { .. }
        | Effect::ExchangeLifeTotals { .. }
        | Effect::TargetPlayersExchangeLifeTotals => {
            facts.reads.add(Stuff::LIFE);
        }

        // Cards.
        Effect::DrawCards { amount } => draws(amount, &[reading.me], certain, reading, facts),
        Effect::DrawCardsFor { amount, who } => {
            draws(amount, &reading.players(who), certain, reading, facts);
        }
        Effect::DrawThenDiscardDrawn { .. } | Effect::DrawRevealDiscardUnless { .. } => {
            facts.deeds.add(Deeds::DRAWS);
            facts.makes.add(Stuff::HAND);
        }
        Effect::Scry { .. }
        | Effect::PlayerScries { .. }
        | Effect::ScryFor { .. }
        | Effect::LookAtTopFind { .. }
        | Effect::LookAtTopExileFaceDown { .. }
        | Effect::LookAtTopPick { .. }
        | Effect::LookAtTopPickThenReorder { .. }
        | Effect::LookAtTopMayPut { .. }
        | Effect::LookAtTopMayTake { .. }
        | Effect::LookAtTopOf { .. }
        | Effect::LookAtTopKeepBottomPlay { .. }
        | Effect::ReorderTopLibrary { .. }
        | Effect::TopToBottomInAnyOrder { .. }
        | Effect::ReorderTopLibraryOf { .. }
        | Effect::ExileTopToPlay { .. }
        | Effect::ExileTopMayCast { .. }
        | Effect::ExileTopWithPermission { .. }
        | Effect::ExileTopFaceDown { .. }
        | Effect::PlotTop { .. }
        | Effect::RevealTop { .. }
        | Effect::NextDrawLooksAtTop { .. } => facts.deeds.add(Deeds::LOOKS),
        Effect::Surveil { .. } => {
            facts.deeds.add(Deeds::LOOKS);
            facts.makes.add(Stuff::GRAVEYARD);
        }
        Effect::SearchLibrary { .. }
        | Effect::SearchLibraryFor { .. }
        | Effect::SearchLibraryOf { .. }
        | Effect::SearchLibraryUpTo { .. }
        | Effect::PlayersSearch { .. }
        | Effect::ExileNamed { .. }
        | Effect::SearchLibraryDistinctNames { .. }
        | Effect::SearchLibraryOrGraveyard { .. }
        | Effect::SearchLibraryAndGraveyard { .. }
        | Effect::SearchSharedLandType
        | Effect::SearchWithManaDifference { .. }
        | Effect::SearchAndReveal { .. }
        | Effect::RevealLibrarySearch { .. }
        | Effect::OptionalBasicLandSearchFor { .. }
        | Effect::SearchLibraryEach { .. } => {
            facts.deeds.add(Deeds::SEARCHES);
            facts.deeds.add(Deeds::SHUFFLES);
        }
        Effect::ShuffleLibrary { .. }
        | Effect::ShuffleSearched
        | Effect::ShuffleIntoLibrary { .. }
        | Effect::ShuffleGraveyardIntoLibrary
        | Effect::ShuffleGraveyardMatchingIntoLibrary { .. }
        | Effect::ShuffleTargetsIntoOwnersLibraries
        | Effect::ShuffleSourceAndTargetsIntoOwnersLibraries
        | Effect::ShuffleTargetsIntoYourLibrary => facts.deeds.add(Deeds::SHUFFLES),
        Effect::Mill { amount, target } => {
            facts.reads.add(counted(amount));
            if reading.players(target).contains(&reading.me) {
                facts.makes.add(Stuff::GRAVEYARD);
            }
        }

        // What the player is asked as it resolves.
        Effect::MayDo { .. }
        | Effect::MayDoFor { .. }
        | Effect::AskPlayers { .. }
        | Effect::MayDoOnceEachTurn { .. }
        | Effect::MayDoElse { .. }
        | Effect::RepeatProcess { optional: true, .. }
        | Effect::RepeatProcessFor { .. } => {
            facts.deeds.add(Deeds::ASKS);
            facts.deeds.add(Deeds::MAY);
        }
        Effect::ChooseOne { .. }
        | Effect::ChooseNumber { .. }
        | Effect::ChooseCardName { .. }
        | Effect::ChooseCreatureType { .. }
        | Effect::ChooseColor
        | Effect::ChooseColors { .. }
        | Effect::ChooseCard { .. }
        | Effect::PeekAndReveal { .. }
        | Effect::RevealFromHand { .. }
        | Effect::PreventFromChosenSource { .. }
        | Effect::PreventFromChosenSourceWithLifeCondition { .. }
        | Effect::DiscardCount { .. }
        | Effect::DiscardMatching { .. }
        | Effect::DiscardUpToThenDraw { .. }
        | Effect::DiscardAnyThenDraw
        | Effect::Connive { .. }
        | Effect::ConniveObject { .. }
        | Effect::Explore { .. }
        | Effect::PutOnTopInAnyOrder { .. } => facts.deeds.add(Deeds::ASKS),
        Effect::DiscardForPlayers { who, .. }
        | Effect::DiscardAmountForPlayers { who, .. }
        | Effect::SacrificeAmountForPlayers { who, .. }
        | Effect::SacrificeFilter { who, .. } => {
            if reading.players(who).contains(&reading.me) {
                facts.deeds.add(Deeds::ASKS);
            }
        }
        Effect::PlayerMayPayOr { .. }
        | Effect::PlayerMayPayManaOr { .. }
        | Effect::PlayerMayPayItsManaCostOr { .. }
        | Effect::PlayerMayPayManaThen { .. }
        | Effect::PayAnyNumberOfTimes { .. }
        | Effect::PlayerMayPayManaEachThenElse { .. }
        | Effect::PlayerMayPayManaAndLifeEachThenElse { .. }
        | Effect::PlayerMayPayThen { .. }
        | Effect::PlayerMayPayThenElse { .. }
        | Effect::PlayerMayPayCostOr { .. }
        | Effect::PlayerMayPayCostThen { .. }
        | Effect::PlayerMayPayTogether(_)
        | Effect::PayManaOrLose { .. } => {
            facts.deeds.add(Deeds::ASKS);
            facts.reads.add(Stuff::MANA);
        }

        // What is taken away.
        Effect::Destroy { .. }
        | Effect::DestroyAll { .. }
        | Effect::DestroyAllOf { .. }
        | Effect::DestroyAllExceptChosen { .. }
        | Effect::DestroyAllWithManaValue { .. }
        | Effect::DestroyRandom { .. }
        | Effect::DestroyTargetSlots { .. }
        | Effect::DestroyWeakest { .. }
        | Effect::Exile { .. }
        | Effect::ExileAll { .. }
        | Effect::ReturnToHand { .. }
        | Effect::ReturnAllToHand { .. }
        | Effect::PutAllInLibrary { .. }
        | Effect::PutTargetOnTopOfLibrary
        | Effect::PutTargetOnBottomOfLibrary
        | Effect::RemoveTargetFromCombat { .. }
        | Effect::DealDamageEach { .. }
        | Effect::DealDamageDivided { .. }
        | Effect::DealDamageExcessToController { .. }
        | Effect::ExileLinked { .. }
        | Effect::ExileWithPermission { .. }
        | Effect::Plot { .. }
        | Effect::TapTarget
        | Effect::TapEventObject
        | Effect::Detain { .. }
        | Effect::DetainFilter { .. }
        | Effect::CounterTargetSpell
        | Effect::CounterTargetAbility => facts.deeds.add(Deeds::REMOVES),
        Effect::SacrificeSelf
        | Effect::ExileSource
        | Effect::ExileSourceHaunting
        | Effect::ExileWarped
        | Effect::ExileSelfReturnAsFace { .. }
        | Effect::ExileSourceWithCounters { .. }
        | Effect::MoveSourceToOwnerGraveyard
        | Effect::PutSourceOnTopOfLibrary => facts.deeds.add(Deeds::LEAVES),

        // What is made bigger or brought in.
        Effect::PumpTarget {
            power, toughness, ..
        } => {
            facts.reads.add(counted(power));
            if shrinks(power, toughness) {
                facts.deeds.add(Deeds::REMOVES);
            } else {
                facts.deeds.add(Deeds::PUMPS);
                facts.makes.add(Stuff::POWER);
            }
        }
        Effect::PumpFilter { .. }
        | Effect::ModifyFilter { .. }
        | Effect::SetPTByCountFilter { .. } => {
            facts.deeds.add(Deeds::PUMPS);
            facts.reads.add(Stuff::BOARD);
            facts.makes.add(Stuff::POWER);
        }
        Effect::CreateContinuousEffect { modifier, .. } => {
            use baylee_cards::dsl::Modifier as M;
            match modifier {
                M::ModifyPT(p, t) if p < 0 || t < 0 => {
                    facts.deeds.add(Deeds::REMOVES);
                    facts.reads.add(Stuff::BOARD);
                }
                M::ModifyPT(p, t) if p > 0 || t > 0 => {
                    facts.deeds.add(Deeds::PUMPS);
                    facts.reads.add(Stuff::BOARD);
                    facts.makes.add(Stuff::POWER);
                }
                M::AddKeyword(_) | M::SetPT(..) => {
                    facts.deeds.add(Deeds::PUMPS);
                    facts.reads.add(Stuff::BOARD);
                    facts.makes.add(Stuff::POWER);
                }
                _ => {}
            }
        }
        Effect::UntapTarget => facts.deeds.add(Deeds::PUMPS),
        Effect::PumpEventObject { .. }
        | Effect::PumpTargetSlot { .. }
        | Effect::ModifySource { .. }
        | Effect::ModifyTargets { .. }
        | Effect::ModifyAttached { .. }
        | Effect::ModifyEvent { .. } => {
            facts.deeds.add(Deeds::PUMPS);
            facts.makes.add(Stuff::POWER);
        }
        Effect::AddCounter { amount, .. } | Effect::PutCountersDivided { amount, .. } => {
            facts.reads.add(counted(amount));
            facts.deeds.add(Deeds::PUMPS);
            facts.makes.add(Stuff::COUNTERS);
            facts.makes.add(Stuff::POWER);
        }
        Effect::PutCounterChoice {
            choices, amount, ..
        } => {
            facts.reads.add(counted(amount));
            // None written: the kinds the object has, which may be several.
            if choices.len() != 1 {
                facts.deeds.add(Deeds::ASKS);
            }
            facts.deeds.add(Deeds::PUMPS);
            facts.makes.add(Stuff::COUNTERS);
            facts.makes.add(Stuff::POWER);
        }
        Effect::AddCounterSource { amount, .. } | Effect::Monstrosity(amount) => {
            facts.reads.add(counted(amount));
            facts.deeds.add(Deeds::PUMPS);
            facts.makes.add(Stuff::OWN_COUNTERS);
            facts.makes.add(Stuff::POWER);
        }
        Effect::AddCounterFilter { .. }
        | Effect::AddCounterCreatedTokens { .. }
        | Effect::AddCountersUpTo { .. }
        | Effect::Backup { .. } => {
            facts.deeds.add(Deeds::PUMPS);
            facts.makes.add(Stuff::COUNTERS);
            facts.makes.add(Stuff::POWER);
        }
        Effect::PutEachCounterKindFromSource { .. } => {
            facts.reads.add(Stuff::OWN_COUNTERS);
            facts.deeds.add(Deeds::PUMPS);
            facts.makes.add(Stuff::COUNTERS);
            facts.makes.add(Stuff::POWER);
        }
        Effect::Bolster(amount) => {
            facts.reads.add(counted(amount));
            facts.reads.add(Stuff::BOARD);
            facts.deeds.add(Deeds::PUMPS);
            facts.makes.add(Stuff::COUNTERS);
            facts.makes.add(Stuff::POWER);
        }
        Effect::BecomeRenowned(count) => {
            if count > 0 {
                facts.deeds.add(Deeds::PUMPS);
                facts.makes.add(Stuff::OWN_COUNTERS);
                facts.makes.add(Stuff::POWER);
            }
        }
        Effect::Incubate { count, .. } => {
            facts.reads.add(counted(count));
            facts.makes.add(Stuff::BOARD);
            facts.makes.add(Stuff::COUNTERS);
        }
        Effect::Exploit => {
            facts.reads.add(Stuff::BOARD);
            facts.deeds.add(Deeds::ASKS);
            facts.deeds.add(Deeds::MAY);
            facts.deeds.add(Deeds::REMOVES);
            facts.makes.add(Stuff::BOARD);
            facts.makes.add(Stuff::GRAVEYARD);
        }
        Effect::Proliferate | Effect::AnotherCounterOfEachKind { .. } | Effect::TimeTravel => {
            facts.reads.add(Stuff::COUNTERS);
            facts.makes.add(Stuff::COUNTERS);
        }
        Effect::CreateTokenN { amount, .. } => {
            facts.reads.add(counted(amount));
            facts.makes.add(Stuff::BOARD);
        }
        Effect::CreateTokenSized {
            amount,
            power,
            toughness,
            ..
        } => {
            facts.reads.add(counted(amount));
            facts.reads.add(counted(power));
            facts.reads.add(counted(toughness));
            facts.makes.add(Stuff::BOARD);
        }
        Effect::Myriad | Effect::CipherCastEncoded => {
            facts.deeds.add(Deeds::ASKS);
            facts.deeds.add(Deeds::MAY);
            facts.makes.add(Stuff::BOARD);
        }
        Effect::ManifestTop { .. }
        | Effect::ReturnCraftedTransformed
        | Effect::Suspect { .. }
        | Effect::Unsuspect { .. }
        | Effect::BecomeUnprepared { .. }
        | Effect::PermanentsToOwners { .. }
        | Effect::ReselectAttacked { .. }
        | Effect::Airbend { .. }
        | Effect::GainControlOfSpell { .. }
        | Effect::ReturnChampioned => {
            facts.makes.add(Stuff::BOARD);
        }
        Effect::ManifestDread => {
            facts.deeds.add(Deeds::LOOKS);
            facts.deeds.add(Deeds::ASKS);
            facts.makes.add(Stuff::BOARD);
            facts.makes.add(Stuff::GRAVEYARD);
        }
        Effect::RingTemptsYou => {
            facts.reads.add(Stuff::BOARD);
            facts.deeds.add(Deeds::ASKS);
            facts.makes.add(Stuff::BOARD);
        }
        Effect::AwakenLand { .. } => {
            facts.makes.add(Stuff::BOARD);
            facts.makes.add(Stuff::COUNTERS);
            facts.makes.add(Stuff::POWER);
        }
        Effect::Cipher => {
            facts.deeds.add(Deeds::ASKS);
            facts.deeds.add(Deeds::MAY);
            facts.reads.add(Stuff::BOARD);
        }
        Effect::Champion { .. } => {
            facts.deeds.add(Deeds::ASKS);
            facts.reads.add(Stuff::BOARD);
            facts.makes.add(Stuff::BOARD);
        }
        Effect::Clash { .. } => {
            facts.deeds.add(Deeds::LOOKS);
            facts.deeds.add(Deeds::ASKS);
        }
        Effect::SoulbondPair { .. } => {
            facts.deeds.add(Deeds::ASKS);
            facts.deeds.add(Deeds::MAY);
            facts.reads.add(Stuff::BOARD);
            facts.makes.add(Stuff::BOARD);
        }
        Effect::TurnFaceUp { .. } => {
            facts.reads.add(Stuff::BOARD);
            facts.makes.add(Stuff::BOARD);
            facts.makes.add(Stuff::POWER);
        }
        Effect::CreateToken { .. }
        | Effect::CreateTokenAttacking { .. }
        | Effect::Mobilize(_)
        | Effect::CreateTokenModified { .. }
        | Effect::CreateTokensFor { .. }
        | Effect::CreateTokenCopyOf { .. }
        | Effect::CreateTokenCopiesOfGraveyard { .. }
        | Effect::CreateTokenCopyOfSource { .. }
        | Effect::CreateTokenCopyOfTarget { .. }
        | Effect::CreateTokenCopy { .. }
        | Effect::CreateTokenCopyOfDeparted { .. }
        | Effect::ChooseAndCreateTokenCopy { .. }
        | Effect::CreateTokenThenCounters { .. }
        | Effect::Populate
        | Effect::Amass { .. }
        | Effect::Fabricate { .. }
        | Effect::Endure(_)
        | Effect::PutFromHandOntoBattlefield { .. }
        | Effect::PutNinjutsuOntoBattlefield
        | Effect::GraveyardToBattlefield { .. }
        | Effect::GraveyardToBattlefieldModified { .. }
        | Effect::YourGraveyardToBattlefield { .. }
        | Effect::PutOntoBattlefieldAttacking { .. }
        | Effect::JoinAttack(_)
        | Effect::JoinBlock { .. } => facts.makes.add(Stuff::BOARD),
        Effect::ExileFaceDown {
            cards: baylee_cards::dsl::HiddenCards::Hand(_),
            ..
        } => facts.reads.add(Stuff::HAND),
        Effect::DeliverGift(kind) => match kind {
            baylee_cards::dsl::GiftKind::Card => facts.makes.add(Stuff::HAND),
            baylee_cards::dsl::GiftKind::Food
            | baylee_cards::dsl::GiftKind::TappedFish
            | baylee_cards::dsl::GiftKind::Treasure
            | baylee_cards::dsl::GiftKind::Octopus => facts.makes.add(Stuff::BOARD),
            baylee_cards::dsl::GiftKind::ExtraTurn => {}
        },
        Effect::Firebend(amount)
        | Effect::AddMana { amount, .. }
        | Effect::AddManaAmountFor { amount, .. }
        | Effect::AddManaChoiceFor { amount, .. } => {
            facts.reads.add(counted(amount));
            facts.makes.add(Stuff::MANA);
        }
        Effect::AddManaFor { .. }
        | Effect::AddManaLikeEvent { .. }
        | Effect::ManaForColorsAmong { .. } => facts.makes.add(Stuff::MANA),

        // What reaches back into a graveyard as it resolves.
        Effect::ChooseFromYourGraveyard { .. }
        | Effect::ReturnChosenToHand { .. }
        | Effect::RandomGraveyardToHand { .. }
        | Effect::GraveyardToHand { .. }
        | Effect::GraveyardToTop { .. }
        | Effect::GraveyardAllToHand { .. }
        | Effect::ExileEventCardFromGraveyard => facts.reads.add(Stuff::GRAVEYARD),

        // What fights reads the power it fights with.
        Effect::Fight { .. }
        | Effect::DamageEqualToPower { .. }
        | Effect::EventObjectDealsDamageEqualToPower { .. } => {
            facts.deeds.add(Deeds::REMOVES);
            facts.reads.add(Stuff::POWER);
        }
        Effect::RevealUntilThen { found, rest, .. } => {
            match found {
                baylee_cards::dsl::RevealUntilFound::Hand => facts.makes.add(Stuff::HAND),
                baylee_cards::dsl::RevealUntilFound::Battlefield { .. } => {
                    facts.makes.add(Stuff::BOARD);
                }
                baylee_cards::dsl::RevealUntilFound::Graveyard => {
                    facts.makes.add(Stuff::GRAVEYARD);
                }
                _ => {}
            }
            match rest {
                baylee_cards::dsl::RevealUntilRest::BottomChosenOrder => {
                    facts.deeds.add(Deeds::ASKS);
                }
                baylee_cards::dsl::RevealUntilRest::ShuffleIntoLibrary => {
                    facts.deeds.add(Deeds::SHUFFLES);
                }
                baylee_cards::dsl::RevealUntilRest::Hand => facts.makes.add(Stuff::HAND),
                baylee_cards::dsl::RevealUntilRest::Graveyard => {
                    facts.makes.add(Stuff::GRAVEYARD);
                }
                _ => {}
            }
        }
        Effect::RepeatEachObject { zone, .. } => match zone {
            baylee_cards::dsl::ZoneSel::Battlefield => facts.reads.add(Stuff::BOARD),
            baylee_cards::dsl::ZoneSel::GraveyardYou
            | baylee_cards::dsl::ZoneSel::GraveyardOf(_)
            | baylee_cards::dsl::ZoneSel::GraveyardOpponents
            | baylee_cards::dsl::ZoneSel::GraveyardAll => facts.reads.add(Stuff::GRAVEYARD),
            _ => {}
        },
        Effect::ChooseCardEx {
            movement,
            not_chosen_movement,
            ..
        } => {
            facts.deeds.add(Deeds::ASKS);
            for mv in [movement, not_chosen_movement] {
                match mv {
                    baylee_cards::dsl::ChooseMove::Hand => facts.makes.add(Stuff::HAND),
                    baylee_cards::dsl::ChooseMove::Battlefield { .. } => {
                        facts.makes.add(Stuff::BOARD);
                    }
                    baylee_cards::dsl::ChooseMove::Graveyard => {
                        facts.makes.add(Stuff::GRAVEYARD);
                    }
                    _ => {}
                }
            }
        }
        Effect::PickEach { picks, rest, .. } => {
            facts.deeds.add(Deeds::ASKS);
            for mv in picks.iter().map(|pick| pick.to).chain([rest]) {
                match mv {
                    baylee_cards::dsl::ChooseMove::Hand => facts.makes.add(Stuff::HAND),
                    baylee_cards::dsl::ChooseMove::Battlefield { .. } => {
                        facts.makes.add(Stuff::BOARD);
                    }
                    baylee_cards::dsl::ChooseMove::Graveyard => {
                        facts.makes.add(Stuff::GRAVEYARD);
                    }
                    _ => {}
                }
            }
        }
        Effect::SeparateIntoTwoPiles { zone, .. } => {
            facts.deeds.add(Deeds::ASKS);
            match zone {
                baylee_cards::dsl::ZoneSel::Battlefield => facts.reads.add(Stuff::BOARD),
                baylee_cards::dsl::ZoneSel::GraveyardYou
                | baylee_cards::dsl::ZoneSel::GraveyardOf(_)
                | baylee_cards::dsl::ZoneSel::GraveyardOpponents
                | baylee_cards::dsl::ZoneSel::GraveyardAll => facts.reads.add(Stuff::GRAVEYARD),
                _ => {}
            }
        }
        Effect::SeparateFaceDownAndFaceUp { count, .. } => {
            facts.deeds.add(Deeds::ASKS);
            facts.reads.add(counted(count));
        }
        Effect::PutOntoBattlefieldAttached { host, .. } => {
            if matches!(
                host,
                baylee_cards::dsl::AttachHost::ChosenPermanent(_)
                    | baylee_cards::dsl::AttachHost::ChosenPlayer(_)
            ) {
                facts.deeds.add(Deeds::ASKS);
            }
            facts.makes.add(Stuff::BOARD);
        }
        Effect::CreateTokenAttached { amount, host, .. } => {
            facts.reads.add(counted(amount));
            if matches!(
                host,
                baylee_cards::dsl::AttachHost::ChosenPermanent(_)
                    | baylee_cards::dsl::AttachHost::ChosenPlayer(_)
            ) {
                facts.deeds.add(Deeds::ASKS);
            }
            facts.makes.add(Stuff::BOARD);
        }
        Effect::ChooseCardConstrained {
            at_random,
            movement,
            ..
        } => {
            if !at_random {
                facts.deeds.add(Deeds::ASKS);
            }
            match movement {
                baylee_cards::dsl::ChooseMove::Hand => facts.makes.add(Stuff::HAND),
                baylee_cards::dsl::ChooseMove::Battlefield { .. } => {
                    facts.makes.add(Stuff::BOARD);
                }
                baylee_cards::dsl::ChooseMove::Graveyard => facts.makes.add(Stuff::GRAVEYARD),
                _ => {}
            }
        }
        Effect::AttachChosen { optional, .. } => {
            facts.deeds.add(Deeds::ASKS);
            if optional {
                facts.deeds.add(Deeds::MAY);
            }
            facts.deeds.add(Deeds::PUMPS);
            facts.reads.add(Stuff::BOARD);
        }
        Effect::DiscardDefined { .. } => {
            facts.makes.add(Stuff::GRAVEYARD);
        }
        _ => {}
    }
}
