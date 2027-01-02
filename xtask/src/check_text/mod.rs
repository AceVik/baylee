//! `validate`: what the printed text says against what the card does —
//! oracle, set line, targets, optional clauses, scope.

use crate::{Path, Pinned, PrintingTally, lines, pinned_printing, set_header_line, stubgen};
use proc_macro2::{Delimiter, TokenStream, TokenTree};

mod oracle;
pub(crate) mod words;
pub(crate) use oracle::{check_oracle_matches_the_printing, header_disagrees};

/// The `//! Set:` line against the printing it claims to name.
///
/// `validate` checked that this line *existed* and never what it said, which
/// is the whole of its job: the Scryfall id in it is carried in three places
/// and agreed everywhere, so the set code, the collector number and the set
/// name beside that id were prose nobody read. Forty hand-owned cards named
/// the wrong printing — Sensei's Divining Top said "EMA #232 — Eternal
/// Masters" over an id that is Double Masters 2022 #314 — and a person
/// checking the card by eye would have looked up a different piece of
/// cardboard and found it agreed.
///
/// It compares the whole line rather than the fields, because the line has
/// one author ([`baylee_cards_codegen::stubgen::set_line`]) and `xtask
/// refresh-oracle` writes exactly what this reads.
pub(crate) fn check_set_line_matches_the_printing(
    root: &Path,
    slug: &str,
    content: &str,
    payload: &serde_json::Value,
    tally: &mut PrintingTally,
    unpinned: &mut usize,
    problems: &mut usize,
) {
    // Held against the printing the header itself names, never against
    // today's default for the name. A printing id does not move, so this
    // comparison is the same one next year.
    let pinned = pinned_printing(root, content, payload);
    let printing = match &pinned {
        Pinned::Default(card) => *card,
        Pinned::Other(card) => card,
        // A skip with a number on it. `xtask scryfall-cache` is what fills
        // them, and the `printings` floor is what catches a run where the
        // skip has quietly become the rule.
        Pinned::Missing => {
            *unpinned += 1;
            return;
        }
    };
    let Some(want) = set_header_line(printing) else {
        return;
    };
    let want = want.trim_end();
    tally.printings += 1;
    let Some(have) = content.lines().find(|l| l.starts_with("//! Set:")) else {
        return; // the "set line" check above already reported the absence
    };
    if have == want {
        return;
    }
    println!("{slug}: the header names a printing its own Scryfall id does not");
    println!("    header  {have}");
    println!("    printing {want}");
    *problems += 1;
}

/// A printed "up to N target" is a **count**, and the code has to be able to
/// say it.
///
/// A bare `TargetSpec` reads as *exactly one*, which is a different card: an
/// ability whose only legal answer is "none" cannot be activated at all, so
/// the sentence after it never happens. Karn, the Great Creator's `+1` and
/// Teferi, Time Raveler's `-3` were both written that way, and Teferi's is
/// the one that shows what it costs — "Return up to one target artifact,
/// creature, or enchantment to its owner's hand. **Draw a card.**" was a
/// draw a player could not reach with an empty board.
///
/// The check is textual on purpose. It reads the printing's own sentence and
/// then asks whether the card's source says a minimum of none *anywhere* —
/// `TargetReq::up_to_one`, `up_to`, `up_to_amount`, `x_targets` or a
/// written-out `min: 0` — or counts its targets between two amounts
/// (`counted`: "exile target artifact … you may exile up to one other").
/// That is coarse: a card with two targeted abilities where only one prints
/// "up to" passes on the other's count. It is still worth having, because the
/// failure it is written for is a card that says "up to" in its header and
/// nowhere in its code. Every ability shape can say a count now. The last two
/// that could not were `Activated` and `ActivatedConditional`, whose target
/// was a bare spec until it became a `TargetReq`. Such a card could pass only
/// by marking itself `Partial`.
pub(crate) fn check_target_counts_match_the_printing(
    slug: &str,
    content: &str,
    payload: &serde_json::Value,
    tally: &mut PrintingTally,
    problems: &mut usize,
) {
    // A stub claims nothing, so there is nothing to disagree with — and a
    // card marked `Partial` has already said, in writing, that it diverges
    // from its printing. That is the sanctioned answer for a sentence the
    // DSL cannot say (Sheoldred's chapter I destroys one permanent *per
    // opponent*, which is not a number `TargetReq` has), and a checker that
    // reported it anyway would be asking the pool to lie the other way.
    if content.contains(stubgen::STUB_MARKER) || content.contains("Coverage::Partial") {
        return;
    }
    let printed = printed_text(payload).to_lowercase();
    let Some(phrase) = up_to_target_phrase(&printed) else {
        return;
    };
    tally.targets += 1;
    // `ObjectOfEachOpponent` is "for each opponent, up to one target … that
    // player controls" and nothing else: the engine asks it as up to one per
    // opponent (`progress.rs`), so the spec is itself a minimum of none.
    if [
        "up_to_one(",
        "up_to(",
        "up_to_x(",
        "up_to_amount(",
        "TargetReq::counted(",
        "up_to_times_kicked(",
        "x_targets(",
        "min: 0",
        "ObjectOfEachOpponent(",
        "GrantTriggeredUpToOne",
        // Exactly one permanent is targeted, then its controller may remove
        // zero through `maximum` counters across any kinds present.
        "RemoveUpToCountersTarget",
        "RemoveCounterCount::UpTo(",
    ]
    .iter()
    .any(|way| content.contains(way))
        || a_repeated_keyword_offers_each(&printed, &phrase, content)
    {
        return;
    }
    println!("{slug}: the printing says \"{phrase}\" and the code says exactly one");
    *problems += 1;
}

/// Whether `phrase` only sums up a keyword printed more than once.
///
/// "Soulshift 4, soulshift 4 (… return up to two target Spirit cards …)": each
/// instance triggers separately (CR 702.46b), so the card is two triggers with
/// one declinable target each, and never one trigger with two. The sentence
/// has to stand in the reminder alone, and the code has to make as many offers
/// of one target as the reminder counts.
fn a_repeated_keyword_offers_each(printed: &str, phrase: &str, content: &str) -> bool {
    let told = phrase
        .split_whitespace()
        .nth(2)
        .and_then(|word| ["two", "three", "four"].iter().position(|w| *w == word))
        .map(|at| at + 2);
    let offers = content
        .matches("Effect::MayDo")
        .count()
        .min(content.matches("TargetReq::one(").count());
    up_to_target_phrase(&strip_reminders(printed)).is_none() && told.is_some_and(|n| offers == n)
}

/// A card whose printing names a **player** as a target has to be able to
/// name one.
///
/// The fault this closes is the one the owner reported from a live game and
/// it has a shape: `PlayerRel::Opponent` written where the card says "target
/// player", which is `EachOpponent` in `eval::players` — so Halimar
/// Excavator milled every opponent at once, and Primaris Eliminator's
/// Hyperfrag Round shrank every creature on the table including its own
/// side. Both read correctly in a duel, which is why both survived every
/// other check in this file and a whole test suite: with one opponent,
/// "each of them" and "the one you chose" are the same seat.
///
/// It is decidable without a second reader, because the card prints it. The
/// printed text says "target player" or "target opponent"; the code either
/// names a player-shaped [`TargetSpec`] or it does not. There is no
/// interpretation in between.
///
/// Three rules keep it from inventing findings:
///
/// - **Reminder text is stripped**, through the [`strip_reminders`] that
///   `check_scope_matches_the_text` already reads with. It is about a
///   keyword, not about this card — the same reading `claim_tests` had to
///   learn — and "target player" inside a parenthesis is somebody else's
///   sentence.
/// - **A stub claims nothing**, and a `Partial` card has already said in
///   writing that it diverges. Both are skipped, exactly as the target-count
///   check above skips them.
/// - It reads the **printing**, not the `//! Oracle:` header, so a card whose
///   header drifted cannot hide the gap by agreeing with its own code.
/// - A **token's own ability** targets too ("… tokens with 'Whenever this
///   token becomes tapped, it deals 1 damage to target player'"). Its
///   definition stands in the token table and not in the card's file, so a
///   card that makes one is also asked through its compiled `def`.
pub(crate) fn check_player_targets_match_the_printing(
    slug: &str,
    content: &str,
    def: Option<&baylee_cards::dsl::CardDef>,
    payload: &serde_json::Value,
    tally: &mut PrintingTally,
    problems: &mut usize,
) {
    if content.contains(stubgen::STUB_MARKER) || content.contains("Coverage::Partial") {
        return;
    }
    let printed = printed_text(payload).to_lowercase();
    let bare = strip_reminders(&printed);
    let Some(phrase) = ["target player", "target opponent"]
        .into_iter()
        .find(|p| bare.contains(p))
    else {
        return;
    };
    tally.player_targets += 1;
    let made = def
        .filter(|_| content.contains("generated_tokens::"))
        .map_or_default(|def| format!("{def:?}"));
    let names = |specs: &[&str]| {
        specs.iter().any(|spec| {
            content.contains(&format!("TargetSpec::{spec}"))
                || made.contains(&format!("spec: {spec}"))
                || made.contains(&format!("target: Some({spec}"))
        })
    };
    if bare.contains("target opponent")
        && !bare.contains("target player")
        && !bare.contains("any target")
    {
        if names(&["AnyOpponent", "ActiveOpponent", "OpponentOrObject"]) {
            return;
        }
        println!(
            "{slug}: the printing says \"target opponent\" and the code names no opponent to target"
        );
        *problems += 1;
        return;
    }
    // `OpponentOrObject` is "target opponent or [filter]" (Huntmaster of
    // the Fells' back face): one instance of the word that may name a player.
    if names(&[
        "AnyPlayer",
        "AnyOpponent",
        "ActiveOpponent",
        "AnyTarget",
        "OpponentOrObject",
        "PlayerOrObject",
        "PlayerWhoAttackedThisTurn",
        "OpponentWithMoreThanActivePlayer",
        "OpponentWithMoreThanPlayer",
        "PlayerWho",
    ]) {
        return;
    }
    println!("{slug}: the printing says \"{phrase}\" and the code names no player to target");
    *problems += 1;
}

/// A card whose printing says "you may" has to hand the player the choice.
///
/// The fault this closes is the one the owner reported by name: Ondu Cleric
/// prints "you may gain life equal to the number of Allies you control" and
/// gained it every time, because the word was read as decoration. Four cards
/// were written that way, and each of them has a board where the automatic
/// answer is the wrong one — which is the whole reason the word is printed.
///
/// It is decidable without a second reader for [`check_player_targets_match_the_printing`]'s
/// reason: the card prints the word, and the code either carries a construct
/// that offers a choice or it does not. What it must **not** be is a list of
/// card names — this is a sweep over the pool, and a sweep that recognises
/// cards one at a time stops being one the moment a card is added.
///
/// So it reads the **compiled `CardDef`** and not the file, through the
/// `Debug` rendering `pool-dump` already writes. That is what makes it a
/// check about constructs: Restoration Angel writes its "may" as a literal
/// `TargetReq { min: 0, .. }` and Sun Titan writes the same thing as
/// `TargetReq::up_to_one`, and the compiled form of both says `min: 0`. A
/// grep over the source would have called one of them a bug.
///
/// The list is longer than `MayDo` because a printed "you may" is said
/// several different ways here, all of them already asking:
///
/// - "you may have **target** player lose life" — a target requirement whose
///   minimum is zero. Declining is choosing no target, which the target
///   prompt already offers (Hagra Diabolist, Sun Titan, Restoration Angel).
/// - "you may pay 2 life" as a land enters — `TappedOrPayLife`, and
///   `PayLifeOrEnterTapped` where the same choice is an effect.
/// - "you may pay `{N}`" during resolution — `PlayerMayPayOr`; the
///   corresponding life payments (`PlayerMayPayLifeOr` and
///   `PlayerMayPayLifeThen`) ask a `YesNo` and require the payment to succeed.
/// - "you may pay … rather than pay this spell's mana cost" — an
///   `AlternativeCost`; a kicker is an additional cost.
/// - "you may have this enter as a copy" — `CopyOnEnter`.
/// - "you may choose new targets for the copy" — the copy effects, which ask
///   on their own (`AwaitingOp::CopyNewTargets`; a copied ability through
///   `retarget::start_copy`, Vantress Visions).
/// - "you may choose a nonland card from it" — `BottomCardFromHand`, which
///   offers a choice of none (Vendilion Clique).
/// - "you may search your library" — an optional search.
/// - "you may put it on the bottom" — scry, a choice by construction.
/// - "you may play those cards … and you may spend mana as though" —
///   `SearchTakeover`. A permission is not a decision: playing a card is
///   optional already, and there is nothing to ask. Gwenom's
///   `PlayFromLibraryTopForManaValueLife` is the same permission with a life
///   price, not a separate resolution-time yes/no question.
/// - "you may spend white mana as though it were red mana" — `SpendManaAs`.
///   The permission adds a payment option while preserving ordinary payment;
///   it neither produces mana nor asks for a separate resolution decision.
/// - "you may play lands from your graveyard" / "you may play an additional
///   land on each of your turns" — `PlayLandsFromGraveyard` and
///   `ExtraLandDrops`, the same argument one rule further on. These widen
///   what CR 305.1 and CR 305.2 allow; the land drop itself is already the
///   player's to make or not, and a permission that asked would be a prompt
///   nobody could answer "no" to usefully. Crucible of Worlds, Ramunap
///   Excavator and Exploration are the three, and they were the first cards
///   through a modifier family that had none when it landed — which is why
///   this bullet exists rather than the list quietly growing.
/// - "you may play it this turn" (Dauthi Voidwalker, Expressive Iteration)
///   — `ChooseExiledToPlay` and `LookAtTopKeepBottomPlay`, which leave a
///   permission to play one card, and the `SearchTakeover` argument again:
///   the player plays it or does not, and nothing is asked.
/// - "you may put it onto the battlefield tapped" (Risen Reef) —
///   `LookAtTopMayPut`, which asks about the looked-at card with `min: 0`
///   in the engine, not in the definition; and "you may discard up to two
///   cards" (Fable of the Mirror-Breaker) — `DiscardUpToThenDraw`, the
///   same `min: 0` question over the hand.
/// - "you may play a land and cast a permanent spell of each permanent type
///   from your graveyard" (Muldrotha) and "you may … cast permanent spells
///   from your graveyard" (Wrenn and Realmbreaker's emblem) —
///   `PermanentOfEachTypeFromGraveyard` and `CastPermanentSpellsFromGraveyard`,
///   the Crucible argument for casting: a permission, not a decision.
/// - "you may put a permanent card from among the milled cards into your
///   hand" (Wrenn's −2) — `MillMayTakeOne`, the `min: 0` question asked in
///   the engine.
/// - "for each card type, you may put a card of that type from among them
///   into your hand" — `RevealTopOnePerType` (Atraxa, Grand Unifier), which
///   asks once per card type with a minimum of none (`resolve::one_per_type`).
/// - "until end of turn, you may cast that card" (Ragavan, Nimble Pilferer)
///   — `ExileTopMayCast`, which leaves a cast-only permission: the
///   `ChooseExiledToPlay` argument, the card is cast or it is not.
///   `ExileTopToPlay` generalizes this to either casting or land plays and
///   to windows ending on the player's next turn; each action is still optional.
/// - "instead you may skip that draw" (Island Sanctuary) and "you may skip
///   your next turn" (Time Vault) — `MaySkipDrawStepDraw` and
///   `SkipTurnToUntapSelf`, replacements whose `YesNo` the engine asks
///   where the draw or the turn would happen (`state/draw_offer.rs`,
///   `offer_turn_skip`).
/// - "you may put it on top of your library instead of into your
///   graveyard" (Library of Leng) — `MayDiscardToLibraryTop`, the
///   arrangement asked before an effect's discard (`state/discard.rs`).
/// - "you may have it block an attacking creature of your choice" (False
///   Orders) — `TargetMayBlockAttackerOfChoice`, a `min: 0` choice of
///   attacker asked as it resolves.
/// - "you may choose a creature card in your hand … If you do, you may cast
///   that card face down" (Illusionary Mask) — `CastFaceDownUsingSpentX`,
///   a `min: 0` choice over the hand asked as the ability resolves
///   (`resolve/immediate.rs`, `AwaitingOp::MaskedCast`); choosing no card
///   is the decline, and the activation is not refunded.
/// - "you may play the exiled card without paying its mana cost" —
///   `MayPlayLinkedExile` asks with `min: 0` during resolution, including
///   each separately playable card linked by a copied hideaway trigger.
/// - "you may activate abilities of creatures you control as though those
///   creatures had haste" (Thousand-Year Elixir) —
///   `ActivatesAsThoughWithHaste`, a permission again.
/// - "you may exile up to one other target" (Return to Dust) — a count of
///   targets between two amounts, read by [`a_target_count_has_room`]:
///   naming the smaller number is the decline.
///
/// A stub claims nothing and a `Partial` card has said in writing that it
/// diverges, so both are skipped — the same two exemptions the checks above
/// take.
///
/// What it counts is what it can decide, and the two are not the same
/// thing. It asks whether the card carries an asking construct *anywhere*,
/// so a printing with two "may"s and one construct passes. A clean sweep
/// therefore says no card in the pool is may-blind; it does not say every
/// printed "may" is asked, and reading it as the second claim is how a
/// check like this stops finding anything.
// Every construct that hands a choice to the player, as the compiled
// definition spells it. `min: 0` is a target requirement's and nothing
// else's — it is the one `min` field in the whole DSL.
pub(crate) const OFFERS_A_CHOICE: &[&str] = &[
    "MayDo",
    "MayChooseNotToUntap",
    "Exploit",
    "EXPLOIT",
    "Clash",
    "min: 0",
    "PayLifeOrEnterTapped",
    "PlayerMayPayCostOr",
    "PlayerMayPayCostThen",
    // Both variants resolve a YesNo prompt and require an affordable
    // payment before applying their respective continuation.
    "PlayerMayPayLifeOr",
    "PlayerMayPayLifeThen",
    "PlayerMayPayOr",
    "PlayerMayPayThen",
    "PlayerMayPayManaOr",
    "PlayerMayPayManaThen",
    "PlayerMayPayManaEachThenElse",
    "PlayerMayPayManaAndLifeEachThenElse",
    "PlayerMayPayThenElse",
    "PlayerMaySacrificeNOr",
    "PlayerMaySacrificeNThen",
    "PlayerMayGainControl",
    "PlayerMayGetPoisonOr",
    "PlayerMayMillOr",
    "RevealTopPlayerMayPutOntoBattlefield",
    "MayRedirectDamageToYou",
    "ChooseNewTargets",
    "PreventNextFromChosenSource",
    "PreventFromChosenSource",
    "CopyOnEnter",
    "CopyTargetSpell",
    "CopyTargetAbility",
    "CopyEventSpellOrAbility",
    "CopyThisSpell",
    "CopySpell",
    "ChooseOne",
    "BottomCardFromHand",
    "OptionalBasicLandSearchFor",
    "MayBehold",
    "SearchWithManaDifference",
    "optional: true",
    "Scry",
    "PutFromHandOnTop",
    "ReorderTopLibrary",
    "SearchTakeover",
    "SpendManaAs",
    // Optional spending permission is exercised during activation payment.
    "CreatureAbilityManaAnyColor",
    "GrantSpecialActionUntilEndOfTurn",
    "PlayLandsFromGraveyard",
    "PlayLandsFromLibraryTop",
    // Playing the top card is already optional, whether its cost is mana
    // or this permission's life payment. No extra trigger prompt exists.
    "PlayFromLibraryTopForManaValueLife",
    "ExtraLandDrops",
    "ChooseExiledToPlay",
    "LookAtTopKeepBottomPlay",
    "LookAtTopFind",
    "RevealTopFind",
    "LookAtTopMayTake",
    "Fabricate",
    "Endure",
    "Sneak",
    "LookAtTopMayPut",
    "DiscardUpToThenDraw",
    "PermanentOfEachTypeFromGraveyard",
    "CastPermanentSpellsFromGraveyard",
    "CastSpellsFromGraveyard",
    "GraveyardInstantSorceryOnce",
    "GraveyardVampireOnce",
    "OneSpellManaAnyType",
    // The player may use the permission on a later casting decision.
    "SpellsHaveFlash",
    "SorceriesHaveFlash",
    "MillMayTakeOne",
    "RevealTopOnePerType",
    "RevealTopPutOntoBattlefield",
    "PickEach",
    "AskPlayers",
    "ExileTopMayCast",
    "ExileTopToPlay",
    "ExileTopWithPermission",
    "ExileWithPermission",
    "GrantLinkedExilePermission",
    "GrantExiledThisWayPermission",
    "GrantRememberedExilePermission",
    "GrantFoundExilePermission",
    "ManifestTop",
    "ManifestDread",
    "TurnFaceUp",
    "Plot",
    "PlotTop",
    "Backup",
    "MaySkipDrawStepDraw",
    "MaySkipDrawStepGainLife",
    "SkipTurnToUntapSelf",
    "MayDiscardToLibraryTop",
    "MayRevealOpponentDiscardToLibraryTop",
    "TargetMayBlockAttackerOfChoice",
    "CastFaceDownUsingSpentX",
    "MayPlayLinkedExile",
    "ExileAndCastCopies",
    "MayCastTargetAnyMana",
    "MayPutFromHandOntoBattlefieldAttachIfEquipment",
    "MayExileFromYourGraveyardThen",
    "RechooseGraveyardCard",
    "MayRemoveCountersSelfCreateTokens",
    "MayExileTokensCreatedWithThisForCounters",
    "OpeningHandBattlefieldWithLuckCounterExilingHandCard",
    "OpeningHandOnBattlefield",
    "OpeningHandRevealAtFirstUpkeep",
    "LookAtLibraryTop",
    "ManaIsAnyColor",
    "PeekAndReveal",
    "RevealFromHand",
    "SoulbondPair",
    "MayAssignCombatDamageAsThoughUnblocked",
    "may_play_this_turn: true",
    "optional_before_first: true",
    "PutAnyFromHandOnBottom",
    "LookAtTopExileFaceDown",
    "ExileChosenFromHandWithSourceAndCast",
    "MayCopyCastLinkedExile",
    "Cipher",
    "MayEffectFromOpeningHand",
    "rider: Copy",
    "MayCastWithAltCost",
    "MayCastFromGraveyardUsingAlt",
    "can_repeat_modes: true",
    "WishToHand",
    "SacrificeX(",
    "GrantFlash",
    "ChooseNumberEx",
    "RemoveAnyCounterX",
    "MayCastFromGraveyardTargeted",
    "MayActivateLoyaltyAsInstant",
    "TaintedPact",
    "revert_cost: Some(",
    "grant_zone_permission: true",
    "ActivatesAsThoughWithHaste",
    // The player may keep what the creature attacks (CR 508.7).
    "ReselectAttacked",
    // `TriggerModes`: the condition allows more modes and asks for none.
    "max: IfCondition {",
    // `WishFromOutside`: "you may reveal a card you own from outside the game".
    "may: true",
    // Both cards or none (Extrapolate the Impossible).
    "RevealTwoFromOutside",
    // The permission it leaves is used or not, like `ExileTopWithPermission`'s.
    "ExileTopFaceDown",
    // "You may pay {0} rather than pay the equip cost": asked with the price of
    // the activation.
    "AlternativeActivationCost",
    // "You may tap two untapped creatures …": one question for the whole price.
    "PlayerMayPayTogether",
    // "You may pay {1} up to three times": each payment is a question.
    "PayAnyNumberOfTimes",
    // Permissions to activate at instant speed, and twice.
    "EquipsAsAnInstant",
    "LoyaltyTwice",
    // "You may create that many … tokens instead": asked as the instruction
    // meets the replacement.
    "MayCreateTokensInstead",
    // "You may cast it from your graveyard as an Adventure": the permission it
    // leaves is used or not.
    "PermitDeadCard",
];

/// Whether a target count of the compiled definition runs between two
/// different amounts, so that the player decides how many to name. "Exactly N"
/// is written with the same amount twice and offers nothing.
fn a_target_count_has_room(compiled: &str) -> bool {
    const BETWEEN: &str = ", max: ";
    let flat = compiled.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.split("CountBetween { min: ").skip(1).any(|rest| {
        let mut depth = 0_i32;
        let end = rest.find(|c: char| {
            depth += i32::from(matches!(c, '{' | '(' | '['));
            depth -= i32::from(matches!(c, '}' | ')' | ']'));
            depth < 0
        });
        let bounds = rest[..end.unwrap_or(rest.len())]
            .trim_end()
            .trim_end_matches(',');
        // The two amounts are equal exactly when `BETWEEN` stands in the
        // middle between two equal halves.
        let half = bounds.len().saturating_sub(BETWEEN.len()) / 2;
        !(bounds.is_char_boundary(half)
            && bounds[half..].strip_prefix(BETWEEN) == Some(&bounds[..half]))
    })
}

/// See above [`OFFERS_A_CHOICE`] for what it closes. A draft instruction is
/// followed while the cards are drafted (CR 905.2), so its "you may" is
/// nothing the game could ask.
pub(crate) fn check_optional_clauses_are_offered(
    slug: &str,
    def: &baylee_cards::dsl::CardDef,
    payload: &serde_json::Value,
    tally: &mut PrintingTally,
    problems: &mut usize,
) {
    if !def.is_fully_read() {
        return;
    }
    let printed = without_draft_instructions(&printed_text(payload).to_lowercase());
    if !strip_reminders(&printed).contains("you may") {
        return;
    }
    tally.optional_clauses += 1;
    // A cost a face offers rather than demands is read from the field, not
    // from the rendering: "you may pay … rather than" and a kicker are the
    // *absence* of a requirement, and an empty list renders as one word.
    if def.faces.iter().any(|f| {
        !f.alternative_costs.is_empty()
            || !f.additional_costs.is_empty()
            || f.optional_cost.is_some()
            || f.miracle.is_some()
            || !f.enter_modifiers.is_empty()
            || f.dash.is_some()
            || f.blitz.is_some()
            || f.buyback.is_some()
            || f.replicate.is_some()
            || f.multikicker.is_some()
            || f.entwine.is_some()
            || f.bestow.is_some()
            || f.madness.is_some()
            || f.flashback.is_some()
            || f.escape.is_some()
            || f.impending.is_some()
            || f.gift.is_some()
            // "You may choose both instead": more modes, as many as wanted.
            || f.modes_instead
                .is_some_and(|instead| instead.choose.min < instead.choose.max)
            || f.has_face_down_cast()
    }) {
        return;
    }
    // Everything else is a construct that appears in the rendering.
    let compiled = format!("{def:#?}");
    if OFFERS_A_CHOICE.iter().any(|c| compiled.contains(c)) || a_target_count_has_room(&compiled) {
        return;
    }
    println!("{slug}: the printing says \"you may\" and the code never asks");
    *problems += 1;
}

/// The printed paragraphs without those that act during the draft alone. What
/// a card noted there and reads in the game stands in a paragraph of its own.
fn without_draft_instructions(printed: &str) -> String {
    const OPENINGS: [&str; 5] = [
        "as you draft a card,",
        "draft this card face up",
        "during the draft,",
        "immediately after the draft,",
        "reveal this card as you draft it",
    ];
    printed
        .lines()
        .filter(|line| !OPENINGS.iter().any(|opening| line.starts_with(opening)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The printed phrase that states a target count of "up to", if there is one.
///
/// Read by scanning rather than by matching a list of whole phrases, because
/// what sits between the number and the noun varies with the card — "up to
/// one target creature", "up to two target **other** creatures", "up to X
/// target lands" — and a list of exact spellings would quietly stop matching
/// the first time a card worded it a new way.
///
/// The window stops at a line break or a bullet, which is the difference
/// between a count of *targets* and a count of *modes*. Ertai Resurrected
/// prints "choose up to one —" and then two bulleted modes that each target
/// something; the "up to one" there is about how many modes are chosen, and
/// the card says it with an empty third mode rather than with a `TargetReq`.
pub(crate) fn up_to_target_phrase(printed: &str) -> Option<String> {
    let mut from = 0;
    while let Some(at) = printed[from..].find("up to ") {
        let start = from + at;
        let mut end = printed.len().min(start + 44);
        while !printed.is_char_boundary(end) {
            end -= 1;
        }
        let rest = &printed[start..end];
        let window = rest.split(['\n', '\u{2022}']).next().unwrap_or_default();
        if let Some(i) = window.find("target") {
            return Some(window[..i + "target".len()].to_string());
        }
        from = start + "up to ".len();
    }
    None
}

/// Every non-blank line, trimmed — the one difference this check forgives.
pub(crate) fn squash(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// The two texts side by side, as `-` header and `+` printing lines.
///
/// A whole-line set difference rather than a real diff: the header is at
/// most a dozen lines, and what a reader needs is which sentence to look at,
/// not an edit script.
pub(crate) fn diff_lines(header: &str, printed: &str) -> Vec<String> {
    let (a, b) = (squash(header), squash(printed));
    let mut out = Vec::new();
    for line in &a {
        if !b.contains(line) {
            out.push(format!("- {line}"));
        }
    }
    for line in &b {
        if !a.contains(line) {
            out.push(format!("+ {line}"));
        }
    }
    out
}

/// Keyword bits that have a printed spelling to look for.
///
/// Not every bit does, and the missing ones are deliberate rather than
/// forgotten. `UNBLOCKABLE` and `UNCOUNTERABLE` are our names for printed
/// *sentences* — "can't be blocked", "this spell can't be countered" — that
/// every card words its own way, so there is no single word to find.
pub(crate) const KEYWORD_WORDS: &[(baylee_cards::dsl::KeywordSet, &str)] = {
    use baylee_cards::dsl::KeywordSet as K;
    &[
        (K::FLYING, "flying"),
        (K::FIRST_STRIKE, "first strike"),
        (K::DOUBLE_STRIKE, "double strike"),
        (K::DEATHTOUCH, "deathtouch"),
        (K::HASTE, "haste"),
        (K::HEXPROOF, "hexproof"),
        (K::INDESTRUCTIBLE, "indestructible"),
        (K::LIFELINK, "lifelink"),
        (K::MENACE, "menace"),
        (K::REACH, "reach"),
        (K::TRAMPLE, "trample"),
        (K::VIGILANCE, "vigilance"),
        (K::DEFENDER, "defender"),
        (K::FLASH, "flash"),
        (K::SHROUD, "shroud"),
        (K::FEAR, "fear"),
        (K::INTIMIDATE, "intimidate"),
        (K::SHADOW, "shadow"),
        (K::HORSEMANSHIP, "horsemanship"),
        (K::INFECT, "infect"),
        (K::WITHER, "wither"),
        (K::PERSIST, "persist"),
        (K::UNDYING, "undying"),
        (K::PROWESS, "prowess"),
        (K::SKULK, "skulk"),
        (K::FLANKING, "flanking"),
        (K::CHANGELING, "changeling"),
        (K::PARTNER, "partner"),
        (K::REBOUND, "rebound"),
        (K::PROTECTION_BLACK, "protection from black"),
        (K::DAYBOUND, "daybound"),
        (K::NIGHTBOUND, "nightbound"),
        (K::CANT_BLOCK, "can't block"),
        (K::SPLIT_SECOND, "split second"),
        (K::ASCEND, "ascend"),
        (K::CANT_ATTACK, "can't attack"),
        (K::UNDYING, "undying"),
        (K::PERSIST, "persist"),
        (K::READ_AHEAD, "read ahead"),
        (K::PROVOKE, "provoke"),
        (K::BATTLE_CRY, "battle cry"),
        (K::DETHRONE, "dethrone"),
        (K::MELEE, "melee"),
        (K::MENTOR, "mentor"),
        (K::TRAINING, "training"),
        (K::MYRIAD, "myriad"),
        (K::EXTORT, "extort"),
        (K::ENLIST, "enlist"),
        (K::RENOWN, "renown"),
        (K::MODULAR, "modular"),
        (K::SOULBOND, "soulbond"),
        (K::EXPLOIT, "exploit"),
        (K::EVOLVE, "evolve"),
        (K::BLOODTHIRST, "bloodthirst"),
        (K::WARP, "warp"),
        (K::DEVOUR, "devour"),
        (K::SPREE, "spree"),
        (K::RETRACE, "retrace"),
        (K::RIOT, "riot"),
        (K::UNLEASH, "unleash"),
        (K::UMBRA_ARMOR, "umbra armor"),
        (K::MOBILIZE, "mobilize"),
        (K::TRANSMUTE, "transmute"),
        (K::SCAVENGE, "scavenge"),
        (K::FIREBENDING, "firebending"),
        (K::FREERUNNING, "freerunning"),
        (K::SNEAK, "sneak"),
        (K::SUNBURST, "sunburst"),
        (K::RAVENOUS, "ravenous"),
        (K::GRAFT, "graft"),
        (K::OUTLAST, "outlast"),
        (K::AFTERLIFE, "afterlife"),
        (K::AFFLICT, "afflict"),
        (K::REINFORCE, "reinforce"),
        (K::SPLICE, "splice"),
        (K::AWAKEN, "awaken"),
        (K::CONSPIRE, "conspire"),
        (K::CIPHER, "cipher"),
        (K::CHAMPION, "champion"),
        (K::TRIBUTE, "tribute"),
    ]
};

/// Whether `text` says `word` as a word, so a Reach creature does not read as
/// having Flash because its own reminder text mentions flashback.
pub(crate) fn mentions_word(text: &str, word: &str) -> bool {
    let boundary = |c: char| !c.is_alphanumeric();
    text.match_indices(word).any(|(at, _)| {
        text[..at].chars().next_back().is_none_or(boundary)
            && text[at + word.len()..].chars().next().is_none_or(boundary)
    })
}

/// Whether `printed` mentions `bit`'s keyword word, allowing `CANT_BLOCK` on
/// cards that print `"can't attack or block"` (*Grakk the Pacifist*).
pub(crate) fn keyword_mentioned(
    printed: &str,
    bit: baylee_cards::dsl::KeywordSet,
    word: &str,
) -> bool {
    mentions_word(printed, word)
        || (bit == baylee_cards::dsl::KeywordSet::CANT_BLOCK
            && mentions_word(printed, "can't attack or block"))
}

/// Every face's printed text, joined.
pub(crate) fn printed_text(payload: &serde_json::Value) -> String {
    let mut out = String::new();
    let mut push = |v: Option<&serde_json::Value>| {
        if let Some(s) = v.and_then(serde_json::Value::as_str) {
            out.push_str(s);
            out.push('\n');
        }
    };
    push(payload.get("oracle_text"));
    if let Some(faces) = payload
        .get("card_faces")
        .and_then(serde_json::Value::as_array)
    {
        for face in faces {
            push(face.get("oracle_text"));
        }
    }
    out
}

/// The printed text of each face, kept apart.
///
/// [`printed_text`] joins them, which is right for a search over "does this
/// card say X anywhere" and wrong for anything that wants an index into one
/// face's sentences: Sheoldred's front prints three lines and its back
/// three more, and a saga chapter numbered against the joined string points
/// at the front face a client is not drawing.
pub(crate) fn face_texts(payload: &serde_json::Value) -> Vec<String> {
    let text = |v: Option<&serde_json::Value>| {
        v.and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    if let Some(faces) = payload
        .get("card_faces")
        .and_then(serde_json::Value::as_array)
    {
        return faces.iter().map(|f| text(f.get("oracle_text"))).collect();
    }
    vec![text(payload.get("oracle_text"))]
}

/// Compares "onto the battlefield **tapped**" in the printed text against the
/// [`Find`](baylee_cards_dsl::effect::Find) the code searches with.
///
/// One word, and it is the difference between two families of land that look
/// identical in a card file: Evolving Wilds puts its basic in tapped and costs
/// nothing, a fetchland puts its dual in untapped and costs a life. Four of
/// the ten fetchlands in the pool shipped with `Find::BATTLEFIELD_TAPPED`
/// while their own header quoted "put it onto the battlefield" and their own
/// comment said `Find::BATTLEFIELD` — nothing compared the two, so the pool
/// disagreed with itself for as long as it had fetchlands in it, and the
/// engine test written from the code rather than from the card made it
/// permanent.
///
/// The reading is deliberately narrow. Only a *put* counts, so a land whose
/// own text says it enters the battlefield tapped is not mistaken for one
/// that taps what it finds, and the claim is presence rather than a count:
/// Cultivate names one destination per sentence and Sword of Hearth and Home
/// names two cards in one, and neither is a drift this check is for.
pub(crate) fn check_search_tapped_matches_text(slug: &str, content: &str, problems: &mut usize) {
    /// The printed phrase both halves of the comparison hang off.
    const ONTO: &str = "onto the battlefield";

    // The code only. A card's comments quote both spellings while explaining
    // which one it is, which is exactly the sentence that went stale.
    let code: String = content
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let finds: String = code
        .match_indices("finds:")
        .filter_map(|(at, _)| {
            let rest = &code[at..];
            rest.find(']').map(|end| &rest[..end])
        })
        .collect::<Vec<_>>()
        .join(" ");
    if finds.is_empty() {
        return;
    }
    let code_tapped = finds.contains("Find::BATTLEFIELD_TAPPED");
    let code_plain = finds
        .match_indices("Find::BATTLEFIELD")
        .any(|(at, _)| !finds[at..].starts_with("Find::BATTLEFIELD_TAPPED"));

    let oracle: String = content
        .lines()
        .filter_map(|l| l.strip_prefix("//! Oracle:"))
        .collect::<Vec<_>>()
        .join(" ");
    let (mut text_tapped, mut text_plain) = (false, false);
    for (at, _) in oracle.match_indices(ONTO) {
        let before: String = oracle[..at]
            .chars()
            .rev()
            .take(60)
            .collect::<String>()
            .to_ascii_lowercase();
        if !before.contains("tup") {
            continue; // "put", read backwards — this is an entry, not a put.
        }
        if oracle[at + ONTO.len()..].starts_with(" tapped") {
            text_tapped = true;
        } else {
            text_plain = true;
        }
    }

    if code_tapped && !text_tapped {
        println!("{slug}: code puts a found card onto the battlefield tapped, the text does not");
        *problems += 1;
    }
    if code_plain && !text_plain {
        println!("{slug}: code puts a found card onto the battlefield untapped, the text does not");
        *problems += 1;
    }
}

/// Cards whose printed "you control" or "an opponent controls" is not a
/// filter on any object, with the reason.
///
/// Every entry here is a sentence the DSL says another way, and naming the
/// way is the point: an exception with no reason is a card nobody looked at.
pub(crate) const SCOPE_EXCEPTIONS: &[(&str, &str)] = &[
    (
        "Exhaustion",
        "DontUntapNextUntapStep names the targeted opponent in `who`, whose permanents the filter is asked of",
    ),
    (
        "Icebreaker Kraken",
        "DontUntapNextUntapStep names the targeted opponent in `who`, whose permanents the filter is asked of",
    ),
    (
        "Detection Tower",
        "IgnoreOpponentsHexproof scopes the permission to its controller's spells and abilities, their opponents and those opponents' creatures",
    ),
    ("Bleachbone Verge", "an Condition, not a filter"),
    (
        "Nathan Drake, Treasure Hunter",
        "a player activates abilities of permanents they control, so Modifier::SpendManaOn names only those they don't own",
    ),
    ("Mox Opal", "metalcraft is an Condition"),
    (
        "Word of Command",
        "\"you control that player\" is control of a player (ControlPlayerPlayCard), not a permanent's controller",
    ),
    (
        "Mindslaver",
        "\"you control target player during that player's next turn\" is turn control (ControlPlayerNextTurn), not permanent control",
    ),
    ("Fierce Guardianship", "an AlternativeCost condition"),
    (
        "Deadly Rollick",
        "the same cycle, the same AlternativeCost condition",
    ),
    (
        "Deflecting Swat",
        "the third of that cycle, and the same condition again",
    ),
    (
        "Strength of the Harvest",
        "ModifyPTPerCount already counts the effect controller's side only",
    ),
    (
        "Reflecting Pool",
        "\"any type a land you control could produce\" is its own mana rule",
    ),
    (
        "Cactus Preserve",
        "its mana rule uses the same owned-land scope as Reflecting Pool; the animation affects itself",
    ),
    (
        "Horizon of Progress",
        "ManaSource::LandColor with mine=true scopes the same mana rule as Reflecting Pool",
    ),
    (
        "Star Compass",
        "ManaSource::FromLands with mine=true scopes the same owned-land mana rule",
    ),
    ("Exotic Orchard", "the same rule, read across the table"),
    ("Fellwar Stone", "the same rule, read across the table"),
    ("Quirion Explorer", "the same rule, read across the table"),
    (
        "Opposition Agent",
        "\"you control your opponents\" is the verb, not the zone",
    ),
    ("Urza's Saga", "the clause is printed on the token it makes"),
    (
        "Ashiok, Dream Render",
        "a player-wide static with no object to filter",
    ),
    (
        "Karn, the Great Creator",
        "the lock is a player rule; see karns_lock_spares_a_teammate",
    ),
    (
        "Leovold, Emissary of Trest",
        "the opponent controls the spell or ability, and `Trigger::TargetedByOpponent` asks that of its controller, not of a permanent",
    ),
];

/// Find the controller field of the counter amount itself. An unrelated
/// field elsewhere in the rendering does not scope this count.
fn total_counters_among_yours(tokens: TokenStream) -> bool {
    let mut counter_amount = false;
    for token in tokens {
        if let TokenTree::Group(group) = &token {
            if counter_amount
                && group.delimiter() == Delimiter::Brace
                && counter_amount_controller_is_you(group.stream())
            {
                return true;
            }
            if total_counters_among_yours(group.stream()) {
                return true;
            }
        }
        counter_amount = matches!(token, TokenTree::Ident(name) if name == "TotalCountersAmong");
    }
    false
}

fn counter_amount_controller_is_you(fields: TokenStream) -> bool {
    let fields: Vec<_> = fields.into_iter().collect();
    fields
        .split(|token| matches!(token, TokenTree::Punct(mark) if mark.as_char() == ','))
        .any(|field| {
            let [
                TokenTree::Ident(name),
                TokenTree::Punct(colon),
                TokenTree::Ident(some),
                TokenTree::Group(relation),
            ] = field
            else {
                return false;
            };
            if name != "controller"
                || colon.as_char() != ':'
                || some != "Some"
                || relation.delimiter() != Delimiter::Parenthesis
            {
                return false;
            }
            let mut relation = relation.stream().into_iter();
            matches!(relation.next(), Some(TokenTree::Ident(player)) if player == "You")
                && relation.next().is_none()
        })
}

/// Whether an effect or a rule names its controller in a field of its own,
/// beside the filter that says what it reaches.
fn names_you_in_a_field(built: &str) -> bool {
    [
        "controller_lki: Some(You)",
        "SpellsCantBeCountered { who: You",
        "SacrificeAnyNumber { who: You",
        // The player who chooses puts them on a permanent of their own.
        "PutCountersOnChosenControlled { who: You",
        // Devotion / Chroma counts mana symbols on permanents controlled by `who`.
        "Devotion { who: You",
        "source_controller: Some(You)",
        // "A creature dealt damage this turn by a source you controlled"
        // (`replacement.rs` compares the damaging source's controller).
        "damaged_by: SourceControllerThisTurn",
        // `eval::conditions` compares only names the ability's controller has.
        "ControlSameName(",
        // "a spell or ability you control": whose spell or ability exiled it.
        "ExiledFromLibraryBy { by: You",
        // "Exile an instant or sorcery spell you control:" is a cost.
        "from: YourSpells",
    ]
    .iter()
    .any(|field| built.contains(field))
}

/// What the card says about *whose* permanents it reaches, against what it
/// does.
///
/// The owner's question, in two directions: an effect that should only touch
/// your own side must say so, and one that reaches across the table must not
/// be able to come back. Both are invisible in a duel played once — a wrong
/// filter still points at *something* — and both are decidable by reading
/// the printed sentence beside the filters the card was built from.
///
/// Reminder text is stripped first. It is printed in parentheses, it is not
/// rules the card carries, and hexproof's own reminder ends "…spells or
/// abilities your opponents control" on every card that has it.
pub(crate) fn check_scope_matches_the_text(
    slug: &str,
    name: &str,
    def: &baylee_cards::dsl::CardDef,
    payload: &serde_json::Value,
    problems: &mut usize,
) {
    if !def.is_fully_read() {
        return;
    }
    if SCOPE_EXCEPTIONS.iter().any(|(card, _)| *card == name) {
        return;
    }
    let printed = strip_reminders(&printed_text(payload)).to_lowercase();

    // The filters the card was built from, read off the one rendering that
    // cannot go stale as the DSL grows a variant.
    let built = format!("{def:?}");
    let says_you = printed.contains("you control");
    let says_theirs =
        printed.contains("opponent controls") || printed.contains("opponents control");
    // `Condition::ControlCount` is the second spelling of "you control", and
    // not a filter at all: `eval::condition_holds` counts only permanents
    // whose `controller == you` and hands the filter each candidate's own id,
    // so the filter inside it says *what* to count and never whose. A card
    // whose only such clause is a count — "activate only if you control an
    // Island", "if you control three or more artifacts" — would otherwise be
    // asked for a `ControlledByYou` that would change nothing, and eighteen
    // generated lands landed in one commit with exactly that shape.
    //
    // Two more say it without a filter. `PtCount::YouControl` counts only
    // what the ability's controller controls ("the number of creatures you
    // control", `layers.rs`), and the rendering reaches into a token's
    // abilities, so Voice of Resurgence's Elemental says it there.
    // `Duration::WhileYouControlSource` is "for as long as you control this
    // creature" (CR 611.2b): a duration, not a set of objects. And
    // `Modifier::GainControl` is "you control enchanted creature" (Control
    // Magic, Steal Artifact, Treachery): the sentence is the change of
    // control itself, whose new controller is the effect's (CR 613.1b).
    let compares_controllers = built.contains("OpponentControlsMore(")
        || built.contains("OpponentControlsMoreBy(")
        || built.contains("IgnoreOpponentsHexproof");
    let filters_you = compares_controllers
        || built.contains("ControlledByYou")
        || built.contains("TargetsPermanentYouControl")
        || built.contains("TappedUnlessRevealOrControl(")
        || built.contains("ControlCount(")
        // The amount can restrict the contributing controller separately
        // from the filter that selects their permanents.
        || (built.contains("TotalCountersAmong {")
            && built.parse().is_ok_and(total_counters_among_yours))
        || built.contains("ControlMoreThanEachOtherPlayer(")
        // This condition sums the controller's creatures' signed power.
        || built.contains("ControlledCreaturePowerAtLeast(")
        || built.contains("YouControl(")
        || built.contains("WhileYouControlSource")
        || built.contains("ControlYourCommander")
        || built.contains("CommanderControlled")
        || built.contains("GainControl")
        // This verb installs a YOUR_CREATURE effect for the trigger controller.
        || built.contains("AttackWithoutTappingWhileSourceUntappedThisCombat")
        // These scope the attack restriction/trigger to you and planeswalkers you control.
        || built.contains("AttackTaxLife")
        || built.contains("AttackTaxMana")
        || built.contains("WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn")
        || built.contains("AttackingYouOrYourPlaneswalker")
        || built.contains("CantAttackYouOrYourPlaneswalkers")
        || built.contains("YouOrYourPlaneswalker")
        || built.contains("DefendingPlayerIsYou")
        // Both comparative combat restrictions count the effect controller's creatures.
        || built.contains("UnlessYouControlMoreCreaturesThan")
        // This cumulative coin-flip effect untaps only lands its controller controls.
        || built.contains("FlipCoinsUntilLossOrStopCumulative")
        || built.contains("PlayersOrTheirPermanents(You)")
        // `RemoveAnyCounter` / `RemoveAnyCounterX` enforce `obj.controller == player`,
        // and `Behold` chooses a permanent you control on the battlefield or reveals from hand.
        || built.contains("RemoveAnyCounter")
        || built.contains("Behold(")
        || built.contains("ControlledSubtypeOnCast(")
        || built.contains("Champion {")
        || built.contains("Domain(You)")
        || built.contains("Revolt")
        || built.contains("ControlPlayerNextTurn")
        || names_you_in_a_field(&built)
        // Combat tax modifiers always require tapping/returning permanents you control.
        || built.contains("CantAttackUnlessYouTap")
        || built.contains("CantBlockUnlessYouTap")
        || built.contains("CantAttackUnlessYouReturn")
        // `eval::conditions` counts only what the ability's controller controls.
        || built.contains("YouControlSharingCreatureType(")
        || built.contains("PlaneswalkersYouControl")
        // "you or permanents you control": the flag is the second half.
        || (built.contains("CantAttackPlayer {") && built.contains("permanents: true"));
    let filters_theirs = compares_controllers
        || built.contains("ControlledByOpponent")
        || built.contains("ObjectOfEachOpponent(")
        || built.contains("PlayersOrTheirPermanents(Opponent)")
        || built.contains("PlayersOrTheirPermanents(EachOpponent)")
        || (built.contains("EachOpponent")
            && (built.contains("ControlledCount { who: Recipient")
                || built.contains("ControlledBy(EventPlayer)")))
        || (built.contains("AnyOpponent")
            && (built.contains("controlled_by: Some(Chosen)")
                || built.contains("ControlledBy(Chosen)")
                || built.contains("DestroyAllOf { who: Chosen")
                || built.contains("TapAllOf { who: Chosen")
                || built.contains("ControlledCount { who: Chosen")
                || built.contains("ControlledCount { who: FirstTargetPlayerOrController")
                || built.contains("ControlledCount { who: TargetPlayerOrController")))
        || built.contains("OpponentControlCountAtMost(")
        || built.contains("OpponentControlCount(")
        // The planeswalker an attack was declared at.
        || built.contains("PlaneswalkerOf(EachOpponent)")
        || built.contains("PayLifeForPtCapWhiteOpponents")
        // These restrict the controller of the effect/spell/ability,
        // rather than the controller of a permanent selected by a filter.
        || built.contains("TargetedByOpponent")
        || built.contains("DiscardedThisByOpponent")
        // `state::discard` asks for an opponent as the cause of the discard.
        || built.contains("PutOntoBattlefieldOnOpponentDiscard")
        || built.contains("MayRevealOpponentDiscardToLibraryTop")
        || built.contains("opponents_only: true")
        || built.contains("controller_lki: Some(Opponent)")
        || built.contains("source_controller: Some(Opponent)")
        || built.contains("controller_lki: Some(EachOpponent)")
        || built.contains("HighestControlledCount { among: EachOpponent,");

    if says_you && !filters_you {
        println!(
            "{slug}: the text says \"you control\" and no filter does; use `Filter::ControlledByYou`, or add an entry to SCOPE_EXCEPTIONS saying why not"
        );
        *problems += 1;
    }
    if says_theirs && !filters_theirs {
        println!(
            "{slug}: the text says an opponent controls it and no filter does; use `Filter::ControlledByOpponent`, or add an entry to SCOPE_EXCEPTIONS"
        );
        *problems += 1;
    }
    if filters_theirs && !printed.contains("opponent") {
        println!(
            "{slug}: reaches only an opponent's permanents and the text never says opponent; \"you don't control\" is `Filter::Not(&Filter::ControlledByYou)`, which a teammate's permanent matches too"
        );
        *problems += 1;
    }
}

/// Oracle text with its reminder text taken out.
///
/// One implementation, in `lines`, because the sentence reader there needs
/// exactly this and a second copy of it would be free to drift from the
/// one the generated table is built with.
pub(crate) fn strip_reminders(text: &str) -> String {
    lines::without_reminder(text)
}

#[cfg(test)]
mod printing_tests;

#[cfg(test)]
mod tests {
    use super::{
        a_target_count_has_room, check_scope_matches_the_text, keyword_mentioned,
        total_counters_among_yours, up_to_target_phrase,
    };
    use baylee_cards::dsl::{Amount, Condition, Filter, KeywordSet, TargetReq, TargetSpec};

    #[test]
    fn total_counter_scope_reads_the_typed_entry_and_static_amounts() {
        use baylee_cards::dsl::{
            AbilityDef, Amount, CardDef, Condition, CounterKind, Coverage, EnterModifier, FaceDef,
            Filter, Modifier, PlayerRel, static_ability,
        };

        const OWN_COUNTERS: Amount = Amount::TotalCountersAmong {
            filter: &Filter::CREATURE,
            controller: Some(PlayerRel::You),
            kind: Some(CounterKind::P1P1),
            exclude_source: true,
        };
        static ENTRY_FACE: [FaceDef; 1] = [FaceDef {
            enter_modifiers: &[EnterModifier::WithCounters {
                kind: CounterKind::P1P1,
                amount: OWN_COUNTERS,
            }],
            ..FaceDef::DEFAULT
        }];
        static ENTRY_CARD: CardDef = CardDef {
            faces: &ENTRY_FACE,
            coverage: Coverage::Generated,
            ..CardDef::DEFAULT
        };
        static STATIC_ABILITIES: [AbilityDef; 1] = [static_ability!(
            Filter::This,
            Modifier::AttacksDespiteDefender,
            condition = Some(Condition::AmountAtLeast(OWN_COUNTERS, 2))
        )];
        static STATIC_CARD: CardDef = CardDef {
            abilities: &STATIC_ABILITIES,
            coverage: Coverage::Generated,
            ..CardDef::DEFAULT
        };

        let payload =
            serde_json::json!({"oracle_text": "Count the counters on creatures you control."});
        for def in [&ENTRY_CARD, &STATIC_CARD] {
            let mut problems = 0;
            check_scope_matches_the_text(
                "counter_proxy",
                "Counter Proxy",
                def,
                &payload,
                &mut problems,
            );
            assert_eq!(problems, 0);
        }
    }

    #[test]
    fn total_counter_scope_requires_the_amounts_own_controller_field() {
        for built in [
            "TotalCountersAmong { filter: Creature, controller: None }",
            "TotalCountersAmong { filter: Creature, controller: Some(EachOpponent) }",
            "[TotalCountersAmong { controller: None }, Other { controller: Some(You) }]",
            "TotalCountersAmong { filter: Other { controller: Some(You) }, controller: None }",
            r#"Text("TotalCountersAmong { controller: Some(You) }")"#,
        ] {
            assert!(
                !total_counters_among_yours(built.parse().unwrap()),
                "{built}"
            );
        }
    }

    /// Three rules that scope to a player without a filter: the engine reads
    /// the player off the condition, the damaging source or the discard.
    #[test]
    fn a_rule_that_names_its_player_itself_needs_no_controller_filter() {
        use baylee_cards::dsl::{
            AbilityDef, CardDef, Condition, Coverage, DamagedByScope, Effect, Filter,
            ReplacementRule, Trigger, triggered,
        };

        const fn dies(damaged_by: DamagedByScope) -> AbilityDef {
            AbilityDef::Replacement(ReplacementRule::ExileInsteadOfGraveyard {
                filter: &Filter::CREATURE,
                origin: None,
                owner: None,
                controller_lki: None,
                damaged_by,
                link_to_source: false,
                counter: None,
            })
        }
        const fn card(abilities: &'static [AbilityDef]) -> CardDef {
            CardDef {
                abilities,
                coverage: Coverage::Generated,
                ..CardDef::DEFAULT
            }
        }
        static KIN: [AbilityDef; 1] = [triggered!(
            Trigger::ETB,
            &[Effect::draw(1)],
            condition = Some(Condition::YouControlSharingCreatureType(3))
        )];
        static YOUR_SOURCE: [AbilityDef; 1] = [dies(DamagedByScope::SourceControllerThisTurn)];
        static ANY_SOURCE: [AbilityDef; 1] = [dies(DamagedByScope::Any)];
        static DISCARDED: [AbilityDef; 1] = [AbilityDef::Replacement(
            ReplacementRule::PutOntoBattlefieldOnOpponentDiscard {
                counter_kind: None,
                counter_count: 0,
            },
        )];

        for (abilities, printed, expected) in [
            (&KIN, "If you control creatures that share a type, draw.", 0),
            (
                &YOUR_SOURCE,
                "Damage by a source you controlled exiles it.",
                0,
            ),
            (
                &ANY_SOURCE,
                "Damage by a source you controlled exiles it.",
                1,
            ),
            (
                &DISCARDED,
                "When an opponent controls the cause, keep it.",
                0,
            ),
            (
                &ANY_SOURCE,
                "When an opponent controls the cause, keep it.",
                1,
            ),
        ] {
            let mut problems = 0;
            check_scope_matches_the_text(
                "scope_proxy",
                "Scope Proxy",
                &card(abilities),
                &serde_json::json!({ "oracle_text": printed }),
                &mut problems,
            );
            assert_eq!(problems, expected, "{abilities:?}: {printed}");
        }
    }

    #[test]
    fn cant_block_allows_cant_attack_or_block_phrase() {
        assert!(keyword_mentioned(
            "this creature can't attack or block.",
            KeywordSet::CANT_BLOCK,
            "can't block",
        ));
        assert!(!keyword_mentioned(
            "this creature attacks each combat if able.",
            KeywordSet::CANT_BLOCK,
            "can't block",
        ));
    }

    #[test]
    fn a_count_of_targets_offers_a_choice_only_between_two_amounts() {
        const ONE: Amount = Amount::Fixed(1);
        const MAYBE_TWO: Amount = Amount::IfCondition {
            condition: &Condition::YourTurn,
            then: &Amount::Fixed(2),
            otherwise: &ONE,
        };
        let spec = TargetSpec::Object(&Filter::CREATURE);
        for (req, room) in [
            (TargetReq::counted(spec, &ONE, &MAYBE_TWO), true),
            (TargetReq::up_to_amount(spec, &MAYBE_TWO), true),
            (TargetReq::exactly_amount(spec, &MAYBE_TWO), false),
            (TargetReq::one(spec), false),
        ] {
            for compiled in [format!("{req:#?}"), format!("{req:?}")] {
                assert_eq!(a_target_count_has_room(&compiled), room, "{compiled}");
            }
        }
    }

    #[test]
    fn up_to_target_phrase_handles_multibyte_em_dash_at_window_boundary() {
        let text = "Exile up to one target nonland permanent.\nSuspend 5\u{2014}{1}{W}";
        assert_eq!(
            up_to_target_phrase(text).as_deref(),
            Some("up to one target")
        );

        let dash_on_44 =
            "When this enters, exile up to one artifact or creature.\nsuspend 5 \u{2014}{1}{W}";
        let _ = up_to_target_phrase(dash_on_44);

        let exact_44_emdash = "exile up to three creatures then pause — wait target";
        assert_eq!(up_to_target_phrase(exact_44_emdash), None);
    }
}
