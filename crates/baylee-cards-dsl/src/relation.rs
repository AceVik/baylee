//! What a filter asks beyond an object's own characteristics: a quality it
//! shares with something else ([`crate::Filter::Shares`]), what it did or had
//! done to it ([`crate::Filter::Did`]), and what it is by itself or in combat
//! ([`crate::Filter::Is`]).

use crate::effect::PlayerRel;
use crate::{Amount, AmountCmp, CounterKind, DefenderIs, Filter};

/// The quality two objects may have in common.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Shared {
    /// A creature type (CR 205.3m).
    CreatureType,
    /// A card type (CR 205.2a).
    CardType,
    /// A permanent type: artifact, battle, creature, enchantment, land or
    /// planeswalker (CR 110.4).
    PermanentType,
    /// A color. A colorless object shares a color with nothing (CR 105.2c).
    Color,
    /// The mana value (CR 202.3), 0 included.
    ManaValue,
    /// The name (CR 201.2a). An object without a name shares it with nothing.
    Name,
}

/// What an object shares a quality with.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SharedWith {
    /// The object of a relational filter ([`Filter::Reference`]): the first
    /// target of the spell or ability, else the object its triggering event
    /// was about. One that has left the battlefield is read as it last existed
    /// there (CR 608.2h): "a creature card that shares a creature type with
    /// it" of a creature that died.
    Reference,
    /// A card in exile with the source ("the exiled card", "a card exiled with
    /// this creature", CR 607.2a).
    ExiledWithSource,
    /// Each object that was sacrificed, exiled or discarded to pay the cost of
    /// the source spell or of the ability of the source that is resolving, as
    /// it last existed (CR 608.2h): "shares a card type with the sacrificed
    /// permanent", "with the card exiled this way". Nothing where the cost
    /// took no object.
    PaidForCost,
    /// Each permanent tapped to pay the cost of the ability of the source that
    /// is resolving, its own {T} aside: "shares a creature type with each
    /// creature tapped this way".
    TappedForCost,
    /// The mana spent to cast the source spell or to activate the ability of
    /// the source that is resolving. Only [`Shared::Color`] can be shared with
    /// mana; colorless mana has none (CR 106.1b).
    ManaSpent,
    /// A permanent other than the object itself that matches: "the same name
    /// as another permanent you control".
    AnotherPermanent(&'static Filter),
    /// A card in your graveyard that matches.
    CardInYourGraveyard(&'static Filter),
    /// The top card of your library, while there is one: "creatures you control
    /// that share a color with that card".
    TopOfYourLibrary,
    /// Another card in the zone it is in: "the same name as another card in
    /// their hand".
    AnotherCardInItsZone,
    /// The spell most recently cast this turn, by anyone, as it was cast.
    LastSpellThisTurn,
    /// Any spell cast this turn, by anyone, as it was cast.
    SpellThisTurn,
}

/// What a permanent did, or had done to it, as the object it is (CR 400.7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Deed {
    /// A loyalty ability of it was activated (CR 606): "planeswalker that was
    /// activated this turn".
    LoyaltyActivated,
    /// It was exerted (CR 701.43).
    Exerted,
    /// It was declared as an attacker (CR 508.1) attacking what the other half
    /// describes: "a creature that attacked you", "attacked a battle".
    Attacked(DefenderIs),
    /// It was declared as an attacker or as a blocker.
    AttackedOrBlocked,
    /// The source blocked it (CR 509.1g).
    WasBlockedBySource,
    /// It dealt combat damage to a player the relation names.
    DealtCombatDamageTo(PlayerRel),
    /// It came into the zone it is in, on the battlefield under the control of
    /// a player the relation names; `None` whoever that was.
    Arrived(Option<PlayerRel>),
}

/// How far back [`Filter::Did`] looks.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Since {
    /// This turn.
    ThisTurn,
    /// This combat: since the combat phase now under way began. Never true
    /// outside one.
    ThisCombat,
    /// Since your last upkeep began; during your upkeep that is the one
    /// before. Since the game began when there was none.
    YourLastUpkeep,
    /// Since your last turn ended, or since the game began when you have not
    /// finished one.
    YourLastTurnEnded,
}

/// What an object is by itself or in combat.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Trait {
    /// Its power is odd, or even. Zero is even; an object without a power is
    /// neither.
    PowerParity {
        /// Odd rather than even.
        odd: bool,
    },
    /// It has no name (CR 201.2a says what follows from that).
    Nameless,
    /// A Phyrexian mana symbol is in its mana cost (CR 107.4f).
    PhyrexianManaInCost,
    /// At least this many colored mana symbols are in its mana cost, each
    /// symbol counted once: {W/U} is one, {2} and {C} are none.
    ColoredSymbols(u8),
    /// It has an activated ability with {T} in its cost, printed or granted.
    TapAbility,
    /// It has exactly this many more colors (CR 105.2) than the object given up
    /// for the cost of the source spell or ability had: "exactly that many
    /// colors plus one" of the sacrificed creature.
    ColorsMoreThanPaid(u8),
    /// Its mana value compares so with an amount read for its own controller,
    /// who is "you" inside the amount: "with mana value less than or equal to
    /// the number of cards in its controller's graveyard". Of a card somebody
    /// is about to cast that player is its controller.
    ManaValueForController(AmountCmp, &'static Amount),
    /// Its power is at most the number of counters of this kind on the source,
    /// as that last existed on the battlefield (CR 608.2h): the source may have
    /// been sacrificed for the ability that asks.
    PowerAtMostCountersOnSource(CounterKind),
    /// It is of the second color chosen as the source entered
    /// ([`EnterModifier::ChooseSecondColor`](crate::EnterModifier)); the first
    /// is `Filter::OfSourceChosenColor`.
    OfSourceSecondColor,
    /// It is blocking the permanent the source is attached to.
    BlockingAttachedOfSource,
    /// It is blocking, or blocked by, a creature that matches, now: "as long as
    /// it's blocking or blocked by a Goblin or Orc".
    InCombatWith(&'static Filter),
    /// It is another creature attacking the player, planeswalker or battle
    /// the source attacks.
    AttacksWithSource,
    /// It is attacking or blocking and no other creature does the same
    /// (CR 506.5), or was as it left the battlefield (CR 603.10a).
    AttackingOrBlockingAlone,
    /// It is tapped, or the spell that asks has been cast already: "you can't
    /// choose an untapped creature as this spell's target as you cast it" says
    /// nothing about the creature later (CR 608.2b).
    TappedAsSpellIsCast,
    /// It is the Nth spell cast this turn, by its caster or by anyone. Of a
    /// permanent it is asked about the spell that became it: "if it was the
    /// second spell you cast this turn".
    SpellOfTurn {
        /// Which one, from 1.
        n: u8,
        /// Count the spells of every player and not only its caster's.
        by_anyone: bool,
    },
}
