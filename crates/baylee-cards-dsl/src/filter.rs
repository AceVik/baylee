//! Declarative object filters — the targeting/selection algebra.
//!
//! Filters are pure data, composable, and const-constructible, so cards can
//! declare them in `static`s and the engine can evaluate them without any
//! per-card code. `you` in evaluations is the controller of the ability or
//! spell; `this` is its source object.

use crate::KeywordSet;
use baylee_core::color::ColorSet;
use baylee_core::ids::SubtypeId;
use baylee_core::types::{SupertypeSet, TypeSet};

/// A predicate over game objects.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
#[part(Filter)]
pub enum Filter {
    /// A spell whose kicker cost was paid or has been announced for this cast.
    Kicked,
    /// A spell cast from hand, as recorded when casting was completed.
    CastFromHand,
    /// The card has been designated as a commander, in any zone (CR 903.3).
    IsCommander,
    /// Has the alternative characteristics of an Adventure, including copies (CR 716.2).
    HasAdventure,
    /// Every object matches.
    Any,
    /// The source object itself.
    This,
    /// Anything except the source object ("another").
    Another,
    /// All must match.
    And(&'static [Filter]),
    /// At least one must match.
    Or(&'static [Filter]),
    /// Must not match.
    Not(&'static Filter),
    /// Has at least one of these types.
    ///
    /// *One* of them, not all: `eval` asks `types.intersects(t)`, so
    /// `HasType(INSTANT.union(SORCERY))` is "an instant or a sorcery" and
    /// not "both at once", which nothing is. Every writing in this pool
    /// names a single type, so the doc that said "all" had never been wrong
    /// about a card — it was wrong about the one thing
    /// [`Self::LacksType`] is the negation of.
    HasType(TypeSet),
    /// Has none of these types — the exact negation of [`Self::HasType`],
    /// and therefore the one spelling for "not a creature". `Not(&HasType(t))`
    /// matches the same objects and is a different `Filter`: only
    /// `state::filter_hash` can tell them apart, and a filter with two
    /// spellings is a filter with two names.
    LacksType(TypeSet),
    /// Has all of these supertypes.
    HasSupertype(SupertypeSet),
    /// Has this subtype.
    HasSubtype(SubtypeId),
    /// The actual printing has a watermark (Unstable's printed-card rule).
    HasWatermark,
    /// Shares a nonempty actual watermark with the source.
    SharesWatermarkWithSource,
    /// The physical card has a silver border or acorn security stamp.
    UnCard,
    /// Has at least one of these colors.
    HasColor(ColorSet),
    /// Is colorless.
    IsColorless,
    /// Exactly one color (Vanishing Verse).
    Monocolored,
    /// An object whose **name** is this one (Muscle Burst counting copies of
    /// itself in every graveyard).
    ///
    /// The name is a rules characteristic and not a handle, so this is a
    /// `&str` and not a `CardIndex`: CR 201.2 compares what an object is
    /// *called*, so a clone, a face-down turned face up and a card whose
    /// name a text-changing effect has rewritten all answer by the name they
    /// carry now. `docs/cards/card-identity.md` is normative on which handle
    /// may be stored where, and a name is the one that may not.
    Named(&'static str),
    /// Has the name chosen for the source permanent.
    NamedBySource,
    /// Has a name originally printed in the specified expansion (CR 206.3a:
    /// City in a Bottle, Golgothian Sylex).
    NameOriginallyPrintedIn(OriginalExpansion),
    /// Is a token (Sheoldred's Edict: "creature token").
    IsToken,
    /// A spell or ability "with a single target" (Misdirection): chosen as
    /// a target once in all, counting every instance of "target" and every
    /// player (CR 115.9a).
    WithSingleTarget,
    /// An activated ability on the stack, whose exact source matches this filter.
    ActivatedAbilityFrom(&'static Filter),
    /// A spell or ability targeting a currently existing permanent you control.
    TargetsPermanentYouControl,
    /// Has an activated or triggered mana ability, whether or not it can
    /// currently be activated. Includes intrinsic and granted abilities.
    HasManaAbility,
    /// Controlled by `you`.
    ControlledByYou,
    /// Controlled by an opponent of `you`.
    ControlledByOpponent,
    /// Controlled by the active player, whose turn it is (CR 102.1): Karma's
    /// "the number of Swamps **they** control", at the beginning of each
    /// player's upkeep. Nobody's choice and nobody's relation to `you`, so
    /// a filter of its own rather than a `PlayerRel` threaded through the
    /// matcher.
    ControlledByActivePlayer,
    /// Controlled by the player defending against the attacker (CR 508.5).
    /// The attack can belong to the source or the creature in the event,
    /// as on Equipment. Without a specific attack, any opponent of the
    /// active player qualifies during combat (CR 802.2).
    ControlledByDefendingPlayer,
    /// Owned by `you`.
    OwnedByYou,
    /// Owned by the source spell's owner, independently of its controller.
    OwnedBySourceOwner,
    /// Currently tapped.
    Tapped,
    /// Currently untapped.
    Untapped,
    /// Currently attacking (in combat).
    Attacking,
    /// Attacking in the same band as the source (CR 702.22): "creatures
    /// banded with this creature" (Camel). The source itself is not banded
    /// with itself; a creature not in a band is banded with nothing.
    BandedWithSource,
    /// Not the target of an ability on the stack whose source is another
    /// object with this name (Goblin Artisans: "that isn't the target of an
    /// ability from another creature named Goblin Artisans").
    NotTargetedByAnotherNamed(&'static str),
    /// A blocking creature (CR 509.1g): declared as a blocker this combat
    /// and not removed from it since.
    Blocking,
    /// A blocked creature (CR 509.1h): attacking, with blockers declared
    /// and at least one declared for it (or made blocked by an effect).
    Blocked,
    /// An unblocked creature (CR 509.1h): attacking, with blockers declared
    /// and none declared for it. Before blockers are declared an attacking
    /// creature is neither blocked nor unblocked, and this is false.
    Unblocked,
    /// Entered the battlefield during the current turn (Oran-Rief, the
    /// Vastwood; Ruins of Oran-Rief; Novijen, Heart of Progress).
    ///
    /// History rather than a characteristic: nothing on the object says it.
    /// The engine keeps the turn's arrivals in a per-turn record, beside
    /// the flag `Effect::IfNotLostLifeThisTurn` reads for "lost life this
    /// turn".
    ///
    /// A view cannot answer it at all: a `PlayerView` carries no such
    /// record, so `baylee-ai` and the client say "don't know" and take the
    /// engine's enumerated options instead, which is what they already do
    /// for every filter they cannot read.
    EnteredThisTurn,
    /// Was put into a graveyard, from anywhere, during the current turn
    /// (Garna, the Bloodflame: "all creature cards in your graveyard that
    /// were put there from anywhere this turn").
    ///
    /// History like [`Self::EnteredThisTurn`], kept in the same per-turn
    /// record and refused by a view for the same reason.
    PutIntoGraveyardThisTurn,
    /// Was declared as an attacker this turn (CR 508.1): Berserk's
    /// "destroy that creature if it attacked this turn". A creature put
    /// onto the battlefield attacking never attacked (CR 508.4), and one
    /// that left the battlefield since is a new object that did not
    /// (CR 400.7). History like [`Self::EnteredThisTurn`], kept in the same
    /// per-turn record and refused by a view for the same reason.
    AttackedThisTurn,
    /// Its controller has controlled it continuously since their most
    /// recent turn began: the half of summoning sickness (CR 302.6) that is
    /// about control, with no exception for haste and asked of any
    /// permanent. Nettling Imp's "non-Wall creature the active player has
    /// controlled continuously since the beginning of the turn" is this
    /// beside [`Self::ControlledByActivePlayer`].
    ControlledSinceTurnBegan,
    /// Has at least one counter of this kind on it (The Reaper, King No
    /// More: "a creature an opponent controls with a -1/-1 counter on it").
    ///
    /// Asked of a permanent that has just left the battlefield, it answers
    /// with the counters the permanent had as it left (CR 603.10a): the move
    /// clears them, so the card in the graveyard has none by the time a dies
    /// trigger asks.
    HasCounter(crate::CounterKind),
    /// At least one counter, of any kind.
    HasAnyCounter,
    /// Has at least one active instance of the rampage triggered ability.
    HasRampage,
    /// Has at least one active instance of the cumulative upkeep triggered ability (CR 702.24a).
    HasCumulativeUpkeep,
    /// Has an Aura attached to it. Equipment alone does not count.
    Enchanted,
    /// Has an Equipment attached to it (CR 301.5c). Auras alone do not count.
    Equipped,
    /// Is blocking the source creature.
    BlockingSource,
    /// Is blocked by the source creature.
    BlockedBySource,
    /// A spell whose selected targets include the exact affected source incarnation.
    SpellTargetingAffected,
    /// The candidate has at least this many counters of the specified kind.
    CountersAtLeast(crate::CounterKind, u16),
    /// Has the subtype the SOURCE object chose as it entered ("the chosen
    /// type" — Roaming Throne, Reflections of Littjara, Cavern of Souls).
    MatchesChosenTypeOfSource,
    /// Is of the colour the SOURCE object chose as it entered (Jihad's "a
    /// nontoken permanent of the chosen color", with
    /// `EnterModifier::ChooseColor`). A source with no chosen colour matches
    /// nothing.
    OfSourceChosenColor,
    /// Has a card type the SOURCE object chose as it entered (Serra's
    /// Emissary). A source with no chosen card type matches nothing.
    OfSourceChosenCardType,
    /// Shares at least one colour with a permanent on the battlefield the
    /// inner filter matches, read with the same "you" (Invoke Prejudice:
    /// "a creature spell that doesn't share a color with a creature you
    /// control" is `Not(SharesAColorWith(&YOUR_CREATURE))`). A colourless
    /// object shares a colour with nothing (CR 105.2c). The object itself is
    /// one of the permanents compared, where the inner filter takes it in:
    /// "creatures that share a color with equipped creature" include the
    /// equipped one (Konda's Banner).
    SharesAColorWith(&'static Filter),
    /// Shares at least one creature subtype with your commander (Path of
    /// Ancestry's scry rider).
    SharesSubtypeWithCommander,
    /// The object the SOURCE is attached to (equipment/auras): matches the
    /// creature the source is attached to.
    AttachedToBySource,
    /// Is attached to the SOURCE (CR 303.4b, 301.5b): the Auras, Equipment
    /// and Fortifications on it, whoever controls them — Rabid Wombat's
    /// "for each Aura attached to it". The other direction from
    /// [`Self::AttachedToBySource`].
    AttachedToSource,
    /// Is attached to an object or player — the object itself, not what it
    /// holds on to (that is [`Self::AttachedToBySource`], read from the other
    /// end).
    ///
    /// Reconfigure's "While attached, this isn't a creature" asks it of its
    /// own source (CR 702.151b), which is what lets an attached reconfigure
    /// Equipment stay on the creature it equips: a creature that is
    /// attached to anything becomes unattached (CR 704.5p). Game state
    /// rather than a characteristic, so no continuous effect changes whether
    /// an object matches.
    IsAttached,
    /// Has this keyword.
    HasKeyword(KeywordSet),
    /// Converted mana cost at most N.
    CmcAtMost(u32),
    /// Mana value at most **X**, the value announced for the ability's own
    /// source (CR 107.3a).
    ///
    /// Not [`Self::CmcAtMost`] with a number in it, and that is the whole
    /// reason it exists: a card printing "a creature card with mana value X
    /// or less" does not know the bound until it is cast, so every such card
    /// was inexpressible. The number is read off the source object rather
    /// than threaded through the matcher, because that is where the engine
    /// already writes it — a filter is evaluated with the ability's source
    /// in hand and with no announced value beside it.
    ///
    /// An ability that announces no X reads 0, which is what
    /// [`crate::Amount::X`] does in the same position: a triggered ability
    /// has no announcement to read.
    CmcAtMostX,
    /// Mana value exactly the X announced for the source (Spell Blast's
    /// "counter target spell with mana value X"), read where
    /// [`Self::CmcAtMostX`] reads it. X is announced before targets are
    /// chosen (CR 601.2b, 601.2c), so the bound is there when the target is.
    CmcExactlyX,
    /// Mana value at most the number of colors of mana spent to cast the
    /// source (the number converge counts, an ability word — CR 207.2c —
    /// with no rules of its own: Prismatic Ending). Read off
    /// the source as it is on the stack, where the payment wrote what it
    /// spent; a source that is gone, was cast for free or is no spell
    /// bounds at 0, as [`Self::CmcAtMostX`] does.
    CmcAtMostColorsSpent,
    /// Converted mana cost at least N.
    CmcAtLeast(u32),
    /// Toughness at most N (Recruiter of the Guard).
    ToughnessAtMost(i16),
    /// Toughness at least N (Baxter Building's draw, gated on "a creature
    /// with toughness 4 or greater").
    ToughnessAtLeast(i16),
    /// Power at least N (Bonders' Enclave, Garruk's Uprising, Temur
    /// Ascendancy).
    ///
    /// The power twin of the two above, and its absence was not one card
    /// sitting unwritten: six cards in this pool print a power comparison
    /// and every one of them had the ability that states it taken **off**
    /// the card, because the alternative — offering `{3}, {T}: Draw a card`
    /// with no gate at all — is a land strictly stronger than the printed
    /// one. CR 602.5 forbids beginning an activation that is prohibited, so
    /// a gate that cannot be stated is a gate that must not be approximated.
    ///
    /// It reads the **projected** power, like every other predicate here: a
    /// 1/1 under an anthem that makes it 4/4 is a creature with power 4 or
    /// greater, which is what CR 613 makes it and what a player sees.
    PowerAtLeast(i16),
    /// Power at most N (Access Tunnel, Escape Tunnel — "target creature with
    /// power 3 or less can't be blocked this turn").
    PowerAtMost(i16),
    /// Compare projected power with the source's power, using its last
    /// battlefield power after it leaves (CR 608.2h). Both need a power.
    PowerLessThanSourcePower,
    /// Toughness less than the source's power (Stone Giant: "target creature
    /// you control with toughness less than Stone Giant's power"), read as
    /// [`Self::PowerLessThanSourcePower`] is.
    ToughnessLessThanSourcePower,
    /// Is in the given zone (cross-zone effects like Maskwood Nexus).
    InZone(ZoneRef),
    /// Power no greater than the source's power, including equality.
    PowerAtMostSourcePower,
    /// Attacking the effect controller directly, not their planeswalkers.
    AttackingYou,
    /// The reference object itself: a resolving spell's or ability's first
    /// target, else its triggering event's object; while a second target is
    /// chosen, the first target (the engine's `RuleContext::reference`).
    /// Nothing anywhere else. A continuous effect whose filter reads the
    /// reference is bound to the objects it names as it resolves.
    Reference,
    /// Blocking the reference object now (Feint: "all creatures blocking
    /// target attacking creature").
    BlockingReference,
    /// Was blocked by the reference object earlier this turn, both as the
    /// objects they are now (CR 400.7): Glyph of Doom's and Glyph of
    /// Reincarnation's "creatures that were blocked by target Wall this
    /// turn".
    BlockedByReferenceThisTurn,
    /// Blocked the reference object earlier this turn, both as the objects
    /// they are now: Glyph of Delusion's "target Wall [that] blocked [target
    /// creature] this turn", as the second target's requirement.
    BlockedReferenceThisTurn,
    /// Was blocked earlier this turn by a creature that is still the object
    /// it was and that the inner filter matches now (Glyph of Delusion's
    /// first target, "creature that target Wall blocked this turn").
    BlockedThisTurnBy(&'static Filter),
    /// Attached to a permanent the inner filter matches, read with the same
    /// "you" (Remove Enchantments: "all Auras you own attached to permanents
    /// you control").
    AttachedTo(&'static Filter),
    /// Has a card type among `types` that the reference object also has
    /// (Gauntlets of Chaos: "target permanent an opponent controls that
    /// shares one of those types with it").
    SharesTypeWithReference(TypeSet),
    /// One of two distinct targets that share a creature type. Write the
    /// same object filter on both sequential target requirements. The first
    /// choice offers only candidates with a legal partner; the second is
    /// relative to the first. Resolution checks the relation symmetrically,
    /// using the other target's last battlefield characteristics if it left.
    SharesCreatureTypeWithOtherTarget,
    /// Dealt damage this turn to the source as the permanent it last was on
    /// the battlefield, and is the same object that dealt it (Brine Hag:
    /// "all creatures that dealt damage to it this turn").
    DealtDamageToSourceThisTurn,
    /// Was dealt positive damage by this source this turn; both objects
    /// must retain the battlefield incarnations involved in that damage.
    DealtDamageBySourceThisTurn,
    /// Currently blocked by the reference object (Sewers of Estark:
    /// "if it's blocking, creatures blocked by it").
    BlockedByReference,
    /// Was dealt damage this turn as the permanent it is now (Giant Shark:
    /// "a creature that has been dealt damage this turn").
    DealtDamageThisTurn,
    /// Blocked a creature earlier this turn as the permanent it is now (Lurker:
    /// "unless it attacked or blocked this turn").
    BlockedThisTurn,
    /// Attacked during its controller's last turn as the permanent it is now
    /// (Tangle Kelp: "if it attacked during its controller's last turn").
    AttackedDuringControllersLastTurn,
    /// Twice its mana value equals the announced X (Reflecting Mirror:
    /// "paying twice {X}, where X is the mana value of that spell or ability").
    TwiceCmcExactlyX,
    /// Was a creature on the battlefield as attackers were declared this turn
    /// that could legally have been declared as an attacker (Season of the Witch:
    /// "each non-Wall creature that didn't attack this turn, except for
    /// creatures that couldn't attack").
    CouldHaveAttackedThisTurn,
    /// Its controller controls a permanent matching the inner filter
    /// (Seasinger: "target creature whose controller controls an Island").
    /// [`Self::This`] and [`Self::Another`] inside it speak of the source.
    ControllerControls(&'static Filter),
    /// Was tapped this turn to pay an activation cost of the source permanent
    /// (Vodalian War Machine: "each Merfolk tapped this turn to pay its cost").
    TappedToPayForSourceThisTurn,
    /// Mana value equals the number of counters of this kind on the source
    /// permanent (Chalice of the Void: "a spell with mana value equal to the
    /// number of charge counters on this artifact").
    CmcEqualsCountersOnSource(crate::CounterKind),
    /// Not controlled by the reference object's controller (Confusion in the
    /// Ranks: "target [type] its controller doesn't control").
    NotControlledByReferenceController,
    /// Has the lowest mana value or is tied for the lowest mana value among
    /// permanents on the battlefield matching the inner filter (Culling Scales:
    /// "target nonland permanent with the lowest mana value").
    LowestManaValueOnBattlefield(&'static Filter),
    /// Has the same name as a card in exile linked to the source permanent
    /// (Extraplanar Lens: "a land with the same name as the exiled card").
    SameNameAsLinkedExile,
    /// Shares at least one color with a card exiled with the source
    /// permanent (CR 406.6).
    SharesColorWithExiledWithSource,
    /// Mana value equals the amount of unspent mana in `you`'s mana pool
    /// (Glissa Sunseeker: "if its mana value is equal to the amount of mana in
    /// your mana pool").
    CmcEqualsYourUnspentMana,
    /// Is face down (CR 708.2): a face-down creature spell on the stack or a
    /// face-down permanent on the battlefield (Dream Chisel, Ixidor).
    FaceDown,
    /// Shares at least one creature type with an object matching the inner
    /// filter (`&Filter::This` for Mistform Warchief's "creature spells you
    /// cast that share a creature type with this creature", or a battlefield
    /// filter), the object itself among them as in [`Self::SharesAColorWith`].
    SharesCreatureTypeWith(&'static Filter),
    /// Has the color chosen earlier in the current resolution (`Effect::ChooseColor`,
    /// CR 608.2d), falling back to the source permanent's persistent chosen color
    /// (`EnterModifier::ChooseColor`). A colorless object or an unset choice matches
    /// nothing (CR 105.2c). Appended to preserve replay identities.
    ChosenColor,
    /// Is historic: has the legendary supertype, the artifact card type, or the
    /// Saga subtype (CR 700.6). Evaluates projected characteristics in any zone.
    /// Appended to preserve replay identities.
    Historic,
    /// Has at least one counter of `Some(kind)`, or at least one counter of any
    /// kind when `None` (with LTB counter look-back on battlefield departures,
    /// CR 603.10a). Appended to preserve replay identities.
    HasCounters(Option<crate::CounterKind>),
    /// Total number of counters across all counter kinds on the object is at
    /// least `n` (with LTB counter look-back on battlefield departures,
    /// CR 603.10a). Appended to preserve replay identities.
    AnyCountersAtLeast(u16),
    /// Controlled by the player the source permanent enchants ("creatures
    /// enchanted player controls", CR 303.4b, CR 303.4m). Matches nothing when
    /// the source is not attached to a player still in the game. Appended to
    /// preserve replay identities.
    ControlledByEnchantedPlayer,
    /// The creature currently paired with the source permanent via soulbond
    /// (CR 702.95a–e). Matches nothing when the source is unpaired or not on
    /// the battlefield. Appended to preserve replay identities.
    PairedWithSource,
    /// An exiled card exiled by a warp delayed trigger (`Rider::WarpedInExile`,
    /// CR 702.185a–b). Appended to preserve replay identities.
    WarpedInExile,
    /// Mana value is less than or equal to the amount of snow mana spent to
    /// cast the source spell or the spell that became the source permanent
    /// (*Blood on the Snow*, *Draugr Necromancer*, CR 107.4h). Appended to
    /// preserve replay identities.
    CmcAtMostSnowManaSpent,
    /// Permanent with the monstrous designation on the battlefield
    /// (CR 701.37a–b). Appended to preserve replay identities.
    Monstrous,
    /// Permanent with the suspected designation on the battlefield
    /// (CR 701.60a–b). Appended to preserve replay identities.
    Suspected,
    /// Creature on the battlefield with the Ring-bearer designation under its
    /// controller's control (CR 701.54a–b, CR 701.54e). Appended to preserve
    /// replay identities.
    RingBearer,
    /// Mana value equals the mana value of this ability's or spell's source,
    /// reading last-known pre-departure characteristics when the source moved
    /// as a cost (transmute, CR 702.53a). Appended to preserve replay
    /// identities.
    SameManaValueAsSource,
    /// Shares at least one color with this ability's or spell's source
    /// (conspire, CR 702.78a). Matches nothing when either object is
    /// colorless. Appended to preserve replay identities.
    SharesColorWithSource,
    /// Modified creature (CR 700.9): a creature on the battlefield (or in
    /// battlefield-departure LKI, CR 603.10a / CR 608.2h) that is equipped,
    /// enchanted by an Aura controlled by that creature's controller, or has
    /// any counter on it. Appended to preserve replay identities.
    Modified,
    /// Controlled by a player matching `PlayerRel` relative to the resolving
    /// ability's controller / resolution context (e.g. `PlayerRel::EventPlayer`
    /// inside `RepeatEach` on *Killing Wave*, or `PlayerRel::Chosen` on
    /// *Liliana of the Veil*). Appended to preserve replay identities.
    ControlledBy(crate::PlayerRel),
    /// Controlled by the specific seat currently answering `Effect::ChooseCard`
    /// or `Effect::ChooseCardEx` (e.g. `"an opponent chooses a creature they
    /// control"`). Matches nothing outside an active card/permanent choice.
    /// Appended to preserve replay identities.
    ControlledByChooser,
    /// Mana value at most the dynamically evaluated [`crate::Amount`] (treated
    /// as matching nothing when the evaluated amount is negative; cycle-capped
    /// in filter evaluation; *Abaddon the Despoiler*, *Anticausal Vestige*,
    /// *Astelli Reclaimer*, *Beseech the Queen*, *Bortuk Bonerattle*, *Buster
    /// Sword*). Appended to preserve replay identities.
    CmcAtMostAmount(&'static crate::Amount),
    /// Mana value equal to the dynamically evaluated [`crate::Amount`] (treated
    /// as matching nothing when the evaluated amount is negative; cycle-capped
    /// in filter evaluation; *Broodcaller Scourge*). Appended to preserve
    /// replay identities.
    CmcEqualsAmount(&'static crate::Amount),
    /// Power at most the dynamically evaluated [`crate::Amount`] (matches only
    /// objects that have a power characteristic, `CR 208.3`; cycle-capped in
    /// filter evaluation; *Alesha, Who Laughs at Fate*, *Arcane Proxy*).
    /// Appended to preserve replay identities.
    PowerAtMostAmount(&'static crate::Amount),
    /// Power at least the dynamically evaluated [`crate::Amount`] (matches only
    /// objects that have a power characteristic, `CR 208.3`; cycle-capped in
    /// filter evaluation; *Expel the Interlopers*). Appended to preserve replay
    /// identities.
    PowerAtLeastAmount(&'static crate::Amount),
    /// Permanent on the battlefield with the saddled designation, which a
    /// Mount has from the resolution of its saddle ability until end of turn
    /// or until it leaves the battlefield (CR 702.171b). Appended to preserve
    /// replay identities.
    Saddled,
    /// The exact incarnation of an object remembered by the innermost
    /// enclosing [`crate::Effect::CaptureAffected`] (`CR 400.7`: a remembered
    /// card that has moved again since is a new object and no longer
    /// matches). Matches nothing outside a capture's `then`. With
    /// [`crate::Effect::RepeatEachObject`] this is "for each of them".
    /// Appended to preserve replay identities.
    IsRemembered,
    /// Not [`Self::IsRemembered`]: "that weren't put there this way"
    /// (Bringer of the Last Gift). Outside a capture's `then` every object
    /// matches, since nothing is remembered. Appended to preserve replay
    /// identities.
    NotRemembered,
    /// Shares a card type (`CR 205.2a`) with at least one remembered object as
    /// it last existed. Appended to preserve replay identities.
    SharesCardTypeWithRemembered,
    /// Has the same name (`CR 201.2`) as at least one remembered object as it
    /// last existed. Appended to preserve replay identities.
    SharesNameWithRemembered,
    /// Shares at least one color with a most-common color among battlefield
    /// permanents matching the inner filter. A multicolor permanent contributes
    /// once to each of its colors; colorless permanents contribute nothing and
    /// match nothing. Zero is never a most-common color. Appended to preserve
    /// replay identities.
    SharesColorWithMostCommon(&'static Filter),
    /// Has the same name (`CR 201.2`) as another permanent on the battlefield.
    /// The other permanent may have any controller and card type; a nameless
    /// object shares a name with nothing (`CR 201.2a`). Appended to preserve
    /// replay identities.
    SharesNameWithAnotherPermanent,
    /// Has an activated ability that is not a mana ability, whether or not it
    /// can currently be activated. Includes granted abilities and respects
    /// ability removal. Appended to preserve replay identities.
    HasNonManaActivatedAbility,
    /// A spell or ability with at least one target that is a permanent you
    /// control matching the nested filter (`CR 115.1`, `CR 608.2b`).
    /// Appended to preserve replay identities.
    TargetsYouControl(&'static Filter),
    /// Power equal to the dynamically evaluated [`crate::Amount`] (`CR 208.3`;
    /// matches only objects with a power characteristic; cycle-capped in filter
    /// evaluation; *Localized Destruction*). Appended to preserve replay
    /// identities.
    PowerEqualsAmount(&'static crate::Amount),
    /// Toughness equal to the dynamically evaluated [`crate::Amount`] (`CR 208.3`;
    /// matches only objects with a toughness characteristic; cycle-capped in
    /// filter evaluation). Appended to preserve replay identities.
    ToughnessEqualsAmount(&'static crate::Amount),
    /// Mana value equal to the number chosen for the ability's source (`CR 607.2a`,
    /// `CR 202.3`; *Sanctum Prelate*, *Talion, the Kindly Lord*). Matches nothing
    /// if no number was chosen for the source. Appended to preserve replay
    /// identities.
    CmcEqualsChosenNumber,
    /// Power equal to the number chosen for the ability's source (`CR 607.2a`,
    /// `CR 208.3`; *Talion, the Kindly Lord*, *Squall, Gunblade Duelist*). Matches
    /// nothing if no number was chosen or the object has no power. Appended to
    /// preserve replay identities.
    PowerEqualsChosenNumber,
    /// Toughness equal to the number chosen for the ability's source (`CR 607.2a`,
    /// `CR 208.3`; *Talion, the Kindly Lord*, *Squall, Gunblade Duelist*). Matches
    /// nothing if no number was chosen or the object has no toughness. Appended to
    /// preserve replay identities.
    ToughnessEqualsChosenNumber,
    /// This object's current incarnation was cast (`CR 601.2i`, `CR 400.7d`,
    /// `CR 707.10`): true for a cast spell on the stack and the permanent that
    /// spell became upon resolving; false for spell copies, tokens, and cards put
    /// onto the battlefield without being cast. Appended to preserve replay
    /// identities.
    WasCast,
    /// This object's current incarnation was cast by `you` (`CR 601.2i`,
    /// `CR 400.7d`, `CR 707.10`). Appended to preserve replay identities.
    WasCastByYou,
    /// This object's current incarnation was cast from the specified zone
    /// (`CR 601.2`, `CR 400.7d`, `CR 707.10`: *Prosper, Tome-Bound*, *Ash Zealot*,
    /// *Melek, Izzet Paragon*, *Party Thrasher*). False for uncast objects and
    /// spell copies. Appended to preserve replay identities.
    CastFromZone(ZoneRef),
    /// A card in a graveyard whose exact current graveyard incarnation was put
    /// there by `you` while surveilling this turn (`CR 701.25a`, `CR 400.7`;
    /// *Eye of Duskmantle*). Appended to preserve replay identities.
    SurveilledByYouThisTurn,
    /// Attacking `you` or a planeswalker `you` control (`CR 508.1`;
    /// `You,Planeswalker.YouCtrl`). Appended to preserve replay identities.
    AttackingYouOrYourPlaneswalker,
    /// Attacking a defender for which `you` are the defending player: `you`, a
    /// planeswalker you control, or a battle you protect (`CR 508.5`;
    /// *Kazuul, Tyrant of the Cliffs*). Appended to preserve replay identities.
    DefendingPlayerIsYou,
    /// Shares at least one card type with the resolving reference object (the
    /// spell or ability's first target, else triggering event object, `CR 300.1`;
    /// *Spirit-Sister's Call*). Appended to preserve replay identities.
    SharesCardTypeWithReference,
    /// Spell currently being cast (or cast-spell snapshot) whose blitz
    /// alternative cost was chosen (`CR 702.152a`; *Henzie "Toolbox" Torre*).
    /// Appended to preserve replay identities.
    CastForBlitz,
    /// Evaluates to `true` for a cast/prospective spell when no *earlier*
    /// spell cast by that spell's controller earlier this turn matched `filter`
    /// (*Anhelo*, *Ashad*, *Maelstrom Nexus*, *Peri Brown*, *The Fifteenth
    /// Doctor*, *The Twelfth Doctor*, *Wild-Magic Sorcerer*). Appended to
    /// preserve replay identities.
    FirstMatchingSpellThisTurn(&'static Filter),
    /// Controlled by a player who chose entry mode `u8` (`EnterModifier::EachPlayerChooseMode`;
    /// *Archangel of Strife*). Appended to preserve replay identities.
    ControlledByPlayerWhoChoseMode(u8),
    /// A token permanent created by this ability's source incarnation
    /// (`Rider::CreatedBy(source)`, *Faerie Artisans*). Appended to preserve replay identities.
    CreatedBySource,
    /// Permanent to which any currently resolution-remembered object is attached
    /// (*Unforge*). Appended to preserve replay identities.
    AttachedHostOfRemembered,
    /// Card or permanent owned by a player named by `PlayerRel` (*Imposing Grandeur*).
    /// Appended to preserve replay identities.
    OwnedBy(crate::PlayerRel),
    /// Controlled by `you` or a teammate (`CR 810.5`; same as [`Self::ControlledByYou`] in 1v1).
    /// Appended to preserve replay identities.
    ControlledByYourTeam,
    /// This object's current incarnation (`CR 400.7`) entered its current zone
    /// during the current turn, optionally from a zone matching `Some(from)`
    /// (`Some(ZoneRef::Battlefield)` for "put into a graveyard from the
    /// battlefield this turn" on *Brought Back*, *Faith's Reward*, *Second
    /// Sunrise*, *Grim Return*, *Activated Sleeper*; `Some(ZoneRef::Library)`
    /// for *Captain N'ghathrod*, *Kagha*; `Some(ZoneRef::Graveyard)` for
    /// *Celes*, *Kotis*; `None` for "put there this turn" / "exiled this turn"
    /// on *Banon*, *Maralen*). Appended to preserve replay identities.
    EnteredCurrentZoneThisTurn(Option<ZoneRef>),
    /// Exiled by `you` (`Rider::ExiledBy(you)`; *Haldan, Avid Arcanist*).
    /// Appended to preserve replay identities.
    ExiledByYou,
    /// Has a morph or megamorph ability (CR 702.37; *Backslide*, *Master of the Veil*,
    /// *Weaver of Lies*). Appended to preserve replay identities.
    HasMorph,
    /// Represented by a double-faced card or double-faced token (CR 712.1; *Tetzin*).
    /// Appended to preserve replay identities.
    DoubleFaced,
    /// Permanent that can transform — a transforming double-faced card or transforming
    /// double-faced token (CR 701.27d; *Tovolar*). Appended to preserve replay identities.
    CanTransform,
    /// Permanent with the flipped status (`Status::FLIPPED`, CR 710.3).
    /// Appended to preserve replay identities.
    Flipped,
    /// Has the alternative characteristics of an Omen, including copies (CR 720).
    /// Appended to preserve replay identities.
    HasOmen,
    /// Spell currently being cast (or cast-spell snapshot) whose flashback
    /// alternative cost was chosen (`CR 702.34a`; *Catalyst Stone*).
    /// Appended to preserve replay identities.
    CastForFlashback,
    /// Spell currently being cast (or cast-spell snapshot) whose dash
    /// alternative cost was chosen (`CR 702.109a`; *Warbringer*).
    /// Appended to preserve replay identities.
    CastForDash,
    /// Permanent on the battlefield with the solved designation (`CR 720.3b`;
    /// Murders at Karlov Manor Cases). Appended to preserve replay identities.
    Solved,
    /// Currently blocked in combat by an object remembered by the current
    /// resolution's [`crate::Effect::CaptureAffected`] scope (*Trial*).
    /// Appended to preserve replay identities.
    BlockedByRemembered,
    /// The mana cost is exactly this one (CR 202.1): Urza's Saga's "an
    /// artifact card with mana cost {0} or {1}". Walking Ballista's {X}{X} and
    /// a card with no mana cost (Treasure Vault) have mana value 0 (CR
    /// 202.3a, 107.3) and neither cost; `{0}` is a cost, and no cost is
    /// `ManaCost::ZERO`. Appended to preserve replay identities: inserted
    /// among the others on 06.12.2026, it moved the derived hash of every
    /// later variant, and 15 of 36 ranked records of that day stopped
    /// replaying.
    ManaCostIs(&'static baylee_core::mana::ManaCost),
    /// A spell at least this many mana of which, spent to cast it, a source
    /// of this kind produced (CR 106.3: the source of mana is the source of
    /// the ability that produced it), the kind as that source was when it
    /// made the mana: Inga and Esika's "if three or more mana from creatures
    /// was spent to cast it", Mastermind Plum's "if mana from a Treasure was
    /// spent to cast it". A creature tapped for convoke spends no mana (CR
    /// 702.51a). Read off the spell's own payment, so only while it is a spell
    /// it is asked of: a cast trigger's filter, checked as the spell becomes
    /// cast. Appended to preserve replay identities.
    ManaFromSpentAtLeast(SpentManaSource, u8),
    /// Alternative object restrictions chosen by the gift promise (CR 702.174a).
    ByGift {
        /// Without promising.
        ordinary: &'static Filter,
        /// With a promise.
        promised: &'static Filter,
    },
    /// Dealt damage this turn to a player the relation names, as the object
    /// it is now (CR 400.7), in combat or not: "target creature that dealt
    /// damage to you this turn" (*Reciprocate*) and, about the source itself,
    /// "if this creature dealt damage to an opponent this turn" (*Dunerider
    /// Outlaw*). An opponent who has left the game was dealt the damage all
    /// the same (CR 800.4a). Appended to preserve replay identities.
    DealtDamageToPlayerThisTurn(crate::effect::PlayerRel),
    /// Has toxic, whatever the number (CR 702.164a): "creature you control
    /// with toxic" (*Necrogen Rotpriest*). Read off the abilities the object
    /// has now, so one that lost them has none. Appended to preserve replay
    /// identities.
    HasToxic,
    // Lane filters.
    /// Goaded (CR 701.15b): "a goaded creature". The designation a spell or
    /// ability gave this incarnation, or a static ability that says it is
    /// goaded; a permanent that left the battlefield answers as it last was
    /// there. Appended to preserve replay identities.
    Goaded,
    /// Renowned (CR 702.112b): "a renowned creature you control". Appended to
    /// preserve replay identities.
    Renowned,
    /// A suspended card (CR 702.62b): in exile, with suspend and with a time
    /// counter on it. Appended to preserve replay identities.
    Suspended,
    /// A "transformed permanent" (CR 701.27g): a double-faced permanent with
    /// its back face up, however it got there and whichever kind of
    /// double-faced card it is. Never a permanent that is several cards
    /// (melded, merged), nor a copy that is represented by a single-faced
    /// card. Appended to preserve replay identities.
    Transformed,
    /// A spell cast using teamwork: its teamwork cost was paid as it was cast
    /// (`CostPart::Teamwork`). Asked of a spell on the stack.
    CastUsingTeamwork,
    /// Attacking alone (CR 506.5): attacking while no other creature is,
    /// however many were declared. Appended to preserve replay identities.
    AttackingAlone,
    /// A permanent another matching permanent is attached to: "a creature
    /// with a Communicator attached to it". The other way round is
    /// [`Self::AttachedTo`]. Appended to preserve replay identities.
    HasAttached(&'static Filter),
    /// One or more mana symbols of this color in the mana cost (CR 107.4),
    /// a hybrid symbol among them. Appended to preserve replay identities.
    ColorInManaCost(baylee_core::color::Color),
    /// Dealt combat damage since it became this permanent: "as long as they
    /// haven't dealt combat damage yet" is its negation. Appended to preserve
    /// replay identities.
    HasDealtCombatDamage,
    /// Has the same name (`CR 201.2`) as a permanent on the battlefield that
    /// matches the inner filter, which is read for the same player: "a card
    /// with the same name as a legendary permanent you control" (Key to the
    /// Side-Door). A nameless object shares a name with nothing (CR 201.2a).
    /// Lane "faults", appended to preserve replay identities.
    SharesNameWithPermanent(&'static Filter),
    // Lane "triggers2", appended to preserve replay identities.
    /// Attacking what [`DefenderIs`] describes (CR 508.1b), and nothing else:
    /// a creature attacking a planeswalker or a battle does not attack its
    /// controller or protector. As the filter of
    /// [`Trigger::Attacks`](crate::Trigger::Attacks) it is "whenever a creature
    /// attacks one of your opponents" and "whenever equipped creature attacks
    /// the monarch" (CR 508.3a), asked as the creature is declared.
    AttackingDefender(DefenderIs),
    /// Has the prepared designation (CR 723.3a).
    Prepared,
    /// A spell that matches, cast when its caster had already cast exactly
    /// `n - 1` matching spells this turn: "your fourth noncreature spell each
    /// turn". [`Self::FirstMatchingSpellThisTurn`] for any number, with the
    /// same memory of the spells cast before it.
    NthMatchingSpellThisTurn(u8, &'static Filter),
    // Lane mixed2.
    /// Has toughness at most an amount: "all creatures with toughness less than
    /// or equal to the number of Islands you control" (*Engulf the Shore*). An
    /// object without a toughness never matches. Appended to preserve replay
    /// identities.
    ToughnessAtMostAmount(&'static crate::Amount),
    /// Has toughness at least an amount; under [`Self::Not`] "with toughness less
    /// than this creature's toughness" (*Thunderkin Awakener*). An object without
    /// a toughness never matches. Appended to preserve replay identities.
    ToughnessAtLeastAmount(&'static crate::Amount),
    /// An activated or a triggered ability on the stack whose exact source
    /// matches this filter: "target activated or triggered ability you control
    /// from an artifact source" (*Scientist Supreme of A.I.M.*). The source is
    /// read as it is, or as it last existed (CR 113.7a). Appended to preserve
    /// replay identities.
    AbilityFrom(&'static Filter),
    /// A triggered ability on the stack whose exact source matches this filter:
    /// "target triggered ability you control" (*Strionic Resonator*). Under
    /// [`Self::Any`] the source is not asked for, so an ability without one, as
    /// an emblem's or the game's own, is matched too. Appended to preserve replay
    /// identities.
    TriggeredAbilityFrom(&'static Filter),
    /// An object "you've put" a counter of this kind on this turn, or any
    /// counter for `None` (*Kid Loki*, *La Forge, Thoughtful as Ever*): the
    /// player who put it is "you" (CR 122.6, counters it entered with
    /// included), and the object is still the one that got it (CR 400.7). It
    /// need not have the counter any more. Appended to preserve replay
    /// identities.
    YouPutCounterOnThisTurn(Option<crate::CounterKind>),
    /// Has a base power that compares so with a number: "with base power 1"
    /// (*Zinnia, Valley's Voice*). Base power is the power before anything that
    /// changes it without setting it: +X/+Y effects, counters and a switch
    /// (CR 208.4b, layers 7c and 7d). An object without a power never matches.
    /// Appended to preserve replay identities.
    BasePower(crate::AmountCmp, i16),
    /// Has a base toughness that compares so with a number; see
    /// [`Self::BasePower`]. Appended to preserve replay identities.
    BaseToughness(crate::AmountCmp, i16),
    /// Has a power that compares so with its own base power: "with power
    /// greater than its base power" (*Kutzil, Malamet Exemplar*). Appended to
    /// preserve replay identities.
    PowerAgainstBase(crate::AmountCmp),
    /// One restriction or the other by whether the spell's own optional cost was
    /// paid (`FaceDef::optional_cost`, CR 118.8b): "exile target creature with
    /// mana value 3 or less. If this spell was cast using teamwork, instead
    /// exile target creature" (*Cruel Alliance*). The cost is announced before
    /// the target (CR 601.2b, 601.2c). Appended to preserve replay identities.
    ByOptionalCost {
        /// Without paying.
        ordinary: &'static Filter,
        /// With the cost paid.
        paid: &'static Filter,
    },
    // --- lane "statics": append only at the end of this block ---
    /// The creature the source haunts from exile (CR 702.55b), as the object
    /// haunt's ability targeted, creature or not by now (CR 400.7). Appended to
    /// preserve replay identities.
    HauntedBySource,
    /// A card its own resolution put where it is: the last that happened to it
    /// on the stack was resolving, not being countered or losing its targets
    /// (CR 608.2n; haunt on a spell, CR 702.55a). Appended to preserve replay
    /// identities.
    LastResolved,
    /// "With the same name as this creature" (CR 201.2a): shares the source's
    /// name, as it is or last was; the source itself does too, so "another" is
    /// said beside it. Appended to preserve replay identities.
    SameNameAsSource,
    // --- end of the block of lane "statics" ---
    // Lane "effects", from here on.
    /// Mana value odd, or even; zero is even (CR 107.1). "Each other
    /// creature with mana value of the chosen quality" is one of the two per
    /// branch of the choice.
    ManaValueParity {
        /// `true` for odd.
        odd: bool,
    },
    // --- lane hand (22.12.2026) ---
    /// Emerged: the spell was cast for its emerge cost (CR 702.119a), or the
    /// permanent is what such a spell became (CR 400.7d), whether the card
    /// prints emerge or was given it: "whenever a creature you control
    /// enters, if it emerged" (*Xeketh, Revenist Faithful*). A creature put
    /// onto the battlefield, blinked or cast for any other cost did not
    /// emerge. It is a fact of the past, so a condition that read it once
    /// reads the same on resolution (CR 603.4). Recorded only while a card in
    /// the game asks. Appended to preserve replay identities.
    Emerged,
    /// Has dealt damage since it became the permanent it is: "as long as it
    /// hasn't dealt damage yet" (*Palladia-Mors, the Ruiner*) is its
    /// negation. Combat damage and any other counts, to a player or a
    /// permanent, whatever the permanent was a copy of then; damage that was
    /// prevented was not dealt (CR 615.1). One that left and came back is a
    /// new object (CR 400.7). Recorded only while a card in the game asks.
    /// Appended to preserve replay identities.
    HasDealtDamage,
    /// Matches the inner filter, with the greatest power among the
    /// permanents its controller controls that do, ties included ("a creature
    /// with the greatest power among creatures that player controls",
    /// *Crackling Doom*).
    GreatestPowerOfItsController(&'static Filter),
    // Lane effects2.
    /// Has {X} in its mana cost (CR 107.3): "whenever you cast a spell with
    /// {X} in its mana cost" (*Zaxara, the Exemplary*). The printed cost and
    /// not what was paid: an X announced as 0 and a spell cast without paying
    /// its mana cost keep it, and an additional or alternative cost with {X}
    /// does not give it. Appended to preserve replay identities.
    XInManaCost,
    /// A loyalty ability on the stack (CR 606.2): "counter target loyalty
    /// ability of a planeswalker" (*Verdant Command*), beside
    /// [`Filter::ActivatedAbilityFrom`] for whose it is. Not every activated
    /// ability of a planeswalker is one. Appended to preserve replay
    /// identities.
    LoyaltyAbility,
    /// A prepared spell: the copy of a permanent's prepare spell that was cast
    /// from exile because the permanent was prepared (CR 723.3c), or a copy of
    /// one on the stack. [`Self::Prepared`] is the permanent. Appended to
    /// preserve replay identities.
    PreparedSpell,
    /// Has the same name (`CR 201.2`) as the reference object: "cards in all
    /// graveyards with the same name as that spell" (the Shrines of Odyssey).
    SharesNameWithReference,
    /// Has the same name (`CR 201.2`) as a card in a graveyard that matches
    /// the inner filter, which is read for the same player: "an instant card
    /// with the same name as a card in your graveyard" (Frostpyre Arcanist).
    SharesNameWithCardInGraveyard(&'static Filter),
    // --- lane "newsets" ---
    /// Is attached to a player the relation names, whoever controls it:
    /// "each Aura attached to you", "Curses attached to that player" (CR
    /// 303.4b). [`Self::AttachedTo`] asks the same about an object.
    AttachedToPlayer(crate::effect::PlayerRel),
    // Lane "targets", December 2026.
    /// Power no greater than the reference object's, which is the first target
    /// where a second one is measured against it ("target creature with power
    /// less than or equal to that creature's power", Spawnbroker). Compared as
    /// printed numbers are, so a negative power is less than 0. Appended to
    /// preserve replay identities.
    PowerAtMostReference,
    // League cards (appended to preserve replay identities).
    /// It was exerted this turn, by whatever and whoever (CR 701.43a): "if
    /// this creature hasn't been exerted this turn".
    ExertedThisTurn,
    /// Whoever controls it is what the clause says of a player: "whose
    /// controller was dealt combat damage by this creature this turn".
    ControllerIs(DefenderIs),
    /// Mana value at most the amount as the object's own controller counts it:
    /// "you" inside the amount is that player ("mana value less than or equal
    /// to the number of cards in its controller's graveyard").
    CmcAtMostItsControllers(&'static crate::Amount),
    /// A spell or ability on the stack that targets you.
    TargetsYou,
    /// This object dealt damage to a player or object this turn, including
    /// itself. [`Self::DealtDamageThisTurn`] checks the recipient instead.
    HasDealtDamageThisTurn,
    // Lane codegen-061.
    /// [`Self::GreatestPowerOfItsController`] with the mana value: "a creature
    /// or planeswalker with the greatest mana value among creatures and
    /// planeswalkers they control" (*Soul Shatter*), ties included.
    GreatestManaValueOfItsController(&'static Filter),
    /// Has the ability a keyword names, printed or given: "a card with
    /// cycling" (*Zenith Flare*), "if it has mutate" (*Pollywog Symbiote*).
    /// The keywords a [`crate::KeywordSet`] holds are [`Self::HasKeyword`].
    WithAbility(NamedAbility),
    /// Its power compared with its own toughness: "toughness greater than its
    /// power" is `LessThan` (*Plagon, Lord of the Beach*). What has neither is
    /// not compared.
    PowerAgainstToughness(crate::AmountCmp),
    /// "With total power and toughness 5 or less" (*Cut Down*).
    PowerPlusToughnessAtMost(i16),
    /// A spell for which that much mana was spent to cast it: "if at least
    /// four mana was spent to cast it" (*Sahagin*), "if no mana was spent to
    /// cast it" (*Roiling Vortex*). Mana that paid for additional costs
    /// counts, and a spell nobody paid for had none.
    ManaSpentToCast(crate::AmountCmp, &'static crate::Amount),
    /// "If the amount of mana spent to cast it was less than its mana value"
    /// (*Ancient Cellarspawn*), X included (CR 202.3e).
    ManaSpentBelowItsManaValue,
}

/// A keyword ability [`Filter::WithAbility`] asks for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum NamedAbility {
    /// Cycling, typecycling included (CR 702.29f).
    Cycling,
    /// Flashback (CR 702.34).
    Flashback,
    /// Disturb (CR 702.146).
    Disturb,
    /// Convoke (CR 702.51).
    Convoke,
    /// Cascade (CR 702.85).
    Cascade,
    /// Mutate (CR 702.140).
    Mutate,
    /// Any ability at all, keyword or not, whatever zone it works in:
    /// "creatures with no abilities" (*Muraganda Petroglyphs*) is its
    /// negation. What an effect only says about the object ("can't block")
    /// is not an ability of it.
    Any,
}

/// What a creature is attacking ([`Filter::AttackingDefender`]), or what the
/// player it attacked is ([`Condition::AttackedPlayerIs`](crate::Condition)).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DefenderIs {
    /// A player the relation names. `DefendingPlayer` is the player the
    /// source of the ability attacks, so "other creatures attacking that
    /// player".
    Player(crate::effect::PlayerRel),
    /// The player who is the monarch.
    Monarch,
    /// A player who has more life than you.
    PlayerWithMoreLifeThanYou,
    /// A player no opponent of yours has more life than.
    PlayerNoOpponentTops,
    /// A player who controls at least this many permanents that match.
    PlayerControlling(&'static Filter, u8),
    /// A planeswalker a player the relation names controls.
    PlaneswalkerOf(crate::effect::PlayerRel),
    /// A battle.
    Battle,
    // Lane "statics", 23.12.2026.
    /// A player with at least this many cards in their graveyard. Appended to
    /// preserve replay identities.
    PlayerWithGraveyardOf(u8),
    // League cards (appended to preserve replay identities).
    /// A player the source dealt combat damage this turn, as the object it is
    /// or last was on the battlefield (CR 400.7).
    DealtCombatDamageBySourceThisTurn,
}

/// What kind of source produced mana a spell was cast with
/// ([`Filter::ManaFromSpentAtLeast`]), fixed as the mana is made.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum SpentManaSource {
    /// A creature (Inga and Esika).
    Creature,
    /// A Treasure (Mastermind Plum, Smaug).
    Treasure,
}

/// Zone references for filters (engine zones, DSL view).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ZoneRef {
    /// The battlefield.
    Battlefield,
    /// The stack.
    Stack,
    /// A library.
    Library,
    /// A hand.
    Hand,
    /// A graveyard.
    Graveyard,
    /// Exile.
    Exile,
    /// The command zone.
    Command,
    /// Any zone except the battlefield ("cards you own that aren't on the
    /// battlefield").
    NotBattlefield,
    /// On the battlefield or in the command zone (CR 113.6b: The Ur-Dragon's
    /// eminence static ability).
    BattlefieldOrCommand,
}

/// An expansion referenced by an expansion-symbol / original-printing rule
/// (CR 206.3a: City in a Bottle, Golgothian Sylex).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum OriginalExpansion {
    /// The *Arabian Nights* expansion (City in a Bottle, CR 206.3a).
    ArabianNights,
    /// The *Antiquities* expansion (Golgothian Sylex, CR 206.3a).
    Antiquities,
}

static ARABIAN_NIGHTS_NAMES: &[&str] = &[
    "Abu Ja'far",
    "Aladdin",
    "Aladdin's Lamp",
    "Aladdin's Ring",
    "Ali Baba",
    "Ali from Cairo",
    "Army of Allah",
    "Bazaar of Baghdad",
    "Bird Maiden",
    "Bottle of Suleiman",
    "Brass Man",
    "Camel",
    "City in a Bottle",
    "City of Brass",
    "Cuombajj Witches",
    "Cyclone",
    "Dancing Scimitar",
    "Dandân",
    "Desert",
    "Desert Nomads",
    "Desert Twister",
    "Diamond Valley",
    "Drop of Honey",
    "Ebony Horse",
    "El-Hajjâj",
    "Elephant Graveyard",
    "Erg Raiders",
    "Erhnam Djinn",
    "Eye for an Eye",
    "Fishliver Oil",
    "Flying Carpet",
    "Flying Men",
    "Ghazbán Ogre",
    "Giant Tortoise",
    "Guardian Beast",
    "Hasran Ogress",
    "Hurr Jackal",
    "Ifh-Bíff Efreet",
    "Island Fish Jasconius",
    "Island of Wak-Wak",
    "Jandor's Ring",
    "Jandor's Saddlebags",
    "Jeweled Bird",
    "Jihad",
    "Junún Efreet",
    "Juzám Djinn",
    "Khabál Ghoul",
    "King Suleiman",
    "Kird Ape",
    "Library of Alexandria",
    "Magnetic Mountain",
    "Merchant Ship",
    "Metamorphosis",
    "Mijae Djinn",
    "Moorish Cavalry",
    "Nafs Asp",
    "Oasis",
    "Old Man of the Sea",
    "Oubliette",
    "Piety",
    "Pyramids",
    "Repentant Blacksmith",
    "Ring of Ma'rûf",
    "Rukh Egg",
    "Sandals of Abdallah",
    "Sandstorm",
    "Serendib Djinn",
    "Serendib Efreet",
    "Shahrazad",
    "Sindbad",
    "Singing Tree",
    "Sorceress Queen",
    "Stone-Throwing Devils",
    "Unstable Mutation",
    "War Elephant",
    "Wyluli Wolf",
    "Ydwen Efreet",
];

static ANTIQUITIES_NAMES: &[&str] = &[
    "Amulet of Kroog",
    "Argivian Archaeologist",
    "Argivian Blacksmith",
    "Argothian Pixies",
    "Argothian Treefolk",
    "Armageddon Clock",
    "Artifact Blast",
    "Artifact Possession",
    "Artifact Ward",
    "Ashnod's Altar",
    "Ashnod's Battle Gear",
    "Ashnod's Transmogrant",
    "Atog",
    "Battering Ram",
    "Bronze Tablet",
    "Candelabra of Tawnos",
    "Circle of Protection: Artifacts",
    "Citanul Druid",
    "Clay Statue",
    "Clockwork Avian",
    "Colossus of Sardia",
    "Coral Helm",
    "Crumble",
    "Cursed Rack",
    "Damping Field",
    "Detonate",
    "Drafna's Restoration",
    "Dragon Engine",
    "Dwarven Weaponsmith",
    "Energy Flux",
    "Feldon's Cane",
    "Gaea's Avenger",
    "Gate to Phyrexia",
    "Goblin Artisans",
    "Golgothian Sylex",
    "Grapeshot Catapult",
    "Haunting Wind",
    "Hurkyl's Recall",
    "Ivory Tower",
    "Jalum Tome",
    "Martyrs of Korlis",
    "Mightstone",
    "Millstone",
    "Mishra's Factory",
    "Mishra's War Machine",
    "Mishra's Workshop",
    "Obelisk of Undoing",
    "Onulet",
    "Orcish Mechanics",
    "Ornithopter",
    "Phyrexian Gremlins",
    "Power Artifact",
    "Powerleech",
    "Priest of Yawgmoth",
    "Primal Clay",
    "Rakalite",
    "Reconstruction",
    "Reverse Polarity",
    "Rocket Launcher",
    "Sage of Lat-Nam",
    "Shapeshifter",
    "Shatterstorm",
    "Staff of Zegon",
    "Strip Mine",
    "Su-Chi",
    "Tablet of Epityr",
    "Tawnos's Coffin",
    "Tawnos's Wand",
    "Tawnos's Weaponry",
    "Tetravus",
    "The Rack",
    "Titania's Song",
    "Transmute Artifact",
    "Triskelion",
    "Urza's Avenger",
    "Urza's Chalice",
    "Urza's Mine",
    "Urza's Miter",
    "Urza's Power Plant",
    "Urza's Tower",
    "Wall of Spears",
    "Weakstone",
    "Xenic Poltergeist",
    "Yawgmoth Demon",
    "Yotian Soldier",
];

impl OriginalExpansion {
    /// Whether `name` is a card name originally printed in this expansion.
    #[must_use]
    pub fn contains_name(self, name: &str) -> bool {
        let names = match self {
            Self::ArabianNights => ARABIAN_NIGHTS_NAMES,
            Self::Antiquities => ANTIQUITIES_NAMES,
        };
        names.binary_search(&name).is_ok()
    }
}

impl Filter {
    // Compose filters inline (`Filter::And(&[A, B])`) — in `static` context
    // the slice promotes to `'static` automatically, so a card needs a
    // `static` of its own only for a filter it refers to more than once.
    //
    // The constants below are the ones the pool kept reinventing: "a
    // creature" was written out as `HasType(TypeSet::CREATURE)` in a
    // differently-named `static` in twenty-six card files, which is
    // twenty-six chances to write `LacksType` by accident and no way to
    // grep for the ones that did.

    /// A creature.
    pub const CREATURE: Self = Self::HasType(TypeSet::CREATURE);
    /// An artifact.
    pub const ARTIFACT: Self = Self::HasType(TypeSet::ARTIFACT);
    /// An enchantment.
    pub const ENCHANTMENT: Self = Self::HasType(TypeSet::ENCHANTMENT);
    /// A land.
    pub const LAND: Self = Self::HasType(TypeSet::LAND);
    /// A planeswalker.
    pub const PLANESWALKER: Self = Self::HasType(TypeSet::PLANESWALKER);
    /// An instant.
    pub const INSTANT: Self = Self::HasType(TypeSet::INSTANT);
    /// A sorcery.
    pub const SORCERY: Self = Self::HasType(TypeSet::SORCERY);
    /// Anything that is not a land — "nonland permanent".
    pub const NONLAND: Self = Self::LacksType(TypeSet::LAND);
    /// Anything that is not a creature.
    pub const NONCREATURE: Self = Self::LacksType(TypeSet::CREATURE);
    /// A basic land — the *supertype* Basic plus the land type (CR 205.4a),
    /// which is why it is two clauses and not a type check.
    ///
    /// The clause order is the one the pool already used, so swapping a
    /// hand-written filter for this constant is provably the same data and
    /// not merely the same meaning.
    pub const BASIC_LAND: Self = Self::And(&[Self::HasSupertype(SupertypeSet::BASIC), Self::LAND]);
    /// An instant or a sorcery.
    pub const INSTANT_OR_SORCERY: Self = Self::Or(&[
        Self::HasType(TypeSet::INSTANT),
        Self::HasType(TypeSet::SORCERY),
    ]);
    /// An artifact or an enchantment.
    pub const ARTIFACT_OR_ENCHANTMENT: Self = Self::Or(&[Self::ARTIFACT, Self::ENCHANTMENT]);
    /// An artifact or a creature — what a clone copies and what half the
    /// removal in this pool points at.
    pub const ARTIFACT_OR_CREATURE: Self = Self::Or(&[Self::ARTIFACT, Self::CREATURE]);
    /// An artifact, a creature, or an enchantment.
    pub const ARTIFACT_CREATURE_OR_ENCHANTMENT: Self =
        Self::Or(&[Self::ARTIFACT, Self::CREATURE, Self::ENCHANTMENT]);
    /// A creature or a planeswalker — the two things damage and destruction
    /// point at, and the most-written filter in the pool that had no name:
    /// four writings in three card files, one of which wrote it twice.
    pub const CREATURE_OR_PLANESWALKER: Self = Self::Or(&[Self::CREATURE, Self::PLANESWALKER]);
    /// A land that is not basic.
    ///
    /// `Not(&HasSupertype(BASIC))` and not a `LacksSupertype`, because that
    /// is the spelling both writings already used and the one the script
    /// reader builds from `Land.nonBasic`.
    pub const NONBASIC_LAND: Self = Self::And(&[
        Self::LAND,
        Self::Not(&Self::HasSupertype(SupertypeSet::BASIC)),
    ]);
    /// A creature that is not a token.
    pub const NONTOKEN_CREATURE: Self = Self::And(&[Self::CREATURE, Self::Not(&Self::IsToken)]);
    /// A creature other than the source ("another creature").
    pub const ANOTHER_CREATURE: Self = Self::And(&[Self::CREATURE, Self::Another]);
    /// A legendary creature.
    ///
    /// Noun first, like its neighbours and like [`f!`](crate::f) — four card
    /// files had written this out, three of them generated, and the order
    /// they all used is the one kept here so that the swap is provably the
    /// same data.
    pub const LEGENDARY_CREATURE: Self =
        Self::And(&[Self::CREATURE, Self::HasSupertype(SupertypeSet::LEGENDARY)]);
    /// A creature that is attacking.
    pub const ATTACKING_CREATURE: Self = Self::And(&[Self::CREATURE, Self::Attacking]);
    /// A creature you control.
    pub const YOUR_CREATURE: Self = Self::And(&[Self::CREATURE, Self::ControlledByYou]);
    /// A creature an opponent controls.
    pub const OPPONENT_CREATURE: Self = Self::And(&[Self::CREATURE, Self::ControlledByOpponent]);
    /// A land you control.
    ///
    /// Noun first, and here that is a decision rather than a habit: the pool
    /// wrote this one adjective first, so the byte-identical spelling would
    /// have been `And(&[ControlledByYou, LAND])` — and that is the one order
    /// this constant may not have, because [`f!`](crate::f) expands
    /// `f!(your LAND)` noun first and a constant the macro cannot spell is a
    /// filter with two names again. So the clauses moved instead: ten slow
    /// lands count this one and the commit that reordered them names every
    /// card whose dump changed.
    pub const YOUR_LAND: Self = Self::And(&[Self::LAND, Self::ControlledByYou]);
    /// A basic land you control.
    ///
    /// Noun first for the reason [`Self::YOUR_LAND`] gives; the noun is
    /// [`Self::BASIC_LAND`], so this nests rather than listing three
    /// clauses, which is what `f!(your BASIC_LAND)` builds — and is why the
    /// ten battle lands that count it are the only cards that may use it.
    /// A card that flattens the three clauses is a different filter and
    /// keeps its own.
    pub const YOUR_BASIC_LAND: Self = Self::And(&[Self::BASIC_LAND, Self::ControlledByYou]);
    /// An artifact you control.
    pub const YOUR_ARTIFACT: Self = Self::And(&[Self::ARTIFACT, Self::ControlledByYou]);
    /// A commander you both own and control (CR 903.3c–d).
    pub const YOUR_COMMANDER: Self =
        Self::And(&[Self::IsCommander, Self::ControlledByYou, Self::OwnedByYou]);
    /// Any commander on the battlefield under your control (CR 903.3d).
    pub const COMMANDER_YOU_CONTROL: Self = Self::And(&[Self::IsCommander, Self::ControlledByYou]);
    /// A creature you control other than the source — "another creature you
    /// control".
    ///
    /// Spelled out rather than shortened to `ANOTHER_YOUR_CREATURE`, because
    /// [`Self::ANOTHER_CREATURE`] is already taken and means something else:
    /// a creature other than the source, *whoever* controls it. The two
    /// differ by one clause and by every card that reads them, so the longer
    /// name is the cheap half of that bargain.
    ///
    /// The clause order is `your` before `another`, which matches
    /// `ANOTHER_ALLY` in `baylee-cards`. It has to be *a* choice rather than
    /// the obvious one, because this is the first constant whose English
    /// [`f!`](crate::f) can spell two ways: `f!(your another CREATURE)` is
    /// this, and `f!(another your CREATURE)` is the same objects in a
    /// different order — a different `Filter` and a different hash.
    /// `the_filter_macro_cannot_be_trusted_to_spell_an_order` in `build.rs`
    /// is that fact as a build failure.
    pub const ANOTHER_CREATURE_YOU_CONTROL: Self =
        Self::And(&[Self::CREATURE, Self::ControlledByYou, Self::Another]);
    /// "A creature you control with power 4 or greater" — the sentence the
    /// *ferocious* cards test, and the one Bonders' Enclave, Garruk's
    /// Uprising, Temur Ascendancy and Fanatic of Rhonas had each written out
    /// for themselves.
    ///
    /// Named for the sentence and not for the word: ferocious is an ability
    /// word (CR 207.2c) and means nothing to the rules, and one card of the
    /// four prints it. The power is the one read after the layers (CR 613),
    /// so a 1/1 under an anthem that makes it 4/4 counts, which is what a
    /// player at the table sees.
    ///
    /// It nests [`Self::YOUR_CREATURE`] rather than flattening it, because
    /// that is the order all four cards already wrote, so the swap is the
    /// same data and not merely the same meaning.
    pub const YOUR_CREATURE_WITH_POWER_4_OR_GREATER: Self =
        Self::And(&[Self::YOUR_CREATURE, Self::PowerAtLeast(4)]);
    /// Either this permanent or the creature currently paired with it via
    /// soulbond ("each of those creatures", CR 702.95a–e).
    pub const SOULBOND_PAIR: Self = Self::Or(&[Self::This, Self::PairedWithSource]);
    /// Your Ring-bearer (`CR 701.54a–e`), noun first like [`Self::YOUR_CREATURE`].
    pub const YOUR_RING_BEARER: Self = Self::And(&[Self::RingBearer, Self::ControlledByYou]);
    /// A modified creature you control (`CR 700.9`), noun first like [`Self::YOUR_RING_BEARER`].
    pub const YOUR_MODIFIED_CREATURE: Self = Self::And(&[Self::Modified, Self::ControlledByYou]);
}

#[cfg(test)]
mod expansion_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// Every constant this file declares, beside the name it is declared
    /// under.
    ///
    /// Hand-written because what is compared here is the *value* and no
    /// reader of the text can supply one — and held against the
    /// declarations below, so a constant added tomorrow fails the check
    /// rather than being quietly left out of every comparison in this
    /// module.
    const NAMED: &[(&str, Filter)] = &[
        ("CREATURE", Filter::CREATURE),
        ("ARTIFACT", Filter::ARTIFACT),
        ("ENCHANTMENT", Filter::ENCHANTMENT),
        ("LAND", Filter::LAND),
        ("PLANESWALKER", Filter::PLANESWALKER),
        ("INSTANT", Filter::INSTANT),
        ("SORCERY", Filter::SORCERY),
        ("NONLAND", Filter::NONLAND),
        ("NONCREATURE", Filter::NONCREATURE),
        ("BASIC_LAND", Filter::BASIC_LAND),
        ("INSTANT_OR_SORCERY", Filter::INSTANT_OR_SORCERY),
        ("ARTIFACT_OR_ENCHANTMENT", Filter::ARTIFACT_OR_ENCHANTMENT),
        ("ARTIFACT_OR_CREATURE", Filter::ARTIFACT_OR_CREATURE),
        (
            "ARTIFACT_CREATURE_OR_ENCHANTMENT",
            Filter::ARTIFACT_CREATURE_OR_ENCHANTMENT,
        ),
        ("CREATURE_OR_PLANESWALKER", Filter::CREATURE_OR_PLANESWALKER),
        ("NONBASIC_LAND", Filter::NONBASIC_LAND),
        ("NONTOKEN_CREATURE", Filter::NONTOKEN_CREATURE),
        ("ANOTHER_CREATURE", Filter::ANOTHER_CREATURE),
        ("LEGENDARY_CREATURE", Filter::LEGENDARY_CREATURE),
        ("ATTACKING_CREATURE", Filter::ATTACKING_CREATURE),
        ("YOUR_CREATURE", Filter::YOUR_CREATURE),
        ("OPPONENT_CREATURE", Filter::OPPONENT_CREATURE),
        ("YOUR_LAND", Filter::YOUR_LAND),
        ("YOUR_BASIC_LAND", Filter::YOUR_BASIC_LAND),
        ("YOUR_ARTIFACT", Filter::YOUR_ARTIFACT),
        ("YOUR_COMMANDER", Filter::YOUR_COMMANDER),
        ("COMMANDER_YOU_CONTROL", Filter::COMMANDER_YOU_CONTROL),
        (
            "ANOTHER_CREATURE_YOU_CONTROL",
            Filter::ANOTHER_CREATURE_YOU_CONTROL,
        ),
        (
            "YOUR_CREATURE_WITH_POWER_4_OR_GREATER",
            Filter::YOUR_CREATURE_WITH_POWER_4_OR_GREATER,
        ),
        ("SOULBOND_PAIR", Filter::SOULBOND_PAIR),
        ("YOUR_RING_BEARER", Filter::YOUR_RING_BEARER),
        ("YOUR_MODIFIED_CREATURE", Filter::YOUR_MODIFIED_CREATURE),
    ];

    /// The table above is the file below. Read out of the source for the
    /// reason `the_authoring_contract_names_every_filter_constant` reads it:
    /// a list retyped and left alone is the same defect the constants exist
    /// to end, one layer up.
    #[test]
    fn the_table_is_every_constant_this_file_declares() {
        let declared: Vec<&str> = include_str!("filter.rs")
            .lines()
            .filter_map(|line| line.trim().strip_prefix("pub const "))
            .filter_map(|rest| rest.split(':').next())
            .map(str::trim)
            .collect();
        let listed: Vec<&str> = NAMED.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            declared, listed,
            "the table and the declarations have drifted — in this order, \
             because a constant belongs beside the ones it is built from"
        );
    }

    /// **No filter has two names.** Two constants that are the same data are
    /// the sin this module's head describes from the other side: `eval`
    /// cannot tell them apart, `state::filter_hash` gives them one hash, and
    /// a card author picking between them is choosing a synonym while
    /// believing they chose a meaning.
    ///
    /// It is a real hazard rather than a tidy one, because these are built
    /// out of each other: `NONCREATURE` and `NONLAND` differ by one
    /// `TypeSet` constant, and `ARTIFACT_OR_CREATURE` and
    /// `ARTIFACT_OR_ENCHANTMENT` by one clause.
    #[test]
    fn no_two_constants_are_the_same_filter() {
        for (i, (name, filter)) in NAMED.iter().enumerate() {
            for (other, twin) in &NAMED[i + 1..] {
                assert_ne!(
                    filter, twin,
                    "{name} and {other} are one filter under two names"
                );
            }
        }
        assert!(NAMED.len() >= 24, "read {} constants", NAMED.len());
    }

    /// **The same objects are not the same filter**, which is the sentence
    /// [`Filter::LacksType`] is documented with and the reason it exists at
    /// all. Each pair below matches exactly the same objects in every game
    /// state there is, and each is two distinct pieces of data — so a card
    /// that writes the wrong one is correct in play and a second name for a
    /// filter that already had one.
    #[test]
    fn two_spellings_of_one_predicate_are_two_filters() {
        static NOT_A_CREATURE: Filter = Filter::HasType(TypeSet::CREATURE);
        assert_ne!(
            Filter::NONCREATURE,
            Filter::Not(&NOT_A_CREATURE),
            "`LacksType(t)` is the one spelling for \"not a creature\""
        );

        assert_ne!(
            Filter::INSTANT_OR_SORCERY,
            Filter::HasType(TypeSet::INSTANT.union(TypeSet::SORCERY)),
            "`HasType` asks `intersects`, so a two-type set is already an \
             \"or\" — and it is not the `Or` the pool writes"
        );

        assert_ne!(
            Filter::YOUR_LAND,
            Filter::And(&[Filter::ControlledByYou, Filter::LAND]),
            "the same two clauses the other way round"
        );

        assert_ne!(
            Filter::YOUR_BASIC_LAND,
            Filter::And(&[
                Filter::HasSupertype(SupertypeSet::BASIC),
                Filter::LAND,
                Filter::ControlledByYou,
            ]),
            "and `YOUR_BASIC_LAND` nests its noun rather than flattening it"
        );
    }

    /// The clause order of every compound constant, which is data and not
    /// style: `f!` spells one order, `state::filter_hash` hashes the order,
    /// and the commit that introduced each of these proved it byte-identical
    /// to what the cards already wrote. Noun first throughout, with the
    /// nesting `YOUR_BASIC_LAND` documents.
    #[test]
    fn every_compound_constant_keeps_the_order_it_was_proved_against() {
        assert_eq!(
            Filter::BASIC_LAND,
            Filter::And(&[Filter::HasSupertype(SupertypeSet::BASIC), Filter::LAND]),
            "the supertype first, which is the order CR 205.4a reads in too"
        );
        assert_eq!(
            Filter::YOUR_LAND,
            Filter::And(&[Filter::LAND, Filter::ControlledByYou])
        );
        assert_eq!(
            Filter::YOUR_BASIC_LAND,
            Filter::And(&[Filter::BASIC_LAND, Filter::ControlledByYou])
        );
        assert_eq!(
            Filter::ANOTHER_CREATURE_YOU_CONTROL,
            Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]),
            "your before another — the one order `f!` can spell two ways"
        );
        assert_eq!(
            Filter::YOUR_CREATURE_WITH_POWER_4_OR_GREATER,
            Filter::And(&[Filter::YOUR_CREATURE, Filter::PowerAtLeast(4)]),
            "the noun nested, as the four cards that wrote it had it"
        );
        assert_eq!(
            Filter::NONBASIC_LAND,
            Filter::And(&[
                Filter::LAND,
                Filter::Not(&Filter::HasSupertype(SupertypeSet::BASIC)),
            ]),
            "`Not(HasSupertype)` and not a `LacksSupertype` that does not exist"
        );
        assert_eq!(
            Filter::ARTIFACT_CREATURE_OR_ENCHANTMENT,
            Filter::Or(&[Filter::ARTIFACT, Filter::CREATURE, Filter::ENCHANTMENT]),
            "and an `Or` is written in the order the card prints the words"
        );
    }
}
