//! Invented scripts for hands: names looked for in them, cards shown from
//! them, spells cast from them.
use super::*;

/// The statics and abilities of a card that must read.
fn text(script: &str) -> String {
    let card = read(script);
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
        assert!(refused(&script.replace(from, to)), "{from} -> {to} reads");
    }
}

fn card(types: &str, lines: &str, oracle: &str) -> String {
    format!("Name:Palmist\nManaCost:2 U\nTypes:{types}\n{lines}\nOracle:{oracle}")
}

#[test]
fn a_named_card_is_looked_for_at_random() {
    let source = card(
        "Artifact",
        "A:AB$ NameCard | Cost$ 2 T | Defined$ You | SubAbility$ Show\n\
         SVar:Show:DB$ Reveal | Random$ True | RememberRevealed$ True | Defined$ You | SubAbility$ Hit\n\
         SVar:Hit:DB$ GainLife | LifeAmount$ 4 | ConditionDefined$ Remembered | ConditionPresent$ Card.NamedCard | ConditionCompare$ EQ1 | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True | ClearNamedCard$ True",
        "{2}, {T}: Choose a card name, then reveal a card at random from your hand. If that card has the chosen name, you gain 4 life.",
    );
    assert_reads(
        &source,
        &[
            "Effect::ChooseCardName { player: PlayerRel::You, types: TypeSet::EMPTY",
            "Effect::RevealRandomFromHand { who: PlayerRel::You, count: Amount::Fixed(1) }",
            "Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Revealed(&Filter::NamedBySource)), 1), then: &[Effect::gain_life(4)",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ConditionCompare$ EQ1", "ConditionCompare$ EQ0"),
            ("ConditionPresent$ Card.NamedCard", "ConditionPresent$ Land"),
            ("Random$ True | ", "Random$ True | NumCards$ 2 | "),
        ],
    );
}

#[test]
fn a_named_card_is_looked_for_in_a_library() {
    let deeper = card(
        "Sorcery",
        "A:SP$ NameCard | Defined$ You | SubAbility$ Dig\n\
         SVar:Dig:DB$ DigUntil | ValidTgts$ Player | Valid$ Card.NamedCard | ValidDescription$ the named | IsCurse$ True | NoMoveFound$ True | FoundDestination$ Library | FoundLibraryPosition$ 0 | RevealedDestination$ Graveyard | NoneFoundDestination$ Library | NoneFoundLibraryPosition$ 0 | Shuffle$ True | ShuffleCondition$ NoneFound",
        "Choose a card name. Target player reveals cards from the top of their library until they find it.",
    );
    assert_reads(
        &deeper,
        &[
            "Amount::CountOf { filter: &Filter::NamedBySource, zone: ZoneSel::LibraryOf(PlayerRel::Chosen) }, 1), then: &[Effect::RevealUntilNamed { player: PlayerRel::Chosen, matched: SearchDest::TopOfLibrary, otherwise: SearchDest::Graveyard }]",
            "otherwise: &[Effect::RevealTop { player: PlayerRel::Chosen, count: Amount::LibrarySize(PlayerRel::Chosen)",
            "Effect::ShuffleLibrary { who: PlayerRel::Chosen }",
        ],
    );
    assert_refused_without(
        &deeper,
        &[
            (" | ShuffleCondition$ NoneFound", ""),
            (
                "RevealedDestination$ Graveyard",
                "RevealedDestination$ Exile",
            ),
        ],
    );
    let top = card(
        "Artifact",
        "A:AB$ NameCard | Cost$ 1 T | ValidTgts$ Player | SubAbility$ Dig\n\
         SVar:Dig:DB$ Dig | DigNum$ 1 | Defined$ Targeted | ChangeNum$ All | ChangeValid$ Card.NamedCard | DestinationZone2$ Graveyard | Reveal$ True | RememberChanged$ True | SubAbility$ Miss\n\
         SVar:Miss:DB$ LoseLife | LifeAmount$ 3 | Defined$ Targeted | ConditionDefined$ Remembered | ConditionPresent$ Card.NamedCard | ConditionCompare$ EQ0 | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True",
        "{1}, {T}: Target player chooses a card name, then reveals the top card of their library.",
    );
    assert_reads(
        &top,
        &[
            "Effect::ChooseCardName { player: PlayerRel::Chosen",
            "Effect::RevealTopByNameThen { player: PlayerRel::Chosen, matched: SearchDest::Hand, otherwise: SearchDest::Graveyard, otherwise_effects: &[Effect::LoseLife",
        ],
    );
    assert_refused_without(&top, &[("ConditionCompare$ EQ0", "ConditionCompare$ EQ1")]);
}

#[test]
fn a_card_drawn_is_shown() {
    let kept = card(
        "Creature Human",
        "PT:1/1\nA:AB$ Draw | Cost$ T | NumCards$ 1 | Reveal$ All | RememberDrawn$ True | SubAbility$ Drop\n\
         SVar:Drop:DB$ Discard | Mode$ Defined | Defined$ You | DefinedCards$ Remembered | ConditionDefined$ Remembered | ConditionPresent$ Card.nonCreature | ConditionCompare$ EQ1 | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True",
        "{T}: Draw a card and reveal it. If it isn't a creature card, discard it.",
    );
    assert_reads(&kept, &["Effect::DrawRevealDiscardUnless { keep: &"]);
    assert!(
        text(&kept).contains("CREATURE"),
        "only a creature card is kept: {}",
        text(&kept)
    );
    assert_refused_without(
        &kept,
        &[
            (
                "ConditionPresent$ Card.nonCreature",
                "ConditionPresent$ Creature",
            ),
            ("NumCards$ 1", "NumCards$ 2"),
        ],
    );
    let worth = card(
        "Creature Human",
        "PT:1/1\nA:AB$ Draw | Cost$ T | Reveal$ True | RememberDrawn$ True | SubAbility$ Pay\n\
         SVar:Pay:DB$ LoseLife | LifeAmount$ X | Defined$ You | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Remembered$CardManaCost",
        "{T}: Draw a card and reveal it. You lose life equal to its mana value.",
    );
    assert_reads(
        &worth,
        &[
            "Effect::CaptureAffected { first: &[Effect::DrawRevealDiscardUnless { keep: &Filter::Any }], then: &[Effect::LoseLife { amount: Amount::RememberedManaValue",
        ],
    );
}

#[test]
fn a_card_shown_names_the_next_one() {
    let twin = card(
        "Artifact",
        "A:AB$ Reveal | Cost$ 3 T | Defined$ You | RevealValid$ Artifact | RememberRevealed$ True | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Remembered.sameName | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True",
        "{3}, {T}: Reveal an artifact card in your hand. Search your library for a card with the same name as that card, reveal it, put it into your hand, then shuffle.",
    );
    assert_reads(
        &twin,
        &[
            "Effect::CaptureAffected { first: &[Effect::RevealFromHand { who: PlayerRel::You, filter: &",
            "min: 1, max: Amount::Fixed(1), if_revealed: &[] }]",
            "Filter::SharesNameWithRemembered",
        ],
    );
    let either = card(
        "Sorcery",
        "A:SP$ Reveal | RememberRevealed$ True | Defined$ You | SubAbility$ Find | ConditionCheckSVar$ X\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Remembered.sameName | ChangeNum$ 1 | ConditionCheckSVar$ X | SubAbility$ Any\n\
         SVar:Any:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Card | ChangeNum$ 1 | Mandatory$ True | ConditionCheckSVar$ X | ConditionSVarCompare$ LT1 | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Count$ValidHand Card.YouOwn",
        "Reveal a card from your hand. Search your library for its twin. Hellbent — If you have no cards in hand, instead search your library for a card.",
    );
    assert_reads(
        &either,
        &[
            "Effect::IfCondition { condition: Condition::HandSizeAtMost(0), then: &[Effect::SearchLibrary { filter: &Filter::Any",
            "otherwise: &[Effect::CaptureAffected { first: &[Effect::RevealFromHand",
        ],
    );
    assert_refused_without(
        &either,
        &[
            ("ConditionSVarCompare$ LT1", "ConditionSVarCompare$ LT2"),
            (
                "SVar:X:Count$ValidHand Card.YouOwn",
                "SVar:X:Count$ValidHand Land.YouOwn",
            ),
        ],
    );
}

#[test]
fn a_hand_is_looked_at_for_a_spell() {
    let source = card(
        "Creature Horror",
        "PT:3/3\nT:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ Look | TriggerZones$ Battlefield\n\
         SVar:Look:DB$ RevealHand | Defined$ TriggeredTarget | Look$ True | SubAbility$ Cast\n\
         SVar:Cast:DB$ Play | Valid$ Card.nonLand+OwnedBy TriggeredTarget | ValidZone$ Hand | ValidSA$ Spell | WithoutManaCost$ True | Optional$ True",
        "Whenever Palmist deals combat damage to a player, look at that player's hand. You may cast a spell from among those cards without paying its mana cost.",
    );
    assert_reads(
        &source,
        &[
            "Effect::ChoosePlayerFrom { among: PlayerRel::DamagedPlayer }, Effect::LookAtChosenHand, Effect::Play { source: PlaySource::Zone { zone: ZoneRef::Hand, owner: PlayerRel::Chosen }",
            "cost: PlayCostMode::WithoutPayingManaCost, cast_only: true",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("OwnedBy TriggeredTarget", "OwnedBy You"),
            ("ValidZone$ Hand", "ValidZone$ Graveyard"),
            (" | Optional$ True", ""),
        ],
    );
}

#[test]
fn hands_are_discarded_for_a_price() {
    let everyone = card(
        "Sorcery",
        "A:SP$ Discard | Mode$ Hand | Defined$ Player | Optional$ True | RememberDiscardingPlayers$ True | SubAbility$ Refill\n\
         SVar:Refill:DB$ Draw | Defined$ Remembered | NumCards$ 4 | SubAbility$ Burn\n\
         SVar:Burn:DB$ DamageAll | ValidPlayers$ Opponent.IsRemembered | NumDmg$ 3 | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True",
        "Each player may discard their hand and draw four cards. Then Palmist deals 3 damage to each opponent who discarded their hand this way.",
    );
    assert_reads(
        &everyone,
        &[
            "first: &[Effect::AskPlayers { players: PlayerRel::EachPlayer, hand: 0 }]",
            "Effect::DiscardHand { who: PlayerRel::RememberedPlayer }, Effect::DrawCardsFor { amount: Amount::Fixed(4), who: PlayerRel::RememberedPlayer }",
            "target: TargetSpec::Player(PlayerRel::RememberedOpponent), amount: Amount::Fixed(3)",
        ],
    );
    let countered = card(
        "Instant",
        "A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | UnlessCost$ Discard<1/Hand>",
        "Counter target spell unless its controller discards their hand.",
    );
    assert_reads(
        &countered,
        &[
            "Effect::AskPlayers { players: PlayerRel::ControllerOfTarget, hand: 0 }",
            "then: &[], otherwise: &[Effect::CounterTargetSpell]",
        ],
    );
}

#[test]
fn it_is_sacrificed_unless_the_colour_was_spent() {
    let source = card(
        "Creature Spirit",
        "PT:2/1\nT:Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Go\n\
         SVar:Go:DB$ Sacrifice | ConditionManaNotSpent$ G",
        "When Palmist enters, sacrifice it unless {G} was spent to cast it.",
    );
    assert_reads(
        &source,
        &[
            "Amount::ManaColorSpentToCast(ManaColor::Green), 1), then: &[], otherwise: &[Effect::SacrificeSelf]",
        ],
    );
}

/// "Look at" is not "reveal": the other players see nothing.
#[test]
fn a_random_look_is_not_a_reveal() {
    let peek = |oracle: &str| {
        card(
            "Artifact",
            "A:AB$ Reveal | Cost$ T | ValidTgts$ Player | Random$ True",
            oracle,
        )
    };
    let private = text(&peek(
        "{T}: Look at a card at random in target player's hand.",
    ));
    assert!(
        private.contains(
            "Effect::LookAtRandomFromHand { who: PlayerRel::Chosen, count: Amount::Fixed(1) }"
        ) && !private.contains("RevealRandomFromHand"),
        "{private}"
    );
    let public = text(&peek(
        "{T}: Target player reveals a card at random from their hand.",
    ));
    assert!(public.contains("Effect::RevealRandomFromHand"), "{public}");
}
