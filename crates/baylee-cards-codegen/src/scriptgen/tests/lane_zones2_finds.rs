//! Invented scripts for what a card says of the cards it turned over, looked
//! at, exiled or milled: what reads, and what a word away does not.
use super::*;

fn text(script: &str) -> String {
    let card = read(script);
    format!("{}\n{}", card.statics, card.abilities.join("\n"))
}

/// Reads `script` with every part in it, and none of the scripts one of the
/// `swaps` makes of it.
#[track_caller]
fn check(script: &str, parts: &[&str], swaps: &[(&str, &str)]) {
    let got = text(script);
    for part in parts {
        assert!(got.contains(part), "{part} is missing from {got}");
    }
    for (from, to) in swaps {
        assert!(script.contains(from), "{from} is not in the script");
        assert!(refused(&script.replace(from, to)), "{from} -> {to} reads");
    }
}

fn enters(body: &str, oracle: &str) -> String {
    format!(
        "Name:Clockmaker\nManaCost:2 R\nTypes:Creature Human\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Go | TriggerDescription$ When it enters, go.\nSVar:Go:DB$ {body}\nSVar:Clean:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True\nOracle:{oracle}"
    )
}

#[test]
fn a_card_exiled_until_found_gains_suspend() {
    check(
        &enters(
            "DigUntil | Valid$ Card.nonLand | FoundDestination$ Exile | RevealedDestination$ Exile | RememberFound$ True | SubAbility$ Time\nSVar:Time:DB$ PutCounter | Defined$ Remembered | CounterType$ TIME | CounterNum$ 2 | SubAbility$ Wait\nSVar:Wait:DB$ Pump | Defined$ Remembered.withoutSuspend | KW$ Suspend | PumpZone$ Exile | Duration$ Permanent | SubAbility$ Clean",
            "When Clockmaker enters, exile cards from the top of your library until you exile a nonland card. Put two time counters on that card. If it doesn't have suspend, it gains suspend.",
        ),
        &[
            "exile_while_revealing: true, found: RevealUntilFound::Exile, rest: RevealUntilRest::Exile",
            "then: &[Effect::SuspendCard { target: TargetSpec::EventObject, counters: Amount::Fixed(2) }]",
        ],
        &[
            ("CounterType$ TIME", "CounterType$ LORE"),
            ("KW$ Suspend", "KW$ Haste"),
            ("PumpZone$ Exile", "PumpZone$ Hand"),
            ("Duration$ Permanent", "Duration$ EndOfTurn"),
        ],
    );
}

#[test]
fn a_counter_or_else_the_exiled_nonland_card() {
    let source = enters(
        "DigUntil | Defined$ You | Valid$ Card.nonLand | FoundDestination$ Exile | RevealedDestination$ Exile | ImprintFound$ True | SubAbility$ Grow\nSVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | RememberPut$ True | Optional$ True | SubAbility$ Else\nSVar:Else:DB$ Effect | StaticAbilities$ May | RememberObjects$ Imprinted | ForgetOnMoved$ Exile | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0 | SubAbility$ Clean\nSVar:May:Mode$ Continuous | MayPlay$ True | MayPlayIgnoreType$ True | Affected$ Card.nonLand+IsRemembered | AffectedZone$ Exile",
        "When Clockmaker enters, you exile cards from the top of your library until they exile a nonland card. You may put a +1/+1 counter on Clockmaker. If you don't, you may cast the exiled nonland card until end of turn and mana of any type can be spent to cast that spell.",
    );
    check(
        &source,
        &[
            "Effect::MayDoElse { then: &[Effect::AddCounterSource",
            "otherwise: &[Effect::GrantRememberedExilePermission",
            "ExilePermission::cast(PlayWindow::ThisTurn).spend_mana_as_any_type()",
        ],
        &[
            ("ConditionCompare$ EQ0", "ConditionCompare$ GE1"),
            ("RememberObjects$ Imprinted", "RememberObjects$ Remembered"),
            (
                "Affected$ Card.nonLand+IsRemembered",
                "Affected$ Card.IsRemembered",
            ),
        ],
    );
}

#[test]
fn cards_found_onto_the_battlefield_go_at_the_end_step() {
    check(
        &enters(
            "DigUntil | Valid$ Land | Amount$ 2 | FoundDestination$ Battlefield | RevealedDestination$ Library | RevealedLibraryPosition$ -1 | RevealRandomOrder$ True | RememberFound$ True | SubAbility$ Later\nSVar:Later:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | Execute$ Gone | RememberObjects$ Remembered | SubAbility$ Clean\nSVar:Gone:DB$ SacrificeAll | Defined$ DelayTriggerRememberedLKI",
            "When Clockmaker enters, reveal cards from the top of your library until you reveal two land cards. Put those land cards onto the battlefield and the rest on the bottom of your library in a random order. Sacrifice those lands at the beginning of your next end step.",
        ),
        &[
            "count: Amount::Fixed(2)",
            "RevealUntilFound::Battlefield { tapped: false, under_your_control: true }, rest: RevealUntilRest::BottomRandom",
            "step: DelayedStep::EndStep, whose: Some(PlayerRel::You)",
            "filter: &Filter::ControlledByYou, then: &[Effect::SacrificeEvent]",
        ],
        &[
            ("RememberObjects$ Remembered", "RememberObjects$ Self"),
            ("ValidPlayer$ You", "ValidPlayer$ Opponent"),
        ],
    );
}

#[test]
fn exiled_until_a_total_mana_value() {
    let source = "Name:Laughter\nManaCost:1 U U\nTypes:Sorcery\nA:SP$ DigUntil | FoundDestination$ Exile | Defined$ Opponent | RevealedDestination$ Exile | MinTotalCMC$ 20\nOracle:Each opponent exiles cards from the top of their library until that player has exiled cards with total mana value 20 or more.";
    check(
        source,
        &[
            "effects: &[Effect::ExileUntilManaValue { library: PlayerRel::EventPlayer, at_least: 20 }]",
        ],
        &[
            ("FoundDestination$ Exile", "FoundDestination$ Hand"),
            ("MinTotalCMC$ 20", "MinTotalCMC$ 20 | Valid$ Creature"),
        ],
    );
}

const LOOK: &str = "PeekAndReveal | Defined$ You | PeekAmount$ 6 | NoReveal$ True | RememberPeeked$ True | SubAbility$ Cast\nSVar:Cast:DB$ Play | ValidZone$ Library | Valid$ Card.IsRemembered | ValidSA$ Spell.cmcLEX | Controller$ You | WithoutManaCost$ True | Optional$ True | Amount$ 1 | ForgetPlayed$ True | SubAbility$ Rest\nSVar:Rest:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Library | Destination$ Library | LibraryPosition$ -1 | RandomOrder$ True | SubAbility$ Clean\nSVar:X:Count$Valid Creature.YouCtrl";

#[test]
fn a_spell_from_among_the_cards_looked_at() {
    check(
        &enters(
            LOOK,
            "When Clockmaker enters, look at the top six cards of your library. You may cast a spell from among them with mana value less than or equal to the number of creatures you control without paying its mana cost. Put the rest on the bottom of your library in a random order.",
        ),
        &[
            "reveal_all: false, reveal_chosen: false",
            "source: PlaySource::Remembered",
            "count: PlayCount::One, cost: PlayCostMode::WithoutPayingIfManaValueWithin(&Amount::",
            "not_chosen_movement: ChooseMove::BottomOfLibraryRandom",
        ],
        &[
            ("Valid$ Card.IsRemembered |", "Valid$ Card |"),
            ("Spell.cmcLEX", "Spell.cmcEQX"),
            ("WithoutManaCost$ True", "WithoutManaCost$ False"),
            (
                "ChangeType$ Card.IsRemembered",
                "ChangeType$ Creature.IsRemembered",
            ),
            (" | RandomOrder$ True", ""),
            // A private look the card would have to reveal.
            (
                "NoReveal$ True | RememberPeeked",
                "NoReveal$ True | RememberRevealed",
            ),
        ],
    );
}

#[test]
fn one_onto_the_battlefield_one_into_the_hand_and_the_rest() {
    check(
        &enters(
            "PeekAndReveal | PeekAmount$ 6 | NoPeek$ True | RememberRevealed$ True | SubAbility$ Field\nSVar:Field:DB$ ChangeZone | ChangeType$ Permanent.IsRemembered | ChangeNum$ 1 | Origin$ Library | Destination$ Battlefield | WithCountersType$ Indestructible | WithCountersAmount$ 1 | ForgetChanged$ True | Shuffle$ False | SubAbility$ Hand\nSVar:Hand:DB$ ChangeZone | ChangeType$ Permanent.IsRemembered | ChangeNum$ 1 | Origin$ Library | Destination$ Hand | ForgetChanged$ True | Shuffle$ False | SubAbility$ Rest\nSVar:Rest:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Library | Destination$ Graveyard | SubAbility$ Clean",
            "When Clockmaker enters, reveal the top six cards of your library. You may put a permanent card from among them onto the battlefield with an indestructible counter on it. You may put a permanent card from among them into your hand. Put the rest into your graveyard.",
        ),
        &[
            "reveal_all: true",
            "counters: Some((CounterKind::Indestructible, Amount::Fixed(1)))",
            "movement: ChooseMove::Hand",
            "not_chosen_movement: ChooseMove::Graveyard",
        ],
        &[
            (
                "Shuffle$ False | SubAbility$ Hand",
                "Shuffle$ True | SubAbility$ Hand",
            ),
            (
                "ChangeType$ Permanent.IsRemembered | ChangeNum$ 1 | Origin$ Library | Destination$ Hand",
                "ChangeType$ Permanent | ChangeNum$ 1 | Origin$ Library | Destination$ Hand",
            ),
        ],
    );
}

#[test]
fn a_land_from_among_them_and_the_rest_into_the_graveyard() {
    let source = enters(
        "Dig | DigNum$ 5 | ChangeNum$ 1 | ChangeValid$ Land | DestinationZone$ Battlefield | Tapped$ True | DestinationZone2$ Graveyard",
        "When Clockmaker enters, reveal the top five cards of your library. Put a land card from among them onto the battlefield tapped and the rest into your graveyard.",
    );
    check(
        &source,
        &[
            "reveal_all: true",
            "min_pick: 1, max_pick: 1, picked: PeekPickDest::Battlefield { tapped: true }, rest: PeekRestDest::Graveyard",
        ],
        &[("Tapped$ True", "Tapped$ True | Chooser$ Opponent")],
    );
}

#[test]
fn the_card_sacrificed_as_the_cost_comes_back() {
    let source = "Name:Gate\nManaCost:3\nTypes:Artifact\nA:AB$ DelayedTrigger | Cost$ 4 Sac<1/Creature.Other+!token/another nontoken creature> | Mode$ Phase | Phase$ End of Turn | RememberObjects$ SacrificedCards | Execute$ Back | SpellDescription$ Return it.\nSVar:Back:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Graveyard,Exile | Destination$ Battlefield\nOracle:{4}, Sacrifice another nontoken creature: Return that card to the battlefield under its owner's control at the beginning of the next end step.";
    check(
        source,
        &[
            "remember: TriggerRemember::SacrificedObject",
            "owner_control: true",
        ],
        &[
            // The card has to say whose control.
            (" under its owner's control", ""),
            (
                "Destination$ Battlefield",
                "Destination$ Battlefield | WithCountersType$ P1P1",
            ),
        ],
    );
}

#[test]
fn a_land_of_each_opponents_exiled_cards() {
    check(
        &enters(
            "Dig | Defined$ Player.Opponent | DigNum$ 3 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Each\nSVar:Each:DB$ RepeatEach | RepeatPlayers$ Opponent | RepeatSubAbility$ Choose | SubAbility$ Give\nSVar:Choose:DB$ ChooseCard | Choices$ Land.IsRemembered+RememberedPlayerOwn | ChoiceZone$ Exile | Mandatory$ True | Amount$ 1 | ImprintChosen$ True\nSVar:Give:DB$ Effect | RememberObjects$ Imprinted | StaticAbilities$ May | Duration$ Permanent | ForgetOnMoved$ Exile | SubAbility$ Clean\nSVar:May:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile",
            "When Clockmaker enters, each opponent exiles the top three cards of their library. For each opponent, choose a land card that player owns exiled this way. You may play the chosen cards for as long as they remain exiled.",
        ),
        &[
            "Effect::ExileTop { who: PlayerRel::EventPlayer, count: Amount::Fixed(3) }",
            "Filter::OwnedBy(PlayerRel::EventPlayer)",
            "permission: ExilePermission::play(PlayWindow::WhileExiled)",
        ],
        &[
            ("RepeatPlayers$ Opponent", "RepeatPlayers$ Player"),
            ("Land.IsRemembered+RememberedPlayerOwn", "Land.IsRemembered"),
            ("RememberObjects$ Imprinted", "RememberObjects$ Remembered"),
        ],
    );
}

const SPLIT: &str = "ChangeZone | Origin$ Library | Destination$ Library | ChangeType$ Creature | ChangeNum$ 4 | DifferentNames$ True | RememberChanged$ True | Reveal$ True | Shuffle$ False | SubAbility$ Theirs\nSVar:Theirs:DB$ ChangeZone | ValidTgts$ Opponent | DefinedPlayer$ You | Chooser$ Targeted | NoLooking$ True | Hidden$ True | Origin$ Library | Destination$ Graveyard | ChangeType$ Card.IsRemembered | ChangeNum$ 2 | Mandatory$ True | Shuffle$ False | SubAbility$ Mine\nSVar:Mine:DB$ ChangeZoneAll | Origin$ Library | Destination$ Hand | ChangeType$ Card.IsRemembered | Shuffle$ True | SubAbility$ Clean";

fn sorcery(body: &str, oracle: &str) -> String {
    format!(
        "Name:Bargain\nManaCost:3 U\nTypes:Sorcery\nA:SP$ {body}\nSVar:Clean:DB$ Cleanup | ClearRemembered$ True | ClearChosenPlayer$ True\nOracle:{oracle}"
    )
}

#[test]
fn the_targeted_opponent_chooses_among_what_was_found() {
    check(
        &sorcery(
            SPLIT,
            "Search your library for up to four creature cards with different names and reveal them. Target opponent chooses two of those cards. Put the chosen cards into your graveyard and the rest into your hand. Then shuffle.",
        ),
        &[
            "count: SearchCount::UpTo(4), distinct: SearchDistinct::Names, reveal: true",
            "chooser: PlayerRel::Chosen",
            "min: 2, max: Amount::Fixed(2)",
            "movement: ChooseMove::Graveyard, not_chosen_movement: ChooseMove::Hand",
            "Effect::ShuffleLibrary { who: PlayerRel::You }",
            "TargetSpec::AnyOpponent",
        ],
        &[
            ("Chooser$ Targeted", "Chooser$ You"),
            ("Shuffle$ True | SubAbility$ Clean", "SubAbility$ Clean"),
            (
                "ChangeType$ Card.IsRemembered | Shuffle",
                "ChangeType$ Creature.IsRemembered | Shuffle",
            ),
            ("Then shuffle.", ""),
            ("and reveal them", ""),
        ],
    );
}

#[test]
fn an_opponent_chooses_and_exactly_two_have_to_be_found() {
    let found = "ChangeZone | Origin$ Library | Destination$ Library | ChangeType$ Card | ChangeNum$ 2 | DifferentNames$ True | Exactly$ True | RememberChanged$ True | Reveal$ True | Shuffle$ False | SubAbility$ Who\nSVar:Who:DB$ ChoosePlayer | Defined$ You | Choices$ Player.Opponent | SubAbility$ Theirs\nSVar:Theirs:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Card.IsRemembered | Chooser$ ChosenPlayer | ChangeNum$ 1 | Mandatory$ True | NoLooking$ True | Shuffle$ False | SubAbility$ Other\nSVar:Other:DB$ ChangeZoneAll | Origin$ Library | Destination$ Graveyard | ChangeType$ Card.IsRemembered | Shuffle$ True | SubAbility$ Clean";
    check(
        &sorcery(
            found,
            "Search your library for exactly two cards that have different names. If you do, reveal those cards. An opponent chooses one of them. Put the chosen card into your hand and the other into your graveyard, then shuffle.",
        ),
        &[
            "SearchCount::Exactly(2)",
            "Effect::ChoosePlayerEx { chooser: PlayerRel::You, filter: PlayerFilter::Among(PlayerRel::EachOpponent)",
            "movement: ChooseMove::Hand, not_chosen_movement: ChooseMove::Graveyard",
        ],
        &[
            ("An opponent chooses", "Target opponent chooses"),
            ("Choices$ Player.Opponent", "Choices$ Player"),
        ],
    );
}

#[test]
fn a_card_found_is_cast_before_the_shuffle() {
    check(
        &sorcery(
            "ChangeZone | ValidTgts$ Opponent | Origin$ Library | Destination$ Library | ChangeType$ Instant,Sorcery | ChangeNum$ 1 | RememberChanged$ True | Reveal$ True | Shuffle$ False | DefinedPlayer$ Targeted | Chooser$ You | SubAbility$ Cast\nSVar:Cast:DB$ Play | Defined$ Remembered | Controller$ You | WithoutManaCost$ True | ValidSA$ Spell | Optional$ True | SubAbility$ Mix\nSVar:Mix:DB$ Shuffle | Defined$ RememberedController | SubAbility$ Clean",
            "Search target opponent's library for an instant or sorcery card. You may cast that card without paying its mana cost. Then that player shuffles.",
        ),
        &[
            "library: PlayerRel::Chosen",
            "source: PlaySource::Remembered",
            "optional: true",
            "Effect::ShuffleLibrary { who: PlayerRel::Chosen }",
        ],
        &[
            ("Defined$ RememberedController", "Defined$ You"),
            ("Optional$ True | SubAbility$ Mix", "SubAbility$ Mix"),
        ],
    );
}

/// "Put it into your hand or graveyard" is decided once the card is found.
#[test]
fn a_card_found_goes_to_the_hand_or_the_graveyard() {
    let line = "ChangeZone | Origin$ Library | Destination$ Hand | DestinationAlternative$ Graveyard | ChangeType$ Artifact | ChangeNum$ 1";
    let shown = "Search your library for an artifact card, reveal it, put it into your hand or graveyard, then shuffle.";
    check(
        &sorcery(line, shown),
        &[
            "count: SearchCount::Of(1), distinct: SearchDistinct::Nothing, reveal: true",
            "min: 0, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Hand, not_chosen_movement: ChooseMove::Graveyard",
            "Effect::ShuffleLibrary { who: PlayerRel::You }",
        ],
        &[
            ("Alternative$ Graveyard", "Alternative$ Exile"),
            ("ChangeNum$ 1", "ChangeNum$ 2"),
            ("hand or graveyard", "hand"),
        ],
    );
    // Nothing is shown where the card does not say so.
    check(
        &sorcery(
            &line
                .replace("Artifact", "Card")
                .replace("ChangeNum$ 1", "ChangeNum$ 1 | Mandatory$ True"),
            "Search your library for a card, put it into your hand or graveyard, then shuffle.",
        ),
        &[
            "filter: &Filter::Any, count: SearchCount::Of(1)",
            "reveal: false",
        ],
        &[],
    );
}

/// "Put all creatures on the bottom of their owners' libraries."
#[test]
fn a_sweep_puts_everything_on_one_end_of_the_owners_libraries() {
    let source = "Name:Burying\nManaCost:3 W W\nTypes:Sorcery\nA:SP$ ChangeZoneAll | ChangeType$ Creature | Origin$ Battlefield | Destination$ Library | LibraryPosition$ -1\nOracle:Put all creatures on the bottom of their owners' libraries.";
    check(
        source,
        &["Effect::PutAllInLibrary {", "top: false"],
        &[
            ("LibraryPosition$ -1", "LibraryPosition$ 2"),
            ("LibraryPosition$ -1", "LibraryPosition$ -1 | Shuffle$ True"),
            ("Origin$ Battlefield", "Origin$ Battlefield,Graveyard"),
        ],
    );
    let on_top = source.replace("Position$ -1", "Position$ 0");
    check(&on_top, &["top: true"], &[]);
}

/// "You may put that card onto the battlefield. If you don't, put it into
/// your hand." An Aura may find nothing to enchant and goes to the hand then
/// too, so it is a rule of its own that reads where the word stands.
#[test]
fn a_card_revealed_is_put_onto_the_battlefield_or_into_the_hand() {
    check(
        &enters(
            "DigUntil | Valid$ Enchantment.namedAura of Dust | FoundDestination$ Battlefield | OptionalFoundMove$ True | OptionalNoDestination$ Hand | RevealedDestination$ Library | RevealedLibraryPosition$ -1 | RevealRandomOrder$ True",
            "When Clockmaker enters, reveal cards from the top of your library until you reveal an enchantment card. You may put that card onto the battlefield. If you don't, put it into your hand. Put the rest on the bottom of your library in a random order.",
        ),
        &[
            "found: RevealUntilFound::StayInLibrary, rest: RevealUntilRest::BottomRandom",
            "max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Battlefield { tapped: false }",
            "not_chosen_movement: ChooseMove::Hand",
        ],
        &[(
            "OptionalNoDestination$ Hand",
            "OptionalNoDestination$ Graveyard",
        )],
    );
}

/// "Return two target creature cards that share a creature type from your
/// graveyard to your hand."
#[test]
fn two_cards_that_share_a_creature_type_are_two_targets() {
    check(
        "Name:Digging\nManaCost:1 B\nTypes:Sorcery\nA:SP$ Charm | Choices$ One,Two\nSVar:One:DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | Mandatory$ True | TgtPrompt$ Select target creature card in your graveyard | ValidTgts$ Creature.YouOwn | AILogic$ NoSameCreatureType\nSVar:Two:DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | Mandatory$ True | TargetsWithSameCreatureType$ True | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Creature.YouOwn | TgtPrompt$ Select two\nOracle:Choose one —\\n• Return target creature card from your graveyard to your hand.\\n• Return two target creature cards that share a creature type from your graveyard to your hand.",
        &[
            "Filter::And(&[Filter::CREATURE, Filter::SharesCreatureTypeWithOtherTarget])",
            "Effect::WithSecondTarget(&[Effect::GraveyardToHand",
            "second_targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(",
        ],
        &[
            ("TargetMin$ 2", "TargetMin$ 0"),
            ("TargetMax$ 2", "TargetMax$ 3"),
            (
                "TargetsWithSameCreatureType$ True",
                "TargetsWithSameCreatureType$ False",
            ),
            (
                "TargetsWithSameCreatureType$ True | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Creature.YouOwn",
                "TargetsWithSameCreatureType$ True | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Creature.OppOwn",
            ),
        ],
    );
}
