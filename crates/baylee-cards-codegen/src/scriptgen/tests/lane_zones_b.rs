//! More invented scripts for the zone rules: cards played from exile,
//! suspend given to a card, abilities that work in exile, targets nobody
//! chooses.
use super::lane_zones::{assert_reads, assert_refused_without, attacks, dies, enters, spell, with};
use super::refused;

const DONE: (&str, &str) = ("Done", "DB$ Cleanup | ClearRemembered$ True");

#[test]
fn a_target_chosen_at_random_is_nobodys_choice() {
    let source = enters(
        "DB$ Destroy | ValidTgts$ Creature.OppCtrl | TargetsAtRandom$ True",
        "When this creature enters, destroy target creature an opponent controls chosen at random.",
    );
    assert_reads(&source, &["Effect::destroy(", ".chosen_at_random()"]);
    assert_refused_without(&source, &[(" chosen at random.", ".")]);
    // The caster chooses a spell's targets, and only the first group of an
    // ability is drawn.
    assert!(refused(&spell(
        "Destroy | ValidTgts$ Creature.OppCtrl | TargetsAtRandom$ True",
        "Destroy target creature an opponent controls chosen at random.",
    )));
    let second = with(
        &enters(
            "DB$ Tap | ValidTgts$ Artifact | SubAbility$ Then",
            "When this creature enters, tap target artifact. Destroy target creature an opponent controls chosen at random.",
        ),
        &[(
            "Then",
            "DB$ Destroy | ValidTgts$ Creature.OppCtrl | TargetsAtRandom$ True",
        )],
    );
    assert!(refused(&second));
    assert!(!refused(
        &second
            .replace(" | TargetsAtRandom$ True", "")
            .replace(" chosen at random", "")
    ));
}

#[test]
fn an_ability_works_from_exile() {
    let script = |zones: &str, origin: &str, sentence: &str| {
        format!(
            "Name:Drifter\nManaCost:2 B\nTypes:Creature Spirit\nPT:2/2\nA:AB$ ChangeZone | Cost$ 2 B | {zones} | Origin$ {origin} | Destination$ Battlefield | Tapped$ True\nOracle:{{2}}{{B}}: {sentence}"
        )
    };
    let exile = script(
        "ActivationZone$ Exile",
        "Exile",
        "Put this card from exile onto the battlefield tapped.",
    );
    assert_reads(
        &exile,
        &[
            "ActivationZone::Exile",
            "TargetSpec::ThisObject",
            "Some(ZoneRef::Exile)",
        ],
    );
    let either = script(
        "ActivationZone$ Graveyard | AdditionalActivationZone$ Exile",
        "Graveyard,Exile",
        "Return this card from your graveyard or from exile to the battlefield tapped.",
    );
    assert_reads(&either, &["ActivationZone::GraveyardOrExile"]);
    assert_refused_without(
        &either,
        &[(
            "AdditionalActivationZone$ Exile",
            "AdditionalActivationZone$ Hand",
        )],
    );
}

#[test]
fn an_exiled_card_gains_suspend() {
    let gains = "DB$ Pump | Defined$ Remembered | ConditionDefined$ Remembered | ConditionPresent$ Card.withoutSuspend | PumpZone$ Exile | KW$ Suspend | Duration$ Permanent | SubAbility$ Done";
    let own_step = with(
        &spell(
            "ChangeZone | ValidTgts$ Creature | Origin$ Battlefield | Destination$ Exile | WithCountersType$ TIME | WithCountersAmount$ 4 | RememberChanged$ True | SubAbility$ Gain",
            "Exile target creature and put four time counters on it. If it doesn't have suspend, it gains suspend.",
        ),
        &[("Gain", gains), DONE],
    );
    let read = [
        "Effect::CountersInExile { card: TargetSpec::EventObject, kind: CounterKind::Time, amount: Amount::Fixed(4) }",
        "Effect::GainSuspend { card: TargetSpec::EventObject }",
    ];
    assert_reads(&own_step, &read);
    assert_refused_without(
        &own_step,
        &[("KW$ Suspend", "KW$ Haste"), (" | Duration$ Permanent", "")],
    );
    let two_steps = with(
        &attacks(
            "DB$ ChangeZone | ValidTgts$ Card.nonLand+YouOwn | Origin$ Graveyard | Destination$ Exile | RememberChanged$ True | SubAbility$ Put",
            "Whenever this creature attacks, exile target nonland card from your graveyard with four time counters on it. If it doesn't have suspend, it gains suspend.",
        ),
        &[
            (
                "Put",
                "DB$ PutCounter | Defined$ Remembered | CounterType$ TIME | CounterNum$ 4 | SubAbility$ Gain",
            ),
            ("Gain", gains),
            DONE,
        ],
    );
    assert_reads(&two_steps, &read);
}

#[test]
fn some_of_the_exiled_cards_may_be_played() {
    let script = |limit: &str, terms: &str, sentence: &str| {
        with(
            &spell(
                "Dig | DigNum$ 3 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ May",
                &format!("Exile the top three cards of your library. {sentence}"),
            ),
            &[
                (
                    "May",
                    "DB$ Effect | StaticAbilities$ Play | RememberObjects$ Remembered | ForgetOnMoved$ Exile | SubAbility$ Done",
                ),
                (
                    "Play",
                    &format!(
                        "Mode$ Continuous | Affected$ Card.IsRemembered | MayPlay$ True | AffectedZone$ Exile{limit}{terms}"
                    ),
                ),
                DONE,
            ],
        )
    };
    let one = script(
        " | MayPlayLimit$ 1",
        "",
        "You may play one of those cards this turn.",
    );
    assert_reads(
        &one,
        &[
            "Effect::PlayRemembered { filter: &Filter::Any, grant: ZonePlayGrant::exiled().with_lands(), duration: Duration::UntilEndOfTurn, limit: Some(1) }",
        ],
    );
    assert_refused_without(&one, &[("one of those cards", "those cards")]);
    let life = script(
        "",
        " | MayPlayAltManaCost$ PayLife<ConvertedManaCost>",
        "You may play those cards this turn. If you cast a spell this way, pay life equal to its mana value rather than pay its mana cost.",
    );
    assert_reads(
        &life,
        &[
            "priced(AltCastPrice::PayLifeEqualToManaValue)",
            "limit: None",
        ],
    );
    assert_refused_without(&life, &[("PayLife<ConvertedManaCost>", "PayLife<2>")]);
}

#[test]
fn the_owner_may_play_the_exiled_card_for_more() {
    let script = |activator: &str, sentence: &str| {
        with(
            &spell(
                "ChangeZone | ValidTgts$ Creature | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ May",
                &format!(
                    "Exile target creature. For as long as that card remains exiled, its owner may play it. {sentence}"
                ),
            ),
            &[
                (
                    "May",
                    "DB$ Effect | Duration$ Permanent | StaticAbilities$ Play,More | RememberObjects$ Remembered | ForgetOnMoved$ Exile | SubAbility$ Done",
                ),
                (
                    "Play",
                    "Mode$ Continuous | Affected$ Card.IsRemembered | MayPlay$ True | AffectedZone$ Exile | MayPlayPlayer$ CardOwner",
                ),
                (
                    "More",
                    &format!(
                        "Mode$ RaiseCost | ValidCard$ Card.IsRemembered+CastSa Spell.MayPlaySource | AffectedZone$ Exile | Type$ Spell | Amount$ 3{activator}"
                    ),
                ),
                DONE,
            ],
        )
    };
    let everybody = script("", "A spell cast this way costs {3} more to cast.");
    assert_reads(
        &everybody,
        &[
            "NormalPlus(Cost { mana: mana!(\"{3}\"), parts: &[] })).to_owners(PlayerRel::EachPlayer)",
        ],
    );
    // The same for a card a player looks for in a hand and may leave there.
    let looked = everybody
        .replace(
            "ValidTgts$ Creature | Origin$ Battlefield | Destination$ Exile",
            "ValidTgts$ Opponent | Origin$ Hand | Destination$ Exile | Chooser$ You | ChangeType$ Card.nonLand | ChangeNum$ 1 | IsCurse$ True",
        )
        .replace(
            "Exile target creature.",
            "Look at target opponent's hand. You may exile a nonland card from it.",
        );
    assert_reads(
        &looked,
        &[
            "&[Effect::LookAtChosenHand, Effect::CaptureAffected { first: &[Effect::ChooseCard {",
            "min: 0, max: Amount::Fixed(1), movement: ChooseMove::Exile",
            "to_owners(PlayerRel::EachPlayer)",
        ],
    );
    let opponents = script(
        " | Activator$ Opponent",
        "A spell cast by an opponent this way costs {3} more to cast.",
    );
    assert_reads(
        &opponents,
        &[
            "filter: &Filter::Not(&Filter::OwnedBy(PlayerRel::EachOpponent)), grant: ",
            ".with_lands().to_owners(PlayerRel::EachPlayer)",
            "filter: &Filter::OwnedBy(PlayerRel::EachOpponent), grant: ",
            "NormalPlus(Cost { mana: mana!(\"{3}\"), parts: &[] })).to_owners(PlayerRel::EachPlayer)",
        ],
    );
    assert_refused_without(
        &opponents,
        &[("Activator$ Opponent", "Activator$ Player.Chosen")],
    );
}

#[test]
fn an_opponent_may_exile_their_own_spell() {
    let source = with(
        &spell(
            "TargetOnly | TargetType$ Spell | TgtZone$ Stack | ValidTgts$ Card.nonCreature+OppCtrl | SubAbility$ Take",
            "Choose target noncreature spell an opponent controls. That player may exile it. If they don't, you draw two cards.",
        ),
        &[
            (
                "Take",
                "DB$ ChangeZone | Defined$ Targeted | Origin$ Stack | Destination$ Exile | RememberChanged$ True | DefinedPlayer$ TargetedController | Optional$ True | Chooser$ TargetedController | SubAbility$ Else",
            ),
            (
                "Else",
                "DB$ Draw | NumCards$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0 | SubAbility$ Done",
            ),
            DONE,
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::MayDoFor { player: PlayerRel::ControllerOfTarget, effects: &[Effect::exile(TargetSpec::Spell",
            "Amount::RememberedCount",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Chooser$ TargetedController", "Chooser$ You"),
            ("That player may exile it.", "Exile it."),
        ],
    );
}

#[test]
fn a_spell_cast_this_way_goes_elsewhere_than_a_graveyard() {
    let some = attacks(
        "DB$ Play | ValidZone$ Graveyard | Valid$ Card.YouOwn | ValidSA$ Spell.Artifact,Spell.Instant,Spell.Sorcery | Controller$ You | Optional$ True | ReplaceGraveyard$ Exile | ReplaceGraveyardValid$ Instant,Sorcery",
        "Whenever this creature attacks, you may cast an artifact, instant, or sorcery spell from your graveyard. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead.",
    );
    assert_reads(
        &some,
        &[
            "Effect::CaptureAffected { first: &[Effect::Play {",
            "exile_instead_of_graveyard: false",
            "Effect::InsteadOfGraveyard { spell: TargetSpec::EventObject, to: SpellDetour::Exile }",
        ],
    );
    assert_refused_without(
        &some,
        &[("ReplaceGraveyard$ Exile", "ReplaceGraveyard$ Hand")],
    );
    let below = with(
        &attacks(
            "DB$ Play | ValidZone$ Graveyard | Valid$ Card.YouOwn | ValidSA$ Spell.Instant | Controller$ You | Optional$ True | RememberPlayed$ True | SubAbility$ Then",
            "Whenever this creature attacks, you may cast an instant spell from your graveyard. If that spell would be put into a graveyard, put it on the bottom of its owner's library instead.",
        ),
        &[
            (
                "Then",
                "DB$ Effect | ReplacementEffects$ Away | RememberObjects$ Remembered",
            ),
            (
                "Away",
                "Event$ Moved | ValidLKI$ Card.IsRemembered | Origin$ Stack | Destination$ Graveyard | ReplaceWith$ Under",
            ),
            (
                "Under",
                "DB$ ChangeZone | Defined$ ReplacedCard | Origin$ Stack | Destination$ Library | LibraryPosition$ -1",
            ),
        ],
    );
    assert_reads(&below, &["to: SpellDetour::LibraryBottom }"]);
    assert_refused_without(
        &below,
        &[
            ("LibraryPosition$ -1", "LibraryPosition$ 0"),
            (
                "Origin$ Stack | Destination$ Graveyard",
                "Origin$ Battlefield | Destination$ Graveyard",
            ),
        ],
    );
}

#[test]
fn what_was_cast_decides_what_follows() {
    let source = with(
        &attacks(
            "DB$ Play | ValidZone$ Graveyard | Valid$ Card.YouOwn | ValidSA$ Spell.Instant | Controller$ You | Optional$ True | RememberPlayed$ True | SubAbility$ Else",
            "Whenever this creature attacks, you may cast an instant spell from your graveyard. If you don't, draw a card.",
        ),
        &[
            (
                "Else",
                "DB$ Draw | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0 | SubAbility$ Done",
            ),
            DONE,
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::CaptureAffected { first: &[Effect::Play {",
            "Amount::RememberedCount",
        ],
    );
    // What is never forgotten would still count the next time.
    assert_refused_without(&source, &[(" | SubAbility$ Done", "")]);
    // The trigger's own "may" is the offer's: a no to a question before it
    // would lose what happens "if you don't".
    let decided = source.replacen(
        "Mode$ Attacks |",
        "Mode$ Attacks | OptionalDecider$ You |",
        1,
    );
    assert_ne!(decided, source);
    assert_reads(
        &decided,
        &["triggered!(Trigger::Attacks(&Filter::This), &[Effect::CaptureAffected {"],
    );
}

#[test]
fn a_card_enters_with_counters_whatever_puts_it_there() {
    let source = dies(
        "DB$ ChangeZone | Origin$ Hand | Destination$ Battlefield | ChangeType$ Creature.YouOwn | ChangeNum$ 1 | WithCountersType$ P1P1 | WithCountersAmount$ 2",
        "Whenever another nontoken creature you control dies, you may put a creature card from your hand onto the battlefield with two additional +1/+1 counters on it.",
    );
    assert_reads(
        &source,
        &[
            "Effect::EntersWith { filter: &Filter::Any, kind: CounterKind::P1P1, amount: Amount::Fixed(2), effects: &[",
        ],
    );
    assert_refused_without(
        &source,
        &[("WithCountersType$ P1P1", "WithCountersType$ Unheard")],
    );
}

#[test]
fn a_card_has_its_place_in_a_library() {
    let source = "Name:Wanderer\nManaCost:2 B\nTypes:Creature God\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard,Exile | ValidCard$ Card.Self | Execute$ Back | OptionalDecider$ You\nSVar:Back:DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Destination$ Library | LibraryPosition$ 3\nOracle:When this creature dies or is put into exile from the battlefield, you may put it into its owner's library fourth from the top.";
    assert_reads(
        source,
        &[
            "Trigger::DiesOrExiled(&Filter::This)",
            "Effect::PutInLibrary { card: TargetSpec::EventObject, departed: true, place: LibraryPlace::Beneath(3) }",
        ],
    );
    // The number on the line is the number on the card.
    assert_refused_without(source, &[("LibraryPosition$ 3", "LibraryPosition$ 2")]);
    let itself = "Name:Wanderer\nManaCost:2 B\nTypes:Creature Worm\nPT:2/2\nA:AB$ ChangeZone | Cost$ B | Origin$ Graveyard | Destination$ Library | LibraryPosition$ 1 | ActivationZone$ Graveyard\nOracle:{B}: Put this card from your graveyard into your library second from the top.";
    assert_reads(
        itself,
        &[
            "ActivationZone::Graveyard",
            "Effect::PutInLibrary { card: TargetSpec::ThisObject, departed: false, place: LibraryPlace::Beneath(1) }",
        ],
    );
}

#[test]
fn the_end_of_the_turn_takes_what_was_put_there() {
    let put = "DB$ ChangeZone | Hidden$ True | Origin$ Hand | Destination$ Battlefield | ChangeType$ Creature | ChangeNum$ 1 | RememberChanged$ True | SubAbility$ Wait";
    let bottom = with(
        &attacks(
            put,
            "Whenever this creature attacks, you may put a creature card from your hand onto the battlefield. At the beginning of the next end step, put it on the bottom of your library. When you do, scry 2.",
        ),
        &[
            (
                "Wait",
                "DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | RememberObjects$ Remembered | Execute$ Under | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Done",
            ),
            (
                "Under",
                "DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Battlefield | Destination$ Library | LibraryPosition$ -1 | RememberChanged$ True | SubAbility$ When",
            ),
            (
                "When",
                "DB$ ImmediateTrigger | Execute$ See | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Done",
            ),
            ("See", "DB$ Scry | ScryNum$ 2"),
            DONE,
        ],
    );
    assert_reads(
        &bottom,
        &[
            "step: DelayedStep::EndStep",
            "Effect::PutInLibrary { card: TargetSpec::EventObject, departed: false, place: LibraryPlace::Bottom }",
            "when: ReflexiveWhen::Always",
        ],
    );
    assert_refused_without(&bottom, &[("When you do, scry 2.", "Scry 2.")]);
    let land = with(
        &attacks(
            put,
            "Whenever this creature attacks, you may put a creature card from your hand onto the battlefield. If you do, sacrifice a land at the beginning of the next end step.",
        ),
        &[
            (
                "Wait",
                "DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ Pay | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Done",
            ),
            ("Pay", "DB$ Sacrifice | SacValid$ Land"),
            DONE,
        ],
    );
    assert_reads(
        &land,
        &[
            "Condition::AmountAtLeast(Amount::RememberedCount, 1), then: &[Effect::RegisterDelayedTrigger {",
        ],
    );
}

#[test]
fn a_card_comes_from_outside_the_game_and_not_from_exile() {
    let shown = "Name:Wanderer\nManaCost:2 B\nTypes:Creature God\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Wish\nSVar:Wish:DB$ ChangeZone | Hidden$ True | Reveal$ True | Origin$ Sideboard | Destination$ Hand | ChangeType$ Instant.YouOwn,Creature.YouOwn | ChangeNum$ 1\nOracle:When this creature enters, you may reveal an instant or creature card you own from outside the game and put it into your hand.";
    assert_reads(
        shown,
        &["Effect::WishFromOutside {", "may: true, reveal: true }"],
    );
    let decided = shown.replacen(
        "Mode$ ChangesZone |",
        "Mode$ ChangesZone | OptionalDecider$ You |",
        1,
    );
    assert_reads(
        &decided,
        &["triggered!(Trigger::ETB, &[Effect::WishFromOutside {"],
    );
    // Whether it may be left, and whether it is shown, is what is printed.
    assert_refused_without(shown, &[("Reveal$ True | ", "")]);
    assert_refused_without(shown, &[("Reveal$ True", "Mandatory$ True")]);
    let must = shown
        .replace("Reveal$ True", "Mandatory$ True")
        .replace(
            "you may reveal an instant or creature card",
            "put an instant or creature card",
        )
        .replace("the game and put it into", "the game into");
    assert_reads(
        &must,
        &["Effect::WishFromOutside {", "may: false, reveal: false }"],
    );
}

#[test]
fn a_graveyard_is_exiled_with_a_permanent_that_speaks_of_it() {
    let source = "Name:Wanderer\nManaCost:2 B\nTypes:Artifact Creature Horror\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Empty\nSVar:Empty:DB$ ChangeZoneAll | ValidTgts$ Opponent | ChangeType$ Card | Origin$ Graveyard | Destination$ Exile\nT:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Pick\nSVar:Pick:DB$ ChooseCard | Choices$ Creature.ExiledWithSource | ChoiceZone$ Exile | Mandatory$ True | SubAbility$ Take\nSVar:Take:DB$ Assimilate | Defined$ ChosenCard | SubAbility$ Done\nSVar:Done:DB$ Cleanup | ClearChosenCard$ True\nOracle:When this creature enters, exile target opponent's graveyard.\\nWhenever this creature attacks, assimilate a creature card exiled with it.";
    assert_reads(
        source,
        &[
            "Effect::CaptureAffected { first: &[Effect::ExileGraveyard { player: PlayerRel::Chosen }], then: &[Effect::LinkRemembered] }",
            "zone: ChooseZone::LinkedExile",
            "Effect::Assimilate { target: TargetSpec::EventObject }",
        ],
    );
    // A graveyard nobody speaks of again is exiled and no more.
    let plain = "Name:Wanderer\nManaCost:2 B\nTypes:Creature Horror\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Empty\nSVar:Empty:DB$ ChangeZoneAll | ValidTgts$ Opponent | ChangeType$ Card | Origin$ Graveyard | Destination$ Exile\nOracle:When this creature enters, exile target opponent's graveyard.";
    assert_reads(
        plain,
        &["Trigger::ETB, &[Effect::ExileGraveyard { player: PlayerRel::Chosen }], targets"],
    );
}

#[test]
fn a_creature_card_is_assimilated() {
    assert_reads(
        &enters(
            "DB$ Assimilate | TgtZone$ Graveyard | ValidTgts$ Creature",
            "When this creature enters, assimilate target creature card from a graveyard.",
        ),
        &["Effect::Assimilate { target: TargetSpec::CardInGraveyard("],
    );
    let first = with(
        &enters(
            "DB$ DigUntil | ValidTgts$ Opponent | Valid$ Creature | FoundDestination$ Exile | RevealedDestination$ Exile | ImprintRevealed$ True | RememberFound$ True | SubAbility$ Take",
            "When this creature enters, target opponent exiles cards from the top of their library until they exile a creature card. Assimilate that card. They put the rest on the bottom in a random order.",
        ),
        &[
            (
                "Take",
                "DB$ Assimilate | Defined$ Remembered | SubAbility$ Rest",
            ),
            (
                "Rest",
                "DB$ ChangeZoneAll | ChangeType$ Card.IsImprinted | Origin$ Exile | Destination$ Library | LibraryPosition$ -1 | RandomOrder$ True | SubAbility$ Done",
            ),
            (
                "Done",
                "DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
            ),
        ],
    );
    assert_reads(
        &first,
        &[
            "library: PlayerRel::Chosen",
            "found: RevealUntilFound::Exile, rest: RevealUntilRest::BottomRandom, then: &[Effect::Assimilate { target: TargetSpec::EventObject }]",
        ],
    );
    assert_refused_without(&first, &[("LibraryPosition$ -1 | ", "")]);
    assert_refused_without(&first, &[("Valid$ Creature", "Valid$ Artifact")]);
}

#[test]
fn cards_exiled_by_everybody_are_exiled_with_it() {
    let source = "Name:Wanderer\nManaCost:3\nTypes:Artifact Creature Construct\nPT:2/2\nA:AB$ ChangeZone | Cost$ T | Hidden$ True | Origin$ Graveyard | Destination$ Exile | DefinedPlayer$ Opponent | ChangeType$ Card | ChangeNum$ 1 | Mandatory$ True | SubAbility$ Mine\nSVar:Mine:DB$ ChangeZone | Hidden$ True | Origin$ Graveyard | Destination$ Exile | DefinedPlayer$ You | Chooser$ You | ChangeType$ Card.YouOwn | ChangeNum$ 1\nT:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Back\nSVar:Back:DB$ ChangeZoneAll | ChangeType$ Creature.YouOwn+ExiledWithSource | Origin$ Exile | Destination$ Battlefield\nOracle:{T}: Each opponent exiles a card from their graveyard. You may exile a card from your graveyard.\\nWhenever this creature attacks, return each creature card you own exiled with it to the battlefield.";
    assert_reads(
        source,
        &[
            "Effect::RepeatEach { domain: RepeatDomain::EachOpponent, effects: &[Effect::ChooseCard { chooser: PlayerRel::EventPlayer, zone: ChooseZone::Graveyard(PlayerRel::EventPlayer), filter: &Filter::Any, min: 1,",
            "Effect::ChooseCard { chooser: PlayerRel::You, zone: ChooseZone::Graveyard(PlayerRel::You), filter: &Filter::Any, min: 0,",
            "then: &[Effect::MoveRemembered(ChooseMove::ExileLinked)]",
            "movement: ChooseMove::ExileLinked, then: &[] }",
            "zone: ZoneSel::LinkedExile",
        ],
    );
    assert_refused_without(source, &[("You may exile a", "You exile a")]);
}

#[test]
fn a_card_comes_out_of_every_opponents_graveyard() {
    let source = attacks(
        "DB$ ChangeZone | ChangeType$ Creature.ThisTurnEnteredFrom_Library | DefinedPlayer$ Opponent | Chooser$ You | ChangeNum$ 1 | Origin$ Graveyard | Destination$ Battlefield | GainControl$ True | Hidden$ True",
        "Whenever this creature attacks, for each opponent, put a creature card from that player's graveyard that was put there from their library this turn onto the battlefield under your control.",
    );
    assert_reads(
        &source,
        &[
            "Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Library))",
            "domain: RepeatDomain::EachOpponent, effects: &[Effect::ChooseCard { chooser: PlayerRel::You, zone: ChooseZone::Graveyard(PlayerRel::EventPlayer)",
            "filter: &Filter::IsRemembered",
        ],
    );
    assert_refused_without(&source, &[("GainControl$ True | ", "")]);
}

#[test]
fn creatures_that_fought_are_watched_for_the_turn() {
    let source = with(
        &enters(
            "DB$ TargetOnly | ValidTgts$ Creature.YouCtrl+Other | SubAbility$ Strike",
            "When this creature enters, choose another target creature you control and target creature an opponent controls. Those creatures fight each other. Whenever a creature that fought this way dies this turn, you draw a card.",
        ),
        &[
            (
                "Strike",
                "DB$ Fight | Defined$ ParentTarget | ValidTgts$ Creature.OppCtrl | SubAbility$ Hear",
            ),
            (
                "Hear",
                "DB$ Effect | Triggers$ Dead | RememberObjects$ Targeted | ConditionDefined$ Targeted | ConditionPresent$ Creature | ConditionCompare$ EQ2",
            ),
            (
                "Dead",
                "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.IsRemembered | TriggerZones$ Command | Execute$ Paid",
            ),
            ("Paid", "DB$ Draw | Defined$ You | NumCards$ 1"),
        ],
    );
    assert_reads(
        &source,
        &[
            "first: &[Effect::Fight { fighter: TargetSlot::First, foe: TargetSlot::Second }]",
            "trigger: &Trigger::Dies(&Filter::This), watch: TriggerRemember::EventObject, duration: DelayedDuration::ThisTurn",
        ],
    );
    assert_refused_without(
        &source,
        &[("ConditionCompare$ EQ2", "ConditionCompare$ GE1")],
    );
}

#[test]
fn an_opponent_picks_one_of_two_from_outside_the_game() {
    let source = with(
        &enters(
            "DB$ ChangeZone | Origin$ Sideboard | ChangeType$ Creature.YouOwn | ChangeNum$ 2 | Exactly$ True | DifferentNames$ True | Hidden$ True | Reveal$ True | RememberChanged$ True | SubAbility$ Pick",
            "When this creature enters, you may reveal exactly two creature cards you own with different names from outside the game. An opponent chooses one of them. You put that card into your hand.",
        ),
        &[
            (
                "Pick",
                "DB$ ChangeZone | Chooser$ Opponent | Origin$ Sideboard | Destination$ Hand | ChangeType$ Card.IsRemembered | ChangeNum$ 1 | Mandatory$ True | Hidden$ True | SubAbility$ Done",
            ),
            DONE,
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::RevealTwoFromOutside {",
            "Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }, Effect::ChooseCard { chooser: PlayerRel::Chosen, zone: ChooseZone::Remembered,",
        ],
    );
    assert_refused_without(&source, &[("Exactly$ True | ", "")]);
}

#[test]
fn a_card_put_there_may_be_turned_over() {
    let source = with(
        &enters(
            "DB$ PeekAndReveal | Defined$ You | PeekAmount$ 5 | NoReveal$ True | RememberPeeked$ True | SubAbility$ Pick",
            "When this creature enters, look at the top five cards of your library. You may put a Goblin or Clue card from among them onto the battlefield. If it's a double-faced card, you may transform it. Put the rest on the bottom of your library in a random order.",
        ),
        &[
            (
                "Pick",
                "DB$ ChooseCard | Defined$ You | Amount$ 1 | Choices$ Goblin.IsRemembered,Clue.IsRemembered | ChoiceZone$ Library | Reveal$ True | SubAbility$ Put",
            ),
            (
                "Put",
                "DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | Defined$ ChosenCard | Optional$ True | Imprint$ True | SubAbility$ Turn",
            ),
            (
                "Turn",
                "DB$ SetState | Defined$ Imprinted | ConditionDefined$ Imprinted | ConditionPresent$ Card.DoubleFaced | Mode$ Transform | Optional$ True | SubAbility$ Rest",
            ),
            (
                "Rest",
                "DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Library | Destination$ Library | LibraryPosition$ -1 | RandomOrder$ True | SubAbility$ Done",
            ),
            (
                "Done",
                "DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
            ),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::PickEach { from: PickFrom::LookedTop { count: Amount::Fixed(5), reveal_picked: false }",
            "rest: ChooseMove::BottomOfLibraryRandom",
            "Effect::ForEachRemembered { filter: &Filter::DoubleFaced, effects: &[Effect::MayDo {",
        ],
    );
    assert_refused_without(&source, &[("ConditionPresent$ Card.DoubleFaced | ", "")]);
}

#[test]
fn a_card_is_exiled_from_its_owners_hand() {
    let plotted = with(
        &enters(
            "DB$ ChangeZone | Origin$ Hand | Destination$ Exile | ChangeType$ Card.nonLand+cmcLE2 | RememberChanged$ True | SubAbility$ Plot",
            "When this creature enters, you may exile a nonland card with mana value 2 or less from your hand. If you do, it becomes plotted.",
        ),
        &[
            (
                "Plot",
                "DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted | SubAbility$ Done",
            ),
            DONE,
        ],
    );
    assert_reads(
        &plotted,
        &[
            "zone: ChooseZone::Hand(PlayerRel::You)",
            "min: 0, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Exile",
            "Effect::Plot { target: TargetSpec::EventObject }",
        ],
    );
    let shared = with(
        &enters(
            "DB$ Draw | SubAbility$ Exile",
            "When this creature enters, draw a card, then exile a card from your hand. If all cards exiled with this creature share a card type, you gain 2 life.",
        ),
        &[
            (
                "Exile",
                "DB$ ChangeZone | Origin$ Hand | Destination$ Exile | SubAbility$ Gain",
            ),
            (
                "Gain",
                "DB$ GainLife | LifeAmount$ 2 | ConditionCheckSVar$ X | ConditionSVarCompare$ EQY",
            ),
            ("X", "ExiledWith$SharesCardTypes"),
            ("Y", "ExiledWith$Amount"),
        ],
    );
    assert_reads(
        &shared,
        &[
            "min: 1, max: Amount::Fixed(1), movement: ChooseMove::Exile, then: &[] }], then: &[Effect::LinkRemembered] }",
            "Condition::Any(&[Condition::Not(&Condition::AmountAtLeast(Amount::CountOf { filter: &Filter::Not(&Filter::HasType(TypeSet::ARTIFACT)), zone: ZoneSel::LinkedExile }, 1))",
        ],
    );
    assert_refused_without(
        &shared,
        &[("ConditionSVarCompare$ EQY", "ConditionSVarCompare$ GEY")],
    );
}

/// The three searches of a script for one name.
fn searches(whose: &str, kind: &str, more: &str, last: &str) -> Vec<(&'static str, String)> {
    let step = |origin: &str, more: &str| {
        format!(
            "DB$ ChangeZone | Origin$ {origin} | Destination$ Exile | DefinedPlayer$ {whose} | ChangeType$ {kind} | ChangeNum$ All{origin} | Chooser$ You{more}"
        )
    };
    let count = |zone: &str| format!("{whose}$CardsIn{zone}");
    vec![
        (
            "Yard",
            step("Graveyard", " | Hidden$ True | SubAbility$ Hold"),
        ),
        ("Hold", step("Hand", &format!("{more} | SubAbility$ Books"))),
        ("Books", step("Library", &format!(" | Shuffle$ True{last}"))),
        ("AllGraveyard", count("Graveyard")),
        ("AllHand", count("Hand")),
        ("AllLibrary", count("Library")),
    ]
}

fn borrowed<'a>(steps: &'a [(&'static str, String)]) -> Vec<(&'a str, &'a str)> {
    steps
        .iter()
        .map(|(name, body)| (*name, body.as_str()))
        .collect()
}

#[test]
fn the_other_copies_of_a_card_are_exiled() {
    let steps = searches("TargetedController", "TargetedCard.sameName", "", "");
    let gone = with(
        &enters(
            "DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Artifact | SubAbility$ Yard",
            "When this creature enters, exile target artifact. Search its controller's graveyard, hand, and library for any number of cards with the same name as that artifact and exile them. Then that player shuffles.",
        ),
        &borrowed(&steps),
    );
    assert_reads(
        &gone,
        &[
            "Effect::NameOf { card: TargetSpec::Object(",
            "Effect::exile(",
            "Effect::ExileNamed { whose: PlayerRel::ControllerOfTarget, most: None, all: false, from_hand: false }",
        ],
    );
    assert_refused_without(
        &gone,
        &[
            (
                "Search its controller's graveyard",
                "Search its owner's hand, graveyard",
            ),
            ("Shuffle$ True", "Shuffle$ False"),
        ],
    );

    let steps = searches(
        "TargetedController",
        "TargetedCard.sameName",
        " | RememberChanged$ True",
        " | SubAbility$ Cards",
    );
    let mut svars = borrowed(&steps);
    svars.extend([
        (
            "Cards",
            "DB$ Draw | Defined$ TargetedController | NumCards$ X | SubAbility$ Done",
        ),
        ("X", "Count$RememberedSize"),
        DONE,
    ]);
    let paid = with(
        &enters(
            "DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Artifact | SubAbility$ Yard",
            "When this creature enters, exile target artifact. Search its controller's graveyard, hand, and library for any number of cards with the same name as that artifact and exile them. That player shuffles, then draws a card for each card exiled from their hand this way.",
        ),
        &svars,
    );
    assert_reads(
        &paid,
        &[
            "Effect::CaptureAffected { first: &[Effect::ExileNamed { whose: PlayerRel::ControllerOfTarget, most: None, all: false, from_hand: true }], then: &[Effect::DrawCardsFor { who: PlayerRel::ControllerOfTarget, amount: Amount::RememberedCount }] }",
        ],
    );
}

/// The same where the script remembers the land, and only with four card types
/// in the graveyard.
#[test]
fn the_name_is_the_one_it_had_and_a_condition_stands_around_the_search() {
    let steps = searches(
        "TargetedController",
        "Remembered.sameName",
        "",
        " | SubAbility$ Done",
    );
    let mut svars = borrowed(&steps);
    svars.push(DONE);
    let dust = with(
        &spell(
            "ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Land.nonBasic | RememberChanged$ True | SubAbility$ Yard",
            "Exile target nonbasic land. Search its controller's graveyard, hand, and library for any number of cards with the same name as that land and exile them. Then that player shuffles.",
        ),
        &svars,
    );
    assert_reads(
        &dust,
        &[
            "&[Effect::NameOf { card: TargetSpec::Object(",
            "Effect::ExileNamed { whose: PlayerRel::ControllerOfTarget, most: None, all: false, from_hand: false }",
        ],
    );

    let steps: Vec<_> = searches("TargetedController", "TargetedCard.sameName", "", "")
        .into_iter()
        .map(|(name, step)| {
            let gated = "DB$ ChangeZone | Condition$ Delirium |";
            (name, step.replace("DB$ ChangeZone |", gated))
        })
        .collect();
    let surgery = with(
        &spell(
            "Counter | TargetType$ Spell | ValidTgts$ Sorcery | SubAbility$ Yard",
            "Counter target sorcery spell. Delirium — If there are four or more card types among cards in your graveyard, search the graveyard, hand, and library of that spell's controller for any number of cards with the same name as that spell, exile those cards, then that player shuffles.",
        ),
        &borrowed(&steps),
    );
    assert_reads(
        &surgery,
        &[
            "Effect::NameOf { card: ",
            "Effect::IfCondition { condition: Condition::GraveyardTypesAtLeast(4), then: &[Effect::ExileNamed { whose: PlayerRel::ControllerOfTarget,",
        ],
    );
}

/// "If the exiled card is a Wizard card": a token that was exiled is no card
/// (CR 111.6).
#[test]
fn a_token_that_was_exiled_names_nothing() {
    let steps: Vec<_> = searches(
        "TargetedController",
        "Remembered.sameName",
        "",
        " | SubAbility$ Done",
    )
    .into_iter()
    .map(|(name, step)| {
        let gated = "DB$ ChangeZone | ConditionDefined$ Remembered | ConditionPresent$ Wizard | ConditionCompare$ GE1 |";
        (name, step.replacen("DB$ ChangeZone |", gated, 1))
    })
    .collect();
    let mut svars = borrowed(&steps);
    svars.push(DONE);
    let source = with(
        &spell(
            "ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Enchantment | RememberChanged$ True | SubAbility$ Yard",
            "Exile target enchantment. If the exiled card is a Wizard card, search its controller's graveyard, hand, and library for any number of cards with the same name as that card and exile them. Then that player shuffles.",
        ),
        &svars,
    );
    assert_reads(
        &source,
        &[
            "Filter::And(&[Filter::Not(&Filter::IsToken), Filter::HasSubtype(",
            "effects: &[Effect::NameOfRemembered, Effect::ExileNamed {",
        ],
    );
}

#[test]
fn a_card_chosen_from_a_hand_names_the_others() {
    let steps = searches("Targeted", "Remembered.sameName", "", " | SubAbility$ Done");
    let mut svars = borrowed(&steps);
    svars.extend([
        (
            "Choose",
            "DB$ ChooseCard | Mandatory$ True | Choices$ Card.nonLand+TargetedPlayerCtrl+inZoneHand | ChoiceZone$ Hand | SubAbility$ Yard | RememberChosen$ True",
        ),
        DONE,
    ]);
    assert_reads(
        &with(
            &enters(
                "DB$ RevealHand | ValidTgts$ Player | SubAbility$ Choose",
                "When this creature enters, target player reveals their hand, then you choose a nonland card from it. Search that player's graveyard, hand, and library for all cards with the same name as the chosen card and exile them. Then that player shuffles.",
            ),
            &svars,
        ),
        &[
            "movement: ChooseMove::None, then: &[] }",
            "then: &[Effect::NameOfRemembered, Effect::ExileNamed { whose: PlayerRel::Chosen, most: None, all: true, from_hand: false }] }",
        ],
    );
}

#[test]
fn up_to_four_cards_of_a_chosen_name_are_exiled() {
    let source = with(
        &enters(
            "DB$ NameCard | Defined$ You | SubAbility$ Hunt",
            "When this creature enters, choose a card name. Search target opponent's graveyard, hand, and library for up to four cards with that name and exile them. Then that player shuffles.",
        ),
        &[(
            "Hunt",
            "DB$ ChangeZone | ValidTgts$ Opponent | ChangeType$ Card.NamedCard | Origin$ Graveyard,Hand,Library | DefinedPlayer$ Targeted | Chooser$ You | Destination$ Exile | ChangeNum$ 4 | Hidden$ True",
        )],
    );
    assert_reads(
        &source,
        &[
            "Effect::ChooseCardName {",
            "Effect::ExileNamed { whose: PlayerRel::Chosen, most: Some(4), all: false, from_hand: false }",
        ],
    );
    assert_refused_without(&source, &[("ChangeNum$ 4", "ChangeNum$ 3")]);
}

#[test]
fn a_creature_has_to_attack_the_player_that_was_hit() {
    let source = "Name:Raider\nManaCost:2 B\nTypes:Creature Rogue\nPT:2/2\nT:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ Push\nSVar:Push:DB$ Effect | ValidTgts$ Creature | StaticAbilities$ Must | RememberObjects$ Targeted & TriggeredTarget | ExileOnMoved$ Battlefield | Duration$ UntilYourNextTurn\nSVar:Must:Mode$ MustAttack | ValidCreature$ Creature.IsRemembered | MustAttack$ Player.IsRemembered\nOracle:Whenever this creature deals combat damage to a player, until your next turn, target creature attacks that player each combat if able.";
    assert_reads(
        source,
        &[
            "modifier: Modifier::MustAttackPlayer(PlayerRel::DamagedPlayer), duration: Duration::UntilYourNextTurn }",
        ],
    );
}

#[test]
fn one_creature_of_each_opponent_keeps_an_ability_with_its_counter() {
    let source = with(
        &enters(
            "DB$ PutCounter | ValidTgts$ Creature.OppCtrl+counters_EQ0_ODOR | TargetMin$ 0 | TargetMax$ Each | TargetsForEachPlayer$ True | CounterType$ ODOR | CounterNum$ 1 | SubAbility$ Reek",
            "When this creature enters, for each opponent, put an odor counter on up to one target creature that player controls without an odor counter on it. Each of those creatures has \"At the beginning of your upkeep, you lose 2 life\" for as long as it has an odor counter on it.",
        ),
        &[
            ("Each", "PlayerCountOpponents$Amount"),
            (
                "Reek",
                "DB$ Effect | RememberObjects$ Targeted | StaticAbilities$ Smells | ForgetOnMoved$ Battlefield | ForgetCounter$ ODOR | Duration$ Permanent",
            ),
            (
                "Smells",
                "Mode$ Continuous | Affected$ Card.IsRemembered | AddTrigger$ Upkeep",
            ),
            (
                "Upkeep",
                "Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Lose",
            ),
            ("Lose", "DB$ LoseLife | Defined$ You | LifeAmount$ 2"),
        ],
    );
    assert_reads(
        &source,
        &[
            "TargetSpec::ObjectOfEachOpponent(",
            "Effect::AddCounter { kind: counters::ODOR, amount: Amount::Fixed(1) }",
            "Effect::ModifyTargets {",
            "duration: Duration::WhileCounterRemains(counters::ODOR)",
        ],
    );
}

#[test]
fn a_land_gives_more_until_the_card_is_cast() {
    let source = "Name:Doom\nManaCost:9\nTypes:Creature Eldrazi\nPT:9/9\nA:AB$ Effect | Cost$ 2 ExileFromHand<1/CARDNAME> | ActivationZone$ Hand | ValidTgts$ Land | RememberObjects$ Targeted & Self | StaticAbilities$ Gives,Plays | Triggers$ Cast | ImprintCards$ Self | Duration$ Permanent | ForgetOnMoved$ Exile\nSVar:Gives:Mode$ Continuous | AffectedZone$ Battlefield | Affected$ Card.IsRemembered+!IsImprinted | AddAbility$ Mana\nSVar:Mana:AB$ Mana | Cost$ T | Produced$ C | Amount$ 2\nSVar:Plays:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsImprinted+IsRemembered | AffectedZone$ Exile | Secondary$ True\nSVar:Cast:Mode$ SpellCast | ValidCard$ Card.IsImprinted+IsRemembered+wasCastFromExile | Execute$ Ends | Static$ True\nSVar:Ends:DB$ ChangeZone | Origin$ Command | Destination$ Exile | Defined$ Self\nOracle:{2}, Exile this card from your hand: Target land gains \"{T}: Add {C}{C}\" until this card is cast from exile. You may cast this card for as long as it remains exiled.";
    assert_reads(
        source,
        &[
            "duration: Duration::UntilCastFromExile }",
            "Modifier::ZonePlayGrant(ZonePlayGrant::exiled()), duration: Duration::Indefinitely }",
            "zone = ActivationZone::Hand",
        ],
    );
    assert_refused_without(
        source,
        &[
            ("+wasCastFromExile", ""),
            ("Duration$ Permanent", "Duration$ UntilYourNextTurn"),
            (" until this card is cast from exile", ""),
        ],
    );
}

#[test]
fn a_card_of_a_hand_is_held_while_the_creature_is_there() {
    let looks = "Name:Moth\nManaCost:1 B\nTypes:Creature Bat\nPT:1/1\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Hold | TriggerDescription$ Hold.\nSVar:Hold:DB$ ChangeZone | Origin$ Hand | Destination$ Exile | ValidTgts$ Opponent | Chooser$ You | ChangeType$ Card.nonLand | ChangeNum$ 1 | IsCurse$ True | Duration$ UntilHostLeavesPlay\nOracle:When Moth enters, look at target opponent's hand. You may exile a nonland card from it until Moth leaves the battlefield.";
    assert_reads(
        looks,
        &[
            "Effect::LookAtChosenHand, Effect::IfCondition { condition: Condition::SourceInZone(ZoneRef::Battlefield)",
            "zone: ChooseZone::Hand(PlayerRel::Chosen), filter: &Filter::NONLAND, min: 0",
            "then: &[Effect::HoldRemembered(ZoneRef::Hand)]",
        ],
    );
    let must = looks.replace(
        "You may exile a nonland card from it until",
        "You choose a nonland card from it. Exile that card until",
    );
    assert_reads(&must, &["min: 1, max: Amount::Fixed(1)"]);
    let each = "Name:Moth\nManaCost:1 B\nTypes:Creature Bat\nPT:1/1\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Hold | TriggerDescription$ Hold.\nSVar:Hold:DB$ ChangeZone | Origin$ Hand | Destination$ Exile | ChangeType$ Card | DefinedPlayer$ Opponent | Mandatory$ True | Hidden$ True | Duration$ UntilHostLeavesPlay\nOracle:When Moth enters, each opponent exiles a card from their hand until Moth leaves the battlefield.";
    assert_reads(
        each,
        &[
            "Effect::CaptureAffected { first: &[Effect::RepeatEach { domain: RepeatDomain::EachOpponent",
            "chooser: PlayerRel::EventPlayer, zone: ChooseZone::Hand(PlayerRel::EventPlayer)",
            "movement: ChooseMove::None, not_chosen_movement: ChooseMove::None",
            "then: &[Effect::MoveRemembered(ChooseMove::Exile), Effect::HoldRemembered(ZoneRef::Hand)]",
        ],
    );
    assert_refused_without(each, &[(" until Moth leaves the battlefield", "")]);
}

#[test]
fn the_enchanted_creature_goes_into_a_library() {
    let source = "Name:Undertow\nManaCost:2 U\nTypes:Enchantment Aura\nK:Enchant:Creature\nA:AB$ ChangeZone | Cost$ 2 U U | Origin$ Battlefield | Destination$ Library | Shuffle$ True | Defined$ Enchanted\nOracle:Enchant creature\\n{2}{U}{U}: Shuffle enchanted creature into its owner's library.";
    assert_reads(
        source,
        &[
            "card: TargetSpec::Object(&Filter::AttachedToBySource), departed: false, place: LibraryPlace::Shuffled",
        ],
    );
    assert_refused_without(source, &[(" | Shuffle$ True", "")]);
    let third = source
        .replace("Shuffle$ True", "LibraryPosition$ 2")
        .replace(
            "Shuffle enchanted creature into its owner's library",
            "Put enchanted creature into its owner's library third from the top",
        );
    assert_reads(&third, &["place: LibraryPlace::Beneath(2)"]);
}

#[test]
fn a_card_looked_at_is_exiled_face_down_to_be_played() {
    let source = "Name:Masks\nManaCost:2 B\nTypes:Creature Goblin\nPT:2/2\nT:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ Take | TriggerDescription$ Take.\nSVar:Take:DB$ Dig | DigNum$ 1 | Defined$ TriggeredTarget | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True | WithMayLook$ True | RememberChanged$ True | SubAbility$ May\nSVar:May:DB$ Effect | StaticAbilities$ Play | Duration$ Permanent | RememberObjects$ Remembered | ForgetOnMoved$ Exile | SubAbility$ Done\nSVar:Play:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile\nSVar:Done:DB$ Cleanup | ClearRemembered$ True\nOracle:Whenever Masks deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled.";
    assert_reads(
        source,
        &[
            "Effect::ExileTopFaceDown { who: PlayerRel::DamagedPlayer, count: Amount::Fixed(1)",
            "ExilePermission::play(PlayWindow::WhileExiled)",
        ],
    );
    assert_refused_without(source, &[(" | WithMayLook$ True", "")]);
    // The card says which mana it is, and the script does not.
    let words = |kind: &str| {
        source
            .replace("MayPlay$ True", "MayPlay$ True | MayPlayIgnoreType$ True")
            .replace(
                "remains exiled.",
                &format!(
                    "remains exiled, and you may spend mana as though it were mana of any {kind} to cast that spell."
                ),
            )
    };
    assert_reads(&words("type"), &[".spend_mana_as_any_type()"]);
    assert_reads(&words("color"), &[".spend_mana_as_any_color()"]);
}

#[test]
fn a_card_is_milled_as_a_price() {
    let source = "Name:Mill\nManaCost:2\nTypes:Artifact Creature Construct\nPT:0/1\nA:AB$ Mana | Cost$ T Mill<1> | Produced$ C\nOracle:{T}, Mill a card: Add {C}.";
    assert_reads(
        source,
        &["Mill(1)", "Effect::mana(ManaColor::Colorless, 1)"],
    );
    assert_refused_without(source, &[("Mill<1>", "Mill<X>")]);
}

#[test]
fn an_offer_to_search_is_answered_by_one_more_search() {
    let source = with(
        &spell(
            "ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.YouCtrl | ChangeNum$ 1 | Hidden$ True | NoShuffle$ True | SubAbility$ They",
            "Search your library for a land card and put it onto the battlefield. Each opponent may search their library for a land card and put it onto the battlefield. For each opponent who searches a library this way, search your library for a land card and put it onto the battlefield. Then each player who searched a library this way shuffles.",
        ),
        &[
            (
                "They",
                "DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land | DefinedPlayer$ Opponent | RememberSearcher$ True | Optional$ True | ChangeNum$ 1 | Hidden$ True | SubAbility$ Again",
            ),
            (
                "Again",
                "DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.YouCtrl | ChangeNum$ Count$RememberedSize | Hidden$ True | Shuffle$ True | SubAbility$ Done",
            ),
            DONE,
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::SearchLibraryBeforeShuffle { filter: &Filter::LAND,",
            "first: &[Effect::AskPlayers { players: PlayerRel::EachOpponent, needs: AskNeeds::Search }]",
            "count: Amount::Players(PlayerRel::RememberedPlayer), find: &Find::BATTLEFIELD",
            "otherwise: &[Effect::ShuffleLibrary { who: PlayerRel::You }]",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("RememberSearcher$ True | ", ""),
            ("Count$RememberedSize", "2"),
            (
                "Then each player who searched a library this way shuffles",
                "Then shuffle",
            ),
        ],
    );
}

#[test]
fn a_searched_card_enters_with_counters_and_is_spoken_of() {
    let quest = with(
        &spell(
            "ChangeZone | Origin$ Library | OriginAlternative$ Graveyard | Destination$ Battlefield | ChangeType$ Creature.Artifact+YouOwn+cmcLEX | ChangeNum$ 1 | WithCountersType$ P1P1 | WithCountersAmount$ X | RememberChanged$ True | SubAbility$ Hurry",
            "Search your library and/or graveyard for an artifact creature card with mana value X or less and put it onto the battlefield with X additional +1/+1 counters. If X is 4 or greater, it gains haste until end of turn. If you search your library this way, shuffle.",
        )
        .replacen("ManaCost:2 U", "ManaCost:X U", 1),
        &[
            (
                "Hurry",
                "DB$ Pump | Defined$ Remembered | KW$ Haste | ConditionCheckSVar$ X | ConditionSVarCompare$ GE4 | SubAbility$ Done",
            ),
            ("X", "Count$xPaid"),
            DONE,
        ],
    );
    assert_reads(
        &quest,
        &[
            "Effect::CaptureAffected { first: &[Effect::EntersWith { filter: &Filter::Any, kind: CounterKind::P1P1, amount: Amount::X, effects: &[Effect::SearchLibraryOrGraveyard {",
            "condition: Condition::XAtLeast(4)",
            "filter: &Filter::IsRemembered",
            "keywords: KeywordSet::HASTE",
        ],
    );
}

#[test]
fn a_permission_that_names_its_cards_twice_is_read_once() {
    let wiccan = "Name:Seer\nManaCost:3 R\nTypes:Creature Wizard\nPT:3/3\nT:Mode$ SpellCast | ValidCard$ Card.nonCreature | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ Out\nSVar:Out:DB$ Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Let\nSVar:Let:DB$ Effect | StaticAbilities$ May | RememberObjects$ Remembered | ForgetOnMoved$ Exile | Duration$ UntilYourNextEndStep | Affected$ Card.IsRemembered | AffectedZone$ Exile | SubAbility$ Done\nSVar:May:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile\nSVar:Done:DB$ Cleanup | ClearRemembered$ True\nOracle:Whenever you cast a noncreature spell, exile the top card of your library. Until your next end step, you may play that card.";
    assert_reads(
        wiccan,
        &[
            "Effect::ExileTopToPlay { who: PlayerRel::You, play: ExilePlay { count: 1, window: PlayWindow::UntilYourNextEndStep,",
        ],
    );
    assert_refused_without(
        wiccan,
        &[(
            "| Affected$ Card.IsRemembered | AffectedZone$ Exile | SubAbility",
            "| Affected$ Creature.IsRemembered | AffectedZone$ Exile | SubAbility",
        )],
    );
}

/// An instant can be a Goblin and is no permanent card: the word is on the
/// card and not in the script.
#[test]
fn a_permanent_card_of_a_type_is_no_instant() {
    let source = |valid: &str, oracle: &str| {
        spell(
            &format!(
                "ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ {valid} | ChangeNum$ 1"
            ),
            oracle,
        )
    };
    let any = "Search your library for a Goblin card, put it onto the battlefield, then shuffle.";
    let permanent = any.replace("Goblin card", "Goblin permanent card");
    assert_reads(
        &source("Goblin", any),
        &["static SEARCH1: Filter = Filter::HasSubtype(subtypes::creature::GOBLIN);"],
    );
    for valid in ["Goblin", "Goblin.YouCtrl", "Permanent.Goblin"] {
        assert_reads(
            &source(valid, &permanent),
            &[
                "Filter::HasType(TypeSet::ARTIFACT.union(TypeSet::BATTLE)",
                "Filter::HasSubtype(subtypes::creature::GOBLIN)",
            ],
        );
    }
}
