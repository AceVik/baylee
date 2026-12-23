//! Invented scripts for the top of a library: what the cards shown, milled
//! or exiled are good for, and who decides where they go.
use super::*;

/// The statics and abilities of a card that must read.
fn text(script: &str) -> String {
    let card = read_with_tokens(script);
    format!("{}\n{}", card.statics, card.abilities.join("\n"))
}

fn assert_reads(script: &str, parts: &[&str]) {
    let got = text(script);
    for part in parts {
        assert!(got.contains(part), "{part} is missing from {got}");
    }
}

fn assert_refused_without(script: &str, swaps: &[(&str, &str)]) {
    for (from, to) in swaps {
        assert!(script.contains(from), "{from} is not in the script");
        assert!(
            refused_with_tokens(&script.replace(from, to)),
            "{from} -> {to} reads"
        );
    }
}

fn card(types: &str, lines: &str, oracle: &str) -> String {
    format!("Name:Stacker\nManaCost:2 U\nTypes:{types}\n{lines}\nOracle:{oracle}")
}

const FORGET: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn tokens_for_what_an_exiled_card_costs() {
    let source = card(
        "Sorcery",
        &format!(
            "A:SP$ Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | Reveal$ True | SubAbility$ Make\n\
             SVar:Make:DB$ Token | TokenAmount$ Z | TokenScript$ r_1_1_goblin | SubAbility$ Forget\n{FORGET}\nSVar:Z:Remembered$CardManaCost"
        ),
        "Exile the top card of your library. Create a number of tokens equal to that card's mana value.",
    );
    assert_reads(
        &source,
        &[
            "Effect::CaptureAffected { first: &[Effect::ExileTop { who: PlayerRel::You, count: Amount::Fixed(1) }]",
            "amount: Amount::RememberedManaValue",
        ],
    );
}

#[test]
fn tokens_for_the_cards_not_taken() {
    let source = card(
        "Sorcery",
        &format!(
            "A:SP$ Dig | DigNum$ 5 | Reveal$ True | ChangeNum$ Any | ChangeValid$ Artifact | DestinationZone2$ Graveyard | RememberRevealed$ True | SubAbility$ Make\n\
             SVar:Make:DB$ Token | TokenAmount$ X | TokenScript$ r_1_1_goblin | TokenOwner$ You | SubAbility$ Forget\n{FORGET}\nSVar:X:Count$ValidGraveyard Card.IsRemembered"
        ),
        "Reveal the top five cards of your library. Put any number of artifact cards from among them into your hand and the rest into your graveyard. Create a token for each card put into your graveyard this way.",
    );
    assert_reads(
        &source,
        &[
            "rest: PeekRestDest::Graveyard",
            "amount: Amount::ThisWay(ThisWay::Milled(&Filter::Any))",
        ],
    );
    assert_refused_without(
        &source,
        &[(
            "Count$ValidGraveyard Card.IsRemembered",
            "Count$ValidHand Card.IsRemembered",
        )],
    );
}

#[test]
fn nothing_taken_draws_a_card() {
    let source = card(
        "Artifact",
        "A:AB$ Dig | Cost$ 1 T Sac<1/CARDNAME> | DigNum$ 4 | Reveal$ True | ChangeNum$ 1 | RememberChanged$ True | ChangeValid$ Artifact | RestRandomOrder$ True | SubAbility$ Draw\n\
         SVar:Draw:DB$ Draw | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0",
        "{1}, {T}, Sacrifice Stacker: Reveal the top four cards of your library. Put an artifact card from among them into your hand and the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way, draw a card.",
    );
    assert_reads(
        &source,
        &[
            "min_pick: 1, max_pick: 1, picked: PeekPickDest::Hand",
            "filter: &Filter::IsRemembered, zone: ZoneSel::HandYou }, 1), then: &[], otherwise: &[Effect::draw(1)]",
        ],
    );
    assert_refused_without(
        &source,
        &[("ConditionCompare$ EQ0", "ConditionCompare$ GE1")],
    );
}

#[test]
fn a_card_shown_is_worth_something() {
    let maybe = card(
        "Enchantment",
        &format!(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Peek\n\
             SVar:Peek:DB$ PeekAndReveal | PeekAmount$ 1 | RevealValid$ Artifact | RevealOptional$ True | RememberRevealed$ True | SubAbility$ Gain\n\
             SVar:Gain:DB$ GainLife | LifeAmount$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1 | SubAbility$ Draw\n\
             SVar:Draw:DB$ Draw | SubAbility$ Forget\n{FORGET}"
        ),
        "At the beginning of your upkeep, look at the top card of your library. You may reveal it if it's an artifact card. You gain 2 life if you revealed it this way. Then draw a card.",
    );
    assert_reads(
        &maybe,
        &[
            "reveal_all: false, reveal_chosen: true",
            "min_pick: 0, max_pick: 1, picked: PeekPickDest::StayOnTop, rest: PeekRestDest::StayInOrder, if_picked: &[Effect::gain_life(2)",
            "}, Effect::draw(1)",
        ],
    );
    let always = card(
        "Sorcery",
        "A:SP$ Scry | ScryNum$ 2 | SubAbility$ Peek\n\
         SVar:Peek:DB$ PeekAndReveal | SubAbility$ Draw\n\
         SVar:Draw:DB$ Draw | NumCards$ X | NumCardsDesc$ that many\nSVar:X:Count$TopOfLibraryCMC",
        "Scry 2, then reveal the top card of your library. Draw cards equal to that card's mana value.",
    );
    assert_reads(
        &always,
        &[
            "Effect::RevealTop { player: PlayerRel::You, count: Amount::Fixed(1)",
            "then: &[Effect::DrawCards { amount: Amount::RememberedManaValue }]",
        ],
    );
}

#[test]
fn an_opponent_hands_them_over_or_not() {
    let source = card(
        "Sorcery",
        &format!(
            "A:SP$ PeekAndReveal | PeekAmount$ 4 | NoPeek$ True | SubAbility$ Ask | RememberRevealed$ True\n\
             SVar:Ask:DB$ GenericChoice | ValidTgts$ Opponent | Choices$ Yes,No | SubAbility$ Forget\n\
             SVar:Yes:DB$ ChangeZone | Defined$ Remembered | Origin$ Library | Destination$ Hand\n\
             SVar:No:DB$ Mill | Defined$ SourceController | NumCards$ X | SubAbility$ Draw\n\
             SVar:Draw:DB$ Draw | Defined$ SourceController | NumCards$ 6\n{FORGET}\nSVar:X:Count$RememberedSize"
        ),
        "Reveal the top four cards of your library. Target opponent may choose to put those cards into your hand. If they don't, put those cards into your graveyard and draw six cards.",
    );
    assert_reads(
        &source,
        &[
            "Effect::AskPlayers { players: PlayerRel::Chosen, hand: 0 }",
            "rest: PeekRestDest::Hand, if_picked: &[] }], otherwise: &[Effect::PeekAndReveal",
            "rest: PeekRestDest::Graveyard, if_picked: &[] }, Effect::draw(6)]",
        ],
    );
}

#[test]
fn each_opponent_leaves_you_a_card() {
    let source = card(
        "Sorcery",
        &format!(
            "A:SP$ PeekAndReveal | PeekAmount$ 7 | RevealValid$ Card | RememberRevealed$ True | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | RepeatPlayers$ Player.Opponent | StartingWith$ Opponent | RepeatSubAbility$ Pick | SubAbility$ Rest\n\
             SVar:Pick:DB$ ChooseCard | Mandatory$ True | ChoiceZone$ Library | Choices$ Card.nonCreature+IsRemembered | Defined$ Player.IsRemembered | ForgetChosen$ True | SubAbility$ Take\n\
             SVar:Take:DB$ ChangeZone | Origin$ Library | Destination$ Hand | Defined$ ChosenCard\n\
             SVar:Rest:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Library | Destination$ Library | LibraryPosition$ -1 | RandomOrder$ True | SubAbility$ Forget\n{FORGET}"
        ),
        "Reveal the top seven cards of your library. Each opponent chooses a different noncreature card from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order.",
    );
    assert_reads(
        &source,
        &[
            "Effect::ForEachPlayer { players: PlayerRel::EachOpponent, effects: &[Effect::ChooseCardEx { chooser: PlayerRel::EventPlayer, zone: ChooseZone::Remembered",
            "movement: ChooseMove::Hand",
            "not_chosen_movement: ChooseMove::BottomOfLibraryRandom",
        ],
    );
}

#[test]
fn a_card_of_theirs_comes_to_you() {
    let source = card(
        "Artifact",
        &format!(
            "A:AB$ PeekAndReveal | Cost$ X T | ValidTgts$ Opponent | PeekAmount$ X | NoPeek$ True | RememberRevealed$ True | SubAbility$ Pick\n\
             SVar:Pick:DB$ ChooseCard | Defined$ You | Amount$ 1 | Choices$ Artifact.cmcLEX+IsRemembered | ChoiceZone$ Library | SubAbility$ Move\n\
             SVar:Move:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | GainControl$ True | Defined$ ChosenCard | SubAbility$ Rest\n\
             SVar:Rest:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Library | Destination$ Library | LibraryPosition$ -1 | RandomOrder$ True | SubAbility$ Forget\n{FORGET}\nSVar:X:Count$xPaid"
        ),
        "{X}, {T}: Target opponent reveals the top X cards of their library. You may put an artifact card with mana value X or less from among them onto the battlefield under your control. That player puts the rest on the bottom of their library in a random order.",
    );
    assert_reads(
        &source.replace("You may put an", "You may put a single"),
        &[
            "Effect::RevealTop { player: PlayerRel::Chosen, count: Amount::X",
            "chooser: PlayerRel::You, zone: ChooseZone::Remembered",
            "min: 0, max: Amount::Fixed(1)",
            "movement: ChooseMove::Battlefield { tapped: false }",
        ],
    );
}

#[test]
fn an_exiled_card_is_cast_or_else() {
    let source = card(
        "Sorcery",
        &format!(
            "A:SP$ Dig | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | Imprint$ True | SubAbility$ Cast\n\
             SVar:Cast:DB$ Play | Valid$ Card.IsImprinted | ValidSA$ Spell | ValidZone$ Exile | Controller$ You | Optional$ True | Amount$ All | RememberPlayed$ True | SubAbility$ Miss\n\
             SVar:Miss:DB$ GainLife | LifeAmount$ 3 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0 | SubAbility$ Forget\n{FORGET}"
        ),
        "Exile the top card of your library. You may cast that card. If you don't, you gain 3 life.",
    );
    assert_reads(
        &source,
        &[
            "cost: PlayCostMode::Normal, cast_only: true",
            "Condition::RememberedMatches(&Filter::InZone(ZoneRef::Stack)), then: &[], otherwise: &[Effect::gain_life(3)",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ConditionCompare$ EQ0", "ConditionCompare$ GE1"),
            (" | RememberPlayed$ True", ""),
        ],
    );
    let burned = card(
        "Sorcery",
        &format!(
            "A:SP$ TargetOnly | ValidTgts$ Creature | SubAbility$ Exile\n\
             SVar:Exile:DB$ Dig | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | Reveal$ True | SubAbility$ Pick\n\
             SVar:Pick:DB$ GenericChoice | Defined$ You | Choices$ Hit,Keep | SubAbility$ Forget\n\
             SVar:Hit:DB$ DealDamage | Defined$ ParentTarget | NumDmg$ X\n\
             SVar:Keep:DB$ Effect | RememberObjects$ RememberedCard | StaticAbilities$ May | ExileOnMoved$ Exile\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile\n{FORGET}\nSVar:X:Remembered$CardManaCost"
        ),
        "Choose target creature. Exile the top card of your library. You may have Stacker deal damage to that creature equal to the exiled card's mana value. If you don't, you may play that card until end of turn.",
    );
    assert_reads(
        &burned,
        &[
            "Effect::MayDoElse { then: &[Effect::DealDamage",
            "amount: Amount::RememberedManaValue",
            "otherwise: &[Effect::GrantRememberedExilePermission",
        ],
    );
}

#[test]
fn a_lesser_spell_is_free() {
    let source = card(
        "Creature Elf",
        &format!(
            "PT:2/3\nT:Mode$ SpellCast | ValidActivatingPlayer$ You | ValidCard$ Card | Execute$ Show | TriggerZones$ Battlefield\n\
             SVar:Show:DB$ PeekAndReveal | PeekAmount$ 1 | RevealValid$ Card | RememberRevealed$ True | SubAbility$ Cast\n\
             SVar:Cast:DB$ Play | Defined$ Remembered | ForgetRemembered$ True | WithoutManaCost$ True | ValidSA$ Spell | Optional$ True | ConditionDefined$ Remembered | ConditionPresent$ Card.nonLand | ConditionCompare$ EQ1 | ConditionCheckSVar$ X | ConditionSVarCompare$ GTY | SubAbility$ Keep\n\
             SVar:Keep:DB$ ChangeZone | Defined$ Remembered | Origin$ Library | Destination$ Hand | NoShuffle$ True | ForgetChanged$ True | SubAbility$ Forget\n{FORGET}\n\
             SVar:X:TriggeredCard$CardManaCost\nSVar:Y:Remembered$CardManaCost"
        ),
        "Whenever you cast a spell, reveal the top card of your library. You may cast it without paying its mana cost if it's a spell with lesser mana value. If you don't cast it, put it into your hand.",
    );
    assert_reads(
        &source,
        &[
            "Condition::AmountAtLeast(Amount::EventManaValue, 1), then: &[Effect::Play",
            "PlayCostMode::WithoutPayingIfManaValueWithin(&Amount::SaturatingSub { base: &Amount::EventManaValue, subtract: 1 })",
            "not_chosen_movement: ChooseMove::Hand",
        ],
    );
    assert_refused_without(
        &source,
        &[("ConditionSVarCompare$ GTY", "ConditionSVarCompare$ GEY")],
    );
}

#[test]
fn a_milled_card_comes_back_unless_they_pay() {
    let source = card(
        "Creature Snake",
        &format!(
            "PT:2/4\nA:AB$ RepeatEach | Cost$ 1 T | RepeatPlayers$ Opponent | RepeatSubAbility$ Mill\n\
             SVar:Mill:DB$ Mill | Imprint$ True | SubAbility$ Back\n\
             SVar:Back:DB$ ChangeZone | Defined$ Imprinted | Origin$ Graveyard | Destination$ Hand | UnlessCost$ PayLife<2> | UnlessPayer$ Remembered | SubAbility$ Forget\n{FORGET}"
        ),
        "{1}, {T}: For each opponent, you mill a card, then return that card from your graveyard to your hand unless that player pays 2 life.",
    );
    assert_reads(
        &source,
        &[
            "Effect::ForEachPlayer { players: PlayerRel::EachOpponent, effects: &[Effect::CaptureAffected { first: &[Effect::Mill { amount: Amount::Fixed(1), target: PlayerRel::You }]",
            "Effect::PlayerMayPayLifeOr { player: PlayerRel::EventPlayer, life: Amount::Fixed(2)",
        ],
    );
}

#[test]
fn as_often_as_you_like_up_to_a_total() {
    let source = card(
        "Sorcery",
        &format!(
            "A:SP$ Shuffle | SubAbility$ Ask\n\
             SVar:Ask:DB$ GenericChoice | Choices$ Again,Cast | Defined$ You\n\
             SVar:Again:DB$ Repeat | RepeatSubAbility$ One | RepeatOptional$ True | SubAbility$ Cast\n\
             SVar:One:DB$ Dig | DigNum$ 1 | Reveal$ True | ChangeNum$ All | ChangeValid$ Card | DestinationZone$ Exile | RememberChanged$ True\n\
             SVar:Cast:DB$ Play | Defined$ Remembered | ValidSA$ Spell | Amount$ All | WithoutManaCost$ True | Optional$ True | ConditionCheckSVar$ X | ConditionSVarCompare$ LE9 | SubAbility$ Forget\n{FORGET}\nSVar:X:Remembered$CardManaCost"
        ),
        "Shuffle your library. As many times as you choose, you may exile the top card of your library. If the total mana value of the cards exiled this way is 9 or less, you may cast any number of spells from among those cards without paying their mana costs.",
    );
    assert_reads(
        &source,
        &[
            "optional: true, optional_before_first: true",
            "left: &Amount::RememberedManaValue, op: AmountCmp::AtMost, right: &Amount::Fixed(9)",
            "count: PlayCount::All",
        ],
    );
}

#[test]
fn two_players_pay_for_each_other() {
    let source = card(
        "Creature Wizard",
        &format!(
            "PT:1/3\nT:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | Execute$ Show | TriggerZones$ Battlefield\n\
             SVar:Show:DB$ PeekAndReveal | NoPeek$ True | ValidTgts$ Opponent | Defined$ TargetedAndYou | RememberRevealed$ True | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | RepeatPlayers$ TargetedAndYou | RepeatSubAbility$ Lose | SubAbility$ Take\n\
             SVar:Lose:DB$ LoseLife | Defined$ Player.IsRemembered | LifeAmount$ X\n\
             SVar:Take:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Library | Destination$ Hand | SubAbility$ Forget\n{FORGET}\n\
             SVar:X:Count$ValidLibrary Card.IsRemembered+RememberedPlayerDontCtrl$SumCMC"
        ),
        "At the beginning of your upkeep, you and target opponent each reveal the top card of your library. You each lose life equal to the mana value of the card revealed by the other player. You each put the card you revealed into your hand.",
    );
    assert_reads(
        &source,
        &[
            "Effect::LoseLife { amount: Amount::ThisWayBy { what: ThisWay::RevealedManaValue, who: PlayerRel::Chosen }, target: PlayerRel::You }",
            "who: PlayerRel::You }, target: PlayerRel::Chosen }",
            "not_chosen_movement: ChooseMove::Hand",
        ],
    );
}

#[test]
fn they_go_down_or_you_draw() {
    let source = card(
        "Sorcery",
        "A:SP$ PeekAndReveal | PeekAmount$ 2 | NoReveal$ True | SubAbility$ Ask\n\
         SVar:Ask:DB$ GenericChoice | Choices$ Down,Draw | Defined$ You\n\
         SVar:Down:DB$ Dig | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Library | LibraryPosition$ -1 | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ 5\n\
         SVar:Draw:DB$ Draw | NumCards$ 2",
        "Look at the top two cards of your library. You may put those cards on the bottom of your library in any order. If you do, you gain 5 life. Otherwise, draw two cards.",
    );
    assert_reads(
        &source,
        &[
            "Effect::MayDoElse { then: &[Effect::PeekAndReveal",
            "rest: PeekRestDest::BottomOfLibrary { random: false }, if_picked: &[] }, Effect::gain_life(5)",
            "otherwise: &[Effect::draw(2)]",
        ],
    );
}
