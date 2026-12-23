//! Ability costs: mana plus non-mana parts (see `docs/cost-model.md`).

use crate::filter::Filter;
use baylee_core::mana::ManaCost;

/// A non-mana cost part (tap, sacrifice, life, …).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CostPart {
    /// Tap the source (`{T}`).
    TapSelf,
    /// Untap the source (`{Q}`).
    UntapSelf,
    /// Exert the source: it does not untap during its controller's next untap step.
    ExertSelf,
    /// Sacrifice the source.
    SacrificeSelf,
    /// Sacrifice a permanent matching the filter.
    Sacrifice(&'static Filter),
    /// Announce X and sacrifice that many matching permanents you control.
    SacrificeX(&'static Filter),
    /// Sacrifice every matching permanent you control, as one payment.
    SacrificeAll(&'static Filter),
    /// Pay life.
    PayLife(u16),
    /// Pay one life for each distinct color in your commanders' color identities.
    PayCommanderColors,
    /// Discard a card matching the filter (choice at payment).
    Discard(&'static Filter),
    /// Discard one uniformly selected hand card during atomic payment.
    DiscardRandom,
    /// Discard the entire hand; an empty hand can pay this cost.
    DiscardHand,
    /// "Discard the last card you drew this turn" (Jandor's Ring): the card
    /// the payer drew last this turn, while it is still in their hand as the
    /// object it was drawn as; with none, the cost can't be paid (ruling:
    /// of several drawn at once, the last of them).
    DiscardLastDrawnThisTurn,
    /// Pay energy counters from the activating player.
    PayEnergy(u16),
    /// Announce X and pay that many energy counters.
    PayEnergyX,
    /// Tap an untapped permanent matching the filter (choice at payment).
    ///
    /// The source is not it: `{T}` is [`CostPart::TapSelf`], and most of the
    /// cards that print this print both — "{T}, Tap an untapped creature you
    /// control: Add one mana of any color". Earthcraft is the exception that
    /// makes it worth two variants rather than a flag on one: it taps a
    /// creature and never itself.
    ///
    /// The filter carries both printed halves, what kind and whose; what the
    /// *rule* supplies is the word "untapped", because CR 118.3 says a
    /// permanent that is already tapped cannot be tapped to pay a cost
    /// whether or not the card bothered to say so.
    ///
    /// **One permanent, named by a filter**, which is where this stops.
    /// Counted by hand over the `//! Oracle:` headers on 2026-09-16,
    /// thirteen cards in the pool print "tap an untapped …": nine are this
    /// shape; Grove of the Guardian taps *two* and Secluded Starforge taps
    /// *X*, which want a count this variant does not carry; and Command
    /// Bridge and Public Thoroughfare print it inside "sacrifice this unless
    /// you tap …", which is a replacement on a trigger and not an activation
    /// cost at all.
    TapOther(&'static Filter),
    /// Announce X and tap that many untapped matching permanents you control.
    TapX(&'static Filter),
    /// Crew N (CR 702.122a): "Tap any number of other untapped creatures you
    /// control with total power N or greater." Written by [`crate::crew!`]
    /// and by nothing else.
    ///
    /// **One question whose answer is a set**, where every other asking
    /// part is one question per object: `cost_wizard` offers the other
    /// untapped creatures the payer controls, the player names any number of
    /// them, and the answer is refused when their total power is short of N.
    /// A negative power counts as negative (CR 107.1b: "if a calculation or
    /// comparison needs to use a negative value, it does so").
    ///
    /// **Alone in its cost**, which is how every Vehicle prints it: the
    /// payment takes every object the question named, so an asking part
    /// printed after it would find no answer left.
    ///
    /// Not [`CostPart::TapOther`] N times: a creature with power 3 pays
    /// Crew 3 alone, and two with power 1 pay Crew 2 together, so the
    /// number of creatures is the player's to choose and not the card's.
    Crew(u8),
    /// Tap other untapped creatures with total power N or greater to saddle (CR 702.171a).
    Saddle(u8),
    /// Discard the source card itself (cycling).
    DiscardSelf,
    /// Exile the source.
    ExileSelf,
    /// Return the source to its owner's hand (Recurring Nightmare).
    ReturnSelfToHand,
    /// Return a permanent matching the filter to its owner's hand (choice at
    /// payment).
    ///
    /// The source is not it, for [`CostPart::TapOther`]'s reason one variant
    /// up: Quirion Ranger bounces a Forest and never itself, and Recurring
    /// Nightmare bounces itself and nothing else, so the two are separate
    /// variants rather than one with a self-filter.
    ///
    /// **Whose** is said twice, here and in the filter the transcoder emits.
    /// Counted over the card-script reference on 2026-09-16, and counting
    /// `Cost$` alone — `UnlessCost$` ends in the same four characters and is
    /// a different key, which a first measurement folded in — **69** scripts
    /// print a return cost, 17 of them naming the source and **52** naming
    /// something else. All 52 print "you control", three of them wording it
    /// differently (Tameshi's oracle drops the "to", Arcanis says "a
    /// creature you control with mana value X", Kaito says "creatures you
    /// control"). No rule requires it the way CR 701.21a does for a
    /// sacrifice; the cards do.
    ///
    /// **One permanent**, for [`CostPart::Sacrifice`]'s reason: a cost that
    /// bounces two is two parts and two questions. Of those 52, **41** return
    /// one, six return two (Gush's Islands), four return three (Thwart's)
    /// and one returns X — and the transcoder refuses the last eleven by
    /// name rather than quietly paying one of them.
    ///
    /// Nothing here says "untapped", and nothing in the corpus asks for it
    /// either: **no** activation or spell cost prints the word. Tapping a
    /// Forest for `{G}` and *then* returning it is the whole play — the mana
    /// stays in the pool (CR 106.4) while the land goes to the hand — so a
    /// rule borrowed from [`CostPart::TapOther`] would take the card's point
    /// away. The six that do want an untapped one are all `UnlessCost$` on
    /// the karoo lands, which is a replacement on a trigger and not this.
    ReturnToHand(&'static Filter),
    /// Exile a card matching the filter from **your** graveyard (Moorland
    /// Haunt's creature card, Mines of Moria's three cards).
    ///
    /// **One card per part**, for [`CostPart::Sacrifice`]'s reason: "exile
    /// three cards from your graveyard" is three equal parts and three
    /// questions, `can_afford` counts the equal parts against the menu, and
    /// each answer is taken off the menus that follow it.
    ///
    /// **Whose** is the variant's, not the filter's: the payer's graveyard
    /// is the only zone `cost_wizard::options` reads for it. No rule
    /// supplies that word the way CR 701.21a does for a sacrifice — the
    /// cards print it, and every card in this pool that exiles from a
    /// graveyard as a cost (Great Arashin City, Moorland Haunt, Mines of
    /// Moria, Hostile Desert, Sunken Palace) says "your graveyard". The
    /// reference spells "a graveyard" with a different key, and that
    /// sentence is not this variant.
    ///
    /// **Not a target** (CR 115.10a): the answer is a `ChooseCards`, never a
    /// `ChooseTargets`. And **not the source**: "exile this card from your
    /// graveyard" is [`CostPart::ExileSelf`] on an ability activated from
    /// the graveyard, which is a zone no ability is activated from yet.
    ///
    /// It belongs on an activated ability and on
    /// `Effect::PlayerMayPayCostOr`, never on a spell's cost lists — a cast
    /// has no stage that asks, and
    /// `offer_tests::no_spell_cost_list_carries_a_part_its_payment_walks_past`
    /// is the build failure.
    ExileFromGraveyard(&'static Filter),
    /// Exile a card from your hand matching the filter (pitch costs).
    ExileFromHand(&'static Filter),
    /// Pay life equal to the spell's X value (Toxic Deluge).
    PayLifeX,
    /// Remove N counters of a kind from the source.
    ///
    /// **The counters come off the source and nowhere else**, which is not
    /// a simplification but what the pool prints. Counted over every
    /// `//! Oracle:` header on 2026-09-16, taking the text left of the colon
    /// as the cost: **40** cards remove a counter in an activation cost and
    /// **39** of them take it off the permanent whose ability it is — all
    /// seventeen storage lands included, which say "from this land" to the
    /// word. The odd one out is Tayam, Luminous Enigma — "Remove three
    /// counters from among creatures you control" — which is a question to
    /// the player and belongs with the [`CostPart::Sacrifice`] family rather
    /// than here.
    ///
    /// So this asks nobody anything: `can_afford` is
    /// `counters.get(kind) >= n` and the payment is arithmetic. That is
    /// the whole reason it is its own variant — writing it as a chooser
    /// with one legal answer would put a prompt in front of a player for a
    /// decision the card never offered.
    ///
    /// It is a **cost**, so the counters leave without a replacement
    /// effect getting a word in — the doubling rules are about counters
    /// being *placed* (CR 614.16), and there is no rule that multiplies a
    /// removal. The counters a permanent arrives with are the opposite
    /// case and take the opposite door: [`crate::EnterModifier::WithCounters`].
    RemoveCounterSelf {
        /// Which counter.
        kind: crate::effect::CounterKind,
        /// How many.
        n: u16,
    },
    /// Remove a number of counters of a kind from the source, **the number
    /// chosen as the ability is activated**.
    ///
    /// The storage lands, and nothing else: counted over every
    /// `//! Oracle:` header on 2026-09-16, **17** cards print a counter cost
    /// with no number in it, all seventeen of them storage counters, in two
    /// printed spellings — "Remove **any number of** storage counters from
    /// this land" on eleven and "Remove **X** storage counters from this
    /// land" on six. What the effect then says is the same sentence twice:
    /// "Add {W} for each storage counter removed this way" and "Add X mana
    /// in any combination of {W} and/or {U}" both mean *the number that came
    /// off*, which is why both read it back as [`crate::Amount::X`] and why
    /// this is one variant rather than two.
    ///
    /// **The two spellings are not the same rule, and the engine asks once.**
    /// An X is announced with the ability (CR 601.2b, reached from
    /// CR 602.2b), before targets are chosen; "any number" is a choice made
    /// as the cost is *paid* (CR 601.2h), after them. This engine asks at
    /// the earlier of the two moments for both, which is legal for the first
    /// and observable for the second only on a card that chose targets in
    /// between — and there is none: of those seventeen headers, **zero**
    /// print the word "target" anywhere in the line. Asking first is also
    /// the strictly more capable order, because a `TargetReq` may count
    /// itself in X.
    ///
    /// **Zero is a legal answer**, so an ability whose only counter cost is
    /// this one can always be activated — a storage land with nothing stored
    /// taps for no mana. That is Magic, not a hole; see `can_afford`.
    RemoveCounterSelfX {
        /// Which counter.
        kind: crate::effect::CounterKind,
    },
    /// Put counters **on** the source as a cost — the other direction of
    /// [`Self::RemoveCounterSelf`], and the one that is never refused.
    ///
    /// "Put a -1/-1 counter on this creature: Untap this creature."
    /// (Devoted Druid). A permanent can always take a counter, so
    /// `can_afford` has nothing to check and the limit on repeating it is
    /// what the counters *do*: Devoted Druid is 0/2, and the third payment
    /// is the one that never happens, because the second leaves a 0/0 that
    /// a state-based action puts in the graveyard (CR 704.5f).
    ///
    /// **No doubler applies, and that is a rule rather than a shortcut.**
    /// CR 614.16 says a replacement reading "if an effect would put one or
    /// more counters on a permanent" applies when *the effect of a resolving
    /// spell or ability* puts them, and when another replacement or
    /// prevention effect does — paying a cost is neither. So this goes
    /// through `replacement::record_counters`, the same door a Saga's
    /// turn-based lore counter takes, and not `put_counters`. Doubling
    /// Season is the pool's only such replacement and prints exactly that
    /// wording.
    PutCounterSelf {
        /// Which counter.
        kind: crate::effect::CounterKind,
        /// How many.
        n: u16,
    },
    /// Tap exactly count distinct untapped matching permanents you control.
    /// Nonsymbol tapping may include summoning-sick creatures and the source.
    TapN {
        /// Eligible permanents.
        filter: &'static Filter,
        /// Exact number to tap simultaneously.
        count: u32,
    },
    /// Exile a matching permanent you control (City of Shadows).
    ExilePermanent(&'static Filter),
    /// Put `n` counters of `kind` on a matching permanent you control
    /// (Tourach's Gate: "Put a -0/-1 counter on a creature you control").
    PutCounterOnOther {
        /// Which permanents you control are eligible.
        filter: &'static Filter,
        /// Which counter.
        kind: crate::effect::CounterKind,
        /// How many.
        n: u16,
    },
    /// Exile `count` matching cards from a single graveyard (Night Soil:
    /// "Exile two creature cards from a single graveyard").
    ExileFromSingleGraveyard {
        /// Eligible cards in that graveyard.
        filter: &'static Filter,
        /// Exact number of cards to exile from the same graveyard.
        count: u8,
    },
    /// Pay the mana cost of the permanent this Aura/Equipment is attached to
    /// (Merseine: "Enchanted creature's controller may pay enchanted
    /// creature's mana cost").
    PayAttachedManaCost,
    /// Exile the top N cards of your library (Arc-Slogger: "Exile the top ten
    /// cards of your library").
    ExileTopOfLibrary(u8),
    /// Sacrifice the exact permanent whose continuous effect granted this
    /// activated ability (Blazing Torch, Ninja's Kunai, Spare Dagger).
    /// Only a granted ability may carry this part; the recipient is not the
    /// permanent being sacrificed. Appended to preserve replay identities.
    SacrificeGrantor,
    /// Return an unblocked attacking creature you control to its owner's hand
    /// (ninjutsu and commander ninjutsu, CR 702.49a, CR 702.49d), recording
    /// what that creature was attacking for [`crate::Effect::PutNinjutsuOntoBattlefield`].
    /// Appended to preserve replay identities.
    ReturnUnblockedAttacker,
    /// The source deals `n` damage to you as a cost (CR 118.3, CR 120.3).
    /// Always payable even under `CantLoseLife` or at low life; goes through
    /// damage replacement and prevention effects. Appended to preserve replay
    /// identities.
    DealDamageToYou(u16),
    /// Announce X and discard that many cards matching the filter from your
    /// hand, binding X for [`crate::Amount::X`] (CR 107.3a, CR 701.9a).
    /// Appended to preserve replay identities.
    DiscardX(&'static Filter),
    /// Announce X and exile that many cards matching the filter from your
    /// graveyard, binding X for [`crate::Amount::X`] (CR 107.3a, CR 406).
    /// Appended to preserve replay identities.
    ExileFromGraveyardX(&'static Filter),
    /// Forage (CR 701.61a): "Exile three cards from your graveyard or sacrifice
    /// a Food." Appended to preserve replay identities.
    Forage,
    /// Exile `min..=max` matching materials from among permanents you control
    /// and/or cards in your graveyard (excluding the source itself) as part of
    /// activating a craft ability (CR 702.167a–c), linking the exiled cards for
    /// [`crate::Effect::ReturnCraftedTransformed`]. Appended to preserve replay
    /// identities.
    CraftMaterials {
        /// Material filter evaluated on controlled permanents and graveyard cards.
        filter: &'static Filter,
        /// Minimum materials to exile.
        min: u8,
        /// Maximum materials to exile (`u8::MAX` for `"one or more"` / `"any number"`).
        max: u8,
    },
    /// Pay either complete cost branch (`"As an additional cost to cast this
    /// spell, [cost A] or [cost B]"`, CR 118.8; *Spark Harvest*, *Bone Shards*,
    /// *Cathartic Pyre*, *Final Payment*, and activated costs). Prompts when
    /// both branches are payable and auto-selects the sole payable branch when
    /// only one can be paid. Appended to preserve replay identities.
    Either(&'static Cost, &'static Cost),
    /// Remove `count` counters (`kind == None` for any counter kind, `Some(k)`
    /// for `k`) from among permanents you control matching `filter`
    /// (`Filter::This` restricts to the source permanent itself; CR 118.3).
    /// Appended to preserve replay identities.
    RemoveAnyCounter {
        /// Total number of counters to remove.
        count: u8,
        /// Specific counter kind required, or `None` for any counter kind.
        kind: Option<crate::effect::CounterKind>,
        /// Filter that permanents losing counters must match (evaluated under the payer's control).
        filter: &'static Filter,
    },
    /// Announce X and remove `X` counters (`kind == None` for any counter kind,
    /// `Some(k)` for `k`) from among permanents you control matching `filter`,
    /// binding `X` for [`crate::Amount::X`] (CR 107.3a, CR 118.3). Appended to
    /// preserve replay identities.
    RemoveAnyCounterX {
        /// Specific counter kind required, or `None` for any counter kind.
        kind: Option<crate::effect::CounterKind>,
        /// Filter that permanents losing counters must match (evaluated under the payer's control).
        filter: &'static Filter,
    },
    /// Behold a [quality] (CR 701.4a): choose a matching permanent you control
    /// on the battlefield or reveal a matching card from your hand. Appended
    /// to preserve replay identities.
    Behold(&'static Filter),
    /// Collect evidence N (CR 701.59a): exile any number of cards from your
    /// graveyard with total mana value N or greater. Appended to preserve
    /// replay identities.
    CollectEvidence(u8),
    /// Reveal one matching card from your hand (`CR 118.3`, `CR 701.20a`).
    /// Multiple reveal/discard/exile-from-hand parts in the same cost require
    /// distinct cards, excluding the spell being cast. Appended to preserve
    /// replay identities.
    RevealFromHand(&'static Filter),
    /// Announce X and reveal that many distinct matching cards from your hand,
    /// binding X for [`crate::Amount::X`] (`CR 107.3a`, `CR 701.20a`; *Martyr*
    /// cycle). Appended to preserve replay identities.
    RevealFromHandX(&'static Filter),
    /// Reveal this card from your hand (`CR 702.57b`; Forecast). Leaves the
    /// card in hand revealed until it leaves the hand or the upkeep step ends.
    /// Appended to preserve replay identities.
    RevealSelfFromHand,
    /// Behold a [quality] and exile it (`CR 701.4a`, `CR 607.2a`; Lorwyn
    /// Eclipsed *Champion of the Clachan* cycle): choose a matching permanent
    /// you control or a matching card from your hand (other than the spell or
    /// source itself), exile it, and link it to the resolving permanent via
    /// `Rider::SpellCostExile`. Appended to preserve replay identities.
    BeholdAndExile(&'static Filter),
    /// Waterbend {N} (`CR 701.67a`): pay `{N}` generic mana, and for each
    /// generic mana in that cost you may tap an untapped artifact or creature
    /// you control rather than pay that mana. Appended to preserve replay
    /// identities.
    Waterbend(u16),
    /// Waterbend {X} (`CR 701.67a`, `CR 107.3`): pay `{X}` generic mana using
    /// Waterbend. Appended to preserve replay identities.
    WaterbendX,
    /// Reveal the player secretly chosen as this permanent entered (`CR 118.3`,
    /// `CR 701.20a`; *Guardian Archon*, *Emissary of Grudges*, *Stalking Leonin*).
    /// Payable only while the source permanent still holds an unrevealed secret
    /// chosen player. Appended to preserve replay identities.
    RevealChosenPlayer,
    /// Teamwork N: tap any number of untapped creatures you control with total
    /// power N or greater, an optional additional cost to cast a spell
    /// ([`crate::FaceDef::optional_cost`]). No {T} symbol, so a creature that
    /// came under your control this turn may pay (CR 302.6). Appended to
    /// preserve replay identities.
    Teamwork(u8),
    // Lane "faults" (22.12.2026), both appended to preserve replay identities.
    /// Put this object on the bottom of your library (Daniels, Temporal
    /// Agent; Timestream Navigator).
    PutSelfOnLibraryBottom,
    /// Put one matching card from one zone into another. A price of three
    /// such cards is three of these; several put on one end of a library go
    /// there in the order they are chosen (CR 401.4).
    MoveCard(&'static MoveCost),
    /// Something the payer does without choosing anything: mill, unattach an
    /// Equipment, let the others gain life.
    Do(CostDeed),
}

/// What [`CostPart::Do`] does.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CostDeed {
    /// Mill this many cards. A library with fewer cannot pay (CR 701.17b).
    Mill(u8),
    /// Unattach this Equipment (Sunforger).
    UnattachSelf,
    /// Unattach the Equipment that grants the ability (Leonin Bola).
    UnattachGrantor,
    /// Each other player gains this much life (Skyshroud Cutter). Not to be
    /// paid while one of them can't gain life (CR 119.7).
    OthersGainLife(u16),
    // --- d2-4 ---
    /// One opponent of the payer's choice gains this much life ("you may
    /// have an opponent gain 3 life", *Invigorate*). Only an opponent who can
    /// gain life can be chosen (CR 119.7). The choice is asked for a spell;
    /// no activated ability prints this cost.
    OpponentGainsLife(u16),
    /// Reveal your hand (*Land Grant*). An empty hand is revealed too.
    RevealHand,
    /// Exile every card of your graveyard (*Grip of Amnesia*); none is a
    /// whole graveyard as well.
    ExileGraveyard,
}

/// The card [`CostPart::MoveCard`] moves, and where to.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MoveCost {
    /// Where the card is.
    pub from: CostFrom,
    /// Where it is put.
    pub to: CostTo,
    /// Which card.
    pub filter: &'static Filter,
}

/// Where a card that pays a [`MoveCost`] is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CostFrom {
    /// The payer's graveyard.
    YourGraveyard,
    /// Any player's graveyard.
    AnyGraveyard,
    /// The payer's hand.
    YourHand,
    /// Exile.
    Exile,
    /// Among the cards exiled with the source.
    ExiledWithThis,
}

/// Where a [`MoveCost`] puts it, always with its owner.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CostTo {
    /// On top of the library.
    LibraryTop,
    /// On the bottom of the library.
    LibraryBottom,
    /// Into the graveyard ("put a card an opponent owns from exile into that
    /// player's graveyard").
    Graveyard,
    /// Into exile.
    Exile,
}

/// A cost reduction printed on a card (Surgical Metamorph) or on one of its
/// activated abilities (Boseiju's channel). It takes generic mana only
/// (CR 118.7a), never below {0}, and is read once, as the total cost is
/// determined (CR 601.2f; CR 602.2b for an ability).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CostReduction {
    /// A self-reduction whose condition is checked while fixing total cost.
    If {
        /// Intervening condition at cost determination, not at resolution.
        condition: crate::Condition,
        /// Generic mana removed after increases.
        amount: u32,
    },
    /// Costs {N} less if you weren't the starting player.
    NotStartingPlayer(u32),
    /// "Costs {`each`} less … for each …": `each` generic mana per unit of
    /// `amount`, read for the player paying with the card or ability as its
    /// source. "For each legendary creature you control" is an
    /// `Amount::CountOf` over the battlefield whose filter says
    /// `ControlledByYou`.
    PerCount {
        /// What is counted.
        amount: crate::effect::Amount,
        /// Generic mana taken off per unit.
        each: u32,
    },
    /// Power-up cost reduction: reduces the activation's mana cost by the
    /// source permanent's own printed/copiable mana cost (`CR 118.7a–g`,
    /// reducing matching colored, colorless, and generic pips with excess
    /// colored spillover into generic) if this permanent entered the
    /// battlefield this turn. Appended to preserve replay identities.
    OwnManaCostIfEnteredThisTurn,
    /// Reduces the activation cost by `mana` when `condition` holds
    /// (*Flying Drone*, *Kami of Jealous Thirst*). Appended to preserve
    /// replay identities.
    IfMana {
        /// Intervening condition checked at activation cost determination.
        condition: crate::Condition,
        /// Mana cost subtracted when `condition` holds.
        mana: ManaCost,
    },
    /// Reduces an activated ability's generic cost by `amount` when at least
    /// `min_count` chosen targets match `filter` (*Raft Security Officer*,
    /// *Wayta, Trainer Prodigy*). Appended to preserve replay identities.
    IfTargetsMatch {
        /// Filter each qualifying chosen target must match.
        filter: &'static Filter,
        /// Minimum number of matching targets required.
        min_count: u8,
        /// Generic mana reduction applied when the threshold is met.
        amount: u32,
    },
}

/// When an alternative cost may be used.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AltCondition {
    /// Always (Force of Will, evoke).
    Always,
    /// Only when it is not your turn (Force of Negation).
    NotYourTurn,
    /// Only while you control your commander (Fierce Guardianship).
    CommanderControlled,
    /// Only while a stated condition holds for the caster ("If …, you may …",
    /// CR 118.9, 601.2b).
    If(&'static crate::Condition),
}

/// An alternative way to pay a spell's cost (CR 601.2b).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AlternativeCost {
    /// What you pay instead of the mana cost.
    pub cost: Cost,
    /// When it may be used.
    pub condition: AltCondition,
}

impl AlternativeCost {
    /// Spectacle [cost] (CR 702.137a): pay `cost` rather than its mana cost if
    /// an opponent lost life this turn.
    #[must_use]
    pub const fn spectacle(cost: Cost) -> Self {
        Self {
            cost,
            condition: AltCondition::If(&crate::Condition::OpponentLostLifeThisTurn),
        }
    }

    /// Surge [cost] (CR 702.117a): pay `cost` rather than its mana cost if you
    /// or one of your teammates has cast another spell this turn.
    #[must_use]
    pub const fn surge(cost: Cost) -> Self {
        Self {
            cost,
            condition: AltCondition::If(&crate::Condition::Surge),
        }
    }

    /// Prowl [cost] (CR 702.76a): pay `cost` rather than its mana cost if a
    /// player was dealt combat damage this turn by a source you controlled at
    /// that time that shared a creature type with this spell.
    #[must_use]
    pub const fn prowl(cost: Cost) -> Self {
        Self {
            cost,
            condition: AltCondition::If(&crate::Condition::Prowl),
        }
    }

    /// Freerunning [cost] (CR 702.173a): pay `cost` rather than its mana cost
    /// if a player was dealt combat damage this turn by a creature that, at the
    /// time it dealt that damage, was an Assassin creature or a commander under
    /// your control.
    #[must_use]
    pub const fn freerunning(cost: Cost) -> Self {
        Self {
            cost,
            condition: AltCondition::If(
                &crate::Condition::DealtCombatDamageToPlayerByAssassinOrCommanderThisTurn,
            ),
        }
    }
}

/// A complete cost: a mana part plus non-mana parts.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Cost {
    /// The mana part (`ManaCost::ZERO` for none).
    pub mana: baylee_core::mana::ManaCost,
    /// The non-mana parts.
    pub parts: &'static [CostPart],
}

impl Cost {
    /// Total energy payment, including each occurrence of an announced X.
    /// Saturation stays above the player resource limit, so overflow cannot discount a cost.
    #[must_use]
    pub fn energy_payment(&self, x: u32) -> u32 {
        self.parts.iter().fold(0_u32, |sum, part| {
            sum.saturating_add(match part {
                CostPart::PayEnergy(n) => u32::from(*n),
                CostPart::PayEnergyX => x,
                _ => 0,
            })
        })
    }

    /// The N of a teamwork cost ([`CostPart::Teamwork`]) among the parts.
    #[must_use]
    pub fn teamwork(&self) -> Option<u8> {
        self.parts.iter().find_map(|part| match part {
            CostPart::Teamwork(total) => Some(*total),
            _ => None,
        })
    }

    /// Free.
    pub const FREE: Cost = Cost {
        mana: ManaCost::ZERO,
        parts: &[],
    };

    /// Tap-only (`{T}: …`).
    pub const TAP: Cost = Cost {
        mana: ManaCost::ZERO,
        parts: &[CostPart::TapSelf],
    };
}

// --- d2-4: additional costs answered with more than yes or no ---

/// An additional cost the caster answers with more than yes or no while the
/// spell is announced (CR 601.2b): how many objects pay it, how often it is
/// paid, or a choice that costs nothing by itself (CR 118.8).
///
/// The entries of [`crate::FaceDef::chosen_costs`] are asked in printed
/// order, before X and before the targets, because the price and the number
/// of targets may depend on the answers (CR 601.2c, 601.2f).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChosenCost {
    /// "You may exile any number of white cards from your hand": the objects
    /// are named together and each pays `each` once.
    AnyNumber {
        /// What one object pays. It has to name an object: a sacrifice, a
        /// tap, an exile from hand.
        each: CostPart,
        /// How much generic mana each object takes off the spell's cost
        /// (CR 601.2f): "this spell costs {2} less to cast for each card
        /// exiled this way".
        less: u8,
        /// "When you do, copy this spell for each creature sacrificed this
        /// way", and a replicate cost (CR 702.56a) an object pays.
        copies: bool,
    },
    /// "You may pay {1}{G} any number of times": how often it was paid is
    /// [`crate::Amount::TimesCostPaid`].
    Repeated {
        /// What one payment is.
        cost: Cost,
        /// Whether the spell is copied for each payment: a replicate cost
        /// (CR 702.56a) that is not mana alone.
        copies: bool,
    },
    /// "Choose a number between 0 and 5": the spell's X.
    Number {
        /// The least number.
        min: u8,
        /// The greatest number.
        max: u8,
    },
    /// "Choose a creature type": the spell's chosen type, and that of the
    /// permanent it becomes ([`crate::Filter::MatchesChosenTypeOfSource`]).
    CreatureType,
}
