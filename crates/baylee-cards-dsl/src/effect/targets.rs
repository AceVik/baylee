//! What an effect points at: zones, players, target specs and the slots a
//! spell's targets fill.

use super::Filter;

/// What may happen to the single inspected card if it is not taken.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum LookRest {
    /// Leave it on top, without moving it.
    Keep,
    /// Its controller may put it on the bottom.
    MayBottom,
    /// Its controller may put it in their graveyard.
    MayGraveyard,
}

/// Zone selectors for amounts/searches.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ZoneSel {
    /// The battlefield.
    Battlefield,
    /// Your library.
    LibraryYou,
    /// Your graveyard.
    GraveyardYou,
    /// Graveyards of the players named by the relation, bound at resolution.
    GraveyardOf(PlayerRel),
    /// All opponents' graveyards.
    GraveyardOpponents,
    /// All graveyards.
    GraveyardAll,
    /// Your hand.
    HandYou,
    /// The hand of the player whose turn it is.
    HandActivePlayer,
    /// The hand of the first targeted player, or the chosen player (Inquisition).
    HandChosen,
    /// Cards in exile that were exiled with the ability's source (CR 406.6,
    /// 607.2a).
    LinkedExile,
    /// All cards in exile across all owners. Appended to preserve replay
    /// identities.
    ExileAll,
    /// Hand(s) of the player(s) named by `PlayerRel`. Appended to preserve
    /// replay identities.
    HandOf(PlayerRel),
    /// Library/libraries of the player(s) named by `PlayerRel`. Appended to
    /// preserve replay identities.
    LibraryOf(PlayerRel),
    /// The permanents an ability of the source linked to it
    /// ([`super::Effect::LinkPermanent`]) and that are still the same objects.
    /// Appended to preserve replay identities.
    LinkedPermanents,
}

/// Relative player references.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum PlayerRel {
    /// You (the controller).
    You,
    /// All opponents when collecting recipients, like [`Self::EachOpponent`].
    /// `PlayerMayPayOr` takes the first of them. Use `EachOpponent` to
    /// give each opponent a separate payment and fallback.
    Opponent,
    /// Each player.
    EachPlayer,
    /// Each opponent.
    EachOpponent,
    /// The player an instruction applying to each player of a relation is
    /// applying to now — Typhoon's "deals damage to each opponent equal to
    /// the number of Islands **that player** controls", Winds of Change's
    /// "each player … draws **that many** cards". Read inside the amount of
    /// such an instruction (`DealDamage` to players, `LoseLife`,
    /// `GainLifeFor`, `DrawCardsFor`); anywhere else it names nobody.
    Recipient,
    /// Each player other than you: Syphon Soul's "each other player". Not
    /// [`Self::EachOpponent`] at a table with teams, where a teammate is
    /// another player and no opponent (CR 102.3).
    EachOtherPlayer,
    /// The controller of the first target.
    ControllerOfTarget,
    /// The first targeted player, or the controller of the first targeted permanent.
    TargetPlayerOrController,
    /// The player or permanent's controller named by the second target group.
    SecondTargetPlayerOrController,
    /// The player who controlled the object the triggering event was about,
    /// as the event happened — Massacre Wurm's "whenever a creature an
    /// opponent controls dies, **that player** loses 2 life". Nothing is
    /// targeted (CR 115.1): the seat is read off the trigger's event, and
    /// last-known (CR 603.10a) because a creature that died is no longer
    /// controlled by anyone and a token that died no longer exists at all.
    ControllerOfEvent,
    /// The player chosen via `Pending::ChoosePlayer`.
    ///
    /// All of them where the requirement in force is "target player" for more
    /// than one ("any number of target players each …"), and only for an
    /// effect that acts on every player it is given, one after another in
    /// turn order. An effect that takes one player takes the first.
    ///
    /// In `TargetSpec::CardInGraveyard` it is "from a single graveyard"
    /// (Unlicensed Hearse): the activation asks which graveyard before it
    /// asks for the targets, and offers only that one's cards.
    Chosen,
    /// "That player" of a trigger on damage dealt to a player — Ragavan,
    /// Nimble Pilferer's "whenever Ragavan deals combat damage to a player,
    /// … exile the top card of **that player's** library". Nothing is
    /// targeted (CR 115.1): the seat is read off the event the ability
    /// triggered on, and a player who has since left the game is nobody's
    /// "that player" (CR 800.4a).
    ///
    /// The damage-trigger spelling of [`Self::EventPlayer`], and the same
    /// seat: for a damage event the player the event is about is the one it
    /// was dealt to. It stays because the reader writes it
    /// (`TriggeredTarget` of a `DamageDone` trigger).
    DamagedPlayer,
    /// The active player, the one whose turn it is (CR 102.1): "that
    /// player" of a trigger at the beginning of a step — Copper Tablet's
    /// "at the beginning of each player's upkeep, this artifact deals 1
    /// damage to that player". The ability resolves in the step it
    /// triggered in, so the player whose step it was is still the active
    /// one.
    ActivePlayer,
    /// The controller of the permanent the source is attached to —
    /// "enchanted land's controller" (Cursed Land). Not the Aura's own
    /// controller: the two need not be the same (CR 303.4e).
    ControllerOfAttached,
    /// The owner of the ability's source, including its last known incarnation.
    OwnerOfSource,
    /// "That player" or "they" of a trigger whose event is a player's: the
    /// player who drew (Sheoldred, the Apocalypse: "whenever an opponent
    /// draws a card, **they** lose 2 life"), who cast the spell (Rhystic
    /// Study: "… unless **that player** pays {1}"), who played the land,
    /// discarded, cycled, whose life changed, or who was dealt the damage.
    ///
    /// One seat, never "each opponent": the trigger's relation says whose
    /// events count, and this names the one whose event this was. Nothing
    /// is targeted (CR 115.1): the seat is written onto the triggered
    /// ability as it is put on the stack, read off the event it triggered
    /// on (CR 603.2), and a player who has since left the game is nobody's
    /// "that player" (CR 800.4a). A spell's caster is the player who put it
    /// on the stack (CR 112.2), whoever controls the spell by the time the
    /// ability resolves.
    EventPlayer,
    /// "The player with the most life" (Ghazbán Ogre): the one player who
    /// has more life than each other player still in the game, and nobody
    /// on a tie. Read as the effect resolves; nothing is targeted.
    MostLife,
    /// The owner of the object the triggering event was about — Reincarnation's
    /// delayed "when that creature dies this turn, return a creature card
    /// from **its owner's** graveyard". A card has its owner wherever it is
    /// (CR 108.3), so this is not last-known information.
    OwnerOfEvent,
    /// Every player with the most life or tied for the most life, still in
    /// the game (The Black Gate's "a player with the most life or tied for
    /// most life"). Read as the effect resolves; nothing is targeted.
    MostLifeOrTied,
    /// Every player with the least life or tied for the least life, still in
    /// the game. Read as the effect resolves; nothing is targeted.
    LeastLifeOrTied,
    /// The player defending against the source or the event's attacker,
    /// including a planeswalker's controller or a battle's protector (CR 508.5).
    DefendingPlayer,
    /// The player the source permanent enchants ("enchanted player" on Curses
    /// and player-attached Auras, CR 303.4b, CR 303.4m). Read off the source
    /// permanent's player attachment (falling back to its last known enchanted
    /// player if the Aura left the battlefield while its ability waited on the
    /// stack, CR 608.2h). Appended to preserve replay identities.
    EnchantedPlayer,
    /// The opponent chosen for this spell's or permanent's promised gift cost
    /// ("the chosen player" / "that player" on Gift spells and permanents,
    /// CR 702.174a–k), including via LKI if a permanent left the battlefield
    /// while its ETB ability waited on the stack (CR 608.2h). Appended to
    /// preserve replay identities.
    GiftRecipient,
    /// The owner of the targeted object (CR 108.3; e.g. *Aerial Extortionist*:
    /// "its owner may cast it"). Unlike controller, ownership never changes
    /// across zone transitions. Appended to preserve replay identities.
    OwnerOfTarget,
    /// The controller of each object remembered by the innermost enclosing
    /// [`crate::Effect::CaptureAffected`], as it last existed before the
    /// capturing instruction moved it (`CR 608.2h`): Act of Authority's "its
    /// controller gains control of this enchantment" after exiling it.
    /// Deduplicated in seat order; nobody when nothing is remembered.
    /// Appended to preserve replay identities.
    RememberedController,
    /// The player chosen for the ability's first target group, or the
    /// controller of its first object target (last known, `CR 608.2h`), read
    /// through [`crate::Effect::WithSecondTarget`] and
    /// [`crate::Effect::WithThirdTarget`] (Bazaar Trader: "target player gains
    /// control of target artifact, creature, or land you control").
    /// Appended to preserve replay identities.
    FirstTargetPlayerOrController,
    /// The player chosen for the ability's third target group, or the
    /// controller of its third object target (last known, `CR 608.2h`), read
    /// from any target scope. Appended to preserve replay identities.
    ThirdTargetPlayerOrController,
    /// Each opponent of "you" still in the game (`CR 102.2`, `CR 800.4a`) other
    /// than the player the triggering event was about ([`Self::EventPlayer`] /
    /// [`Self::DamagedPlayer`]; *Hydra Omnivore*, *Amarant Coral*, *Grenzo's
    /// Ruffians* `"each other opponent"`). Appended to preserve replay
    /// identities.
    OtherOpponents,
    /// The player or opponent chosen for the ability's source permanent as it
    /// entered (`EnterModifier::ChooseOpponent` or
    /// `EnterModifier::ChooseAnyPlayer`), including last-known information if
    /// the source left the battlefield while its ability waited on the stack
    /// (`CR 614.12a`, `CR 608.2h`: *True-Name Nemesis*, *Saskia the Unyielding*,
    /// *Stuffy Doll*, *Sewer Nemesis*, *Sawhorn Nemesis*, *Canker Abomination*).
    /// Appended to preserve replay identities.
    ChosenBySource,
    /// The player seated immediately to the resolving controller's right (preceding in turn order).
    PlayerToYourRight,
    /// The second player chosen as the resolving ability's source permanent
    /// entered (`EnterModifier::ChooseTwoPlayers`; *Bitter Feud*, *Sower of
    /// Discord*). Appended to preserve replay identities.
    SecondChosenBySource,
    /// The resolving controller and the first targeted opponent, in APNAP
    /// order (*Expert-Level Safe*). Appended to preserve replay identities.
    YouAndTargetOpponent,
    /// Living player(s) recorded in the current resolution's player memory
    /// (`Effect::CaptureAffected`, `Effect::ChoosePlayerEx`,
    /// `Effect::RememberTargetsThen`). Appended to preserve replay identities.
    RememberedPlayer,
    /// Living owner(s) of the object(s) remembered by `Effect::CaptureAffected`
    /// (`CR 108.3`, `CR 608.2h`). Appended to preserve replay identities.
    RememberedOwner,
    // Lane "zones", 22.12.2026.
    /// The players of [`Self::RememberedPlayer`] who are opponents of "you":
    /// "each opponent who discarded their hand this way".
    RememberedOpponent,
    /// Every player still in the game whom [`Self::RememberedPlayer`] does
    /// not name: "each player who doesn't".
    UnrememberedPlayer,
    // --- lane "statics" ---
    /// Each player whose turn it is not ("players can cast spells only during
    /// their own turns", City of Solitude). Appended to preserve replay
    /// identities.
    NonactivePlayers,
    // --- end of lane "statics" ---
}

impl PlayerRel {
    /// Alias for [`Self::ControllerOfEvent`]: the controller of the object
    /// that caused the triggering event, including last-known controller via
    /// CR 603.10a (*Contested War Zone*, *Charisma*-likes).
    #[allow(non_upper_case_globals)]
    pub const EventSourceController: Self = Self::ControllerOfEvent;
}

/// Target specifications (chosen at cast/activation, CR 601.2c).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
#[part(Target)]
pub enum TargetSpec {
    /// An object matching the filter (battlefield, or stack for spells).
    Object(&'static Filter),
    /// "For each opponent, … up to one target [filter] that player
    /// controls" (The True Scriptures I): one question per opponent, each
    /// offering only that player's permanents, the answers gathered into
    /// one list. Written with `TargetReq::up_to(spec, u8::MAX)`; the count
    /// is the opponents' (CR 601.2c, 115.1).
    ObjectOfEachOpponent(&'static Filter),
    /// "Target opponent or [filter]" (Ravager of the Fells: "target opponent
    /// or planeswalker"): one choice over the opponents and the permanents
    /// the filter matches, offered together the way "any target" offers its
    /// two lists (CR 115.1d).
    OpponentOrObject(&'static Filter),
    /// "Target [filter] that player or that planeswalker's controller
    /// controls" — a **second** instance of "target" whose permanents are
    /// those of the player the first instance named, or of the controller of
    /// the permanent it named (Ravager of the Fells). Written only as an
    /// ability's `second_targets`; the engine binds it to
    /// [`Self::ObjectControlledBy`] once the first answer is in, since the
    /// targets of one instance are chosen before the next (CR 601.2c).
    ObjectOfFirstTargetsPlayer(&'static Filter),
    /// A permanent matching the filter that one named player controls. Never
    /// written on a card: it is what a spec that names "that player" becomes
    /// once the engine knows which player that is, kept on the stack object
    /// so the resolution-time re-check (CR 608.2b) asks the same question
    /// the offer did.
    ObjectControlledBy(&'static Filter, baylee_core::ids::PlayerId),
    /// "Target [filter] that player controls", where "that player" is the
    /// one the triggering event dealt damage to (Questing Beast: "it deals
    /// that much damage to target planeswalker that player controls"). The
    /// engine binds it to [`Self::ObjectControlledBy`] as the trigger is
    /// put on the stack.
    ObjectOfEventPlayer(&'static Filter),
    /// A spell on the stack matching the filter.
    Spell(&'static Filter),
    /// A spell on the stack OR a permanent on the battlefield (Venser).
    StackOrBattlefield(&'static Filter),
    /// A permanent on the battlefield or a card in any graveyard, chosen
    /// together from one target list (Angel of Serenity).
    ObjectOrCardInAnyGraveyard(&'static Filter),
    /// A card in a graveyard matching the filter.
    CardInGraveyard(&'static Filter, PlayerRel),
    /// A second target group, restricted to the first targeted player's graveyard.
    CardInFirstTargetsGraveyard(&'static Filter),
    /// Captured graveyard owner for the preceding dependent target requirement.
    CardInPlayersGraveyard(&'static Filter, baylee_core::ids::PlayerId),
    /// A graveyard card below the triggering permanent's last battlefield
    /// mana value. The engine binds this before offering targets.
    CardInGraveyardBelowEvent(&'static Filter, PlayerRel),
    /// A captured strict mana-value bound, retained on a stacked trigger
    /// for target rechecks and copies. Card definitions use `BelowEvent`.
    CardInGraveyardBelowValue(&'static Filter, PlayerRel, u32),
    /// The source object.
    ThisObject,
    /// An activated/triggered ability on the stack (Tishana's Tidebinder).
    AbilityOnStack(&'static Filter),
    /// A spell or ability on the stack (Ertai Resurrected's counter mode).
    SpellOrAbility(&'static Filter),
    /// The object the triggering event was about (Wartime Protestors'
    /// "that creature").
    EventObject,
    /// The players a [`PlayerRel`] names, relative to the controller — every
    /// one of them, and no choice. `Player(EachOpponent)` is "each opponent",
    /// `Player(EachPlayer)` "each player", `Player(You)` "you": Mount Doom's
    /// and Ramunap Ruins' "deals 1 damage to each opponent" is
    /// `DealDamage { target: Player(EachOpponent) }`. With no `targets = …`
    /// on the ability it is not a target (CR 115.10a); a printed "target
    /// opponent" is [`Self::AnyOpponent`].
    Player(PlayerRel),
    /// Any player (choice via `Pending::ChoosePlayer`).
    AnyPlayer,
    /// "Target player who has attacked this turn" (Fire and Brimstone).
    PlayerWhoAttackedThisTurn,
    /// Any *opponent* — the same choice as [`Self::AnyPlayer`] over a
    /// smaller set.
    ///
    /// Its own variant rather than `AnyPlayer` with a filter, because a
    /// player has no characteristics to filter on, and rather than
    /// `Player(PlayerRel::Opponent)`, which is *every* opponent and no
    /// choice at all. "Target opponent" printed on a card is one opponent,
    /// picked, and in a game of four that is three different things.
    AnyOpponent,
    /// "Target opponent who controls more [filter] than the active player"
    /// (Oath of Druids). The trigger binds the active player before offering
    /// targets; an unbound occurrence offers nobody.
    OpponentWithMoreThanActivePlayer(&'static Filter),
    /// The bound form of [`Self::OpponentWithMoreThanActivePlayer`], retained
    /// on the stack so target legality compares with the triggering player.
    OpponentWithMoreThanPlayer(&'static Filter, baylee_core::ids::PlayerId),
    /// "Any target" (CR 115.4): a creature, a planeswalker, a battle, **or
    /// a player** — one choice over a set that spans objects and players.
    ///
    /// It is its own variant rather than a `Filter`, because no filter can
    /// match a player: a player has no characteristics to filter on. Every
    /// burn spell printed says this, so a transcoder that reads it as
    /// "matches everything on the battlefield" produces cards that cannot
    /// point at a player and still call themselves implemented.
    AnyTarget,
    /// A player or a permanent matching the filter, chosen from one union.
    PlayerOrObject(&'static Filter),
    // Lane "targets", appended to preserve replay identities.
    /// "Target opponent whose turn it is": the active player, who has to be an
    /// opponent of the chooser. Nobody on the chooser's own turn or a
    /// teammate's.
    ActiveOpponent,
    /// One other member of the controller's team (CR 102.3, 804.2).
    AnyTeammate,
    /// One player a further test is true of: "another target player", "target
    /// player who lost life this turn". Appended to preserve replay
    /// identities.
    PlayerWho(PlayerTest),
    /// "Target permanent or suspended card": a permanent the filter matches,
    /// or a card in exile that is suspended (CR 702.62b) and matches it too.
    /// Appended to preserve replay identities.
    PermanentOrSuspended(&'static Filter),
}

/// What a card says of the player it targets beyond "player" or "opponent"
/// ([`TargetSpec::PlayerWho`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum PlayerTest {
    /// "Another target player", "target player other than this artifact's
    /// owner".
    OtherThan(PlayerRel),
    /// The same with the player a trigger's event was about, as it was when the
    /// trigger went on the stack.
    OtherThanPlayer(baylee_core::ids::PlayerId),
    /// "Target player who lost life this turn", whatever they gained since.
    LostLifeThisTurn,
    /// "Target player dealt damage by this creature this turn".
    DealtDamageBySource {
        /// Combat damage only.
        combat: bool,
    },
}

/// The permanent whose colors an instruction changes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ColorSubject {
    /// The exact source of this spell or ability, independent of its targets.
    Source,
    /// The explicitly targeted permanent.
    Target,
    /// The source's currently attached host, with departure LKI when needed.
    Attached,
}

/// Relational constraint across multiple objects chosen within a single
/// [`TargetReq`] (`TargetsWithSameController$ True`, `TargetsForEachPlayer$ True`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TargetConstraint {
    /// Every chosen object must share the same controller on the
    /// battlefield/stack or reside in the same player's non-battlefield zone
    /// (e.g. *Bioshift*, *Simic Guildmage*, *Unlicensed Hearse*, *Ebony Charm*).
    SameController,
    /// Apply the target count separately to each player in scope, in turn
    /// order. An opponent filter includes only opponents. With `min == 0`
    /// the chooser may decline for any player even with a legal target.
    /// Otherwise every required player must have a legal target controlled
    /// by them or in a zone they own (CR 115.1).
    OnePerPlayer,
    /// Every target chosen for this target group must be distinct from all
    /// targets (objects and players) already chosen in earlier target groups
    /// of the same spell or ability (`TargetUnique$ True` across independent
    /// target clauses; e.g. *Arm the Cathars*, *Cone of Flame*, CR 115.3,
    /// CR 115.7, CR 601.2c). Appended to preserve replay identities.
    DistinctFromPriorTargetGroups,
    /// The number of targets is itself a count, read once when the targets
    /// are chosen ([`TargetReq::counted`]). It limits how many and relates no
    /// target to another, so [`TargetReq::constraint`] does not report it.
    /// Appended to preserve replay identities.
    CountBetween {
        /// The fewest targets.
        min: &'static crate::Amount,
        /// The most targets.
        max: &'static crate::Amount,
    },
    /// [`Self::CountBetween`] once it has been read. The engine writes it;
    /// a card never does. Appended to preserve replay identities.
    CountSettled {
        /// The fewest targets.
        min: u32,
        /// The most targets.
        max: u32,
    },
    // Lane effects2.
    /// The chosen objects add up to `most` or less
    /// ([`TargetReq::with_total_at_most`]). Appended to preserve replay
    /// identities.
    TotalAtMost {
        /// What is added up.
        of: super::TargetMeasure,
        /// The limit, itself allowed.
        most: &'static crate::Amount,
    },
    /// The chosen targets stand in a relation to one another. The engine
    /// asks for them one at a time and offers the ones that leave a way to
    /// the whole group; a card's words say which relation it is.
    /// Appended to preserve replay identities (lane "targets").
    Related(TargetRelation),
}

/// What [`TargetConstraint::Related`] holds the targets of one group to.
///
/// Each of these holds for every part of a group it holds for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TargetRelation {
    /// "… controlled by different players": no two targets have the same
    /// controller. A card outside the battlefield and the stack has its owner.
    DifferentControllers,
    /// "… that share a card type": one card type all of them have.
    SharesCardType,
    /// "… that share a permanent type": one permanent type all of them have
    /// (CR 110.4), which kindred is not.
    SharesPermanentType,
    /// "… that share a creature type": one creature type all of them have.
    SharesCreatureType,
    /// "… with different names": no two targets have a name in common, and
    /// none is without one (CR 201.2b).
    DifferentNames,
    /// "… with equal toughness".
    SameToughness,
    /// "One … of each card type": each target can be given a card type of its
    /// own that no other target takes. A card with two types stands for
    /// either, never for both.
    OneOfEachCardType,
}

/// Who chooses targets without changing the spell or ability's controller.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TargetChooser {
    /// The spell or ability's controller chooses.
    Controller,
    /// An opponent chosen by the controller chooses.
    Opponent,
    /// The player captured by the triggering event chooses this trigger's targets.
    EventPlayer,
    /// The spell or ability's controller chooses, constrained across the group.
    /// Appended to preserve replay identities and `TargetReq` struct literals.
    ConstrainedController(TargetConstraint),
    // ----- lane zones -----
    /// Nobody chooses: "target creature chosen at random" (Scab-Clan Giant).
    /// What may be targeted is what the ability's controller could have
    /// chosen among.
    AtRandom,
}

/// How many targets an ability/spell requires.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct TargetReq {
    /// What may be targeted.
    pub spec: TargetSpec,
    /// Who chooses targets; event-player selection belongs to triggered abilities.
    pub chooser: TargetChooser,
    /// Minimum number of targets (0 = may decline).
    pub min: u8,
    /// Maximum number of targets (255 = "any number", X-driven).
    pub max: u8,
    /// Whether the count is exactly X (Curse of the Swine).
    pub count_is_x: bool,
    /// Whether the count scales with the number of times the spell was kicked
    /// (Comet Storm, Strength of the Tajuru, Zethi, Marshal's Anthem).
    /// When `max == 254`, the range is `0..=times_kicked`; otherwise it is
    /// `(min + times_kicked)..=(max + times_kicked)`.
    pub count_is_times_kicked: bool,
    /// Every chosen object must have a different mana value (Agadeem's Awakening).
    pub distinct_mana_values: bool,
}

impl TargetSpec {
    /// The filter of a target whose restriction a cost announced before it can
    /// replace (`Filter::ByGift`, `Filter::ByOptionalCost`): a permanent, a
    /// spell, or a card in a graveyard. Any other kind has none here.
    #[must_use]
    pub const fn announced_filter(self) -> Option<&'static Filter> {
        match self {
            Self::Object(filter) | Self::Spell(filter) | Self::CardInGraveyard(filter, _) => {
                Some(filter)
            }
            _ => None,
        }
    }

    /// This kind of target under another filter; unchanged where
    /// [`Self::announced_filter`] is none.
    #[must_use]
    pub const fn refiltered(self, filter: &'static Filter) -> Self {
        match self {
            Self::Object(_) => Self::Object(filter),
            Self::Spell(_) => Self::Spell(filter),
            Self::CardInGraveyard(_, whose) => Self::CardInGraveyard(filter, whose),
            other => other,
        }
    }
}

impl TargetReq {
    /// Have an opponent chosen by the controller choose these activation targets.
    #[must_use]
    pub const fn chosen_by_opponent(mut self) -> Self {
        self.chooser = TargetChooser::Opponent;
        self
    }

    /// Have the captured event player choose this triggered ability's targets.
    #[must_use]
    pub const fn chosen_by_event_player(mut self) -> Self {
        self.chooser = TargetChooser::EventPlayer;
        self
    }

    /// Have chance choose these targets among the legal ones.
    #[must_use]
    pub const fn chosen_at_random(mut self) -> Self {
        self.chooser = TargetChooser::AtRandom;
        self
    }

    /// Require all chosen target objects in this instance to satisfy `constraint`.
    ///
    /// # Panics
    ///
    /// When it limits a total this requirement cannot have
    /// ([`TargetReq::with_total_at_most`]).
    #[must_use]
    pub const fn with_constraint(mut self, constraint: TargetConstraint) -> Self {
        self.check_total(constraint);
        self.chooser = TargetChooser::ConstrainedController(constraint);
        self
    }

    /// Group-level target constraint on this target requirement, if any.
    ///
    /// Only what relates the chosen targets to each other: a counted number
    /// of targets is read through [`Self::bounds`].
    #[must_use]
    pub const fn constraint(self) -> Option<TargetConstraint> {
        match self.chooser {
            TargetChooser::ConstrainedController(
                TargetConstraint::CountBetween { .. } | TargetConstraint::CountSettled { .. },
            )
            | TargetChooser::Controller
            | TargetChooser::Opponent
            | TargetChooser::EventPlayer
            | TargetChooser::AtRandom => None,
            TargetChooser::ConstrainedController(constraint) => Some(constraint),
        }
    }

    /// Exactly one target.
    pub const fn one(spec: TargetSpec) -> Self {
        Self {
            spec,
            min: 1,
            max: 1,
            count_is_x: false,
            count_is_times_kicked: false,
            distinct_mana_values: false,
            chooser: crate::TargetChooser::Controller,
        }
    }

    /// Exactly `n` targets ("tap two target lands").
    pub const fn exactly(spec: TargetSpec, n: u8) -> Self {
        Self {
            spec,
            min: n,
            max: n,
            count_is_x: false,
            count_is_times_kicked: false,
            distinct_mana_values: false,
            chooser: crate::TargetChooser::Controller,
        }
    }

    /// How many targets may be chosen, once `x` has been announced.
    ///
    /// A ranged printed maximum 255 means any number; exactly 255 remains
    /// exact. A pending choice
    /// bounds that open maximum by its actual legal options. X retains its
    /// full announced value; boards may contain more than 255 objects.
    #[must_use]
    pub const fn bounds(self, x: u32) -> (u32, u32) {
        self.bounds_with_kicks(x, 0)
    }

    /// How many targets may be chosen once both `x` and `times_kicked` have
    /// been announced (CR 601.2b–c, CR 702.33d).
    #[must_use]
    pub const fn bounds_with_kicks(self, x: u32, times_kicked: u32) -> (u32, u32) {
        // A count nobody settled would offer the widest number it can reach.
        debug_assert!(
            self.counted_bounds().is_none(),
            "a counted number of targets is settled before it is asked"
        );
        if let TargetChooser::ConstrainedController(TargetConstraint::CountSettled { min, max }) =
            self.chooser
        {
            (min, max)
        } else if self.count_is_times_kicked {
            if self.is_up_to_times_kicked() {
                (0, times_kicked)
            } else {
                (
                    (self.min as u32).saturating_add(times_kicked),
                    (self.max as u32).saturating_add(times_kicked),
                )
            }
        } else if self.count_is_x {
            (if self.is_up_to_x() { 0 } else { x }, x)
        } else {
            (
                self.min as u32,
                if self.max == u8::MAX && self.min < self.max {
                    u32::MAX
                } else {
                    self.max as u32
                },
            )
        }
    }

    /// Whether an X-scaled count is "up to X" (`0..=X`) rather than "exactly X".
    #[must_use]
    pub const fn is_up_to_x(self) -> bool {
        self.count_is_x && self.max == 254
    }

    /// Whether a kick-scaled count is "up to K" (`0..=times_kicked`) rather
    /// than "exactly `base + times_kicked`".
    #[must_use]
    pub const fn is_up_to_times_kicked(self) -> bool {
        self.count_is_times_kicked && self.max == 254
    }

    /// Up to one target.
    pub const fn up_to_one(spec: TargetSpec) -> Self {
        Self {
            spec,
            min: 0,
            max: 1,
            count_is_x: false,
            count_is_times_kicked: false,
            distinct_mana_values: false,
            chooser: crate::TargetChooser::Controller,
        }
    }

    /// Up to `max` targets.
    pub const fn up_to(spec: TargetSpec, max: u8) -> Self {
        Self {
            spec,
            min: 0,
            max,
            count_is_x: false,
            count_is_times_kicked: false,
            distinct_mana_values: false,
            chooser: crate::TargetChooser::Controller,
        }
    }

    /// Exactly X targets.
    pub const fn x_targets(spec: TargetSpec) -> Self {
        Self {
            spec,
            min: 0,
            max: 255,
            count_is_x: true,
            count_is_times_kicked: false,
            distinct_mana_values: false,
            chooser: crate::TargetChooser::Controller,
        }
    }

    /// Up to X targets (`Support X`, etc.).
    pub const fn up_to_x(spec: TargetSpec) -> Self {
        Self {
            spec,
            min: 0,
            max: 254,
            count_is_x: true,
            count_is_times_kicked: false,
            distinct_mana_values: false,
            chooser: crate::TargetChooser::Controller,
        }
    }

    /// Exactly `base + times_kicked` targets (Comet Storm, Strength of the Tajuru).
    /// Paying a single optional additional cost also counts as one here.
    pub const fn times_kicked_plus(spec: TargetSpec, base: u8) -> Self {
        Self {
            spec,
            min: base,
            max: base,
            count_is_x: false,
            count_is_times_kicked: true,
            distinct_mana_values: false,
            chooser: crate::TargetChooser::Controller,
        }
    }

    /// Up to `times_kicked` targets (`0..=times_kicked`, Zethi, Marshal's Anthem).
    pub const fn up_to_times_kicked(spec: TargetSpec) -> Self {
        Self {
            spec,
            min: 0,
            max: 254,
            count_is_x: false,
            count_is_times_kicked: true,
            distinct_mana_values: false,
            chooser: crate::TargetChooser::Controller,
        }
    }
}

/// Which object an effect names when an ability says "target" twice.
///
/// Every other effect reads **one** instance of the word: `res.targets` is the
/// list chosen for the ability's [`TargetReq`], and an effect that points at
/// "the target" points at that list. A fight is the sentence that cannot be
/// said that way — "target creature you control fights target creature you
/// don't control" is two instances, each with its own requirement and its own
/// answer (CR 115.3 lets one object be chosen for each), and the effect is a
/// relation *between* them. So the two sides of it are named here rather than
/// by adding positions to the one list: a second target appended to
/// `targets` would change what every existing reader of it means.
///
/// [`TargetSlot::This`] is the third participant a fight can have — "this
/// creature fights target creature" (CR 701.14a's first half) — and is what
/// lets that shape be written with **one** requirement.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TargetSlot {
    /// The source of the spell or ability.
    This,
    /// The object chosen for the ability's first instance of "target".
    First,
    /// The object chosen for its second instance
    /// (`second_targets` on the ability).
    Second,
    /// The object chosen for its third instance
    /// (`third_targets` on the ability).
    Third,
    // Lane values, appended to preserve replay identities.
    /// What the source Aura or Equipment is attached to, or last was if it has
    /// left (CR 608.2h): "enchanted creature fights up to one target creature".
    Attached,
    /// The object the trigger's event named, while it is that object (CR
    /// 400.7): "that creature fights target creature an opponent controls".
    EventObject,
}

/// Which battlefield attachment [`crate::Effect::RelocateAttachment`] moves.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum AttachmentSource {
    /// Attachment resolved through a [`TargetSpec`] (`ThisObject`, `EventObject`,
    /// targeted permanent, etc.).
    Spec(TargetSpec),
    /// The permanent that granted the currently resolving triggered/activated
    /// ability (`Rider::GrantedSource`, e.g. *Nettlevine Blight*).
    GrantedSource,
}

/// Which permanent(s) [`crate::Effect::DoublePT`] doubles (`CR 701.10b–c`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DoublePtSubject {
    /// The resolving ability's source permanent (`Defined$ Self` or omitted `Defined$`).
    Source,
    /// The permanent the source Aura, Equipment, or Fortification is attached to.
    Attached,
    /// The triggering event's permanent (`TriggeredAttacker`, `TriggeredCard`, …).
    EventObject,
    /// Every legal object target in the ability's first target slot.
    Targets,
    /// Every battlefield permanent matching `0` at resolution (`CR 611.2c`).
    Filter(&'static Filter),
}
