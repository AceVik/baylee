//! Invented scripts for what is done with the cards one line discarded,
//! sacrificed, revealed or exiled: what reads, and what a word away does not.
use super::*;

/// The abilities of a card that must read, one per line.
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

/// A creature with one ability line, more lines behind it and its text.
fn creature(line: &str, more: &str, oracle: &str) -> String {
    format!(
        "Name:Lamplighter\nManaCost:2 B\nTypes:Creature Human\nPT:2/2\n{line}\n{more}\nOracle:{oracle}"
    )
}

fn sorcery(line: &str, more: &str, oracle: &str) -> String {
    format!("Name:Lamplight\nManaCost:2 B\nTypes:Sorcery\nA:SP$ {line}\n{more}\nOracle:{oracle}")
}

const ENTERS: &str = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Do";
const FORGET: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn the_card_exiled_as_the_price_is_copied() {
    let source = creature(
        "A:AB$ CopyPermanent | Cost$ 2 T ExileFromGrave<1/Creature> | Defined$ Exiled | NumCopies$ 2 | AddTypes$ Artifact | SorcerySpeed$ True",
        "",
        "{2}, {T}, Exile a creature card from your graveyard: Create two tokens that are copies of the exiled card, except they're artifacts in addition to their other types. Activate only as a sorcery.",
    );
    assert_reads(
        &source,
        &[
            "zone: ZoneSel::ExiledForThis",
            "target: TargetSpec::EventObject",
            "amount: Amount::Fixed(2)",
            "CopyMod::AddType(TypeSet::ARTIFACT)",
        ],
    );
    // Two cards exiled are not "the exiled card".
    assert_refused_without(
        &source,
        &[
            ("ExileFromGrave<1", "ExileFromGrave<2"),
            ("ies of the exiled card", "ies of it"),
        ],
    );
}

#[test]
fn a_card_at_random_is_exiled_and_may_be_played() {
    let source = creature(
        "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Do",
        &format!(
            "SVar:Do:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ChangeType$ Card | ChangeNum$ 1 | DefinedPlayer$ You | Hidden$ True | Mandatory$ True | AtRandom$ True | RememberChanged$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | RememberObjects$ RememberedCard | StaticAbilities$ Play | SubAbility$ Forget | ExileOnMoved$ Exile\n\
             SVar:Play:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile\n{FORGET}"
        ),
        "Whenever this creature attacks, exile a card at random from your graveyard. You may play that card this turn.",
    );
    assert_reads(
        &source,
        &[
            "at_random: true",
            "ChooseZone::Graveyard(PlayerRel::You)",
            "movement: ChooseMove::Exile",
            "ExilePermission::play(PlayWindow::ThisTurn)",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ChangeNum$ 1", "ChangeNum$ 2"),
            ("at random from your", "from your"),
            ("DefinedPlayer$ You", "DefinedPlayer$ Opponent"),
        ],
    );
}

#[test]
fn as_many_come_back_as_were_sacrificed() {
    let source = sorcery(
        "Sacrifice | Amount$ All | Optional$ True | SacValid$ Artifact,Card.token | RememberSacrificed$ True | SubAbility$ Back",
        &format!(
            "SVar:Back:DB$ ChangeZone | ChangeType$ Creature.YouOwn | Origin$ Graveyard | Mandatory$ True | Destination$ Battlefield | ChangeNum$ Many | Hidden$ True | SubAbility$ Forget\n\
             SVar:All:Count$Valid Artifact.YouCtrl,Card.token+YouCtrl\nSVar:Many:Remembered$Amount\n{FORGET}"
        ),
        "Sacrifice any number of artifacts and/or tokens. Return that many creature cards from your graveyard to the battlefield.",
    );
    assert_reads(
        &source,
        &[
            "Effect::SacrificeAnyNumber { who: PlayerRel::You",
            "ChosenCount::Of(Amount::ThisWay(ThisWay::SacrificedCount))",
            "zone: ChooseZone::Graveyard(PlayerRel::You)",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Artifact.YouCtrl,", "Creature.YouCtrl,"),
            ("Remembered$Amount", "Remembered$CardPower"),
            ("Return that many", "Return two"),
        ],
    );
}

#[test]
fn a_discard_at_random_burns_and_repeats() {
    let source = sorcery(
        "Repeat | RepeatSubAbility$ Drop | RepeatOptional$ True",
        &format!(
            "SVar:Drop:DB$ Discard | Defined$ You | NumCards$ 1 | Mode$ Random | RememberDiscarded$ True | SubAbility$ Burn\n\
             SVar:Burn:DB$ DamageAll | ValidCards$ Creature | NumDmg$ X | ConditionCheckSVar$ Y | ConditionCompare$ GE1 | SubAbility$ Forget\n\
             SVar:X:Remembered$CardManaCost\nSVar:Y:Remembered$Amount\n{FORGET}"
        ),
        "Discard a card at random. If you do, Lamplight deals damage equal to that card's mana value to each creature. You may repeat this process any number of times.",
    );
    assert_reads(
        &source,
        &[
            "Effect::RepeatProcess",
            "Effect::DiscardRandom",
            "amount: Amount::RememberedManaValue",
            "optional: true, optional_before_first: false",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("X:Remembered$CardManaCost", "X:Remembered$CardPower"),
            ("Mode$ Random", "Mode$ TgtChoose"),
            ("NumCards$ 1", "NumCards$ 2"),
        ],
    );
}

#[test]
fn each_player_draws_as_many_as_they_discarded() {
    let source = sorcery(
        "RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Drop | SubAbility$ Take",
        &format!(
            "SVar:Drop:DB$ Discard | Defined$ Player.IsRemembered | Mode$ Hand | RememberDiscarded$ True | SubAbility$ Take\n\
             SVar:Take:DB$ Draw | NumCards$ X | Defined$ Player.IsRemembered | SubAbility$ Forget\n\
             SVar:X:Remembered$Amount\n{FORGET}"
        ),
        "Each player discards all the cards in their hand, then draws that many cards.",
    );
    assert_reads(
        &source,
        &[
            "Effect::DiscardHand { who: PlayerRel::EachPlayer }",
            "Amount::ThisWayBy { what: ThisWay::Discarded, who: PlayerRel::EventPlayer }",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("RepeatPlayers$ Player", "RepeatPlayers$ Player.Opponent"),
            ("Remembered$Amount", "Remembered$Amount/Plus.1"),
        ],
    );
}

#[test]
fn discarded_cards_are_picked_by_mana_value() {
    let pick = |n: u32, next: &str| {
        format!(
            "DB$ ChooseCard | Defined$ You | Choices$ Artifact.IsRemembered+cmcEQ{n} | ImprintChosen$ True | ChoiceZone$ Graveyard,Exile | SubAbility$ {next}"
        )
    };
    let source = creature(
        "A:AB$ Discard | Cost$ 4 T | Defined$ You | RememberDiscarded$ True | Mode$ Hand | SubAbility$ Take",
        &format!(
            "SVar:Take:DB$ Draw | Defined$ You | NumCards$ X | SubAbility$ One\nSVar:One:{}\nSVar:Two:{}\n\
             SVar:Back:DB$ ChangeZone | Defined$ Imprinted | Origin$ Graveyard,Exile | Destination$ Battlefield | SubAbility$ Forget\n\
             SVar:X:Remembered$Amount\n{FORGET}",
            pick(1, "Two"),
            pick(2, "Back"),
        ),
        "{4}, {T}: Discard all the cards in your hand, then draw that many cards. You may choose an artifact card with mana value 1 you discarded this way, then do the same for artifact cards with mana value 2. Return those cards to the battlefield.",
    );
    assert_reads(
        &source,
        &[
            "Effect::DrawCards { amount: Amount::RememberedCount }",
            "PickFrom::Zone(ChooseZone::Remembered)",
            "CardPick { filter: &PICK1",
            "CardPick { filter: &PICK2",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Artifact.IsRemembered+cmcEQ1", "Artifact.cmcEQ1"),
            ("Defined$ Imprinted", "Defined$ Remembered"),
        ],
    );
}

#[test]
fn a_sacrifice_of_itself_counts_the_counters_it_had() {
    let source = creature(
        "T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ Do | TriggerZones$ Battlefield",
        "SVar:Do:DB$ PutCounter | Defined$ Self | CounterType$ CHARGE | CounterNum$ 1 | SubAbility$ Give\n\
             SVar:Give:DB$ Sacrifice | SacValid$ Card.Self | RememberSacrificed$ True | Optional$ True | SubAbility$ Top\n\
             SVar:Top:DB$ Dig | ConditionDefined$ Remembered | ConditionPresent$ Card | Defined$ You | DestinationZone$ Exile | DigNum$ X | ChangeNum$ All | Imprint$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | RememberObjects$ Imprinted | StaticAbilities$ Play | SubAbility$ Forget | ForgetOnMoved$ Exile\n\
             SVar:Play:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile\n\
             SVar:X:Count$CardCounters.CHARGE\nSVar:Forget:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
        "Whenever Lamplighter deals combat damage to a player, put a charge counter on Lamplighter. Then you may sacrifice it. If you do, exile the top X cards of your library, where X is the number of charge counters on Lamplighter. You may play those cards this turn.",
    );
    assert_reads(
        &source,
        &[
            "Effect::MayDo { effects: &[Effect::SacrificeSelfThen",
            "Effect::ExileTop { who: PlayerRel::You, count: Amount::CountersOnSource(CounterKind::Charge) }",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("SacValid$ Card.Self", "SacValid$ Creature"),
            ("RememberObjects$ Imprinted", "RememberObjects$ Remembered"),
        ],
    );
}

#[test]
fn a_card_shown_or_one_controlled_is_enough() {
    let source = creature(
        ENTERS,
        &format!(
            "SVar:Do:DB$ Reveal | RevealValid$ Goblin | RememberRevealed$ True | Optional$ True | SubAbility$ Gain\n\
             SVar:Gain:DB$ GainLife | ConditionCheckSVar$ Count$RememberedSize/Plus.Others | LifeAmount$ 3 | SubAbility$ Forget\n\
             SVar:Others:Count$Valid Goblin.Other+YouCtrl\n{FORGET}"
        ),
        "When this creature enters, you may reveal a Goblin card from your hand. If you do or if you control another Goblin, you gain 3 life.",
    );
    assert_reads(
        &source,
        &[
            "Effect::RevealFromHand { who: PlayerRel::You",
            "left: &Amount::ThisWay(ThisWay::Revealed(&Filter::Any))",
            "zone: ZoneSel::Battlefield",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("If you do or if you control", "If you do and you control"),
            ("RememberedSize/Plus.Others", "RememberedSize/Minus.Others"),
        ],
    );
}

#[test]
fn the_top_card_answers_a_spell_or_a_permanent() {
    let answers = "Name:Lamp Post\nManaCost:U U\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Opponent | OptionalDecider$ You | TriggerZones$ Battlefield | Execute$ Show\n\
         SVar:Show:DB$ Dig | DigNum$ 1 | Reveal$ True | DestinationZone$ Library | LibraryPosition$ 0 | LibraryPosition2$ 0 | SubAbility$ Stop\n\
         SVar:Stop:DB$ Counter | Defined$ TriggeredSpellAbility | ConditionPresent$ Card.cmcEQX | ConditionDefined$ TriggeredCard | ConditionCompare$ GE1\n\
         SVar:X:Count$TopOfLibraryCMC\n\
         Oracle:Whenever an opponent casts a spell, you may reveal the top card of your library. If you do, counter that spell if it has the same mana value as the revealed card.";
    assert_reads(
        answers,
        &[
            "Effect::CaptureAffected { first: &[Effect::PeekAndReveal { library: PlayerRel::You, count: Amount::Fixed(1), reveal_all: true",
            "left: &Amount::RememberedManaValue, op: AmountCmp::Equal, right: &Amount::EventManaValue",
        ],
    );
    assert_refused_without(answers, &[("Card.cmcEQX", "Card.cmcLEX")]);

    let takes = creature(
        "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Permanent.YouCtrl+Other | TriggerZones$ Battlefield | Execute$ Do",
        "SVar:Do:DB$ Dig | DigNum$ 1 | ChangeNum$ 1 | Optional$ True | LibraryPosition$ 0 | LibraryPosition2$ 0 | ChangeValid$ Card.sharesCardTypeWith TriggeredCard",
        "Whenever another permanent you control enters, look at the top card of your library. If it shares a card type with that permanent, you may reveal that card and put it into your hand.",
    );
    assert_reads(
        &takes,
        &[
            "&Filter::SharesCardTypeWithReference",
            "reveal_chosen: true",
            "rest: PeekRestDest::StayInOrder",
        ],
    );
    assert_refused_without(&takes, &[("LibraryPosition2$ 0", "LibraryPosition2$ -1")]);
}

#[test]
fn shown_cards_go_below_and_a_name_among_them_hits() {
    let source = sorcery(
        "Dig | DigNum$ 7 | Reveal$ True | RememberRevealed$ True | ChangeNum$ 0 | DestinationZone2$ Library | SubAbility$ Hit",
        &format!(
            "SVar:Hit:DB$ DealDamage | NumDmg$ 7 | ValidTgts$ Any | ConditionDefined$ Remembered | ConditionPresent$ Card.namedLamplight | ConditionCompare$ GE1 | SubAbility$ Forget\n{FORGET}"
        ),
        "Reveal the top seven cards of your library, then put those cards on the bottom of your library in any order. If a card named Lamplight was revealed this way, Lamplight deals 7 damage to any target.",
    );
    assert_reads(
        &source,
        &[
            "max_pick: 0",
            "PeekRestDest::BottomOfLibrary { random: false }",
            "ThisWay::Revealed(&NAMED1)",
            "TargetSpec::AnyTarget",
        ],
    );
    assert_refused_without(
        &source,
        &[("ConditionCompare$ GE1", "ConditionCompare$ GE2")],
    );
}

#[test]
fn some_cards_of_one_kind_may_be_discarded() {
    let any = creature(
        ENTERS,
        &format!(
            "SVar:Do:DB$ Discard | DiscardValid$ Land | NumCards$ All | Optional$ True | Mode$ TgtChoose | RememberDiscarded$ True | SubAbility$ Grow\n\
             SVar:Grow:DB$ PutCounter | CounterType$ P1P1 | CounterNum$ Many | SubAbility$ Take\n\
             SVar:Take:DB$ Draw | NumCards$ Many | SubAbility$ Forget\n\
             SVar:All:Count$ValidHand Land.YouOwn\nSVar:Many:Remembered$Amount\n{FORGET}"
        ),
        "When this creature enters, you may discard any number of land cards. Put that many +1/+1 counters on this creature and draw that many cards.",
    );
    assert_reads(
        &any,
        &[
            "max: Amount::HandSize(PlayerRel::You)",
            "Effect::DiscardDefined { cards: DefinedObjects::Found }",
            "Amount::RememberedCount",
        ],
    );
    assert_refused_without(
        &any,
        &[
            ("ValidHand Land.YouOwn", "ValidHand Card.YouOwn"),
            ("any number of land", "up to two land"),
        ],
    );
}

#[test]
fn a_creature_brought_back_is_sacrificed_at_the_end_step() {
    let source = |whose: &str, oracle: &str| {
        sorcery(
            &format!(
                "ChangeZone | Origin$ Graveyard | Destination$ Battlefield | GainControl$ True | ValidTgts$ Creature.{whose} | SubAbility$ Rush"
            ),
            "SVar:Rush:DB$ Pump | Defined$ Targeted | NumAtt$ +2 | KW$ Haste | AtEOT$ Sacrifice",
            oracle,
        )
    };
    assert_reads(
        &source(
            "OppCtrl",
            "Put target creature card from an opponent's graveyard onto the battlefield under your control. It gets +2/+0 and gains haste until end of turn. Sacrifice it at the beginning of the next end step.",
        ),
        &["Effect::AtNextEndStep { effects: &[Effect::SacrificeEvent] }"],
    );
}
