//! How much an effect does: a number, or a count read off the game.

use super::{CounterKind, Filter, ZoneSel};

/// A computed number (CR 107.1).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
#[part(Amount)]
pub enum Amount {
    /// A fixed value.
    Fixed(u32),
    /// Total life opponents have lost this turn; later gains do not subtract.
    OpponentsLifeLostThisTurn,
    /// Creature arrivals under your control this turn, including departed entrants.
    CreaturesEnteredUnderYourControlThisTurn,
    /// The value of X chosen at cast time.
    X,
    /// X if this spell was foretold, otherwise the stated amount. The rider
    /// is on the spell, not on a later permanent incarnation (CR 702.143c).
    XIfSourceWasForetold {
        /// Amount for an ordinary cast or another non-foretold source.
        otherwise: u32,
    },
    /// The negated value of X (Toxic Deluge's `-X/-X`; evaluated as a
    /// negative at use sites).
    NegX,
    /// The value of X plus the controller's commander-cast count
    /// (Commander's Insight).
    XPlusCommanderCasts,
    /// Twice X (Heliod's Intervention).
    DoubleX,
    /// Number of distinct colors among battlefield objects matching the
    /// filter (General Tazri).
    DistinctColorsAmong(&'static Filter),
    /// Number of distinct **basic land types** among battlefield objects
    /// matching the filter — the count every "domain" card spells out.
    ///
    /// Domain is an ability word and so has no rules meaning of its own
    /// (CR 207.2c): what the card actually says is "for each basic land
    /// type among lands you control", which is why this takes a filter
    /// rather than being a bare `Domain` variant with "lands you control"
    /// hidden inside the engine.
    ///
    /// It is not [`Amount::CountOf`] and not [`Amount::DistinctColorsAmong`],
    /// which is what left three cards in the pool unwritable: `CountOf`
    /// counts *objects*, so one Tundra answers 1 where the card wants 2 and
    /// two Forests answer 2 where the card wants 1; and a land is
    /// colourless, so the colour count answers 0 for any of them. The five
    /// types are CR 305.6's, and no other land type counts.
    BasicLandTypesAmong(&'static Filter),
    /// A fixed negative value (-N at use sites).
    NegXFixed(u32),
    /// The power of the first target (last known characteristics).
    TargetPower,
    /// The toughness of the first target (last known characteristics).
    TargetToughness,
    /// The power of the ability's own source (Esper Sentinel's tax).
    ///
    /// Read off the *projected* characteristics, so an anthem or a counter
    /// raises it — which is the whole reason the card prints `{X}` instead
    /// of `{1}`. A source that is not a creature, or that has left the
    /// battlefield, counts as zero rather than as its printed number: an
    /// ability whose amount comes off a permanent has nothing to read when
    /// the permanent is gone.
    SourcePower,
    /// Creatures currently blocking the source beyond the first (CR 702.23b).
    BlockersBeyondFirst,
    /// How many counters of a kind are on the ability's own source — Aether
    /// Vial's "the number of charge counters on this artifact", cumulative
    /// upkeep's "for each age counter on it" (CR 702.24a).
    ///
    /// Resolution reads the source's current incarnation or its captured last
    /// battlefield information if it left (CR 608.2h), including a source
    /// sacrificed to pay the ability's cost. Outside resolution this is a live
    /// count only. Earlier instructions' counter changes are visible.
    CountersOnSource(CounterKind),
    /// Number of counters of this kind held by the player evaluating the effect or cost.
    CountersOnYou(CounterKind),
    /// Devotion to the color produced by an `AddMana` instruction (CR 700.5).
    /// Evaluated per available color by mana resolution; zero without that context.
    DevotionToManaColor,
    /// The mana value of the first target (Reanimate's life loss).
    TargetCmc,
    /// The triggering event's amount, including damage, life gained or lost,
    /// counters placed, or a group's matching attackers or discarded cards.
    /// Zero when the event supplies no amount.
    EventAmount,
    /// Last battlefield toughness of the event permanent, captured on its
    /// triggered ability. Negative values count as zero.
    EventLastToughness,
    /// Power of the event permanent (or its last battlefield power if it left,
    /// CR 608.2h). Negative values count as zero.
    EventPower,
    /// "The sacrificed creature's mana value": the mana value, as it last
    /// existed on the battlefield (CR 608.2h), of the permanent sacrificed
    /// to pay the cost of the spell or ability that is resolving (Eldritch
    /// Evolution, Neoform, Birthing Pod).
    ///
    /// Read off the stack object, which is where the payment wrote it down:
    /// a spell's `Sacrifice` additional cost in the cast wizard, an
    /// activation's in `pay_cost`. A single card exiled as an activation
    /// cost and a sacrifice on resolution also fill this record.
    /// Without a recorded payment the amount is zero.
    SacrificedManaValue,
    /// "The sacrificed creature's power" (Kazuul's Fury, Life Chisel's
    /// sibling Miren): as [`Self::SacrificedManaValue`], the power it had
    /// as it last existed on the battlefield (CR 608.2h). Never negative.
    SacrificedPower,
    /// "The sacrificed creature's toughness" (Diamond Valley, Miren, the
    /// Moaning Well): likewise, its toughness. Never negative.
    SacrificedToughness,
    /// "The total power of the creatures sacrificed this way" (Sword of the
    /// Ages, Angelic Aberration, Disciple of Bolas): the sum of the powers the
    /// permanents sacrificed during this resolution or via a `CostPart::Sacrifice*`
    /// payment had as they last existed on the battlefield (CR 608.2h), floored
    /// at 0 (CR 107.1b).
    SacrificedTotalPower,
    /// "The amount of mana spent to cast this spell" (Memory Deluge): what
    /// the cast paid in mana (CR 601.2h), read off the stack object where
    /// the payment wrote it, as [`Self::SacrificedManaValue`] is. A free
    /// cast spent none; a flashback spent its flashback cost.
    ManaSpentToCast,
    /// Actual units of this mana type assigned to the printed X payment,
    /// excluding fixed, additional and increased costs. No payment means zero.
    ManaTypeSpentOnX(baylee_core::mana::ManaColor),
    /// "The tapped creature's power": the power of the permanent a
    /// `CostPart::TapOther` tapped to pay the cost of the ability that is
    /// resolving — station's "put a number of charge counters on this
    /// permanent equal to the tapped creature's power" (CR 702.184a). Its
    /// power as the effect applies while it is still on the battlefield as
    /// the same object, and as it last existed there otherwise (CR 608.2h).
    ///
    /// The creature is not a target (station targets nothing), so hexproof
    /// does not stop it. Read off the stack object, where `pay_cost` wrote
    /// which creature it tapped; nothing tapped reads 0.
    TappedPower,
    /// "For each creature that died this turn" (Scavenging Ghoul): the
    /// creatures put into a graveyard from the battlefield this turn
    /// (CR 700.4), every player's, tokens included. A permanent counts as
    /// a creature if it was one as it left, not if the card in the graveyard
    /// is one. It is counted once, as the effect applies (CR 608.2h).
    CreaturesDiedThisTurn,
    /// Untapped lands the active player controlled as this turn began,
    /// before the untap step or phasing. This historical count is retained
    /// even if the ability's source was not on the battlefield then.
    UntappedLandsAtTurnStart,
    /// "The damage dealt to you this turn" (Simulacrum): every point of
    /// damage dealt to the ability's controller since the turn began,
    /// combat and not, from any source. Damage dealt, not life lost: a
    /// player whose life can't change is still dealt it, and life gained
    /// back since takes none of it away. Prevented damage was never dealt
    /// (CR 615.1). Read as the effect applies (CR 608.2h).
    DamageDealtToYouThisTurn,
    /// "The number of Mountains put into a graveyard this way" (Volcanic
    /// Eruption): how many of the resolving ability's targets a graveyard
    /// now holds as new objects, read after the effect that moved them. A
    /// target that was regenerated, went somewhere else instead, or was
    /// dropped as illegal (CR 608.2b) is not one. Outside a resolution, 0.
    TargetsPutIntoGraveyard,
    /// Number of objects matching a filter in a zone.
    CountOf {
        /// What to count.
        filter: &'static Filter,
        /// Where to count.
        zone: ZoneSel,
    },
    /// Number of cards in the named player's library, read on resolution.
    LibrarySize(super::PlayerRel),
    /// Number of cards in the named player's hand.
    HandSize(super::PlayerRel),
    /// The named player's current life total, floored at zero for a magnitude.
    LifeTotal(super::PlayerRel),
    /// The named player's starting life total (CR 103.4).
    StartingLifeTotal(super::PlayerRel),
    /// Total life the named player gained this turn; later losses do not subtract.
    LifeGainedThisTurn(super::PlayerRel),
    /// Number of matching permanents the named player controls.
    ControlledCount {
        /// Controller relative to the resolving ability.
        who: super::PlayerRel,
        /// Permanent characteristics to count.
        filter: &'static Filter,
    },
    /// Greatest mana value among your designated commanders, in any zone.
    GreatestCommanderManaValue,
    /// Half a magnitude, with the printed rounding direction.
    Half {
        /// Magnitude to halve.
        base: &'static Amount,
        /// Round odd values up instead of down.
        round_up: bool,
    },
    /// Divide a magnitude by a positive integer with the printed rounding.
    Divided {
        /// Magnitude to divide.
        base: &'static Amount,
        /// A zero divisor is unrepresentable.
        divisor: core::num::NonZeroU32,
        /// Round a fractional result up instead of down.
        round_up: bool,
    },
    /// Multiply a magnitude by a nonnegative integer, saturating on overflow.
    Times {
        /// Magnitude to multiply.
        base: &'static Amount,
        /// Nonnegative multiplier.
        factor: u32,
    },
    /// Add two magnitudes, saturating only if the result exceeds the engine's numeric range.
    Sum {
        /// First magnitude.
        left: &'static Amount,
        /// Second magnitude.
        right: &'static Amount,
    },
    /// Subtract one magnitude from another, flooring the result at zero.
    Difference {
        /// Minuend.
        left: &'static Amount,
        /// Subtrahend.
        right: &'static Amount,
    },
    /// Number of players still in the game matching this relation.
    Players(super::PlayerRel),
    /// Another amount with a constant added to it: Muscle Burst's "3 plus
    /// the number of cards named Muscle Burst in all graveyards".
    ///
    /// A wrapper for the same reason [`Self::Negated`] is one — the offset
    /// is said once instead of doubling every counting amount there is — and
    /// it saturates rather than wraps, because a count is a count.
    ///
    /// The base is a **magnitude**: [`Self::is_negative`] reads a `Plus` as
    /// positive, because that is what the addition computes, and
    /// `amount_sign_tests::no_amount_in_the_pool_offsets_a_negative` is what
    /// keeps a negative base out rather than letting it resolve upwards.
    Plus {
        /// The amount being offset.
        base: &'static Amount,
        /// What is added to it.
        offset: u32,
    },
    /// The negation of another amount: "-1/-1 for each artifact you control"
    /// (Irradiate).
    ///
    /// [`Amount::NegX`] and [`Amount::NegXFixed`] are the two negatives the
    /// pool had before this, and they are the two whose magnitude is already
    /// a variant of its own. A *counted* quantity has no such twin — there is
    /// one `CountOf`, and a card wanting its negative had nothing to write —
    /// so this says the negation rather than doubling every amount there is.
    ///
    /// The sign is not in the evaluated number: the engine's `eval::amount`
    /// answers a magnitude, and every reader asks [`Amount::is_negative`] for
    /// the sign. Ask that function and never `matches!` on the variants: the
    /// three places that spelled the question out by hand would each have
    /// read this one as positive, which is a card that prints `-X/-X` and
    /// hands out `+X/+X`.
    Negated(&'static Amount),
    /// Subtract a constant from a nonnegative amount, with zero as the floor.
    SaturatingSub {
        /// The amount being reduced.
        base: &'static Amount,
        /// The constant subtracted.
        subtract: u32,
    },
    /// A constant minus a nonnegative amount, with zero as the floor: the
    /// reverse of [`Self::SaturatingSub`] (The Rack and Storm World: "3 minus
    /// the number of cards in their hand").
    ConstantMinus {
        /// The constant.
        constant: u32,
        /// The amount subtracted from it.
        subtract: &'static Amount,
    },
    /// Mana value of the captured triggering spell, including its chosen X.
    EventManaValue,
    /// "… this way" and "that many" (CR 608.2c): what the resolving spell
    /// or ability has already done, counted as this instruction runs — never
    /// what anything else did, and never what a later instruction of the
    /// same resolution will do. Hellfire's "the number of creatures that
    /// died this way", Syphon Soul's "the damage dealt this way", Recall's
    /// "for each card discarded this way".
    ///
    /// A resolving mana ability can also count its own effects (Metalworker).
    /// Outside a resolution, as in a static ability or a cost, the count is
    /// zero. [`Self::ThisWayBy`] counts only one player's part.
    ThisWay(ThisWay),
    /// [`Self::ThisWay`], counting only the part of the players `who`
    /// names: whose cards were discarded or put into a library, whose
    /// permanents died or were returned (as their controller as they left),
    /// or to whom damage was dealt. Winds of Change's "each player … then
    /// draws that many cards" is
    /// `ThisWayBy { what: PutIntoLibraryFromHand, who: PlayerRel::Recipient }`
    /// inside `Effect::DrawCardsFor { who: EachPlayer, .. }`: each player
    /// draws the number they shuffled in.
    ThisWayBy {
        /// What is counted.
        what: ThisWay,
        /// Whose part.
        who: super::PlayerRel,
    },
    /// Damage dealt this turn (after prevention, CR 615.1) to `to` by
    /// sources the filter matches **as they were when they dealt it**, read
    /// with the ability's controller as "you" and its source as "this":
    /// Reverse Polarity's "the damage dealt to you so far this turn by
    /// artifacts", Blazing Effigy's "damage dealt to it this turn by other
    /// sources named Blazing Effigy", Temple of Power's "red sources you
    /// controlled dealt 4 or more noncombat damage this turn". `combat`
    /// narrows it to combat (`Some(true)`) or noncombat (`Some(false)`)
    /// damage.
    DamageThisTurn {
        /// Who or what was dealt it.
        to: DamageTo,
        /// The sources counted.
        by: &'static Filter,
        /// Only combat, only noncombat, or both.
        combat: Option<bool>,
    },
    /// How many times the spell was kicked (CR 702.33d): "for each time it
    /// was kicked", 0 for a spell or permanent that was not.
    ///
    /// Read off the object itself, which is what lets one word serve the
    /// spell's own effect and the permanent it became (CR 400.7d): an entry
    /// replacement and an enters trigger of a multikicked creature count the
    /// payments of the spell it was, and a permanent that arrived any other
    /// way counts none, because arriving from anywhere but the stack clears
    /// the count with the X (`progress::apply_enter_modifiers`).
    TimesKicked,
    /// Result of the most recent [`Effect::RollDice`](super::Effect::RollDice)
    /// executed earlier in this resolution (CR 706.2).
    LastDieRoll,
    /// Number of coin flips won by the controller so far in this resolution
    /// (CR 705.2).
    CoinsWonThisResolution,
    /// Number of distinct opponents you declared at least one attacking
    /// creature against during this combat (CR 702.121a: melee, Adriana).
    OpponentsYouAttackedThisCombat,
    /// Total damage dealt to your opponents this turn (Bloodthirst X,
    /// CR 702.54b — strictly damage dealt, not non-damage life loss).
    /// Appended to preserve replay identities.
    DamageDealtToOpponentsThisTurn,
    /// Amount of snow mana (mana produced by snow sources, CR 107.4h) spent to
    /// cast this spell or the spell that became this permanent (or the source
    /// of this triggered ability, CR 400.7d, CR 608.2h). Zero when not cast or
    /// when copied. Appended to preserve replay identities.
    SnowManaSpentToCast,
    /// Number of permanents sacrificed as this permanent entered the
    /// battlefield via [`crate::EnterModifier::Devour`] or
    /// [`crate::EnterModifier::SacrificeForPowerToughness`] ("each creature it
    /// devoured", CR 702.82b, CR 608.2h). Appended to preserve replay
    /// identities.
    EntrySacrifices,
    /// Number of spells warped by players matching the relation this turn
    /// (CR 702.185c). Appended to preserve replay identities.
    SpellsWarpedThisTurn(super::PlayerRel),
    /// Cumulative mana spent to cast spells this turn by players matching the
    /// relation (expend, CR 700.14). Appended to preserve replay identities.
    ManaExpendedOnSpellsThisTurn(super::PlayerRel),
    /// Number of distinct opponents currently being attacked directly by
    /// creatures you control (CR 506.3–4, CR 508.4).
    OpponentsYouAreAttacking,
    /// Evaluates `then` when `condition` holds, otherwise `otherwise`
    /// (`"deals 2 damage … if this spell's additional cost was paid, it deals 4
    /// damage instead"`). Appended to preserve replay identities.
    IfCondition {
        /// Condition tested when the amount is evaluated.
        condition: &'static crate::Condition,
        /// Amount evaluated when `condition` holds.
        then: &'static Amount,
        /// Amount evaluated when `condition` does not hold.
        otherwise: &'static Amount,
    },
    /// Greatest power among objects matching `filter` (`0` if none match or
    /// their greatest power is negative, `CR 107.1b`; scans the battlefield by
    /// default or all zones when `filter` reaches non-battlefield zones;
    /// *Bouncer's Beatdown*, *Selvala, Heart of the Wilds*). A filter that
    /// compares with it (`Filter::PowerEqualsAmount`, *Topple*) uses the
    /// negative number itself from rules revision 6. Appended to preserve
    /// replay identities.
    GreatestPowerAmong(&'static Filter),
    /// Greatest mana value among objects matching `filter` (`0` if none match;
    /// scans the battlefield by default or all zones when `filter` reaches
    /// non-battlefield zones; *Shadow of Mortality*, *Yuriko*-likes). Appended
    /// to preserve replay identities.
    GreatestManaValueAmong(&'static Filter),
    /// Devotion of player(s) matching `who` to `colors` (`CR 700.5`): number of
    /// mana symbols in the mana costs of permanents controlled by `who` that
    /// include at least one color in `colors` (each symbol counted once even
    /// when a hybrid symbol matches two colors in `colors`; nonmodal back
    /// faces / tokens without copied mana costs contribute 0; e.g. *Daybreak
    /// Chimera*). Appended to preserve replay identities.
    Devotion {
        /// Whose permanents are counted.
        who: super::PlayerRel,
        /// Color(s) included in the devotion count.
        colors: baylee_core::color::ColorSet,
    },
    /// Number of creatures in the party of `who` (up to one each of Cleric,
    /// Rogue, Warrior, and Wizard, `0..=4`, `CR 700.8a–c`; e.g. *Deadly
    /// Alliance*). Appended to preserve replay identities.
    PartySize(super::PlayerRel),
    /// Total spells cast this turn by players matching `who` (e.g.
    /// `PlayerRel::Opponent` / `PlayerRel::EachOpponent` for *Delightful
    /// Discovery*). Appended to preserve replay identities.
    SpellsCastThisTurn(super::PlayerRel),
    /// Total cards drawn this turn by players matching `who` (e.g.
    /// `PlayerRel::You` for *Deem Inferior*). Appended to preserve replay
    /// identities.
    CardsDrawnThisTurn(super::PlayerRel),
    /// Sum of projected powers of permanents on the battlefield matching
    /// `filter`, floored at `0` (`CR 107.1b`; negative powers reduce the sum
    /// before flooring at `0`, e.g. *Ghalta, Primal Hunger*). Appended to
    /// preserve replay identities.
    TotalPowerAmong(&'static Filter),
    /// Total toughness of permanents sacrificed during this resolution or as
    /// part of paying this spell's or ability's cost, as they last existed on
    /// the battlefield (CR 608.2h), floored at 0 (CR 107.1b). Appended to
    /// preserve replay identities.
    SacrificedTotalToughness,
    /// Total mana value of permanents sacrificed during this resolution or as
    /// part of paying this spell's or ability's cost, as they last existed on
    /// the battlefield (CR 608.2h). Appended to preserve replay identities.
    SacrificedTotalManaValue,
    /// Number of distinct colors among permanents sacrificed during this
    /// resolution or as part of paying this spell's or ability's cost, as they
    /// last existed on the battlefield (CR 608.2h; *Bound*). Appended to
    /// preserve replay identities.
    SacrificedDistinctColors,
    /// Number most recently chosen (and paid, when `pay_cost.is_some()`) by
    /// [`super::Effect::ChooseNumberEx`] earlier in the current resolution
    /// (`CR 107.1`, `CR 608.2d`, `CR 608.2h`; *Galvanic Discharge*, *Aether Spike*,
    /// *Aether Refinery*, *Die Young*, *By Invitation Only*, *Expel the
    /// Interlopers*, *Choice of Damnations*). Evaluates to `0` outside an active
    /// resolution or before a number is chosen. Appended to preserve replay
    /// identities.
    ResolutionChosenNumber,
    /// Objects that moved into zone `to` this turn (from zone `from`, or from
    /// anywhere including token creation when `None`), each counted once per
    /// move and matched against `filter` **as it was** (CR 400.7, CR 608.2h):
    /// an arrival on the battlefield as it entered, with every co-arrival
    /// present (CR 603.6a), and a departure from the battlefield as it last
    /// existed there. Departed objects still count.
    ///
    /// `owner_or_ctrl` names whose moves count: the player the object
    /// entered under for a battlefield arrival, and the zone's owner (the
    /// card's owner) for every other destination — celebration's "two or
    /// more nonland permanents entered the battlefield under your control"
    /// (Armory Mice), Asmira's "each creature put into your graveyard from
    /// the battlefield this turn". `exclude_source` leaves out the ability's
    /// own source as the object it is now ("another"). Appended to preserve
    /// replay identities.
    EnteredThisTurn {
        /// What the object was as it moved.
        filter: &'static Filter,
        /// The zone it left, or `None` for any (including being created).
        from: Option<crate::ZoneRef>,
        /// The zone it entered.
        to: crate::ZoneRef,
        /// Controller (battlefield) or owner (other zones) relative to "you".
        owner_or_ctrl: super::PlayerRel,
        /// Leave out the ability's source as the object it is now.
        exclude_source: bool,
    },
    /// Spells cast this turn by players matching `caster` that matched
    /// `filter` as they were cast (CR 601.2i), countered or not: Arclight
    /// Phoenix's "three or more instant and sorcery spells this turn".
    /// Copies are not cast (CR 707.10). Appended to preserve replay
    /// identities.
    SpellsCastMatchingThisTurn {
        /// What the spell was as it became cast.
        filter: &'static Filter,
        /// Who cast it, relative to "you".
        caster: super::PlayerRel,
    },
    /// Distinct card types (CR 300.1, CR 205.2a) among spells players
    /// matching the relation cast this turn, as they were cast (April
    /// O'Neil). Supertypes and subtypes are not card types. Appended to
    /// preserve replay identities.
    DistinctCardTypesCastThisTurn(super::PlayerRel),
    /// Distinct creatures declared as attackers this turn (CR 508.1, so a
    /// creature put onto the battlefield attacking is not one, CR 508.4) by
    /// players matching `controller`, matched against `filter` as each is
    /// now, or as it last existed on the battlefield if it has left
    /// (CR 608.2h). Appended to preserve replay identities.
    CreaturesAttackedThisTurn {
        /// What the attacker is (or last was).
        filter: &'static Filter,
        /// The attacking player, relative to "you".
        controller: super::PlayerRel,
    },
    /// Number of different mana values (CR 202.3) among objects in the zone
    /// matching the filter ("for each different mana value among cards in
    /// your graveyard"). Zero is a mana value like any other. Appended to
    /// preserve replay identities.
    DistinctManaValuesInZone {
        /// Where to look.
        zone: ZoneSel,
        /// What to count.
        filter: &'static Filter,
    },
    /// Number of different kinds of counters on the ability's own source
    /// (CR 122.1; "for each kind of counter on it"), read as
    /// [`Self::CountersOnSource`] reads its source. Appended to preserve
    /// replay identities.
    DistinctCounterKindsOnSource,
    /// The greatest number of cards in hand among "your" opponents still in
    /// the game (CR 102.2, CR 800.4a), zero without one. Appended to preserve
    /// replay identities.
    HighestOpponentHandSize,
    /// Number of objects remembered by the innermost enclosing
    /// [`super::Effect::CaptureAffected`] ("that many": Arjun, the Shifting
    /// Flame draws as many cards as it put on the bottom). Counts objects that
    /// have since ceased to exist (a sacrificed token was still sacrificed).
    /// `0` outside a capture's `then`. Appended to preserve replay identities.
    RememberedCount,
    /// Total mana value of the remembered objects, each as it last existed
    /// before the capturing instruction moved it (`CR 608.2h`). Appended to
    /// preserve replay identities.
    RememberedManaValue,
    /// Total power of the remembered objects as they last existed
    /// (`CR 608.2h`), floored at 0 (`CR 107.1b`). Appended to preserve replay
    /// identities.
    RememberedPower,
    /// Total toughness of the remembered objects as they last existed
    /// (`CR 608.2h`), floored at 0 (`CR 107.1b`). Appended to preserve replay
    /// identities.
    RememberedToughness,
    /// Units of mana of the specified [`baylee_core::mana::ManaColor`] (`{W}`, `{U}`, `{B}`,
    /// `{R}`, `{G}`, `{C}`) actually spent to cast this spell or the spell
    /// that became this permanent (`CR 601.2h`, `CR 400.7d`; `0` when not cast
    /// or copied, `CR 707.10`). Powers Adamant (*Ardenvale Paladin*), the
    /// `{C}{C}` Elemental Incarnation cycle (*Catharsis*), and mana-pair
    /// scalers (*Bladecoil Serpent*, *Clay Champion*). Appended to preserve
    /// replay identities.
    ManaColorSpentToCast(baylee_core::mana::ManaColor),
    /// Number of distinct colors of mana (`0..=5`; colorless is not a color,
    /// `CR 105.4`) spent to cast this spell or the spell that became this
    /// permanent (`CR 207.2c` converge, `CR 601.2h`, `CR 400.7d`). Appended to
    /// preserve replay identities.
    ColorsOfManaSpentToCast,
    /// Number of creatures tapped to pay this spell's cost via convoke
    /// (`CR 702.51a`, `CR 400.7d`; `0` when not cast or copied, `CR 707.10`;
    /// *Ancient Imperiosaur*). Appended to preserve replay identities.
    ConvokedCount,
    /// Total mana spent to cast the spell that caused the triggering event
    /// (`CR 601.2h`, `CR 608.2h`; *Aetherflux Conduit*, *Tellah, Great Sage*).
    /// Appended to preserve replay identities.
    EventManaSpentToCast,
    /// Total mana spent to cast the first targeted spell, including LKI when an
    /// earlier instruction in the same resolution countered or moved that spell
    /// (`CR 601.2h`, `CR 608.2h`; *Unravel*). Appended to preserve replay
    /// identities.
    TargetManaSpentToCast,
    /// Number of tokens created on the battlefield this turn (`CR 111.1`,
    /// `CR 111.2`; excluding resolving copies of permanent spells, which enter
    /// as tokens without being created per `CR 111.13`) by players matching
    /// `creator` whose arriving snapshot matches `filter` (*Bennie Bracks,
    /// Zoologist*). Appended to preserve replay identities.
    TokensCreatedThisTurn {
        /// Filter matched against the created token's arriving snapshot.
        filter: &'static Filter,
        /// Token creator (`CR 111.2`: owner on creation), relative to "you".
        creator: super::PlayerRel,
    },
    /// Number of objects that left public zone `from` this turn (`Battlefield`,
    /// `Graveyard`, `Stack`, `Command`, or face-up `Exile`), matched against
    /// `filter` as each last existed in `from` (`CR 603.6c`, `CR 603.10a`),
    /// controlled by (`Battlefield`) or owned by (other zones) `owner_or_ctrl`
    /// (*Gau, Feral Youth*, *Syrix*, Void's nonland departure check). Appended
    /// to preserve replay identities.
    LeftZoneThisTurn {
        /// Filter matched against the departing snapshot in `from`.
        filter: &'static Filter,
        /// Public zone the object departed from.
        from: crate::ZoneRef,
        /// Last controller (`Battlefield`) or owner (other zones) relative to "you".
        owner_or_ctrl: super::PlayerRel,
    },
    /// Total life lost this turn (`CR 119.3`, `CR 119.4`) summed across players
    /// matching the relation, including seats that have since left the game
    /// (*Luminarch Ascension*, *Lunar Convocation*). Appended to preserve
    /// replay identities.
    LifeLostThisTurn(super::PlayerRel),
    /// Greatest amount of life lost this turn (`CR 119.3`, `CR 119.4`) by any
    /// single player matching the relation, including seats that have since
    /// left the game (*Bloodchief Ascension*, *Sygg, River Cutthroat*, *Knight
    /// of the Ebon Legion*). Appended to preserve replay identities.
    HighestLifeLostThisTurn(super::PlayerRel),
    /// Total cards discarded this turn (`CR 701.9`) by players matching the
    /// relation (*The Raven Man*, *Tinybones, Trinket Thief*, *Recalibrate*).
    /// Appended to preserve replay identities.
    CardsDiscardedThisTurn(super::PlayerRel),
    /// Number of permanents matching `filter` (as each last existed on the
    /// battlefield, `CR 608.2h`) sacrificed this turn (`CR 701.17`) by players
    /// matching `who` (*Phoenix Fleet Airship*, *Sawblade Skinripper*).
    /// Appended to preserve replay identities.
    PermanentsSacrificedThisTurn {
        /// Sacrificing player, relative to "you".
        who: super::PlayerRel,
        /// Filter matched against the sacrificed permanent's departure snapshot.
        filter: &'static Filter,
    },
    /// Power of the permanent beheld or card revealed from hand to pay this
    /// spell's or ability's cost (`CR 608.2h`, `CR 107.1b`; *Dragon's Fire*,
    /// *Monstrous Emergence*, *Charge of the Forever-Beast*). Appended to
    /// preserve replay identities.
    BeheldOrRevealedPower,
    /// Mana value of the permanent beheld or card revealed from hand to pay this
    /// spell's or ability's cost (`CR 608.2h`, `CR 202.3`; *Disaster Radius*,
    /// *Induce Despair*, *Living Destiny*). Appended to preserve replay
    /// identities.
    BeheldOrRevealedManaValue,
    /// Number of distinct projected powers (`CR 208.3`, including negative and
    /// zero values; objects without a power characteristic are ignored) among
    /// battlefield permanents matching `filter` (Coven: *Augur of Autumn*,
    /// *Golden Ratio*, *Celebrate the Harvest*, *Selvala, Eager Trailblazer*,
    /// *Sigarda's Vanguard*, *Sigardian Zealot*). Appended to preserve replay
    /// identities.
    DistinctPowersAmong(&'static Filter),
    /// Number of times players matching `who` have cast a commander from the
    /// command zone this game (`CR 903.8`; *Jeska, Thrice Reborn*, *The
    /// Swarmlord*). Appended to preserve replay identities.
    CommanderCasts(super::PlayerRel),
    /// Greatest number of permanents matching `filter` controlled by any single
    /// active player matching `among` (*Investigator's Journal*). Appended to
    /// preserve replay identities.
    HighestControlledCount {
        /// Candidate players whose controlled counts are compared.
        among: super::PlayerRel,
        /// Permanent characteristics counted per player.
        filter: &'static Filter,
    },
    /// Greatest number of cards drawn this turn by any single player matching
    /// `who` (*Thought Sponge*). Appended to preserve replay identities.
    HighestCardsDrawnThisTurn(super::PlayerRel),
    /// Sum of mana values (`CR 202.3`) of cards/objects in `zone` matching
    /// `filter` (*Inferno Project*). Appended to preserve replay identities.
    TotalManaValueInZone {
        /// Zone scanned.
        zone: ZoneSel,
        /// Filter matched against each object in `zone`.
        filter: &'static Filter,
    },
    /// Number of distinct printed mana costs (`CR 202.1`; e.g. `{2}{B}` and
    /// `{1}{B}{B}` are different mana costs) among cards in `zone` matching
    /// `filter` (*Embodiment of Agonies*). Appended to preserve replay
    /// identities.
    DistinctExactManaCostsInZone {
        /// Zone scanned.
        zone: ZoneSel,
        /// Filter matched against each card in `zone`.
        filter: &'static Filter,
    },
    /// Sum of mana values (`CR 202.3`) across all resolving chosen targets,
    /// using last-known characteristics if a target left its zone during
    /// resolution (`CR 608.2h`; *Command the Dreadhorde*). Appended to preserve
    /// replay identities.
    TotalTargetsManaValue,
    /// Number of distinct nonempty names (`CR 201.2`, `CR 201.2a`) among objects
    /// in `zone` matching `filter` (*All-Fates Scroll*, *Audience with Trostani*,
    /// *Branching Timeline*, *Cloak and Phaser*, *Deep Space Scan*, *Eerie
    /// Ultimatum*, *Warp Speed*). Face-down and nameless objects contribute
    /// nothing. Appended to preserve replay identities.
    DistinctNames {
        /// Zone scanned.
        zone: ZoneSel,
        /// Filter matched against each object in `zone`.
        filter: &'static Filter,
    },
    /// Toughness of this ability's source (or its LKI toughness if departed;
    /// *Exuberant Wolfbear*, *Galion*, *Woodcaller Automaton*). Appended to
    /// preserve replay identities.
    SourceToughness,
    /// Mana value of the card discarded to pay this spell or ability's cost
    /// (`CR 608.2h`; *Slumbering Tora*). Appended to preserve replay identities.
    DiscardedManaValue,
    /// Number of distinct basic land types among lands controlled by `who`
    /// (`Domain`, `CR 305.6`; *Collective Restraint*). Appended to preserve
    /// replay identities.
    Domain(super::PlayerRel),
    /// Total number of counters of all kinds on the subject object (the
    /// prospective attacker for [`crate::Modifier::AttackManaTax`] on *Nils,
    /// Discipline Enforcer*, or the source object elsewhere). Appended to
    /// preserve replay identities.
    TotalCountersOnSubject,
    /// Number of counters of `kind` on player(s) matching `player`
    /// (*Bring the Ending* poison counters, *Vexing Radgull* rad counters).
    /// Appended to preserve replay identities.
    PlayerCounters {
        /// Player(s) whose counters are read.
        player: super::PlayerRel,
        /// Counter kind counted (e.g. `CounterKind::Poison`, `CounterKind::Rad`).
        kind: super::CounterKind,
    },
    /// Total number of times the Ring has tempted `player` this game
    /// (`CR 701.54`; *Frodo, Sauron's Bane*). Appended to preserve replay
    /// identities.
    RingTemptedCount(super::PlayerRel),
    /// Cumulative sum accumulated during this resolution by
    /// [`super::Effect::AccumulateChosenNumber`] (Join forces: *Alliance of
    /// Arms*, *Collective Voyage*, *Mana-Charged Dragon*, *Minds Aglow*,
    /// *Shared Trauma*). Appended to preserve replay identities.
    ResolutionAccumulatedNumber,
    /// Number of distinct card types (`CR 300.1`) among objects in `zone`
    /// matching `filter` (*Emrakul, the Promised End*). Appended to preserve
    /// replay identities.
    DistinctCardTypesInZone {
        /// Zone scanned.
        zone: ZoneSel,
        /// Filter matched against each object in `zone`.
        filter: &'static Filter,
    },
    /// Number of distinct card types (`CR 300.1`) among permanents sacrificed
    /// this turn by players matching `PlayerRel`, using each permanent's
    /// pre-departure LKI types (*Korvold, Gleeful Glutton*). Appended to
    /// preserve replay identities.
    DistinctSacrificedCardTypesThisTurn(super::PlayerRel),
    /// Number of distinct opponents you attacked this turn (*Fast Forward*,
    /// *Own the Day*). Appended to preserve replay identities.
    OpponentsAttackedThisTurn,
    /// Number of distinct opponents still in the game who were dealt damage
    /// this turn (*Gnoll War Band*). Appended to preserve replay identities.
    OpponentsDealtDamageThisTurn,
    /// Total noncombat damage dealt to opponents this turn (*Chandra's
    /// Incinerator*). Appended to preserve replay identities.
    NonCombatDamageDealtToOpponentsThisTurn,
    /// Total `{E}` (energy counters) paid or lost this turn by players
    /// matching `PlayerRel` (*Blaster Hulk*). Appended to preserve replay
    /// identities.
    EnergyRemovedThisTurn(super::PlayerRel),
    /// Power of the permanent this source is currently attached to, floored at
    /// 0 (`CR 107.1b`; *Glamdring, Foe-hammer*). Appended to preserve replay
    /// identities.
    AttachedPower,
    /// Units of mana produced by Treasures spent to cast or activate this spell
    /// or ability (`CR 106.12`, `CR 601.2h`, `CR 602.2b`, `CR 400.7d`; *Mr.
    /// House, President and CEO*, *Marut*). Appended to preserve replay
    /// identities.
    TreasureManaSpent,
    /// Number of even kept results from the most recent dice roll in this
    /// resolution (`CR 706.2`; *Clown Car*, *Luck Bobblehead*, *Attempted
    /// Murder*). Appended to preserve replay identities.
    LastDiceEvenCount,
    /// Number of odd kept results from the most recent dice roll in this
    /// resolution (`CR 706.2`; *Clown Car*, *Attempted Murder*). Appended to
    /// preserve replay identities.
    LastDiceOddCount,
    /// Number of kept results equal to the die's maximum face (`sides`) from
    /// the most recent dice roll in this resolution (`CR 706.2`; *Luck
    /// Bobblehead*). Appended to preserve replay identities.
    LastDiceMaxFaceCount,
    /// Number of distinct values among kept results from the most recent dice
    /// roll in this resolution (`CR 706.2`; *Circuits Act*). Appended to
    /// preserve replay identities.
    LastDiceDistinctCount,
    /// Total counters on distinct matching permanents on the battlefield
    /// (CR 122.1, 608.2h, 702.26b). Appended to preserve replay identities.
    TotalCountersAmong {
        /// Which permanents contribute counters.
        filter: &'static Filter,
        /// Restrict which player's permanents contribute, when specified.
        controller: Option<super::PlayerRel>,
        /// The named kind, or all kinds when none is named.
        kind: Option<CounterKind>,
        /// Whether to leave out the ability's original source incarnation.
        exclude_source: bool,
    },
    /// Greatest toughness among matching objects, using projected characteristics.
    /// Empty and negative results yield zero (CR 107.1b). Scans the battlefield
    /// unless the filter selects other zones. Appended to preserve replay identities.
    GreatestToughnessAmong(&'static Filter),
    /// Greatest number of spells any single player matching `who` cast this
    /// turn, countered or not (*Mindbreak Trap*: "if an opponent cast three or
    /// more spells this turn" — one opponent, not all of them together).
    /// Appended to preserve replay identities.
    HighestSpellsCastThisTurn(super::PlayerRel),
    /// Distinct opponents dealt combat damage by any source this turn.
    OpponentsDealtCombatDamageThisTurn,
    /// Every counter on the ability's source, regardless of type or target.
    /// Uses the original incarnation's last known information (CR 608.2h).
    TotalCountersOnSource,
    // Lane filters.
    /// "Your speed" (CR 702.179f), zero while you have none. Appended to
    /// preserve replay identities.
    YourSpeed,
    /// "The number of creature types among creatures you control": the
    /// different subtypes of one kind the matching permanents have between
    /// them, each counted once (every creature type for a changeling). Appended
    /// to preserve replay identities.
    SubtypesAmong {
        /// Which kind of subtype is counted.
        kind: SubtypeKind,
        /// Whose subtypes.
        filter: &'static Filter,
    },
    /// "The number of colors that spell is": the colors of the event object as
    /// the trigger saw it. Appended to preserve replay identities.
    EventColors,
    /// How many mana symbols of this color the event object has in its mana
    /// cost (CR 107.4), hybrid symbols among them. Appended to preserve replay
    /// identities.
    EventManaSymbols(baylee_core::color::Color),
    /// Extra turns the ability's controller has begun this game. Appended to
    /// preserve replay identities.
    ExtraTurnsBegun,
    // --- lane "values" ---
    /// Counters of this kind on the event's object, which inside
    /// [`crate::Effect::ForEachTarget`] is that target: "target planeswalker
    /// you control deals damage equal to its loyalty to …"
    /// (Compel Brutality, CR 306.5c). Read as it last was if it has left.
    /// Appended to preserve replay identities.
    EventCounters(CounterKind),
    // Lane "triggers2", appended to preserve replay identities.
    /// How often a player the relation names has done one of these things this
    /// turn: "if you've scried or surveilled this turn", "if you cycled two or
    /// more cards this turn".
    TimesDoneThisTurn(super::PlayerRel, &'static [TurnDeed]),
    // Lane mixed2.
    /// Number of cards in the named player's starting deck (CR 103.2a): the deck
    /// without its sideboard, and with the commander that is set aside from it
    /// later (CR 702.139b, 903.6). A constant of the game.
    StartingDeckSize(super::PlayerRel),
    // End of lane mixed2.
    // --- lane "values" ---
    /// Spells matching `filter` as they were cast that players matching
    /// `caster` cast this turn, other than this spell or the one this
    /// permanent was: Soul Reap's "if you've cast another black spell this
    /// turn". Appended to preserve replay identities.
    OtherSpellsCastThisTurn {
        /// What the spell was as it became cast.
        filter: &'static Filter,
        /// Who cast it, relative to "you".
        caster: super::PlayerRel,
    },
    // --- end of lane "values" ---
    // Lane "statics", 23.12.2026.
    /// How many players of the relation are what the second part says: "for
    /// each graveyard with seven or more cards in it" (Master's
    /// Councillors), every player having one graveyard. Appended to preserve
    /// replay identities.
    PlayersWho(super::PlayerRel, crate::DefenderIs),
    // Lane "faults".
    /// How many players have a part in [`Self::ThisWay`]: "for each player
    /// who controlled a permanent destroyed this way" (*Shai-Hulud*). Whose
    /// part it is, is what [`Self::ThisWayBy`] says. Appended to preserve
    /// replay identities.
    PlayersThisWay(ThisWay),
    // Lane zones2 (appended to preserve replay identities).
    /// The greatest part any one player had in [`Self::ThisWay`]: Windfall's
    /// "the greatest number of cards a player discarded this way".
    HighestThisWay(ThisWay),
    // League cards.
    /// How many of these players lost life this turn, however little and
    /// whatever they gained beside it; one who has since lost the game is
    /// counted.
    PlayersWhoLostLifeThisTurn(super::PlayerRel),
    // Lane codegen-061.
    /// [`Self::TotalPowerAmong`] with the toughness: "the total toughness of
    /// creatures you control" (*Towering Titan*).
    TotalToughnessAmong(&'static Filter),
    /// Counters of every kind on the event's object, as it last was if it has
    /// left: "a card for each counter on it". [`Self::EventCounters`] is one
    /// kind.
    EventCountersTotal,
}

/// The kinds of subtype [`Amount::SubtypesAmong`] counts (CR 205.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, crate::Parts)]
pub enum SubtypeKind {
    /// Creature types (CR 205.3m).
    Creature,
    /// Planeswalker types (CR 205.3j).
    Planeswalker,
}

/// What a player does that a later sentence of the turn asks about
/// ([`Amount::TimesDoneThisTurn`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum TurnDeed {
    /// Scries (CR 701.22), however many cards but at least one.
    Scry,
    /// Surveils (CR 701.25), however many cards but at least one.
    Surveil,
    /// Activates a loyalty ability (CR 606).
    ActivateLoyalty,
    /// Activates a cycling or typecycling ability (CR 702.29).
    Cycle,
    /// Activates an ability of a card in a graveyard.
    ActivateInGraveyard,
    /// Casts a spell from a graveyard.
    CastFromGraveyard,
    /// Faces a dilemma (CR 700.17), once for each spell or ability and however
    /// many of its modes are chosen. Appended to preserve replay identities.
    FaceDilemma,
}

/// The recipient [`Amount::DamageThisTurn`] counts.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum DamageTo {
    /// The ability's controller.
    You,
    /// The ability's source, as the permanent it last was on the
    /// battlefield (a dies trigger counts the damage the creature took
    /// before it died).
    Source,
    /// Any player or permanent.
    Anything,
}

/// What a resolution has done, as [`Amount::ThisWay`] counts it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ThisWay {
    /// Damage the resolving spell's or ability's source dealt, after
    /// prevention (damage prevented was never dealt, CR 615.1): Syphon
    /// Soul's "you gain life equal to the damage dealt this way".
    DamageDealt,
    /// The part of that damage dealt to the ability's controller: Mishra's
    /// War Machine's "if it deals damage to you this way".
    DamageDealtToYou,
    /// Permanents put into a graveyard from the battlefield (CR 700.4,
    /// "dies") that matched the filter as they last existed there
    /// (CR 608.2h): Hellfire's "creatures that died this way". A creature
    /// that was regenerated, or went to exile instead, did not die.
    Died(&'static Filter),
    /// Permanents destroyed by this resolution that matched the filter as they
    /// last existed on the battlefield. A replacement changing the destination
    /// (including exile) still counts; regeneration and indestructibility do not.
    /// Sacrifice and direct exile are not destruction.
    Destroyed(&'static Filter),
    /// Permanents exiled from the battlefield that matched the filter as they
    /// last existed there (CR 608.2h): Martyr's Cry's "for each creature
    /// exiled this way, its controller draws a card".
    ExiledFromBattlefield(&'static Filter),
    /// Permanents returned from the battlefield to a hand that matched the
    /// filter as they last existed there: Arid Archway's "if another Desert
    /// was returned this way" (`Filter::Another` excludes the source).
    ReturnedToHand(&'static Filter),
    /// Cards discarded (CR 701.9): Recall's "for each card discarded this
    /// way".
    Discarded,
    /// Cards discarded this way that match the filter, read in the graveyard.
    DiscardedMatching(&'static crate::Filter),
    /// Cards moved from a library to exile earlier in this resolution that
    /// match the filter as they exist in exile.
    ExiledFromLibrary(&'static crate::Filter),
    /// Counters of this kind removed from the resolving source earlier in
    /// this resolution, including only actual reductions.
    CountersRemoved(crate::CounterKind),
    /// Counters of every kind actually removed from this resolution's object
    /// or player targets, including counters held by players.
    CountersRemovedFromTargets,
    /// Cards milled (CR 701.17a: put from a library into a graveyard) that
    /// match the filter as they are in the graveyard: Grist, the Hunger
    /// Tide's "if an Insect card was milled this way".
    Milled(&'static Filter),
    /// Cards put from a hand into a library: Winds of Change's shuffle,
    /// Valakut Awakening's "put any number of cards from your hand on the
    /// bottom of your library, then draw that many cards plus one". A card
    /// a replacement put somewhere else (a commander to the command zone,
    /// CR 903.9b) was not put there.
    PutIntoLibraryFromHand,
    /// Permanents whose controller changed (Gauntlets of Chaos: "if those
    /// permanents are exchanged this way" is two).
    ControlChanged,
    /// Cards revealed (CR 701.20) that match the filter: Wand of Ith's
    /// "if it's a land card".
    Revealed(&'static Filter),
    /// Total mana value of cards revealed this way: Wand of Ith's
    /// "unless they pay life equal to its mana value".
    RevealedManaValue,
    /// Total life actually lost by players earlier in this resolution
    /// (extort's "you gain life equal to the total life lost this way",
    /// CR 702.101a). Appended to preserve replay identities.
    LifeLost,
    /// Cards moved from a graveyard to exile during this resolution that
    /// match the filter in exile.
    ExiledFromGraveyard(&'static Filter),
    /// Cards or permanents moved from any zone to exile during this resolution
    /// that match the filter (as they last existed on the battlefield when
    /// exiled from the battlefield, CR 608.2h, or as they exist in exile when
    /// exiled from any other zone). Appended to preserve replay identities.
    Exiled(&'static Filter),
    /// Number of votes cast for option `index` in the most recent
    /// [`crate::Effect::Vote`] of this resolution (Council's dilemma,
    /// CR 701.38). Appended to preserve replay identities.
    VoteCount(u8),
    /// Excess damage dealt to permanents (creatures, planeswalkers, and/or
    /// battles) earlier in this resolution (CR 120.10), summed across all
    /// excess-damage events caused by this resolution's source or instructed
    /// damage sources. Appended to preserve replay identities.
    ExcessDamage,
    /// Total damage prevented or replaced by the enclosing damage prevention /
    /// replacement-with-rider shield or static modifier (CR 615.5, CR 614.1a;
    /// *Awe Strike*, *Gloom Surgeon*, *Force Bubble*). Bound inside the `then`
    /// slice of [`crate::Effect::PreventNextDamageWithThen`] and
    /// [`crate::Modifier::ReplaceOrPreventDamageWithThen`]. Appended to
    /// preserve replay identities.
    DamagePrevented,
    /// Number of permanents sacrificed earlier in this resolution (CR 701.21a),
    /// including permanents sent elsewhere by a replacement effect (such as
    /// exile under Rest in Peace). Appended to preserve replay identities.
    SacrificedCount,
    /// Power of the permanent chosen or card revealed from hand to pay a
    /// [`crate::CostPart::Behold`] or [`crate::CostPart::RevealFromHand`] cost
    /// of this spell or ability (`CR 608.2h`; *Dragon's Fire*). Uses current
    /// projected power if a chosen permanent is still that same incarnation on
    /// the battlefield, otherwise its LKI/card power when chosen or revealed.
    /// Appended to preserve replay identities.
    BeheldOrRevealedPower,
    /// Number of objects countered by the preceding effect.
    Countered,
    /// Total counters actually moved by [`super::Effect::MoveCounters`] earlier
    /// in this resolution (`CR 122.5`). Appended to preserve replay identities.
    CountersMoved,
    /// Total counters actually removed by counter-removal effects earlier in
    /// this resolution. Appended to preserve replay identities.
    CountersRemovedAny,
    // --- lane "values" ---
    /// Cards drawn (CR 121.1): Rise of the Deathbringer's "you lose life
    /// equal to the number of cards drawn this way". A draw something else
    /// replaced (dredge, CR 702.52a) drew nothing, and a doubled one counts
    /// twice. Appended to preserve replay identities.
    Drawn,
    /// Counters of this kind put on permanents and players: Guinan's "if you
    /// put two or more +1/+1 counters on creatures this way", and the "when
    /// you do" after "put a +1/+1 counter on it". Counts what was really put
    /// there, after replacements. Appended to preserve replay identities.
    CountersPut(crate::CounterKind),
    /// The greatest mana value among the cards revealed, zero if none was:
    /// Alexander's "X is the greatest mana value among cards revealed this
    /// way". Appended to preserve replay identities.
    GreatestRevealedManaValue,
    // --- end of lane "values" ---
    // Lane "effects".
    /// The cards `of` counts that are alike another card it counts: "if two
    /// cards that share a color were milled this way" is at least two of
    /// them. Only [`Self::Milled`], [`Self::Exiled`] and
    /// [`Self::ExiledFromLibrary`] name cards this can compare; every other
    /// count has none. Appended to preserve replay identities.
    Alike {
        /// The cards that are compared with one another.
        of: &'static Self,
        /// What two of them have in common.
        by: Likeness,
    },
    /// Cards put onto the battlefield, from any other zone, that match the
    /// filter there; a token is not put, it is created. Appended to preserve
    /// replay identities.
    PutOntoBattlefield(&'static Filter),
}

/// What makes two cards alike for [`ThisWay::Alike`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum Likeness {
    /// They share a color; a colorless card shares none (CR 105.2c).
    Color,
    /// They have the same name; a nameless card has none to share
    /// (CR 201.2a).
    Name,
}

impl Amount {
    /// Construct a division, rejecting an invalid divisor before evaluation.
    ///
    /// # Panics
    /// Panics if `divisor` is zero. Static card definitions validate at compile time.
    #[must_use]
    pub const fn divided(base: &'static Self, divisor: u32, round_up: bool) -> Self {
        Self::Divided {
            base,
            divisor: core::num::NonZeroU32::new(divisor).expect("amount divisor must be nonzero"),
            round_up,
        }
    }

    /// Whether this amount counts **downwards**.
    ///
    /// The one place the question is answered, because it was four places
    /// before: `resolve::counters` spelled `matches!(a, Amount::NegX |
    /// Amount::NegXFixed(_))` in three separate closures and `baylee-ai`'s
    /// `tactics` had a fourth arm of its own. Four positive lists over an
    /// enum is four chances for the next negative amount to be read as a
    /// bonus, and nothing in a test suite reads a sign as a bug: the card
    /// resolves, the creature changes size, and only the direction is wrong.
    ///
    /// Nesting is answered by parity rather than refused, because that is
    /// what the word means. No card prints a double negative.
    #[must_use]
    pub const fn is_negative(&self) -> bool {
        match self {
            Self::NegX | Self::NegXFixed(_) => true,
            Self::Negated(inner) => !inner.is_negative(),
            Self::IfCondition {
                then, otherwise, ..
            } => then.is_negative() && otherwise.is_negative(),
            _ => false,
        }
    }
}
