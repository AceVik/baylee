//! The prompts a question carries: cast modes, choices, numbers, targets and yes-or-no questions.

use super::AnswerFault;
use baylee_core::ids::{ObjectId, PlayerId, TargetRef};

/// One legal way to cast a spell (CR 601.2b).
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct CastModeDesc {
    /// Option index (answered via `PlayerAction::ChooseMode`).
    pub index: u32,
    /// Which kind of cast this is.
    pub kind: CastModeKind,
    /// The mana part to pay with this option.
    pub cost: baylee_core::mana::ManaCost,
}

/// The kind of a cast option.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum CastModeKind {
    /// Choose a zone permission supplied by this source (none means unrestricted).
    Permission(Option<ObjectId>),
    /// A counter kind chosen during resolution, not a spell mode.
    Counter(baylee_cards_dsl::CounterKind),
    /// A combination of colors chosen during effect resolution, not a cast mode.
    Colors(baylee_core::color::ColorSet),
    /// Printed cost.
    Normal,
    /// Printed cost plus kicker, chosen before its replacement targets.
    Kicked,
    /// An alternative cost (pitch, evoke, …).
    Alternative(usize),
    /// A spell mode (overload and friends).
    Mode(usize),
    /// Several modes of a spell that chooses more than one (CR 700.2a):
    /// bit `i` is mode `i`. Announced as one set, and carried out in the
    /// order the modes are printed (CR 608.2c). The option's cost is the
    /// spell's plus every chosen mode's own (spree, CR 702.172a).
    Modes(u8),
    /// Cast a non-front face for its own printed cost — an MDFC's back
    /// (CR 712.8b), an adventure (CR 716), a disturb back (CR 702.146).
    ///
    /// It used to name The True Scriptures, which is none of those: a
    /// *transformed* back is reached by turning the card over and never by
    /// paying (CR 712.2), and it was on this list only because its `FaceDef`
    /// carried a cost the printing does not have. Swift Spiral, on the back
    /// of Twining Twins, is the pool's real example.
    Face(usize),
    /// Play a specific land face of an MDFC (pathways; CR 712.12).
    PlayLandFace(usize),
    /// Cast with prototype characteristics (CR 719).
    Prototype,
    /// Cast face down as a 2/2 creature with ward {2}.
    Disguise,
    /// Miracle cast (CR 702.94).
    Miracle,
    /// Cast a foretold card from exile for its foretell cost after the turn
    /// it was exiled (CR 702.143a). This is an alternative cost.
    Foretell,
    /// Cast from the graveyard for the card's printed flashback cost
    /// (CR 702.34a). A *granted* flashback is paid with the mana cost and is
    /// offered as [`Self::Normal`].
    Flashback,
    /// Beam me up's graveyard cost and returning a controlled creature.
    BeamMeUp,
    /// Mayhem's graveyard cost for a card discarded by its owner this turn (`CR 702.187a`).
    Mayhem,
    /// Cast for the card's dash cost rather than its mana cost
    /// (CR 702.109a): the permanent it becomes has haste and returns to its
    /// owner's hand at the beginning of the next end step.
    Dash,
    /// Cast for the card's mutate cost rather than its mana cost (CR 702.140a),
    /// targeting a non-Human creature its owner owns to merge with.
    Mutate,
    /// Resolving a mutating spell: true puts it on top, false underneath.
    MutatePosition(bool),
    /// Choose the dungeon to enter.
    Dungeon(baylee_core::dungeon::Dungeon),
    /// Follow a printed arrow into this room.
    DungeonRoom {
        /// Dungeon containing the room.
        dungeon: baylee_core::dungeon::Dungeon,
        /// Zero-based room index.
        room: u8,
    },
    /// Cast from the owner's graveyard for the card's escape cost
    /// (CR 702.138a): its mana, and as many other cards from that graveyard
    /// exiled, asked as the cast's cost (`ChoicePrompt::CostExile`).
    Escape,
    /// Escape granted at a face's mana cost, with its announced spell modes.
    EscapeGranted {
        /// Use the prototype characteristics and mana cost.
        prototype: bool,
        /// Whether this escape pays the optional kicker cost.
        kicked: bool,
        /// Prospective face, including an Adventure.
        face: usize,
        /// Chosen modal bit set; zero for a nonmodal spell.
        modes: u8,
        /// Other graveyard cards required by the chosen grant.
        exile: u8,
    },
    /// How a resolved instant or sorcery leaves the stack, chosen because
    /// more than one "instead" wants the same move (CR 616.1e). Not a way of
    /// casting: the spell has already resolved.
    SpellEnding(SpellEnding),
    /// Cast the card exiled by its madness replacement for its madness cost
    /// while that keyword's triggered ability resolves (CR 702.35a).
    Madness,
    /// Cast a library's top card, paying life equal to the announced face's
    /// mana value rather than its mana cost. `modes == 0` is the ordinary
    /// face; otherwise it is the announced modal bit set. Additional costs,
    /// including an optional kicker, still apply and any remaining mana part
    /// is carried by [`CastModeDesc::cost`].
    LibraryTopLife {
        /// Life fixed when this route was offered.
        life: u32,
        /// Prospective card face.
        face: usize,
        /// Announced modal bit set; zero for an ordinary or kicked cast.
        modes: u8,
        /// Whether the replacement-target kicker option was announced.
        kicked: bool,
    },
    /// Cast bestowed for the face's bestow cost (CR 702.103a): becomes an Aura
    /// enchantment spell with enchant creature, resolving as a creature if its
    /// target becomes illegal (CR 702.103e).
    Bestow,
    /// Cast from the owner's graveyard using jump-start (CR 702.133a): pays the
    /// face's mana cost plus discarding a card, and exiles when leaving the stack.
    JumpStart,
    /// Cast for the face's blitz cost (CR 702.152a): the permanent it becomes
    /// has haste, draws a card when it dies, and is sacrificed at the beginning
    /// of the next end step.
    Blitz,
    /// Cast for the face's emerge cost (CR 702.119a–b): sacrifices a matching
    /// permanent and reduces the spell's generic mana cost by its mana value.
    Emerge,
    /// Cast both halves of a split card with fuse from hand (CR 702.102a–d):
    /// pays the combined mana cost of both halves, carries combined
    /// characteristics on the stack, and resolves left then right.
    Fused,
    /// Cast a plotted card from exile as a sorcery without paying its mana cost
    /// on a turn after the turn in which it became plotted (CR 702.170d).
    Plot,
    /// Cast a spell for its impending alternative cost (CR 702.176a): enters
    /// with N time counters, is not a creature while it has a time counter, and
    /// removes a time counter at the beginning of each of your end steps.
    Impending,
    /// Cast from your hand for the face's warp cost (CR 702.185a): exiles the
    /// permanent it becomes at the beginning of the next end step, and its
    /// owner may cast that card from exile on a later turn.
    Warp,
    /// Cast from the owner's graveyard using retrace (CR 702.81a): pays the
    /// face's mana cost plus discarding a land card, and returns to the
    /// graveyard normally on resolution or counter.
    Retrace,
    /// Cast any time you could cast an instant during your declare blockers step
    /// for its sneak cost and returning an unblocked creature you control to its
    /// owner's hand (CR 702.190a–b): if a permanent spell, enters tapped and
    /// attacking the same player, planeswalker, or battle.
    Sneak,
    /// Cast for the spell's awaken alternative cost (CR 702.113a): adds target
    /// land you control, puts N +1/+1 counters on that land, and makes it a 0/0
    /// Elemental creature with haste that's still a land.
    Awaken,
    /// Vote for the `index`-th named [`baylee_cards_dsl::VoteOption`] during
    /// resolution (`CR 701.38`). Not a way of casting.
    VoteOption(u8),
    /// Multiple chosen modes of a spell that allows choosing the same mode more
    /// than once (`CR 700.2d`): nibble `i` (`(packed >> (4 * i)) & 0xF`, `i < 8`)
    /// holds the multiplicity of mode `i`, carried out in printed order (`CR 608.2c`).
    RepeatedModes(u32),
    /// Cast paying this face's non-kicker [`baylee_cards_dsl::FaceRare::optional_cost`]
    /// (`"As an additional cost to cast this spell, you may [cost]"`, CR 118.8b).
    /// Sets `Rider::OptionalCostPaid` / `Condition::OptionalCostPaid` without
    /// kicking the spell.
    OptionalCost,
}

/// One way a resolved instant or sorcery can leave the stack in place of the
/// graveyard of CR 608.2n. Each replaces that one move, so each applied leaves
/// nothing for the others to replace (CR 616.1f), and which applies is its
/// controller's choice (CR 616.1, 616.1e).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum SpellEnding {
    /// Its owner's hand: its buyback cost was paid (CR 702.27a).
    Hand,
    /// Exile, and a free cast at the beginning of its controller's next
    /// upkeep: it has rebound and was cast from hand (CR 702.88a).
    Rebound,
    /// Exile on an adventure, from where its controller may play it
    /// (CR 716.3d).
    Adventure,
    /// Shuffled into its owner's library as an Omen spell resolves (CR 720.3d).
    Omen,
    /// Exile and nothing more: an effect that replaces the graveyard, such
    /// as Yawgmoth's Will's or Dauthi Voidwalker's.
    Exile,
}

/// Why a [`Pending::ChooseCards`] is presented (UI hint).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum ChoicePrompt {
    /// Choose which incoming object’s entry replacements to process first.
    EntryOrder,
    /// Choose which source’s entry replacement applies next.
    EntryReplacement,
    /// Non-targeted counter recipients from the objects tapped by this effect.
    TappedForCounters {
        /// One counter of this kind goes on each chosen permanent.
        kind: baylee_cards_dsl::CounterKind,
    },
    /// Choose permanents to receive another counter of every kind already present.
    Proliferate,
    /// Optional creature from hand, cast face down under the resolving effect.
    CastFaceDown {
        /// Announced X; only this much of the paid mana can justify the card.
        x: u32,
        /// Actual activation payment, in WUBRG/colorless order.
        paid: [u32; 6],
        /// Fixed activation cost that the same receipt must also cover.
        fixed_cost: baylee_core::mana::ManaCost,
    },
    /// Choose the card a controlled player must play if able.
    CommandCard,
    /// Choose an Aura host as it enters or moves (Kudzu). Not a target.
    /// Relocation may allow none to leave the Aura where it is.
    NewHost {
        /// The Aura that moves.
        aura: baylee_core::ids::ObjectId,
    },
    /// Choose a permanent that this player sacrifices; the chooser may be
    /// an opponent, and the choice does not target the permanent.
    SacrificeFor {
        /// The player who will sacrifice the selected permanent.
        player: PlayerId,
    },
    /// Choose a land from which this ability removes all linked counters.
    RemoveLandCounters,
    /// Privately inspect the offered hand. `min == max == 0` is inspection
    /// only; a positive limit selects cards for their owner to discard.
    LookAtHand,
    /// Privately inspect library cards, then confirm without selecting any.
    LookAtLibrary,
    /// Choose a matching permanent you control or reveal a matching hand card.
    Behold,
    /// Of cards already assigned to the library, reveal these through Nephalia
    /// Academy; unselected cards use Library of Leng and stay hidden.
    RevealDiscard,
    /// Library search (tutor/fetch).
    SearchLibrary,
    /// Put cards from your hand on top of your library (chosen order).
    PutBackOnTop,
    /// A wish: cards from outside the game, or face-up in your exile.
    Wish,
    /// Dredge (CR 702.52a): the cards in the drawing player's graveyard
    /// whose dredge could replace the draw at hand. Naming one mills its
    /// count and returns it to their hand instead of drawing; naming none
    /// leaves the draw to be made (`min` 0, `max` 1).
    Dredge,
    /// Which replacement applies to the draw at hand next, when more than
    /// one could and the order matters (CR 616.1, 616.1e). The menu holds
    /// each one's source: a dredge card in the graveyard, a Chains of
    /// Mephistopheles on the battlefield, the Aladdin's Lamp or Ring of
    /// Ma'rûf whose effect waits for the draw. Exactly one is named; the
    /// draw it leaves is asked about again (CR 616.1f).
    DrawReplacement,
    /// Which complete replacement applies to a life gain. The menu holds the
    /// sources of the applicable effects; the affected player chooses exactly
    /// one, and no life-gain event remains for another to replace (CR 616.1).
    LifeGainReplacement,
    /// Delve: exile cards from your graveyard, each paying for {1}
    /// (CR 702.66). Not a search and not a discard — the pile is offered so
    /// the caster can spend it.
    ///
    /// The first of the six prompts in this enum that are part of a *cost*,
    /// and the only one that asks for a heap rather than one card, which is
    /// what makes it worth telling apart: `options` is the whole graveyard, but
    /// `max` is the generic mana in the spell's total cost (CR 702.66a), and
    /// answering below it leaves a cast that cannot pay. The house AI reads
    /// this variant for exactly that reason.
    Delve,
    /// "Sacrifice a creature" in an activation cost (CR 701.21a).
    ///
    /// The second of the prompts here that are part of a *cost* rather than
    /// an effect, for the reason [`Self::Delve`] gives: a question a
    /// player is being asked in order to pay is a different question from a
    /// search, and a client that cannot tell them apart asks somebody to
    /// "choose a card" while what it means is "which one are you giving up".
    ///
    /// Not a target (CR 115.1). `Pending::ChooseCards` and not
    /// `ChooseTargets` is what says so, and it matters on the board: a
    /// creature with hexproof can be sacrificed to its own controller's
    /// outlet, and nothing "becomes the target of" an ability by being eaten
    /// by one.
    CostSacrifice,
    /// "Discard a card" in an activation cost (CR 701.9a).
    CostDiscard,
    /// Keep these hand cards; the unchosen ones will be discarded.
    Keep,
    /// Keep these lands; the unchosen ones will be sacrificed.
    KeepLands,
    /// Keep these creatures; the unchosen ones will be sacrificed.
    KeepCreatures,
    /// Keep these other matching permanents; the rest will be sacrificed.
    KeepPermanents,
    /// "Tap an untapped creature you control" in an activation cost.
    ///
    /// The first cost prompt whose answer is not destroyed, which is why it
    /// needs its own word rather than sharing the sacrifice's: a player told
    /// "choose a permanent to sacrifice" over a menu of their own creatures
    /// would decline a cost that only taps one. CR 118.3 supplies the
    /// "untapped"; nothing in the rules supplies "you control", so the card
    /// prints it and `cost_wizard::options` draws the line anyway.
    CostTap,
    /// "Return a Forest you control to its owner's hand" in an activation
    /// cost (Quirion Ranger).
    ///
    /// The second whose answer survives, and the word matters for the same
    /// reason [`Self::CostTap`] earned its own: a player shown "which one
    /// are you giving up" over their own lands would decline a cost that
    /// hands the land back. What the two do not share is which permanents
    /// are on the menu — a tap wants an untapped one (CR 118.3), a return
    /// takes either, and tapping the Forest for mana *first* is the play.
    CostReturn,
    /// "Exile a creature card from your graveyard" in an activation cost
    /// (Moorland Haunt, Mines of Moria), and escape's "exile five other
    /// cards from your graveyard" (CR 702.138a), asked once with `min` and
    /// `max` both the count.
    ///
    /// Not [`Self::CostDiscard`], though both answers end up somewhere a
    /// card is not played from: the noun has to say which pile the card
    /// leaves, and a player told "card to discard" over their graveyard
    /// would look for it in their hand. And not [`Self::Delve`], which
    /// exiles from the same pile: delve's `max` is the generic mana in a
    /// spell's cost and the house AI answers it with `max`, where this asks
    /// for exactly one card per part.
    CostExile,
    /// "Which of these do you want to leave tapped?" — the untap step's own
    /// determination (CR 502.3), on the permanents that print
    /// "you may choose not to untap".
    ///
    /// The only prompt here that is neither a cost nor an effect: it is a
    /// turn-based action asking the question its own rule gives the active
    /// player. It is phrased as what stays tapped rather than what untaps
    /// because the menu holds only the permanents with a second answer —
    /// listing everything the player controls would ask them to re-confirm
    /// the whole board every turn.
    LeaveTapped,
    /// "Which of these untap?" — the same determination (CR 502.3) under a
    /// limit on how many may untap (`Modifier::UntapAtMost`: Smoke, Winter
    /// Orb). The menu holds what may still untap and the answer is what
    /// untaps, so it is the opposite of [`Self::LeaveTapped`]: naming more
    /// is the better answer. Only the limit keeps a permanent tapped, so the
    /// question is asked again until no limit has room for anything on it.
    Untap,
    /// "Which attackers are in a band with this one?" (CR 508.1e,
    /// 702.22c), asked of each attacking creature with banding once the
    /// attack is declared and before anything triggers on it. The menu
    /// holds the other attackers aimed at the same player or planeswalker
    /// that are in no band yet (CR 702.22d); at most one of the answer may
    /// lack banding, and naming nothing leaves `with` out of any band.
    Band {
        /// The attacker with banding the band forms around.
        with: ObjectId,
    },
    /// "You may have it block an attacking creature of your choice" (False
    /// Orders): the menu holds the attackers `blocker` could be blocking,
    /// and naming none leaves it out of combat.
    BlockWith {
        /// The creature that will block what is chosen.
        blocker: ObjectId,
    },
    /// Raging River: "divides all creatures without flying they control
    /// into a 'left' pile and a 'right' pile". The menu holds the defending
    /// player's creatures without flying; the ones chosen are the left
    /// pile, the rest the right.
    LeftPile,
    /// Camouflage, instead of declaring blockers: the creatures for pile
    /// `pile` of `of` (one pile per creature attacking this player). A
    /// creature goes into one pile; the piles are then assigned to the
    /// attackers at random.
    CamouflagePile {
        /// Which pile, from 1.
        pile: u8,
        /// How many piles.
        of: u8,
    },
    /// Revealed cards of one card type, one of which may be put into the
    /// hand (Atraxa, Grand Unifier: "for each card type, you may put a card
    /// of that type … into your hand"). Asked once per type, and the type
    /// is the question: the menu holds only that type's cards. Taking one is
    /// never worse than leaving it, since the rest go to the bottom, so the
    /// house AI takes the best.
    OneOfType {
        /// The card type asked about.
        card_type: baylee_core::types::TypeSet,
    },
    /// "You may reveal a matching card from your hand; if you don't, this
    /// land enters tapped."
    ///
    /// A prompt of its own rather than [`Self::Generic`] because declining
    /// is never right: nothing is spent, the card stays in hand (CR 701.20b)
    /// and the only thing given up is the information. The house AI keys on
    /// exactly that — its `ChooseCards` rule answers `min` for a prompt it
    /// does not recognise, so a generic one would have every AI reveal land
    /// enter tapped for the rest of the game.
    RevealOrEnterTapped,
    /// Looked-at cards, one or more of which go into the hand (Expressive
    /// Iteration's first question, a dig's keep). The answer is what the
    /// player keeps, so the house AI takes the best of them.
    PutIntoHand,
    /// Looked-at cards, the chosen one of which goes on the bottom of the
    /// library (Expressive Iteration's second question): the answer is what
    /// the player gives up.
    PutOnBottom,
    /// Exiled cards, the chosen one of which the player may play this turn
    /// (Dauthi Voidwalker).
    PlayFromExile,
    /// A looked-at card the player may put onto the battlefield, and which
    /// goes elsewhere if they name nothing (Risen Reef's land). The answer
    /// is what the player puts down, so the house AI puts it down.
    PutOntoBattlefield,
    /// Cards in a graveyard, one of which may be put where the effect says;
    /// naming none searches the library instead (Finale of Devastation's
    /// "search your library and/or graveyard"). The house AI takes the best.
    FromGraveyard,
    /// Cards in the hand, the chosen ones of which are discarded — not as a
    /// price but as the effect itself ("you may discard up to two cards; if
    /// you do, draw that many"). The house AI lets its least valuable card
    /// go.
    Discard,
    /// Another player's found cards, the chosen ones of which go to their
    /// owner's graveyard and the rest to that player's hand (Realms
    /// Uncharted's opponent). The chooser is denying the other player, so
    /// the house AI sends the best of them away.
    PutIntoGraveyard,
    /// Revealed cards to separate into two piles (Fact or Fiction's
    /// opponent): the chosen ones are the first pile and the rest the
    /// second, and either may be empty. The other player then takes one
    /// pile into their hand, so the house AI puts the best card alone.
    FirstPile,
    /// Creatures to tap to saddle a permanent (CR 702.171a), with total
    /// effective power meeting the question's [`CardTotal`].
    CostSaddle {
        /// The N of saddle N.
        power: u8,
    },
    /// Creatures to tap to crew a Vehicle (CR 702.122a), with total effective
    /// power meeting the question's [`CardTotal`]. An insufficient answer
    /// is refused with [`AnswerFault::TotalTooLow`].
    CostCrew {
        /// The N of "Crew N".
        power: u8,
    },
    /// A vote (CR 701.38a): the menu holds the choices this player may vote
    /// for, and the one named is their ballot. Asked of each player in turn
    /// order; the ballots cast before it are public (CR 608.2d), journaled as
    /// `GameEvent::Voted` and read by `Engine::ballots`.
    Vote,
    /// Generic selection.
    Generic,
    /// Choose the Army that receives amass counters and the named subtype.
    Amass,
    /// Optional simultaneous tap payment: decline or select exactly this many.
    CostTapExactlyOrNone {
        /// Exact number of distinct permanents needed to pay.
        count: u32,
    },
    /// Library search for up to two cards where the first chosen card enters
    /// the battlefield tapped and the second goes into the searcher's hand
    /// (Kodama's Reach, Cultivate).
    SearchLibraryTappedAndHand,
    /// Amplify (CR 702.38a, CR 702.38b): reveal any number of cards from your
    /// hand that share a creature type with the entering permanent to put +1/+1
    /// counters on it. Naming none declines to reveal any cards.
    Amplify,
    /// Manifest dread (CR 701.62a): look at the top two cards of your library,
    /// choose one to manifest onto the battlefield face down, and put the other
    /// into your graveyard.
    ManifestDread,
    /// Devour N (CR 702.82a): sacrifice any number of other matching controlled
    /// permanents as this permanent enters (`factor == 0` means `count * count`
    /// +1/+1 counters). Choosing none declines to devour anything.
    Devour {
        /// +1/+1 counters per devoured permanent (`0` means `count * count`).
        factor: u8,
    },
    /// Choose a creature you control to become your Ring-bearer when the Ring
    /// tempts you (`CR 701.54a`). Mandatory (`min == 1, max == 1`) whenever you
    /// control at least one creature.
    ChooseRingBearer,
    /// Splice (CR 702.47a–c): reveal a card with splice from your hand and pay
    /// its splice cost to add its rules text to the spell being cast. Choosing
    /// none finishes splicing.
    Splice,
    /// Cipher (CR 702.99b): exile the resolving spell card encoded on a
    /// creature you control. Choosing none declines to encode it.
    CipherEncode,
    /// Champion (CR 702.72a): exile another matching permanent you control, or
    /// choose none and sacrifice this permanent.
    Champion,
    /// Choose a permanent you control from which to remove a counter to pay a
    /// cost (`CostPart::RemoveAnyCounter` / `RemoveAnyCounterX`, CR 118.3).
    CostRemoveCounter,
    /// Exile any number of cards from your graveyard with total mana value
    /// `mana_value` or greater (`CostPart::CollectEvidence`, CR 701.59a).
    CollectEvidence {
        /// Minimum combined mana value required (`N` of `"collect evidence N"`).
        mana_value: u8,
    },
    /// Behold a card to pay an additional cost, or choose none to pay the
    /// indicated mana surcharge (`min == 0`).
    BeholdOrPay {
        /// Additional mana owed when no card is beheld.
        mana: baylee_core::mana::ManaCost,
    },
    /// Find one card when the library and graveyard are both being searched.
    SearchLibraryOrGraveyard,
    /// Waterbend (`CR 701.67a`): tap any number of untapped artifacts and/or
    /// creatures you control, each paying for `{1}` of the waterbend cost.
    Waterbend,
    /// An opening-hand action before the first turn, or pass (CR 805.3b).
    OpeningHandAction,
}

/// What a [`Pending::ChooseNumber`] counts (UI hint).
///
/// Three questions share the variant because each is a bounded number the
/// player announces as the spell or ability is put on the stack (CR 601.2b,
/// 601.2d), and the answer is [`PlayerAction::ChooseNumber`] every time;
/// what they *mean* is this field, for the reason [`TargetPrompt`] gives
/// about convoke. Without it a
/// player casting Lose Focus with mana to spare was asked to "choose a
/// number (0–2)" and nothing said what for.
#[derive(
    Clone, Copy, PartialEq, Eq, Hash, Debug, Default, serde::Serialize, serde::Deserialize,
)]
pub enum NumberPrompt {
    /// Optional energy payment before choosing counter recipients.
    EnergyPayment {
        /// Number of permanents actually tapped by the instruction; overpayment is legal.
        candidates: u32,
    },
    /// The twenty distinct ordered pairs in a five-word vocabulary.
    TextReplacement {
        /// Printed color words or basic land type words.
        kind: baylee_cards_dsl::TextWordKind,
        /// Exact target whose rules words are being changed.
        target: baylee_core::ids::DamageSourceRef,
    },
    /// Spend any chosen amount of floating mana to prevent damage.
    ManaPayment {
        /// Damage this payment can prevent; overpayment is legal.
        preventable_damage: u32,
    },
    /// How many counters to put on an object while an effect resolves.
    Counters {
        /// Object receiving the counters.
        target: ObjectId,
        /// Kind of counters to put.
        kind: baylee_cards_dsl::CounterKind,
    },
    /// The value of X (CR 107.3): a spell's printed `{X}`, an activation's,
    /// or the X of a counter cost.
    #[default]
    X,
    /// Generic mana another player pays toward a spell with assist (`CR 702.132a`).
    Assist,
    /// How many times to pay a spell's replicate cost (CR 702.56a). The
    /// maximum is the most the caster's floating mana pays for, and the
    /// spell is copied once for each.
    Replicate {
        /// The cost paid each time.
        cost: baylee_core::mana::ManaCost,
    },
    /// "Damage divided as you choose" (CR 601.2d): how much of what is left
    /// goes to one target, asked target by target in the order they were
    /// chosen. The last target takes the rest and is not asked, and each
    /// target is given at least 1, which is what `min` and `max` say.
    DivideDamage {
        /// The exact object or player this share goes to.
        target: TargetRef,
        /// Its place among the targets, from 0.
        index: u8,
        /// How many targets share the damage.
        of: u8,
        /// The damage not yet given to a target.
        left: u32,
    },
    /// One creature's share of another creature's combat damage divided
    /// among two or more: an attacker's by its controller (CR 510.1c), a
    /// blocker's by its own (510.1d), or either by the player banding
    /// names (702.22j–k). How much of what is left goes to `recipient`,
    /// asked creature by creature in declaration order. The last takes the
    /// rest and is not asked, and a share may be 0.
    ///
    /// A trampler its controller divides (CR 702.19b,
    /// `HouseRules::divide_trample`) is asked about the last blocker too,
    /// unless nothing is left to decide: what that leaves over goes to what
    /// the attacker attacks, so `min` there is what is lethal to it.
    CombatDamage {
        /// The creature whose damage is divided.
        source: ObjectId,
        /// The creature this share goes to.
        recipient: ObjectId,
        /// Its place among the recipients, from 0.
        index: u8,
        /// How many creatures share the damage.
        of: u8,
        /// The damage not yet given to a creature.
        left: u32,
        /// What is lethal to `recipient`, on a trampler's question while the
        /// rest can still go past the blockers; absent, it cannot: this is
        /// an ordinary division, and a question from before the field.
        #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
        lethal: Option<u32>,
    },
    /// How many eligible permanents to sacrifice as an object enters.
    Sacrifices,
    /// A bounded number chosen by a resolving or entry instruction.
    Choice,
    /// How many times to pay a spell's multikicker cost (CR 702.33c), which
    /// is how many times it was kicked. The maximum is what the floating
    /// mana pays for, or the engine's ceiling while there is more mana to
    /// make, as an X's is: a count nothing can pay reverses the cast
    /// (CR 601.2h, 734.1).
    Multikicker {
        /// The cost paid each time.
        cost: baylee_core::mana::ManaCost,
    },
    /// Starting chapter number (`1..=final_chapter`) chosen as a Saga with read
    /// ahead enters the battlefield (CR 702.155b, CR 715.3b).
    ReadAhead {
        /// The entering Saga object.
        saga: ObjectId,
    },
    /// How many times to pay a spell's squad cost (CR 702.157a): when the
    /// creature enters, it creates a token copy of itself for each payment.
    Squad {
        /// Mana part paid per instance.
        cost: baylee_core::mana::ManaCost,
        /// Non-mana parts paid per instance, if any.
        parts: BuybackParts,
    },
    /// "Distribute N [kind] counters as you choose" (CR 601.2d): how many of
    /// the remaining counters go to one target, asked target by target in the
    /// order they were chosen, with at least 1 assigned per target and the last
    /// target automatically taking the rest.
    DivideCounters {
        /// Counter kind being distributed.
        kind: baylee_cards_dsl::CounterKind,
        /// Exact target object receiving this share.
        target: TargetRef,
        /// Zero-based position among the targets.
        index: u8,
        /// Total number of targets sharing the counters.
        of: u8,
        /// Counters not yet assigned to a target.
        left: u32,
    },
    /// Choose how much generic mana to pay for the resolving effect.
    VariableManaPayment,
    /// Choose how much energy to pay for the resolving effect.
    VariableEnergyPayment,
    /// Choose how much life to pay for the resolving effect.
    VariableLifePayment,
}

/// Why a [`Pending::ChooseTargets`] is presented (UI hint).
///
/// The convoke question is not targeting, and the only thing that ever said
/// so was the name of the variant it arrives in: a player casting a waterbend
/// spell was asked for "up to 99 targets" when what was wanted was "tap what
/// you like to help pay". Both are a bounded selection over permanents, which
/// is why they share a variant; what they *mean* is this field.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum TargetPrompt {
    /// The targets of a spell or ability (CR 115).
    #[default]
    Targets,
    /// Targets must have distinct mana values; pairs are sorted by object handle.
    DistinctManaValues(Vec<(ObjectId, u32)>),
    /// Change one existing target. An empty answer retains that target when
    /// `min` is zero; a required answer changes it to a legal new target.
    Retarget {
        /// The target this slot currently retains unless it is changed.
        current: TargetRef,
        /// Zero-based position in the spell or ability's target sequence.
        index: u32,
        /// Total number of targets retained by the spell or ability.
        of: u32,
    },
    /// Tap permanents to help pay, each paying for {1}: creatures for
    /// convoke (CR 702.51a), artifacts and creatures for a paid waterbend
    /// (CR 701.67a). `options` says which.
    Convoke,
    /// Choose what a permanent enters as a copy of (CR 614.12a):
    /// a choice, not a target (Vesuvan Doppelganger's "any creature").
    CopyOf,
}

impl TargetPrompt {
    /// Additional constraints shared by the engine and every answer builder.
    #[must_use]
    pub fn selection_fault(&self, objects: &[ObjectId]) -> Option<AnswerFault> {
        let Self::DistinctManaValues(values) = self else {
            return None;
        };
        let mut selected = std::collections::BTreeSet::new();
        for object in objects {
            let Ok(index) = values.binary_search_by_key(object, |(id, _)| *id) else {
                return Some(AnswerFault::NotOffered);
            };
            if !selected.insert(values[index].1) {
                return Some(AnswerFault::SameManaValue);
            }
        }
        None
    }
}

/// What a buyback cost asks besides mana, in the words a question can carry:
/// the card's own [`baylee_cards_dsl::CostPart`]s hold `'static` filters,
/// which no wire can, and a reader that cannot look the card up still has to
/// name the whole price.
#[derive(
    Clone, Copy, PartialEq, Eq, Hash, Debug, Default, serde::Serialize, serde::Deserialize,
)]
pub struct BuybackParts {
    /// Life paid. Four bytes in all keep `Pending` the size it was: no
    /// printed buyback asks more than four life.
    pub life: u8,
    /// Permanents sacrificed.
    pub sacrifices: u8,
    /// Cards discarded, chosen by the caster.
    pub discards: u8,
    /// Cards discarded at random.
    pub random_discards: u8,
}

impl BuybackParts {
    /// The count of each part of a printed buyback cost.
    #[must_use]
    pub fn of(parts: &[baylee_cards_dsl::CostPart]) -> Self {
        use baylee_cards_dsl::CostPart;
        parts.iter().fold(Self::default(), |sum, part| match part {
            CostPart::PayLife(n) => Self {
                life: sum.life.saturating_add(u8::try_from(*n).unwrap_or(u8::MAX)),
                ..sum
            },
            CostPart::Sacrifice(_) => Self {
                sacrifices: sum.sacrifices.saturating_add(1),
                ..sum
            },
            CostPart::Discard(_) => Self {
                discards: sum.discards.saturating_add(1),
                ..sum
            },
            CostPart::DiscardRandom => Self {
                random_discards: sum.random_discards.saturating_add(1),
                ..sum
            },
            _ => sum,
        })
    }
}

/// What a [`Pending::YesNo`] asks.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum YesNoPrompt {
    /// Select one replacement for a permanent that would untap.
    RemoveCountersInsteadOfUntapping {
        /// Exact batch member represented by this visible permanent.
        permanent: ObjectId,
        /// Counters removed instead of untapping.
        kind: baylee_cards_dsl::CounterKind,
        /// Number of counters removed by this replacement.
        count: u16,
    },
    /// Clear marked damage instead of applying another destruction replacement.
    UseDamageClearingReplacement {
        /// Permanent facing destruction.
        permanent: ObjectId,
    },
    /// Use an intrinsic shield counter instead of regeneration.
    UseShieldCounter {
        /// Permanent facing destruction.
        permanent: ObjectId,
    },
    /// Apply this additive counter replacement before other applicable replacements.
    ApplyAdditionalCountersNext {
        /// Permanent receiving counters.
        permanent: ObjectId,
        /// Additional counters of the specified kind, or each kind in this placement.
        additional: u16,
        /// An entry replacement's counter kind; none adds to every existing kind.
        kind: Option<baylee_cards_dsl::CounterKind>,
    },
    /// Use a one-shot shield rather than a standing regeneration replacement.
    UseRegenerationShield {
        /// Permanent being regenerated.
        permanent: ObjectId,
    },
    /// Use one North Star permission for this spell’s mana cost.
    ManaAnyType,
    /// Choose whether another player may pay generic mana for assist (`CR 702.132a`).
    Assist,
    /// Optionally enter tapped and receive the displayed player counters.
    EnterTappedForCounters {
        /// Player counter kind.
        kind: baylee_cards_dsl::CounterKind,
        /// Counters received when accepted.
        amount: u16,
    },
    /// Add another counter of each kind already on this player.
    ProliferatePlayer {
        /// Counter recipient, not the deciding player.
        player: PlayerId,
    },
    /// Pay energy counters.
    PayEnergy {
        /// Number of counters.
        amount: u16,
    },
    /// "You may pay N life; if you don't, this enters tapped" (shocklands).
    PayLifeOrEnterTapped {
        /// Life to pay.
        amount: u16,
    },
    /// Kicker/additional cost yes-or-no at cast time.
    Kicker,
    /// "Pay {N}?" for a tax trigger (Rhystic Study & co.).
    PayTax {
        /// Generic mana to pay.
        mana: u16,
    },
    /// "Waterbend {N}?" for a resolving tax/ward/unless choice (`CR 701.67a`).
    PayWaterbend {
        /// Generic waterbend mana to pay.
        mana: u16,
    },
    /// "Pay {U}?" for a tax or price with colour in it
    /// (`Effect::PlayerMayPayManaOr`, `Effect::PlayerMayPayManaThen`):
    /// Phantasmal Forces' upkeep, Force of Nature's.
    PayMana {
        /// The printed price.
        cost: baylee_core::mana::ManaCost,
    },
    /// Pay one complete mana-and-life price, or decline both parts.
    PayManaAndLife {
        /// The full mana component.
        cost: baylee_core::mana::ManaCost,
        /// The full life component.
        life: u32,
    },
    /// Make mana for a pact's debt. Declining loses the game.
    PayPact {
        /// The full, possibly colored cost.
        cost: baylee_core::mana::ManaCost,
    },
    /// Pay life for a resolving ability (including ward).
    PayLife {
        /// Life to pay without truncating computed cumulative costs.
        amount: u32,
        /// The permanent the payment is for, where it is for one: Cleansing
        /// asks each player, land by land, whether to pay 1 life so that
        /// land is not destroyed (CR 608.2d), and the question has to say
        /// which land. A permanent on the battlefield, so public. `None`
        /// for a payment about no one permanent (ward, a resolving "you may
        /// pay N life"); left out of JSON then, as before protocol 45.
        #[serde(default, skip_serializing_if = "baylee_core::wire::left_out")]
        permanent: Option<ObjectId>,
    },
    /// Cast the drawn card for its miracle cost (CR 702.94a)? From rules
    /// revision 1 its trigger asks this as it resolves, the card revealed
    /// already ([`Self::RevealForMiracle`]); below it this one question
    /// reveals and casts, at the next priority round to end on an empty
    /// stack.
    Miracle {
        /// The drawn card.
        card: baylee_core::ids::ObjectId,
    },
    /// "A draw was offered. Accept?" (CR 104.4i). Everyone still in the
    /// game has to say yes; one no and play continues where it left off.
    DrawOffer {
        /// The player who offered.
        proposer: PlayerId,
    },
    /// "Your commander is in a graveyard or in exile — put it into the
    /// command zone instead?" (CR 903.9a).
    CommanderZone {
        /// The commander card, wherever it currently is.
        card: baylee_core::ids::ObjectId,
    },
    /// "Something is about to put your commander into your hand or library
    /// — put it into the command zone instead?" (CR 903.9b).
    ///
    /// Asked *before* the effect moves anything, because a replacement
    /// effect that asked afterwards would have already let the card land
    /// where it was not going to.
    CommanderReplace {
        /// The commander card, still where the effect found it.
        card: baylee_core::ids::ObjectId,
        /// Whether the library is the destination being replaced. The two
        /// answers are not the same question: a commander tucked into a
        /// library is gone, while one bounced to hand recasts untaxed
        /// (CR 903.8), so the prompt has to say which is happening.
        to_library: bool,
    },
    /// "You may cast that card without paying its mana cost" — cascade's
    /// offer (CR 702.85a), about the card it just exiled.
    CastWithoutPaying {
        /// The exiled card.
        card: baylee_core::ids::ObjectId,
    },
    /// "You may cast that card", paying its costs, as the ability resolves
    /// (Conduit of Worlds, CR 608.2g). A yes opens a payment window for its
    /// mana cost.
    CastPaying {
        /// The card to cast.
        card: baylee_core::ids::ObjectId,
    },
    /// Continue a bounded removal with another kind of counter, or stop.
    ContinueRemovingCounters {
        /// The targeted permanent's current incarnation.
        target: ObjectId,
        /// How many more counters the instruction may remove.
        remaining: u16,
    },
    /// "You may …" inside a resolving ability ([`baylee_cards_dsl::Effect::MayDo`]).
    MayDo,
    /// "Its owner puts it on their choice of the top or bottom of their
    /// library" ([`baylee_cards_dsl::Effect::OwnerPutsOnTopOrBottom`]),
    /// asked of the owner: yes is the top, no the bottom. For
    /// [`baylee_cards_dsl::Effect::OwnerPutsSecondFromTopOrBottom`] yes is
    /// second from the top; whoever words the question sees that on the
    /// resolving object, the top one of the stack.
    TopOfLibrary {
        /// The card that is going.
        card: baylee_core::ids::ObjectId,
    },
    /// "You may cast that card without paying its mana cost. If you don't
    /// cast it, put that card into your hand." (discover, CR 701.57a),
    /// asked of the player who discovered it: yes casts it, no puts it
    /// into their hand. Asked only of a card that can be cast.
    Discover {
        /// The discovered card, in exile.
        card: baylee_core::ids::ObjectId,
    },
    /// "If you would begin your turn while this artifact is tapped, you may
    /// skip that turn instead" (Time Vault, CR 614.10), asked of the player
    /// whose turn would begin, before it begins: yes skips the turn and
    /// untaps `source` as the next turn that occurs begins (CR 614.10b), no
    /// takes the turn.
    SkipTurn {
        /// The tapped permanent whose replacement effect is offered.
        source: baylee_core::ids::ObjectId,
    },
    /// Liar's Pendulum: the guess whether `holder` has a card with the
    /// name chosen for it in hand. The name was chosen aloud, so the
    /// question carries it (`card`'s face `face`); yes guesses it is there.
    GuessNamedCardInHand {
        /// Whose hand the guess is about.
        holder: PlayerId,
        /// The card whose name was chosen.
        card: baylee_core::ids::CardIndex,
        /// Which of its faces names it.
        face: u8,
    },
    /// Generic yes/no (optional effects).
    Generic,
    /// Pay the full sacrifice required before this card may enter the battlefield.
    SacrificeToEnter {
        /// Number of eligible permanents that must be sacrificed together.
        count: u8,
    },
    /// Pay this spell's buyback cost (CR 702.27a)? Asked with the other
    /// additional costs (CR 601.2b), and only of a spell that can pay it.
    Buyback {
        /// The mana part of the cost as it stands, after anything that
        /// reduces it (`Modifier::BuybackCostsLess`).
        cost: baylee_core::mana::ManaCost,
        /// What it asks besides mana. The objects are asked after a yes.
        parts: BuybackParts,
    },
    /// Cast the card exiled by madness for its madness cost? Declining puts
    /// that card into its owner's graveyard (CR 702.35a).
    Madness {
        /// The exact card the madness trigger is about.
        card: baylee_core::ids::ObjectId,
    },
    /// Liar's Pendulum's optional reveal ("You may reveal your hand. If you
    /// do and your opponent guessed wrong, draw a card"), carrying what
    /// `guesser` just guessed so the hand's owner knows whether revealing
    /// draws a card.
    RevealHandForGuess {
        /// Who made the guess.
        guesser: PlayerId,
        /// The card whose name was chosen.
        card: baylee_core::ids::CardIndex,
        /// Which of its faces names it.
        face: u8,
        /// Whether `guesser` guessed that a card with that name is in hand.
        guessed_in_hand: bool,
    },
    /// Pay one specific kicker cost of a spell with more than one kicker cost
    /// (CR 702.33b, CR 702.33f): `index` names `face.additional_costs[index]`.
    KickerOption {
        /// Zero-based index into `FaceDef::additional_costs`.
        index: u8,
        /// The mana part of this kicker cost.
        cost: baylee_core::mana::ManaCost,
        /// Non-mana parts of this kicker cost, if any.
        parts: BuybackParts,
    },
    /// Bargain optional additional cost yes-or-no at cast time (CR 702.166a).
    /// Appended to preserve replay identities.
    Bargain,
    /// Pay this spell's offspring cost (CR 702.175a)? When the permanent
    /// enters, if paid, create a 1/1 token copy of it.
    Offspring {
        /// Mana part of the offspring cost.
        cost: baylee_core::mana::ManaCost,
        /// Non-mana parts of the offspring cost, if any.
        parts: BuybackParts,
    },
    /// Pay this spell's casualty cost by sacrificing a creature with projected
    /// power `min_power` or greater (CR 702.153a)? When cast with casualty
    /// paid, copy the spell on the stack (`may_choose_new_targets = true`).
    Casualty {
        /// Minimum projected power of the sacrificed creature.
        min_power: u8,
    },
    /// Promise this spell's optional [`baylee_cards_dsl::GiftKind`] additional
    /// cost by choosing an opponent (CR 702.174a)?
    Gift {
        /// What the chosen opponent receives when the gift is delivered.
        kind: baylee_cards_dsl::GiftKind,
    },
    /// Riot's as-enters choice (CR 702.136a–b): enter with an additional +1/+1
    /// counter (`true`) or gain haste (`false`)?
    Riot {
        /// The entering permanent.
        permanent: ObjectId,
    },
    /// Unleash's optional as-enters choice (CR 702.98a): have this permanent
    /// enter with an additional +1/+1 counter?
    Unleash {
        /// The entering permanent.
        permanent: ObjectId,
    },
    /// Choose whether to pay the first (`true`) or second (`false`) branch of
    /// the `index`-th [`baylee_cards_dsl::CostPart::Either`] when both branches
    /// are payable (`CR 118.8`).
    ChooseFirstCostBranch {
        /// Zero-based index among `CostPart::Either` parts of this cast or activation.
        index: u8,
    },
    /// Begin the game with this card from your opening hand on the battlefield
    /// (*Leyline* cycle, `CR 103.6a`)?
    OpeningHandBattlefield,
    /// Reveal this card from your opening hand to register its first-upkeep
    /// delayed triggered ability (*Chancellor* cycle / *Sphinx of Foresight*,
    /// `CR 103.6b`)?
    OpeningHandReveal,
    /// Have `attacker` assign its combat damage as though it weren't blocked
    /// (`Modifier::MayAssignCombatDamageAsThoughUnblocked`, CR 510.1c)?
    AssignDamageAsThoughUnblocked {
        /// The blocked attacking creature assigning combat damage.
        attacker: baylee_core::ids::ObjectId,
    },
    /// Endure N (CR 701.63a): put `0` (`N`) +1/+1 counters on this permanent
    /// instead of creating an `N/N` white Spirit creature token?
    Endure(u32),
    /// Clash (CR 701.30c): put the revealed top card of your library on the
    /// bottom of your library? Answering yes puts it on the bottom; answering
    /// no leaves it on top.
    ClashBottom {
        /// The revealed top card of the deciding player's library.
        card: baylee_core::ids::ObjectId,
    },
    /// Conspire (CR 702.78a): tap two untapped creatures you control that share
    /// a color with this spell as an additional cost to copy it when cast?
    Conspire,
    /// Tribute N (CR 702.104a): asked of the chosen opponent as `permanent`
    /// enters — have `permanent` enter with `counters` additional +1/+1
    /// counters on it?
    Tribute {
        /// The creature entering the battlefield with tribute.
        permanent: baylee_core::ids::ObjectId,
        /// Number of +1/+1 counters placed if tribute is paid.
        counters: u16,
    },
    /// Vote an additional time while voting (`Modifier::AdditionalVotes { optional: true }`,
    /// CR 701.38c; Ballot Broker, Tivit, Seller of Secrets)?
    AdditionalVote,
    /// Include the library in the search and shuffle, or search only the graveyard?
    SearchLibrary,
    /// Reveal the first card drawn this turn for miracle (CR 702.94a)?
    /// Asked of the drawing player alone, as the card is drawn (rules
    /// revision 1 on). Yes reveals it and puts its trigger on the stack,
    /// which asks [`Self::Miracle`] as it resolves; no keeps it hidden.
    RevealForMiracle {
        /// The exact card drawn into the deciding player's hand.
        card: ObjectId,
    },
    /// Pay the optional attack cost before attack triggers stack (CR 508.1g).
    Exert {
        /// The public permanent being declared as an attacker.
        attacker: ObjectId,
    },
    /// A targeted player may search their library and then shuffle.
    /// Declining leaves it untouched (CR 701.23).
    SearchAndShuffle,
}

impl YesNoPrompt {
    /// Whether a stored standing answer may answer this question for the
    /// seat.
    ///
    /// The gate is the *kind of question*, never the handle it arrives
    /// under. Every yes/no a card asks carries an [`AbilityRef`] — kicker,
    /// a shockland's two life, a tax trigger, a miracle — so a rule keyed
    /// on "it names an ability" would have let the first standing answer a
    /// player ever stored silence a decision about **cost**. A player who
    /// says "always take Ondu Cleric's life" has said nothing whatsoever
    /// about paying `{2}` for a kicker.
    ///
    /// So the list holds only the questions where saying yes costs nothing
    /// but the choice itself.
    ///
    /// [`Self::CommanderZone`] is on it because it is what
    /// `AbilityRef::COMMANDER_ZONE` was reserved for — "always put Katara
    /// back" is a preference a player is meant to be able to keep — and the
    /// `{2}` it leads to is a tax on a *later* cast rather than a cost paid
    /// here. Its sibling [`Self::CommanderReplace`] is deliberately **off**
    /// it: the right answer there depends on where the commander was going
    /// (a library is a loss, a hand is strictly better than the command
    /// zone), and a stored `Yes` cannot see the `to_library` that decides
    /// it.
    #[must_use]
    pub fn automatable(self) -> bool {
        matches!(self, Self::MayDo | Self::CommanderZone { .. })
    }

    /// Whether answering "no" does nothing, which is what a seat that ran
    /// out of time is answered with ([`timeout_answer`]).
    ///
    /// Everything a card offers is declined by not doing it: the life not
    /// paid, the kicker not paid, the tax not paid, the miracle not cast,
    /// the "you may" not done, and a draw offer not accepted. The two
    /// commander questions are not: declining leaves the commander in a
    /// graveyard, in exile, or tucked into a library, which is a loss and
    /// not a pause. The house answers those. Neither is
    /// [`Self::TopOfLibrary`]: both answers move the card, and "no" is the
    /// bottom rather than nothing.
    #[must_use]
    pub const fn declining_does_nothing(self) -> bool {
        match self {
            Self::UseRegenerationShield { .. }
            | Self::SacrificeToEnter { .. }
            | Self::EnterTappedForCounters { .. }
            | Self::ProliferatePlayer { .. }
            | Self::PayEnergy { .. }
            | Self::PayLifeOrEnterTapped { .. }
            | Self::Kicker
            | Self::Bargain
            | Self::Offspring { .. }
            | Self::Casualty { .. }
            | Self::Gift { .. }
            | Self::Unleash { .. }
            | Self::AssignDamageAsThoughUnblocked { .. }
            | Self::Endure(_)
            | Self::KickerOption { .. }
            | Self::Buyback { .. }
            | Self::ManaAnyType
            | Self::Assist
            | Self::PayTax { .. }
            | Self::PayWaterbend { .. }
            | Self::PayMana { .. }
            | Self::PayManaAndLife { .. }
            | Self::PayLife { .. }
            | Self::Miracle { .. }
            | Self::RevealForMiracle { .. }
            | Self::Exert { .. }
            | Self::SearchAndShuffle
            | Self::CastWithoutPaying { .. }
            | Self::CastPaying { .. }
            | Self::DrawOffer { .. }
            | Self::MayDo
            | Self::RevealHandForGuess { .. }
            | Self::ContinueRemovingCounters { .. }
            | Self::SkipTurn { .. }
            | Self::OpeningHandBattlefield
            | Self::OpeningHandReveal
            | Self::ClashBottom { .. }
            | Self::Conspire
            | Self::Tribute { .. }
            | Self::AdditionalVote
            | Self::Generic => true,
            // Declining discover moves the card into the hand: a card for
            // the player, but not nothing, and a free spell is not a
            // question to answer by the clock. Declining madness likewise
            // moves the exiled card to its owner's graveyard (CR 702.35a),
            // so the house decides rather than the clock. A guess is a guess
            // either way: "no" is not passing it up. Skipping a library
            // search can require taking a card from the graveyard.
            Self::RemoveCountersInsteadOfUntapping { .. }
            | Self::SearchLibrary
            | Self::UseDamageClearingReplacement { .. }
            | Self::UseShieldCounter { .. }
            | Self::ApplyAdditionalCountersNext { .. }
            | Self::CommanderZone { .. }
            | Self::CommanderReplace { .. }
            | Self::PayPact { .. }
            | Self::TopOfLibrary { .. }
            | Self::Discover { .. }
            | Self::Madness { .. }
            | Self::Riot { .. }
            | Self::ChooseFirstCostBranch { .. }
            | Self::GuessNamedCardInHand { .. } => false,
        }
    }
}
