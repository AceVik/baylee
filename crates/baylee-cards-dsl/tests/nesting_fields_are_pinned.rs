//! Every field of `Effect` that holds another `Effect`, counted.
//!
//! #109 replaced five hand-rolled descents with one walker, and the property
//! that makes that worth doing is that a **new** carrier cannot go quiet. An
//! exhaustive `match` buys most of it: add a variant to `Effect` and the one
//! function that owns the type fails to build.
//!
//! It does not buy all of it, and the gap is why this file exists. A `match`
//! is exhaustive over *variants*, never over *fields* — an arm written
//! `Effect::IfKicked { then, otherwise, .. }` accepts a third
//! `&'static [Effect]` without a word, in every reader at once, which is the
//! exact defect #109 was opened for. `..` is the house idiom here, so this is
//! a live hazard rather than a hypothetical one.
//!
//! So the count is pinned. A fifteenth carrier reddens one named test that
//! says what to do about it, instead of being descended into by nobody.
//!
//! Written deliberately by a session that did not write the walker: a test by
//! the author of the thing it checks shares that author's blind spot, which
//! is the house rule card batches followed when this was written.

/// Fields in `Effect` that carry a child instruction or a branch of instructions.
///
/// Derived twice from the source rather than recalled — once here and once by
/// a script in the session that wrote the walker — and the two agreed.
///
/// Raised 14 → 15 on 2026-09-24 by `Effect::Reflexive`'s body. The walker was
/// shown to descend into it before the number moved:
/// `lints::a_reflexive_fault_fires_on_each_bad_shape` finds a reflexive
/// trigger written inside another one's body, which only a walk through that
/// body can reach.
/// Raised 15 → 16 for `PlayerMayPayLifeOr`; its fallback walk is tested in
/// `verb_tests::life_payment_fallback_is_visited`.
/// Raised 16 → 17 on 2026-09-29 for `MayDoOnceEachTurn` (The Reaper, King
/// No More); its body's walk is tested in
/// `verb_tests::once_each_turn_body_is_visited`.
/// Raised 17 → 18 the same day for `NthResolutionThisTurn` (Omnath, Locus of
/// Creation); `verb_tests::nth_resolution_effects_are_visited`.
/// Raised 18 → 19 the same day for `IfTargetMatches` (Prismatic Ending);
/// `verb_tests::if_target_matches_body_is_visited`.
/// Raised 19 → 20 the same day for `ChooseYoursThen` (Final Showdown);
/// `verb_tests::chosen_permanent_body_is_visited`.
/// Raised 20 → 21 by the merge with the library group's
/// `IfResolvedTimesThisTurn` (Nissa, Resurgent Animist); its branch walk is
/// `verb_tests::the_nth_resolution_branch_is_visited`.
/// Raised 21 → 22 for `PlayerMayPayThen` (Crystal Rod: "you may pay {1}. If
/// you do, …"); `verb_tests::a_price_paid_body_is_visited`.
/// Raised 22 → 24 for `PlayerMayPayManaOr` and `PlayerMayPayManaThen`
/// (Phantasmal Forces, Farmstead: a price with colour in it);
/// `verb_tests::a_coloured_price_body_is_visited`.
/// Raised 24 → 25 for `AtNextEndStep` (Stone Giant's delayed "destroy that
/// creature"); `verb_tests::at_next_end_step_body_is_visited`.
/// Raised 25 → 26 for `IfActivatedThisTurnAtLeast` (Dragon Whelp: "if this
/// ability has been activated four or more times this turn");
/// `verb_tests::activated_at_least_body_is_visited`.
/// Raised 26 → 27 for `AtEndOfCombat` (Cockatrice's delayed "destroy that
/// creature at end of combat"); `verb_tests::at_end_of_combat_body_is_visited`.
/// Raised 27 → 28 for `IfEventObjectMatches` (Berserk's delayed "destroy that
/// creature if it attacked this turn");
/// `verb_tests::if_event_object_matches_body_is_visited`.
/// Linked counter cleanup adds a delayed body; its traversal has a behavioral test.
/// Raised 29 → 30 on 2026-10-07 for `BottomCardFromHand::then` (Vendilion
/// Clique's "if you do"); `verb_tests::bottom_card_from_hand_body_is_visited`.
/// Raised 30 → 32 for `FlipCoin::won` and `::lost` (Mijae Djinn: "flip a
/// coin; if you lose the flip, …"); `verb_tests::both_flip_branches_are_visited`.
/// Raised 32 → 33 for `WhenTargetDiesThisTurn::effects` (Sandals of
/// Abdallah); `verb_tests::flip_coin_and_dies_this_turn_bodies_are_visited`.
/// Raised 33 → 34 for `SacrificeOneThen::then` (Serendib Djinn's "if you
/// sacrifice an Island this way");
/// `verb_tests::sacrifice_one_then_body_is_visited`.
// PlayerMayPayCostThen adds the paid branch, covered by the walker test.
// ChooseOne carries every inline resolution branch, covered by its walker test.
// IfTargetHadType carries its retained-information branch; walker tested.
// Both IfTargetMatchesElse branches are exercised by both_target_match_branches_are_visited.
// AtNextUpkeep traversal is covered by at_next_upkeep_body_is_visited.
// MayPayEnergyOr adds one fallback, exercised by energy_payment_fallback_is_visited.
// Both sacrifice outcomes retain an effect branch; tested by sacrifice_outcomes_are_visited.
// MayBehold adds its successful-action branch, tested by behold_body_is_visited.
// LookAtTopMayTake adds a successful-move continuation, walker tested.
// PlayerMayPayThenElse carries both outcomes; walker regression covers both.
// Repeat, RepeatWhile and WhenSourceDiesThisTurn (wave 1) add one each,
// covered by `repeated_and_source_watching_bodies_are_visited`, and so does
// WheneverTargetDealtDamageThisTurn and AtEndOfCombatThisTurn (wave 2, Glyph
// of Life and Glyph of Doom), and WheneverYouAttackThisTurn (wave 3,
// Dalkovan Encampment), and PlayerMayPayManaEachThenElse's two branches
// (Cyclone), and AtNextEndStepAboutSubject (Infinite Authority).
// PlayerMayGetPoisonOr, WheneverOneOrMoreDealCombatDamageToPlayerThisTurn,
// WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn,
// MayExileFromYourGraveyardThen, PlayerMaySacrificeNThen,
// WhenSourceLeavesBattlefieldForCreatedTokens, WhenCreatedTokenLeavesBattlefield,
// WhenTargetLeavesBattlefieldThisTurn, WhenSourceLeavesBattlefieldThisTurn,
// AnyPlayerMaySacrificeOrTakeDamageThen, WheneverTappedForManaThisTurn,
// WhenTargetAttacksAndIsntBlockedThisTurn, PlayerMayMillOr,
// ForEachMatching, and AtNextTurnsUpkeep add one each (tested in verb_tests).
// Ten Ice Age carriers add eleven nested effect fields. Each is walked by
// Effect::branches; the composite mana/life payment has paid and unpaid arms.
// AtNextEndStepForCreatedTokens adds one walker-tested delayed-effect body.
// PlayerMayPayLifeThen adds one walker-tested successful-payment body.
// ReflexiveTrigger and RegisterDelayedTrigger add one walker-tested body each.
// FlipCoins, FlipUntilLose, and IfDieRollInRange add two walker-tested bodies each.
// RepeatEach, ChooseCard, PeekAndReveal, and RevealFromHand add one walker-tested
// body each; RevealTop adds two walker-tested bodies.
// Clash adds two walker-tested bodies (`on_win` and `on_loss`).
// RepeatProcess and RepeatProcessFor add one walker-tested body (`effects`) each.
// VoteObjects adds one walker-tested body (`if_no_votes`; VoteOption bodies are
// also walked by `Effect::walk` and tested in `vote_options_and_vote_objects_fallback_are_visited`).
// RevealUntilThen and RepeatEachObject add one walker-tested body each (`then`).
// ChooseCardEx (`then`, `for_unchosen`) and SeparateIntoTwoPiles (`chosen_pile`,
// `unchosen_pile`) add two walker-tested bodies each.
// WithSecondTarget and WithThirdTarget add one walker-tested body each.
// PreventNextDamageWithThen (`then`) adds one walker-tested body.
// ChooseOneRestricted (`choices`) adds one walker-tested body.
// ChooseNumberEx (`then`) and MoveAttachment (`then_if_moved`) add one
// walker-tested body each.
// ChooseCardConstrained (`then`) adds one walker-tested body.
// CaptureAffected (`first`, `then`) adds two walker-tested bodies;
// ForEachRemembered (`effects`) and WithAllTargets add one walker-tested body
// each. AnyPlayerMayPayLifeOr (`effects`) adds one walker-tested body.
// ChooseDistinctPowersOnBattlefield (`then`) adds one walker-tested body.
// AnyPlayerMayPayManaAmount (`effects`) and AnyPlayerMayPayCost (`effects`) add two.
// MayPayEnergyEqualToTargetCmcThen (`then`) adds one walker-tested body.
// PlayerMayWaterbendOr (`effect`) and RememberTargetsThen (`then`) + 3 Wave 18b effects add 5 bodies.
// PreventNextFromChosenSourceWithThen (`then: DamageRider`) adds one walker-tested body.
// SetState (`if_cant`) adds one walker-tested body.
// AttachChosenThen (`then_if_attached`) and RelocateAttachment (`then_if_moved`) add 2 bodies.
// Each conditional or turn-bound end step adds one effects slice.
// PreventNextAmountWithThen (`then: DamageRider`) adds one walker-tested body.
// AsPlayer (`effects`) adds one walker-tested body.
// EntersWith (`effects`) adds one walker-tested body.
// SeparateFaceDownAndFaceUp adds two walker-tested bodies.
// ChooseCardType and WithRememberedObjects add one walker-tested body each.
// WithEventObject and PayAnyNumberOfTimes (`then`) add one walker-tested body each.
// ExtraTurnWith (`end_step`) adds one walker-tested body.
// WhenPlayerLoses (`effects`) adds one walker-tested body.
// MayDoElse (`then`, `otherwise`) adds two walker-tested bodies.
// PlayerMayPayItsManaCostOr (`effect`) adds one walker-tested body.
const NESTING_FIELDS: usize = 161;

/// How many variants contain those fields.
///
/// Pinned **beside** the field count rather than instead of it, because the
/// two move for different reasons and only one of them describes the defect
/// this came from. A new variant that nests moves both. A second branch added
/// to a variant that already nests — `IfKicked` growing a third arm — moves
/// the field count alone, and that is the case `PlayerMayPayOr` was: not a
/// new variant at all, but a field on an existing one that nobody descended
/// into. A test watching only the variant count would have passed through the
/// whole of #109.
///
/// `IfCondition` is the first variant to move **both** since this was
/// written: one new carrier, two new branches. That is the shape the pin is
/// for — it is a limitation whose breaking is the success, so the number is
/// raised once the walker is shown to descend into the newcomer, and never
/// to make a red test quiet.
///
/// `Reflexive` moved both again on 2026-09-24: one new carrier, one new
/// branch. `MayDoOnceEachTurn`, `NthResolutionThisTurn`, `IfTargetMatches`
/// and `ChooseYoursThen` moved both on 2026-09-29, the same shape, and so
/// did `IfResolvedTimesThisTurn` the same day.
///
/// `PlayerMayPayThen` moved both on 2026-09-29: one new carrier, one branch.
/// `PlayerMayPayManaOr` and `PlayerMayPayManaThen` moved both on 2026-09-30:
/// two new carriers, one branch each. `AtNextEndStep` moved both on
/// 2026-09-30: one new carrier, one branch.
/// `IfActivatedThisTurnAtLeast` moved both on 2026-09-30: one new carrier,
/// one branch. `AtEndOfCombat` moved both on 2026-09-30: one new carrier,
/// one branch. `IfEventObjectMatches` moved both on 2026-09-30: one new
/// carrier, one branch.
/// `ScheduleLinkedCounterCleanup` is the twenty-sixth carrier.
/// `BottomCardFromHand` is the twenty-seventh (2026-10-07): one new
/// carrier, one branch.
/// `FlipCoin` is the twenty-eighth (2026-10-10): one new carrier, two
/// branches. `WhenTargetDiesThisTurn` (Sandals of Abdallah's delayed
/// "destroy this artifact") is the twenty-ninth (2026-10-10).
/// `SacrificeOneThen` (Serendib Djinn) is the thirtieth (2026-10-10).
/// `Repeat`, `RepeatWhile` and `WhenSourceDiesThisTurn` (2026-10-13) are
/// the forty-fourth to forty-sixth. `WheneverTargetDealtDamageThisTurn`
/// (Glyph of Life's delayed damage trigger, 2026-10-13) is the
/// forty-seventh: one new carrier, one branch. `AtEndOfCombatThisTurn`
/// (Glyph of Doom's "this turn's next end of combat", the same day) is the
/// forty-eighth, the same shape. `WheneverYouAttackThisTurn` (Dalkovan
/// Encampment) is the forty-ninth, the same shape again.
/// `PlayerMayPayManaEachThenElse` (Cyclone) is the fiftieth: one new carrier,
/// two branches. `AtNextEndStepAboutSubject` (Infinite Authority's "the
/// first creature") is the fifty-first: one new carrier, one branch.
/// `IfCastFromGraveyard`, `MayPayEnergyOr` and `LookAtTopMayTake` are the
/// fifty-second to fifty-fourth carriers.
/// `PlayerMayGetPoisonOr`, `WheneverOneOrMoreDealCombatDamageToPlayerThisTurn`,
/// `WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn` and
/// `MayExileFromYourGraveyardThen` are the fifty-fifth to fifty-eighth carriers.
/// `PlayerMaySacrificeNThen`, `WhenSourceLeavesBattlefieldForCreatedTokens`,
/// `WhenCreatedTokenLeavesBattlefield`, `WhenTargetLeavesBattlefieldThisTurn`,
/// `WhenSourceLeavesBattlefieldThisTurn`,
/// `AnyPlayerMaySacrificeOrTakeDamageThen`, `WheneverTappedForManaThisTurn`,
/// `WhenTargetAttacksAndIsntBlockedThisTurn`, `PlayerMayMillOr`,
/// `ForEachMatching` and `AtNextTurnsUpkeep` are the fifty-ninth to
/// sixty-ninth carriers. `AtNextEndStepForCreatedTokens` is the eightieth.
/// `PlayerMayPayLifeThen` is the eighty-first; its successful-payment effects
/// are walked by `life_payment_outcomes_are_visited`.
/// `ReflexiveTrigger` and `RegisterDelayedTrigger` are the eighty-second and
/// eighty-third (`reflexive_and_registered_delayed_trigger_bodies_are_visited`).
/// `FlipCoins`, `FlipUntilLose`, and `IfDieRollInRange` are the eighty-fourth
/// through eighty-sixth (`multi_coin_and_die_roll_branches_are_visited`).
/// `RepeatEach`, `ChooseCard`, `PeekAndReveal`, `RevealFromHand`, and
/// `RevealTop` are the eighty-seventh through ninety-first
/// (`repeat_each_choose_card_peek_and_reveal_branches_are_visited`).
/// `Clash` is the ninety-second (`clash_branches_and_additional_combat_phase_are_visited`).
/// `RepeatProcess` is the ninety-third (`repeat_process_body_is_visited`).
/// `VoteObjects` is the ninety-fourth (`vote_options_and_vote_objects_fallback_are_visited`).
/// `RevealUntilThen` and `RepeatEachObject` are the ninety-fifth and ninety-sixth
/// (`reveal_until_then_and_repeat_each_object_bodies_are_visited`).
/// `ChooseCardEx` and `SeparateIntoTwoPiles` are the ninety-seventh and ninety-eighth
/// (`choose_card_ex_and_separate_into_two_piles_branches_are_visited`).
/// `WithSecondTarget` and `WithThirdTarget` are the ninety-ninth and hundredth
/// (`with_second_and_third_target_bodies_are_visited`).
/// `PreventNextDamageWithThen` is the hundred-first.
/// `ChooseOneRestricted` is the hundred-second
/// (`choose_one_restricted_branches_and_sacrifice_any_number_are_visited`).
/// `ChooseNumberEx` and `MoveAttachment` are the hundred-third and hundred-fourth
/// (`choose_number_ex_and_move_attachment_bodies_are_visited`).
/// `ChooseCardConstrained` is the hundred-fifth
/// (`wave15b_choose_card_constrained_body_is_visited`).
/// `CaptureAffected`, `ForEachRemembered`, and `WithAllTargets` are the
/// hundred-sixth through hundred-eighth
/// (`capture_affected_for_each_remembered_and_with_all_targets_are_visited`).
/// `AnyPlayerMayPayLifeOr` is the hundred-ninth; its fallback walk is tested in
/// `verb_tests::any_player_life_payment_fallback_is_visited`.
/// `ChooseDistinctPowersOnBattlefield` is the hundred-tenth; its body walk is
/// tested in `verb_tests::choose_distinct_powers_body_is_visited`.
/// `MayPayEnergyEqualToTargetCmcThen` + `AnyPlayerMayPayManaAmount` + `AnyPlayerMayPayCost` +
/// `PlayerMayWaterbendOr` through `RememberTargetsThen` bring total carrying variants to 118.
// PreventNextFromChosenSourceWithThen brings carrying variants to 119.
/// `SetState` (`if_cant`) brings total carrying variants to 119.
/// `AttachChosenThen` + `RelocateAttachment` bring total carrying variants to 120.
/// `RepeatProcessFor` brings total carrying variants to 127 (`repeat_process_for_body_is_visited`).
/// `ExtraTurnWithEndStep` and `AtNextEndStepIfStillExiled` bring it to 129
/// (`turn_bound_and_conditional_end_step_bodies_are_visited`).
/// `AsPlayer` brings it to 130 (`another_players_instructions_are_visited`),
/// `EntersWith` to 131 (`what_enters_with_counters_is_visited`) and
/// `PreventNextAmountWithThen` to 132 (`a_shields_and_spent_manas_bodies_are_visited`).
/// `SeparateFaceDownAndFaceUp` brings it to 133 with two branches
/// (`face_down_and_face_up_pile_branches_are_visited`), `ChooseCardType` and
/// `WithRememberedObjects` to 135 (`a_choice_among_card_types_is_visited`,
/// `capture_affected_for_each_remembered_and_with_all_targets_are_visited`).
/// `WithEventObject` and `PayAnyNumberOfTimes` bring it to 137
/// (`with_event_object_body_is_visited`, `what_repeated_payments_buy_is_visited`).
/// `ExtraTurnWith` brings it to 138 (`a_ruled_extra_turn_is_visited`).
/// `WhenPlayerLoses` brings it to 139 (`what_happens_when_a_player_loses_is_visited`).
/// `MayDoElse` brings it to 140 (`both_optional_outcomes_are_visited`).
/// `PlayerMayPayItsManaCostOr` brings it to 141
/// (`what_an_unpaid_mana_cost_does_is_visited`).
const CARRYING_VARIANTS: usize = 141;

/// The floor under the reader itself.
///
/// A textual reader that finds nothing must fail loudly, not report zero and
/// pass something downstream. Eleven readers of the card pool in this repo
/// have now been found answering a question they could not see, and the one
/// that said so carried a bound exactly like this one. `Effect` has well over
/// eighty variants, so a body that yields fewer than sixty has not been read.
const MIN_VARIANTS: usize = 60;

/// The body of `pub enum Effect { … }`, by brace balance.
///
/// Balance rather than a regular expression because the body contains braces
/// of its own on nearly every line, and a lazy match would stop at the first
/// variant.
fn enum_body(src: &str) -> String {
    let head = src
        .find("pub enum Effect {")
        .expect("`pub enum Effect {` is not in effect/mod.rs — has it been renamed?");
    let open = src[head..].find('{').expect("checked above") + head;
    let mut depth = 0_usize;
    for (i, c) in src[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return src[open + 1..open + i].to_string();
                }
            }
            _ => {}
        }
    }
    panic!("`enum Effect` is never closed");
}

/// The same body with every comment line dropped.
///
/// The prose above these variants discusses `&'static [Effect]` by name, so a
/// reader that counted doc comments would count the documentation as fields.
fn without_comments(body: &str) -> String {
    body.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn every_field_that_nests_an_effect_is_one_the_walker_knows_about() {
    const FIELD_TYPES: [&str; 3] = ["&'static [Effect]", "&'static Effect", "DamageRider"];
    let src = include_str!("../src/effect/mod.rs");
    let body = without_comments(&enum_body(src));

    // A variant opens with an upper-case name at one level of indentation.
    // Only a floor is read off this, so an approximation is honest here in a
    // way it would not be if a number were derived from it.
    let variants = body
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            l.len() - t.len() == 4
                && t.starts_with(|c: char| c.is_ascii_uppercase())
                && (t.ends_with('{') || t.contains('(') || t.ends_with(','))
        })
        .count();
    assert!(
        variants >= MIN_VARIANTS,
        "only {variants} variants found in `enum Effect`, under a floor of \
         {MIN_VARIANTS}. The reader has gone blind rather than the enum \
         having shrunk — fix the reader before believing the count below."
    );

    // A DamageRider wraps one instruction exposed by Effect::branches.
    let [slices, singles, riders] = FIELD_TYPES.map(|ty| body.matches(ty).count());
    let found = slices + singles + riders;

    // Which variants those sit on. The variant is read first and the field
    // second on the same line, so a tuple variant — `Sequence(&'static
    // [Effect])`, where both are one line — is attributed to itself rather
    // than to whatever came before it.
    let mut carrying: Vec<&str> = Vec::new();
    let mut current = "";
    for line in body.lines() {
        let t = line.trim_start();
        if line.len() - t.len() == 4 && t.starts_with(|c: char| c.is_ascii_uppercase()) {
            current = t
                .split(|c: char| !c.is_ascii_alphanumeric())
                .next()
                .unwrap_or("");
        }
        if FIELD_TYPES.iter().any(|ty| t.contains(ty)) && !carrying.contains(&current) {
            carrying.push(current);
        }
    }
    assert_eq!(
        carrying.len(),
        CARRYING_VARIANTS,
        "{} variants of `Effect` nest another one, and this test is pinned to \
         {CARRYING_VARIANTS}: {carrying:?}",
        carrying.len()
    );

    assert_eq!(
        found, NESTING_FIELDS,
        "`Effect` now declares {found} fields that hold another `Effect` \
         ({slices} slices, {singles} singles, {riders} damage riders), and this test is pinned to \
         {NESTING_FIELDS}.\n\
         \n\
         If you added one: `Effect::branches` in this crate has to descend \
         into it, and then this number moves. An exhaustive `match` will not \
         tell you — a new *field* on an existing variant is accepted by any \
         arm that ends in `..`, silently, in every reader at once. That is \
         what #109 closed and what this number keeps closed.\n\
         \n\
         If you removed one, the same, downwards."
    );
}
