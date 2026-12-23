//! Triggers about one thing done at once ([`super::super::lane_triggers`]).

use super::read;

fn said(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let said = said(script);
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[track_caller]
fn refused(script: &str) {
    assert!(super::refused(script), "read as\n{}", said(script));
}

/// One creature that gains life when `event` happens.
fn when(event: &str) -> String {
    format!(
        "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ {event} | TriggerZones$ Battlefield | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 5"
    )
}

#[test]
fn a_dilemma_faced_names_the_player_who_faces_it() {
    says(
        &when("FacesDilemma | ValidPlayer$ You"),
        &[
            "Trigger::Performs { action: KeywordAction::FaceDilemma, who: PlayerRel::You, filter: &Filter::Any }",
        ],
    );
    says(
        &when("FacesDilemma | ValidPlayer$ Opponent"),
        &["who: PlayerRel::EachOpponent"],
    );
    refused(&when("FacesDilemma | ValidPlayer$ Player.withMostLife"));
}

#[test]
fn a_dilemma_can_be_heard_in_the_graveyard_and_asked_about_at_the_end_step() {
    says(
        "Name:Ledger Keeper\nManaCost:2 B\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ FacesDilemma | ValidPlayer$ You | TriggerZones$ Graveyard | Execute$ Back\n\
         SVar:Back:DB$ ChangeZone | Defined$ Self | Origin$ Graveyard | Destination$ Hand",
        &[
            "zone = TriggerZone::Graveyard",
            "KeywordAction::FaceDilemma",
        ],
    );
    says(
        &format!(
            "{}\nSVar:Faced:Count$YouFaceDilemmaThisTurn",
            when("Phase | Phase$ End of Turn | CheckSVar$ Faced")
        ),
        &["condition = Some(Condition::FacedDilemmaThisTurn(PlayerRel::You))"],
    );
    says(
        &format!(
            "{}\nSVar:Faced:Count$YouFaceDilemmaThisTurn",
            when("Phase | Phase$ End of Turn | CheckSVar$ Faced | SVarCompare$ GE2")
        ),
        &[
            "Amount::DilemmasFacedThisTurn(PlayerRel::You)",
            "Amount::Fixed(2)",
        ],
    );
}

#[test]
fn a_creature_that_connives_is_the_object_of_the_event() {
    says(
        &when("Connives | ValidCard$ Creature.YouCtrl"),
        &[
            "action: KeywordAction::Connive, who: PlayerRel::EachPlayer, filter: &Filter::YOUR_CREATURE",
        ],
    );
}

#[test]
fn counters_put_on_a_permanent_say_who_puts_them() {
    says(
        &when(
            "CounterPlayerAddedAll | ValidSource$ You | ValidObject$ Goblin.YouCtrl+inRealZoneBattlefield,Creature.withDefender+YouCtrl+inRealZoneBattlefield",
        ),
        &["Trigger::CountersPut { by: PlayerRel::You, filter: &TRIGGER"],
    );
    // A player gets counters as well, and so may a card in another zone.
    refused(&when(
        "CounterPlayerAddedAll | ValidSource$ You | ValidObject$ Card.YouCtrl",
    ));
    refused(&when(
        "CounterPlayerAddedAll | ValidSource$ You | ValidObject$ Player.Opponent",
    ));
}

#[test]
fn what_is_turned_face_up_is_on_the_battlefield_said_or_not() {
    for (with, without) in [
        ("Permanent.inZoneBattlefield", "Permanent"),
        ("Permanent.YouCtrl+inZoneBattlefield", "Permanent.YouCtrl"),
        (
            "Card.Self,Creature.Other+YouCtrl+inZoneBattlefield",
            "Card.Self,Creature.Other+YouCtrl",
        ),
    ] {
        let turned = |valid: &str| said(&when(&format!("TurnFaceUp | ValidCard$ {valid}")));
        assert!(turned(with).contains("Trigger::TurnedFaceUp"));
        assert_eq!(turned(with), turned(without));
    }
}

#[test]
fn the_counters_just_put_are_put_again() {
    let on = |source: &str, valid: &str, rest: &str| {
        format!(
            "Name:Test Echo\nManaCost:2 W\nTypes:Creature Human\nPT:2/2\n\
             T:Mode$ CounterPlayerAddedAll | ValidSource$ {source} | ValidObject$ {valid} | \
             TriggerZones$ Battlefield | Execute$ Again | TriggerDescription$ Test.\n\
             SVar:Again:DB$ PutCounter | Placer$ TriggeredSource | TriggeredCounterMap$ True | \
             {rest}\nSVar:X:TriggeredObject$Valid Goblin\nOracle:Test."
        )
    };
    let other = "Creature.inRealZoneBattlefield+Other+nonGoblin";
    says(
        &on(
            "You",
            other,
            "Defined$ Self | Optional$ True | ConditionCheckSVar$ X | ConditionSVarCompare$ EQ0",
        ),
        &[
            "Trigger::CountersPut { by: PlayerRel::You,",
            "condition: Condition::Not(&Condition::ObjectMatches { what: &TargetSpec::EventObject, filter: &",
            "then: &[Effect::MayDo { effects: &[Effect::PutAllCountersFrom { donor: CounterDonor::JustPut { one_of_each: false }, target: TargetSpec::ThisObject }] }], otherwise: &[]",
        ],
    );
    says(
        &on(
            "You",
            "Card.Self+inRealZoneBattlefield",
            "CounterMapValues$ 1 | TargetMin$ 0 | TargetMax$ 1 | ValidTgts$ Creature.Other",
        ),
        &[
            "Effect::PutAllCountersFrom { donor: CounterDonor::JustPut { one_of_each: true }, target: TargetSpec::Object(",
        ],
    );
    // The opponent who put them would put these as well.
    refused(&on("Opponent", other, "Defined$ Self"));
}

#[test]
fn damage_dealt_at_once_is_heard_for_each_player_or_for_all_of_them() {
    says(
        &when("DamageDoneOnce | ValidSource$ Goblin.YouCtrl | ValidTarget$ Player"),
        &[
            "Trigger::DamageAtOnce { source: &TRIGGER",
            "to: DealtTo::Player(PlayerRel::EachPlayer), combat: None, once: OncePer::Recipient }",
        ],
    );
    says(
        &when("DamageAll | ValidTarget$ Opponent | CombatDamage$ False"),
        &[
            "Trigger::DamageAtOnce { source: &Filter::Any, to: DealtTo::Player(PlayerRel::EachOpponent), combat: Some(false), once: OncePer::Time }",
        ],
    );
    says(
        &when("DamageDoneOnce | ValidTarget$ You | CombatDamage$ True"),
        &["to: DealtTo::Player(PlayerRel::You), combat: Some(true), once: OncePer::Recipient }"],
    );
    says(
        &when("DamageDoneOnce | ValidSource$ Card | ValidTarget$ Card.Self | CombatDamage$ False"),
        &["to: DealtTo::Permanent(&Filter::This), combat: Some(false), once: OncePer::Recipient }"],
    );
    refused(&when("DamageAll | ValidTarget$ Player,Battle"));
}

#[test]
fn a_damaged_permanent_is_not_asked_what_death_changes() {
    let hit = |target: &str| {
        when(&format!(
            "DamageDealtOnce | ValidSource$ Card.Self | ValidTarget$ {target}"
        ))
    };
    says(
        &hit("Creature"),
        &["to: DealtTo::Permanent(&Filter::CREATURE), combat: None, once: OncePer::Source }"],
    );
    refused(&hit("Creature.blocking"));
    refused(&hit("Creature.OppCtrl"));
}

#[test]
fn you_play_the_card_a_target_opponent_exiled() {
    says(
        "Name:Test Thief\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ DigUntil | ValidTgts$ Opponent | Valid$ Card.nonLand | FoundDestination$ Exile | \
         RevealedDestination$ Exile | RememberFound$ True | SubAbility$ DBPlay\n\
         SVar:DBPlay:DB$ Play | Defined$ Remembered | ValidSA$ Spell | WithoutManaCost$ True | \
         Optional$ True | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n",
        &["library: PlayerRel::Chosen", "controller: PlayerRel::You"],
    );
}

#[test]
fn damage_a_source_deals_is_heard_once_for_the_source() {
    says(
        &when("DamageDoneOnce | ValidSource$ Instant.YouCtrl"),
        &[
            "to: DealtTo::Anything, combat: None, once: OncePer::Source }",
            // A spell, and not the card's cycling ability.
            "Filter::And(&[Filter::InZone(ZoneRef::Stack), ",
        ],
    );
    says(
        &when(
            "DamageDealtOnce | ValidSource$ Card.YouCtrl,Emblem.YouCtrl | ValidTarget$ Opponent | CombatDamage$ False",
        ),
        &[
            "to: DealtTo::Player(PlayerRel::EachOpponent), combat: Some(false), once: OncePer::Source }",
            "Filter::ControlledByYou",
        ],
    );
    says(
        &when(
            "DamageDoneOnce | ValidSource$ Goblin.YouCtrl | ValidTarget$ Opponent | CombatDamage$ True",
        ),
        &[
            "DealtTo::Player(PlayerRel::EachOpponent), combat: Some(true), once: OncePer::Recipient }",
        ],
    );
    // The older readings stay what they are.
    says(
        &when("DamageDealtOnce | ValidSource$ Creature.YouCtrl | CombatDamage$ True"),
        &["Trigger::DealsCombatDamage("],
    );
    says(
        &when("DamageDoneOnce | ValidTarget$ Player"),
        &["Trigger::PlayerDealtDamage(PlayerRel::EachPlayer)"],
    );
    says(
        &when(
            "DamageDoneOnce | ValidSource$ Creature.YouCtrl | ValidTarget$ Player | CombatDamage$ True",
        ),
        &["Trigger::OneOrMoreDealCombatDamageToPlayer("],
    );
}

#[test]
fn those_creatures_are_what_dealt_the_damage() {
    let script = |event: &str| {
        format!(
            "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
             T:Mode$ {event} | TriggerZones$ Battlefield | Execute$ Freeze\n\
             SVar:Freeze:DB$ Tap | Defined$ TriggeredSources | SubAbility$ Stun\n\
             SVar:Stun:DB$ PutCounter | Defined$ TriggeredSources | CounterType$ STUN | CounterNum$ 1"
        )
    };
    says(
        &script("DamageDoneOnce | ValidSource$ Creature | ValidTarget$ You | CombatDamage$ True"),
        &[
            "only_found: true, then: &[Effect::TapEventObject] }",
            "only_found: true, then: &[Effect::AddCounterFilter { filter: &Filter::Reference, kind: CounterKind::Stun, amount: Amount::Fixed(1) }] }",
        ],
    );
    // This event remembers no sources.
    refused(&script("DamageDoneOnce | ValidTarget$ You"));
}

#[test]
fn a_card_from_anywhere_but_the_battlefield_is_buried() {
    says(
        &when(
            "ChangesZone | Origin$ Library,Hand,Exile,Command,Stack | Destination$ Graveyard | ValidCard$ Artifact.!token+YouOwn",
        ),
        &["Trigger::PutIntoGraveyard { origin: Some(ZoneRef::NotBattlefield), filter: &TRIGGER"],
    );
    // Without the word for it a token would count.
    refused(&when(
        "ChangesZone | Origin$ Library,Hand,Exile,Command,Stack | Destination$ Graveyard | ValidCard$ Artifact.YouOwn",
    ));
}

/// A trigger that chooses among three modes as `charm` says, and `after` the
/// lines of its variables. The second mode has a target.
fn chooses(trigger: &str, charm: &str, after: &str) -> String {
    format!(
        "Name:Test Schemer\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ {trigger} | TriggerZones$ Battlefield | Execute$ Pick\n\
         SVar:Pick:DB$ Charm | Choices$ Gain,Hurt,Card{charm}\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 5\n\
         SVar:Hurt:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 2\n\
         SVar:Card:DB$ Draw\n{after}"
    )
}

const TAPS: &str = "Taps | ValidCard$ Card.Self";
const ENTERS: &str = "ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield";

#[test]
fn a_trigger_that_chooses_several_modes_says_how_many() {
    for (charm, choose) in [
        (" | CharmNum$ 2", "&TriggerModes::exactly(Amount::Fixed(2))"),
        (
            " | CharmNum$ 1 | MinCharmNum$ 0",
            "&TriggerModes::up_to(Amount::Fixed(1))",
        ),
        (
            " | CharmNum$ 3 | MinCharmNum$ 1",
            "&TriggerModes::one_to(Amount::Fixed(3))",
        ),
        (
            " | CharmNum$ 2 | Optional$ True",
            "&TriggerModes { min: None, max: Amount::Fixed(2), optional: true, different_players: false }",
        ),
    ] {
        says(
            &chooses(TAPS, charm, ""),
            &[
                &format!("choose = {choose}"),
                "modal_triggered!(Trigger::BecomesTapped(&Filter::This)",
            ],
        );
    }
    // "Choose one" stays the ability it was.
    let one = said(&chooses(TAPS, " | CharmNum$ 1 | MinCharmNum$ 1", ""));
    assert!(!one.contains("choose ="), "{one}");
}

#[test]
fn the_most_modes_may_be_counted_as_they_are_chosen() {
    says(
        &chooses(
            TAPS,
            " | CharmNum$ X | MinCharmNum$ 1",
            "SVar:X:Count$Compare Y EQ0.3.1\nSVar:Y:Count$ValidHand Card.YouOwn\n",
        ),
        &[
            "TriggerModes::one_to(Amount::IfCondition { condition: &",
            "then: &Amount::Fixed(3), otherwise: &Amount::Fixed(1) }",
        ],
    );
    let x = "SVar:X:Count$xPaid\n";
    let up_to_x = " | CharmNum$ X | MinCharmNum$ 0";
    says(
        &chooses(ENTERS, up_to_x, x),
        &["choose = &TriggerModes::up_to(Amount::X)"],
    );
    refused(&chooses(TAPS, up_to_x, x));
}

#[test]
fn several_modes_of_a_trigger_are_refused_where_they_say_more() {
    refused(&chooses(TAPS, " | CharmNum$ 0", ""));
    refused(&chooses(TAPS, " | CharmNum$ 2 | MinCharmNum$ 2", ""));
    refused(&chooses(TAPS, " | CharmNum$ 2 | CanRepeatModes$ True", ""));
    refused(&chooses(TAPS, " | CharmNum$ 2 | Random$ True", ""));
    // A mode for each opponent, with nothing that keeps them apart.
    refused(&chooses(
        TAPS,
        " | CharmNum$ X | MinCharmNum$ 0",
        "SVar:X:PlayerCountOpponents$Amount\n",
    ));
}

#[test]
fn the_words_beside_the_choice_say_what_its_numbers_say_or_refuse_the_card() {
    let counted = "SVar:X:Count$Compare Y EQ0.2.1\nSVar:Y:Count$ValidHand Card.YouOwn\n";
    let both = " | AdditionalDescription$ . If you have no cards in hand, choose both instead.";
    let may = " | AdditionalDescription$ . If you have no cards in hand, you may choose both.";
    let some =
        " | AdditionalDescription$ . If you have no cards in hand, choose one or more instead.";
    says(
        &chooses(TAPS, &format!(" | CharmNum$ X{both}"), counted),
        &["choose = &TriggerModes::exactly(Amount::IfCondition"],
    );
    for words in [may, some] {
        says(
            &chooses(
                TAPS,
                &format!(" | CharmNum$ X | MinCharmNum$ 1{words}"),
                counted,
            ),
            &["choose = &TriggerModes::one_to(Amount::IfCondition"],
        );
        // It may be both and need not be.
        refused(&chooses(TAPS, &format!(" | CharmNum$ X{words}"), counted));
    }
    refused(&chooses(
        TAPS,
        &format!(" | CharmNum$ X | MinCharmNum$ 1{both}"),
        counted,
    ));
    // No number changes with it, or it says something else.
    refused(&chooses(TAPS, &format!(" | CharmNum$ 2{both}"), ""));
    refused(&chooses(
        TAPS,
        &format!(" | CharmNum$ X{both} You lose 2 life."),
        counted,
    ));
    refused(&chooses(
        TAPS,
        " | CharmNum$ 2 | AdditionalDescription$ . Each mode must target a different player.",
        "",
    ));
}

#[test]
fn modes_that_target_different_players_say_so_once() {
    let script = |second: &str| {
        format!(
            "Name:Test Envoy\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
             T:Mode$ {ENTERS} | TriggerZones$ Battlefield | Execute$ Pick\n\
             SVar:Pick:DB$ Charm | MinCharmNum$ 1 | CharmNum$ 2 | Choices$ Cards,Other | \
             AdditionalDescription$ . Each mode must target a different player.\n\
             SVar:Cards:DB$ Draw | ValidTgts$ Player | TargetUnique$ True | NumCards$ 2\n\
             SVar:Other:{second}\n\
             Oracle:When this enters, choose one or both. Each mode must target a different player."
        )
    };
    says(
        &script("DB$ Scry | ScryNum$ 3 | ValidTgts$ Player | TargetUnique$ True"),
        &[
            "min: Some(1), max: Amount::Fixed(2), optional: false, different_players: true",
            // The player it targets looks at their own library.
            "Effect::ScryFor { player: PlayerRel::Chosen, amount: Amount::Fixed(3) }",
        ],
    );
    refused(&script("DB$ Draw | NumCards$ 1"));
}

#[test]
fn instead_is_one_decision() {
    let taps = |count: &str, first: &str, second: &str| {
        format!(
            "Name:Test Tinkerer\nManaCost:1 U\nTypes:Creature Human\nPT:1/2\n\
             T:Mode$ Taps | ValidCard$ Card.Self | Execute$ Learn\n\
             SVar:Learn:DB$ Surveil | Amount$ 1 | ConditionCheckSVar$ X | \
             ConditionSVarCompare$ {first} | SubAbility$ Gain\n\
             SVar:Gain:DB$ Draw | ConditionCheckSVar$ X | ConditionSVarCompare$ {second}\n\
             SVar:X:{count}"
        )
    };
    says(
        &taps("Count$CardPower", "LT4", "GE4"),
        &[
            "&[Effect::IfCondition { condition: ",
            "then: &[Effect::surveil(1)], otherwise: &[Effect::draw(1)] }])",
        ],
    );
    // Surveil gains no life, so asking twice is asking once.
    says(
        &taps("Count$LifeYouGainedThisTurn", "LT1", "GE1"),
        &["then: &[Effect::surveil(1)], otherwise: &[] }, "],
    );
    // Two conditions that are not each other's opposite stay two.
    says(
        &taps("Count$CardPower", "LT4", "GE5"),
        &[
            "then: &[Effect::surveil(1)], otherwise: &[] }, ",
            "then: &[Effect::draw(1)], otherwise: &[] }])",
        ],
    );
}

#[test]
fn an_upkeep_written_as_two_modes_is_cumulative_upkeep() {
    let upkeep = |price: &str, not: &str| {
        format!(
            "Name:Test Toll\nManaCost:1 R\nTypes:Creature Human\nPT:3/4\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | \
             Execute$ Toll\n\
             SVar:Toll:DB$ Charm | Choices$ Pay,Not\n\
             SVar:Pay:DB$ PutCounter | Defined$ Self | CounterType$ AGE | CounterNum$ 1 | \
             SubAbility$ Price\n\
             SVar:Price:{price}\n\
             SVar:Once:DB$ GainLife | Defined$ You | LifeAmount$ 1\n\
             SVar:Not:DB$ PutCounter | Defined$ Self | CounterType$ AGE | CounterNum$ 1 | \
             SubAbility$ Gone\n\
             SVar:Gone:{not}\n\
             SVar:Ages:Count$CardCounters.AGE"
        )
    };
    let sacrifice = "DB$ Sacrifice | Defined$ Self";
    says(
        &upkeep(
            "DB$ Repeat | RepeatSubAbility$ Once | MaxRepeat$ Ages",
            sacrifice,
        ),
        &[
            "triggered!(Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::You }, \
             &[Effect::AddCounter { kind: counters::AGE, amount: Amount::Fixed(1) }, \
             Effect::ChooseOne { choices: &[\
             Effect::Repeat { times: Amount::CountersOnSource(counters::AGE), effects: &[",
            "Effect::SacrificeSelf] }], condition = Some(",
        ],
    );
    // Any other pair of modes is chosen as the trigger goes on the stack.
    says(
        &upkeep("DB$ Draw | NumCards$ 1", "DB$ Draw | NumCards$ 2"),
        &["modal_triggered!("],
    );
}

#[test]
fn a_creature_that_becomes_blocked_is_not_the_one_that_blocks_it() {
    let script = |valid: &str| {
        format!(
            "Name:Test Recruit\nManaCost:2 W\nTypes:Creature Human\nPT:3/1\n\
             T:Mode$ AttackerBlocked | ValidCard$ {valid} | Execute$ Spare\n\
             SVar:Spare:DB$ Effect | ReplacementEffects$ None | \
             RememberObjects$ TriggeredAttackerLKICopy | ExileOnMoved$ Battlefield\n\
             SVar:None:Event$ DamageDone | Prevent$ True | IsCombat$ True | \
             ValidSource$ Card.IsRemembered"
        )
    };
    says(
        &script("Card.Self"),
        &[
            "Trigger::BecomesBlocked, &[Effect::ModifySource { modifier: Modifier::PreventDamageFromIt",
        ],
    );
    says(
        &script("Creature.YouCtrl"),
        &[
            "Trigger::ControlledBecomesBlocked(",
            "&[Effect::ModifyEvent { modifier: ",
        ],
    );
}

#[test]
fn a_card_returned_to_your_hand_is_yours() {
    let yours = super::super::lane_triggers::to_your_hand;
    assert_eq!(
        yours("Card.Self,Creature.YouOwn+Other"),
        "Card.Self+YouOwn,Creature.YouOwn+Other"
    );
    assert_eq!(
        yours("Card.Self,Creature.Other"),
        "Card.Self,Creature.Other"
    );
}

#[test]
fn what_an_aura_does_not_grant_is_its_own() {
    let aura = |oracle: &str, counter: &str| {
        format!(
            "Name:Test Embrace\nManaCost:2 B\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
             S:Mode$ Continuous | AffectedDefined$ Enchanted | Affected$ Creature | \
             AddPower$ 1 | AddToughness$ 1 | AddTrigger$ Fed | AddSVar$ Feed\n\
             SVar:Fed:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | \
             ValidCard$ Creature.DamagedBy | TriggerZones$ Battlefield | Execute$ Feed\n\
             SVar:Feed:{counter}\n\
             Oracle:{oracle}"
        )
    };
    let counter = "DB$ PutCounter | Defined$ Self | CounterNum$ 1 | CounterType$ P1P1";
    says(
        &aura("Whenever that happens, it does this.", counter),
        &[
            "Modifier::ModifyPT(1, 1))",
            "triggered!(Trigger::DiesAfterDamageByAttached(&Filter::CREATURE), \
             &[Effect::AddCounterFilter { filter: &Filter::AttachedToBySource, \
             kind: CounterKind::P1P1, amount: Amount::Fixed(1) }])",
        ],
    );
    says(
        &aura("Enchanted creature has \"it does this.\"", counter),
        &[
            "Modifier::GrantTriggeredDefinition(",
            "Trigger::DiesAfterDamageByThis(",
        ],
    );
    refused(&aura(
        "Whenever that happens, it does this.",
        "DB$ Draw | NumCards$ 1",
    ));
}

#[test]
fn a_discard_nobody_calls_optional_is_none() {
    let looter = |oracle: &str| {
        format!(
            "Name:Test Looter\nManaCost:1 U\nTypes:Creature Human\nPT:1/3\n\
             A:AB$ Draw | Cost$ 1 T | NumCards$ 1 | SubAbility$ Toss | SpellDescription$ X\n\
             SVar:Toss:DB$ Discard | NumCards$ 1 | Mode$ TgtChoose | Optional$ True\n\
             Oracle:{oracle}"
        )
    };
    says(
        &looter("{1}, {T}: Draw a card, then discard a card."),
        &["&[Effect::draw(1), Effect::DiscardForPlayers { who: PlayerRel::You, count: 1 }]"],
    );
    let kept = said(&looter(
        "{1}, {T}: Draw a card, then you may discard a card.",
    ));
    assert!(
        !kept.contains("draw(1), Effect::DiscardForPlayers"),
        "{kept}"
    );
}

#[test]
fn revealing_the_top_card_is_the_choice() {
    let scout = |oracle: &str| {
        format!(
            "Name:Test Scout\nManaCost:1 G\nTypes:Creature Elf\nPT:2/2\n\
             T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Look | TriggerDescription$ X\n\
             SVar:Look:DB$ Dig | DigNum$ 1 | Reveal$ True | Optional$ True | ChangeNum$ 1 | \
             ChangeValid$ Land | DestinationZone$ Battlefield | Tapped$ True | \
             DestinationZone2$ Library | LibraryPosition2$ 0\n\
             Oracle:{oracle}"
        )
    };
    let whole = "&[Effect::MayDo { effects: &[Effect::PeekAndReveal { library: PlayerRel::You, \
                 count: Amount::Fixed(1), reveal_all: true, reveal_chosen: false, \
                 filter: &Filter::LAND, min_pick: 1, max_pick: 1, \
                 picked: PeekPickDest::Battlefield { tapped: true }";
    says(
        &scout(
            "Whenever this attacks, you may reveal the top card of your library. If a land \
             card is revealed this way, put it onto the battlefield tapped.",
        ),
        &[whole],
    );
    let forced = said(&scout(
        "Whenever this attacks, reveal the top card of your library. If it's a land card, \
         you may put it onto the battlefield tapped.",
    ));
    assert!(!forced.contains(whole), "{forced}");
}

#[test]
fn whom_they_attacked_is_settled_as_it_triggers() {
    says(
        "Name:Test Commando\nManaCost:3 W\nTypes:Creature Angel\nPT:4/3\n\
         T:Mode$ AttackersDeclared | AttackingPlayer$ Player.Other | ValidAttackers$ Creature | \
         ValidAttackersAmount$ GE2 | TriggerZones$ Battlefield | Execute$ Gift | \
         TriggerDescription$ X\n\
         SVar:Gift:DB$ Draw | Defined$ TriggeredAttackingPlayer | NumCards$ 1 | \
         ConditionPresent$ Creature.attackingYou | ConditionCompare$ EQ0\n\
         Oracle:Whenever another player attacks with two or more creatures, they draw a card \
         if none of those creatures attacked you.",
        &[
            "Trigger::AttackersNumber {",
            "condition = Some(Condition::TriggerOnly(&Condition::BattlefieldCountAtMost(",
        ],
    );
}

#[test]
fn a_choice_of_counters_goes_on_the_source_or_its_bearer() {
    let squire = |on: &str| {
        format!(
            "Name:Test Squire\nManaCost:1 W\nTypes:Creature Human\nPT:2/2\n\
             T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Arm | TriggerDescription$ X\n\
             SVar:Arm:DB$ PutCounter | Defined$ {on} | CounterType$ First Strike,Lifelink | \
             CounterNum$ 1\n\
             Oracle:Whenever this attacks, put your choice of a first strike counter or a \
             lifelink counter on it."
        )
    };
    says(
        &squire("Self"),
        &[
            "Effect::PutCounterChoice { target: TargetSpec::ThisObject, \
           choices: &[CounterKind::FirstStrike, CounterKind::Lifelink], \
           amount: Amount::Fixed(1) }",
        ],
    );
    says(
        &squire("Equipped"),
        &["Effect::RepeatEachObject { zone: ZoneSel::Battlefield, \
           filter: &Filter::AttachedToBySource, only_found: false, \
           then: &[Effect::PutCounterChoice { target: TargetSpec::EventObject, "],
    );
    refused(&squire("Remembered"));
}

#[test]
fn two_permanents_go_back_to_hand_together() {
    let riders = |more: &str| {
        format!(
            "Name:Test Riders\nManaCost:4 W\nTypes:Creature Human\nPT:4/3\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | \
             ValidCard$ Card.Self | Execute$ Back | TriggerDescription$ X\n\
             SVar:Back:DB$ ChangeZone | Origin$ Battlefield | Destination$ Hand | \
             Hidden$ True | ChangeType$ Creature.YouCtrl | ChangeNum$ 2 | Mandatory$ True{more}\n\
             Oracle:When this enters, return two creatures you control to their owner's hand."
        )
    };
    says(
        &riders(""),
        &[
            "zone: ChooseZone::Battlefield, filter: &Filter::YOUR_CREATURE, min: 2, \
           max: Amount::Fixed(2), movement: ChooseMove::Hand, then: &[] }",
        ],
    );
    refused(&riders(" | DefinedPlayer$ Player"));
}

#[test]
fn the_creatures_a_spell_was_cast_at_gain_any_keyword() {
    says(
        "Name:Test Rider\nManaCost:1 G W\nTypes:Creature Mutant\nPT:4/4\n\
         T:Mode$ SpellCast | ValidActivatingPlayer$ You | \
         TargetsValid$ Creature.inZoneBattlefield | Execute$ Lift | \
         TriggerZones$ Battlefield | TriggerDescription$ X\n\
         SVar:Lift:DB$ Pump | Defined$ TriggeredSpellAbilityTargets | KW$ Flying\n\
         Oracle:Whenever you cast a spell that targets one or more creatures, those creatures \
         gain flying until end of turn.",
        &[
            "Trigger::SpellCastAt { who: PlayerRel::You, spell: &Filter::Any, player: None, \
             permanent: Some(&Filter::CREATURE), only: false }",
            "keywords: KeywordSet::FLYING, duration: Duration::UntilEndOfTurn }",
        ],
    );
}
