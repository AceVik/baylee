//! Windows and restrictions on playing a card exiled by an effect.
use baylee_core::types::TypeSet;

/// A permission follows the benefiting player's turns, including extra turns,
/// or lasts for as long as the exiled card or the granting source remains in its zone.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum PlayWindow {
    /// Expires in this turn's cleanup step.
    ThisTurn,
    /// Expires as the benefiting player's next turn starts.
    UntilYourNextTurn,
    /// Expires as the benefiting player's next actual upkeep begins.
    UntilYourNextUpkeep,
    /// Expires in the cleanup step of that player's next turn.
    ThroughYourNextTurn,
    /// Lasts for as long as the exiled card incarnation remains in exile.
    WhileExiled,
    /// Lasts for as long as the resolving source permanent's incarnation remains on the battlefield.
    WhileSourceOnBattlefield,
    // lane zones
    /// "For as long as you control" the resolving source permanent; ends for
    /// good once you do not (CR 611.2b).
    WhileYouControlSource,
    /// Expires as the benefiting player's next end step begins.
    UntilYourNextEndStep,
    // Lane mixed2 (written there, taken over for Gandalf, Goblins' Bane by zones2).
    /// "For as long as they remain exiled, you may play them if you control a
    /// Wizard": lasts like [`Self::WhileExiled`] and is of use only while the
    /// condition holds for that player. The exiled card is its source.
    WhileExiledIf(&'static crate::Condition),
}

/// How mana may be spent to cast a spell under an exile permission (CR 609.4b, CR 118.14).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ExileMana {
    /// Ordinary mana spending rules apply.
    Exact,
    /// Spend mana as though it were mana of any color (`{C}` still requires colorless, CR 609.4b).
    AnyColor,
    /// Mana of any type can be spent to cast that spell (including `{C}`, CR 118.14).
    AnyType,
}

/// Composable play or cast permission granted on exiled card incarnations (CR 601.1a, CR 609.4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct ExilePermission {
    /// Duration of the permission.
    pub window: PlayWindow,
    /// `true` allows casting spells only (no land drops, CR 305.9); `false` allows playing lands and casting spells.
    pub cast_only: bool,
    /// Optional prospective spell-type filter (`None` permits any spell type).
    pub spell_types: Option<TypeSet>,
    /// Cast without paying its mana cost (CR 118.9).
    pub free: bool,
    /// Mana spending relaxation while casting this card (CR 609.4b).
    pub mana: ExileMana,
    /// Who receives the permission (`PlayerRel::You` by default;
    /// `PlayerRel::OwnerOfTarget` / `PlayerRel::OwnerOfEvent` grants the
    /// exiled card's owner permission, e.g. *Aerial Extortionist*).
    pub caster: super::PlayerRel,
}

impl ExilePermission {
    /// Grant permission to play (lands + spells) for `window` (CR 601.1a).
    #[must_use]
    pub const fn play(window: PlayWindow) -> Self {
        Self {
            window,
            cast_only: false,
            spell_types: None,
            free: false,
            mana: ExileMana::Exact,
            caster: super::PlayerRel::You,
        }
    }

    /// Grant permission to cast spells only (no land plays, CR 305.9) for `window`.
    #[must_use]
    pub const fn cast(window: PlayWindow) -> Self {
        Self {
            window,
            cast_only: true,
            spell_types: None,
            free: false,
            mana: ExileMana::Exact,
            caster: super::PlayerRel::You,
        }
    }

    /// Grant this permission to `caster` instead of only the resolving
    /// controller (for example `PlayerRel::OwnerOfTarget` for "its owner may
    /// cast it", *Aerial Extortionist*).
    #[must_use]
    pub const fn for_player(mut self, caster: super::PlayerRel) -> Self {
        self.caster = caster;
        self
    }

    /// Restrict casting to spells intersecting `spell_types` (implies `cast_only: true`).
    #[must_use]
    pub const fn with_spell_types(mut self, spell_types: TypeSet) -> Self {
        self.cast_only = true;
        self.spell_types = Some(spell_types);
        self
    }

    /// Allow casting without paying its mana cost (CR 118.9).
    #[must_use]
    pub const fn without_paying_mana_cost(mut self) -> Self {
        self.free = true;
        self
    }

    /// Allow spending mana as though it were mana of any color to cast it (CR 609.4b).
    #[must_use]
    pub const fn spend_mana_as_any_color(mut self) -> Self {
        self.mana = ExileMana::AnyColor;
        self
    }

    /// Allow spending mana of any type to cast it (CR 118.14).
    #[must_use]
    pub const fn spend_mana_as_any_type(mut self) -> Self {
        self.mana = ExileMana::AnyType;
        self
    }
}

/// How many library cards to exile and the permission granted for each.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct ExilePlay {
    /// Top cards, or all remaining cards if the library contains fewer.
    pub count: u8,
    /// Lifetime independent of the source remaining on the battlefield.
    pub window: PlayWindow,
    /// Waive the mana cost, but still pay additional costs and increases.
    pub free: bool,
    /// Mana of any actual type may pay any mana symbol while casting this card.
    pub mana_any_type: bool,
    /// Restrict casting by the prospective spell's types; disallow land plays.
    /// `None` permits both casting spells and playing lands.
    pub spell_types: Option<TypeSet>,
}

/// Where a spell's card goes instead of a graveyard, whenever and however it
/// would be put there from the stack ([`super::Effect::InsteadOfGraveyard`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum SpellDetour {
    /// "Exile it instead."
    Exile,
    /// "Put it on the bottom of its owner's library instead."
    LibraryBottom,
}

/// What a spell's card is in exile once it was exiled as it resolved
/// ([`super::Effect::ExileEventSpellAsItResolves`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct ExiledSpell {
    /// "With a dream counter on it": the kind and how many.
    pub counter: Option<(super::CounterKind, u8)>,
    /// "If you do, …".
    pub then: ExiledSpellThen,
}

/// The rest of the sentence that exiles a resolving spell ([`ExiledSpell`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ExiledSpellThen {
    /// Nothing more.
    Stays,
    /// "Return it to your hand at the beginning of the next end step."
    ReturnsToHandAtNextEndStep,
    /// "If the exiled card doesn't have suspend, it gains suspend."
    GainsSuspend,
    /// "It becomes plotted."
    BecomesPlotted,
}

/// Which permanents [`super::Effect::DontUntapNextUntapStep`] holds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum UntapHold {
    /// All that match in that player's untap step, later ones too: the
    /// sentence changes no characteristic (CR 611.2c).
    AllInThatStep,
    /// "Those creatures don't untap during that player's next untap step":
    /// the ones that match as it resolves.
    ThoseInThatStep,
    /// "They don't untap during their controller's next untap step": the ones
    /// that match as it resolves, in the step of whoever controls each.
    ThoseInTheirStep,
}

/// A place in a library ([`super::Effect::PutInLibrary`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum LibraryPlace {
    /// With this many cards above it: 0 is the top, 2 is "third from the
    /// top". In a library with fewer cards it is the bottom.
    Beneath(u8),
    /// The bottom.
    Bottom,
    /// Anywhere: the owner shuffles the library afterwards.
    Shuffled,
}

/// One named option in an [`super::Effect::Vote`] ballot (`CR 701.38`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct VoteOption {
    /// Option label shown to voters (for example `"time"`, `"knowledge"`).
    pub name: &'static str,
    /// Effects executed when this option is selected by the vote's [`VoteOutcome`].
    pub effects: &'static [super::Effect],
}

/// How an [`super::Effect::Vote`] resolves once all ballots are cast (`CR 701.38`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum VoteOutcome {
    /// **Will of the council**: run the option with strictly the most votes, or
    /// `options[tied_option]` if tied for most votes.
    MajorityOrTied {
        /// Zero-based option index executed on a tie for most votes.
        tied_option: u8,
    },
    /// Run every option tied for the most votes in printed order (*Council Guardian*).
    AllWinners,
    /// **Council's dilemma**: record vote totals for [`super::Amount::VoteCount`]
    /// and execute each option's `effects` (whenever `votes[i] > 0`) in printed order.
    PerOptionCount,
    /// **Per-vote repetition** (*Expropriate*): for each option in printed order,
    /// execute its `effects` once per ballot cast for it with `EventPlayer` bound
    /// to that ballot's voter.
    RepeatPerVote,
}

/// What [`super::Effect::VoteObjects`] does to every object tied for the most votes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum VoteObjectAction {
    /// Exile each winning object.
    Exile,
    /// Destroy each winning permanent (`no_regen` forbids regeneration).
    Destroy {
        /// Whether winning permanents can't be regenerated.
        no_regen: bool,
    },
    /// Return each winning object to its owner's hand.
    ReturnToHand,
}

/// Where [`super::Effect::Play`] gathers candidate cards from (`CR 608.2g`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum PlaySource {
    /// Objects resolved through a [`super::TargetSpec`] (`FirstTarget`,
    /// `EventObject`, `Chosen`, `These`, etc.).
    Subject(super::TargetSpec),
    /// Cards exiled with the resolving source's current acquisition (`Rider::LinkedExile`).
    LinkedExile,
    /// Cards in `zone` (`Hand`, `Graveyard`, `Exile`, or `Library` top) owned by `owner`.
    Zone {
        /// Zone inspected for candidate cards.
        zone: crate::filter::ZoneRef,
        /// Player(s) whose zone is inspected.
        owner: super::PlayerRel,
    },
    // Lane "statics", 23.12.2026.
    /// The cards exiled to pay for the resolving ability
    /// ([`crate::CostPart::ExileForSymbols`]), and no others its source ever
    /// exiled ("those exiled cards"). Appended to preserve replay identities.
    ExiledForCost,
    // Lane mixed2 (appended to preserve replay identities).
    /// The exiled card this ability was granted about
    /// ([`super::Effect::GrantAboutRemembered`]), while it stays in exile.
    OfGrant,
    // Lane zones2 (appended to preserve replay identities).
    /// Cards remembered by the innermost enclosing
    /// [`super::Effect::CaptureAffected`] that are still where it left them
    /// (CR 400.7): "from among them".
    Remembered,
}

/// How many candidate cards [`super::Effect::Play`] offers to play/cast.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum PlayCount {
    /// Play/cast at most one matching card (`Amount$ 1`).
    One,
    /// Play/cast up to `n` matching cards.
    UpTo(u8),
    /// Play/cast any number of matching cards from the candidate set (`Amount$ All`).
    All,
}

/// Cost regime used by [`super::Effect::Play`] (`CR 118.9`, `CR 608.2g`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum PlayCostMode {
    /// Cast without paying its mana cost (`CR 118.9`).
    WithoutPayingManaCost,
    /// Pay the spell's normal mana cost (`CR 608.2g`).
    Normal,
    /// Pay the spell's normal mana cost, spending mana as though it were mana of any type.
    AnyManaColor,
    /// Pay an explicit alternative mana cost rather than the card's mana cost (`PlayCost$`).
    Alternative(baylee_core::mana::ManaCost),
    /// Cast without paying its mana cost, if the resulting spell's mana value
    /// is at most this (Beseech the Mirror). It is the mana value of the face
    /// being cast, with X = 0 (CR 107.3b, 202.3d), not of the card. Appended
    /// to preserve replay identities.
    WithoutPayingIfManaValueAtMost(u8),
    // Lane "targets", appended to preserve replay identities.
    /// "Any number of spells with total mana value N or less … without paying
    /// their mana costs": as [`Self::WithoutPayingIfManaValueAtMost`], and
    /// what one spell takes of the number the next one no longer has.
    WithoutPayingWithinTotal(u8),
    // Lane zones2 (appended to preserve replay identities).
    /// [`Self::WithoutPayingIfManaValueAtMost`] with a counted limit, read
    /// once as the instruction begins ("with mana value less than or equal
    /// to the greatest power among attacking creatures you control").
    WithoutPayingIfManaValueWithin(&'static super::Amount),
}
