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

/// A creature that offers whom it damages `cards` new cards, for as long as
/// the watch named `ends` says.
fn signs(cards: &str, ends: &str, copied: &str) -> String {
    format!(
        "Name:Ledger Keeper\nManaCost:2 B\nTypes:Creature Goblin\nPT:4/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player.counters_EQ0_Contract \
         | CombatDamage$ True | Execute$ Offer\n\
         SVar:Offer:DB$ Draw | Defined$ TriggeredTarget | NumCards$ {cards} \
         | UnlessCost$ Discard<1/Hand> | UnlessPayer$ TriggeredTarget | UnlessSwitched$ True \
         | UnlessResolveSubs$ WhenPaid | SubAbility$ Sign\n\
         SVar:Sign:DB$ PutCounter | Defined$ TriggeredTarget | CounterType$ Contract \
         | CounterNum$ 1 | SubAbility$ Watch\n\
         SVar:Watch:DB$ Effect | RememberObjects$ TriggeredTarget | Triggers$ Lost,Over \
         | Duration$ Permanent\n\
         SVar:Lost:Mode$ LosesGame | ValidPlayer$ Player.IsRemembered | Execute$ Heirs\n\
         SVar:Heirs:DB$ CopyPermanent | Defined$ TriggeredLastStateBattlefieldLKICopy.{copied}\n\
         SVar:Over:Mode$ Always | TriggerZones$ Battlefield \
         | CheckDefinedPlayer$ Player.IsRemembered+counters_EQ0_{ends} | Execute$ Gone \
         | Static$ True\n\
         SVar:Gone:DB$ ChangeZone | Origin$ Command | Destination$ Exile | Defined$ Self"
    )
}

#[test]
fn what_a_player_signs_lasts_as_long_as_the_counter() {
    let theirs = "Creature+ControlledBy TriggeredPlayer,Artifact+ControlledBy TriggeredPlayer";
    says(
        &signs("7", "Contract", theirs),
        &[
            "Trigger::DealsCombatDamageToPlayerWithout { source: &Filter::This, \
             counter: counters::CONTRACT }",
            "Effect::AsPlayer { who: PlayerRel::EventPlayer, effects: &[Effect::MayDo { effects: &[\
             Effect::DiscardHand { who: PlayerRel::You }, \
             Effect::DrawCards { amount: Amount::Fixed(7) }, \
             Effect::PlayerCounters { who: PlayerRel::You, kind: counters::CONTRACT, \
             amount: Amount::Fixed(1) }] }] }",
            "Effect::WhenPlayerLoses { who: PlayerRel::EventPlayer, \
             while_counter: Some(counters::CONTRACT), remember: &",
            "effects: &[Effect::CreateCopyOfEachRemembered] }",
        ],
    );
    // Another counter than the one they got, or not all of it theirs.
    refused(&signs("7", "Poison", theirs));
    refused(&signs(
        "7",
        "Contract",
        "Creature,Artifact+ControlledBy TriggeredPlayer",
    ));
    refused(&signs("X", "Contract", theirs));
}

/// A creature whose power-up ability gives another turn, in which `rule` holds.
fn another_turn(rule: &str) -> String {
    format!(
        "Name:Ledger Keeper\nManaCost:2 U\nTypes:Creature Goblin\nPT:2/2\n\
         A:AB$ AddTurn | Cost$ 5 U | NumTurns$ 1 | PowerUp$ True | \
         ExtraTurnDelayedTrigger$ Begins | ExtraTurnDelayedTriggerExecute$ Rules\n\
         SVar:Begins:ThisTurn$ True | Static$ True | Mode$ Phase | Phase$ Upkeep\n\
         SVar:Rules:DB$ Effect | Defined$ You | StaticAbilities$ Held\nSVar:Held:{rule}"
    )
}

#[test]
fn an_extra_turn_can_have_a_rule_of_its_own() {
    says(
        &another_turn("Mode$ CantBeActivated | ValidCard$ Card | ValidSA$ Activated.PowerUp"),
        &[
            "Effect::ExtraTurnWith { during: &[Modifier::Rule(StaticRule::CantActivate { \
             who: PlayerRel::EachPlayer, sources: &Filter::Any, \
             which: Activations::Of(ActivatedAbilityKind::PowerUp) })], end_step: &[] }",
        ],
    );
    refused(&another_turn(
        "Mode$ CantBeActivated | ValidCard$ Card.YouCtrl | ValidSA$ Activated.PowerUp",
    ));
    refused(&another_turn(
        "Mode$ CantBeCast | ValidCard$ Card | Caster$ You",
    ));
}

#[test]
fn a_power_up_ability_and_a_spell_with_x_are_heard() {
    says(
        &when("AbilityCast | ValidSA$ Activated.PowerUp | ValidActivatingPlayer$ You"),
        &[
            "Trigger::SpellOrAbility",
            "kind: Some(ActivatedAbilityKind::PowerUp)",
        ],
    );
    let x = "SpellAbilityCast | ValidSA$ Spell.Permanent,Activated.!ManaAbility \
             | ValidActivatingPlayer$ You \
             | HasXManaCost$ True";
    says(&when(x), &["Trigger::SpellOrAbility", "with_x: true"]);
}

#[test]
fn x_can_become_another_number_for_the_spell_that_was_cast() {
    let script = |step: &str| {
        format!(
            "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
             T:Mode$ SpellAbilityCast | ValidSA$ Spell.Permanent | ValidActivatingPlayer$ You \
             | HasXManaCost$ True | TriggerZones$ Battlefield | OptionalDecider$ You \
             | Execute$ Five\nSVar:Five:DB$ ChangeX | {step}"
        )
    };
    says(
        &script("Defined$ TriggeredSpellAbility | Value$ 5"),
        &["Effect::EventXBecomes { value: Amount::Fixed(5) }"],
    );
    refused(&script("Defined$ Targeted | Value$ 5"));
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
        &["&[TurnDeed::FaceDilemma]), op: AmountCmp::AtLeast, right: &Amount::Fixed(2)"],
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
            " | CharmNum$ 3 | MinCharmNum$ 0",
            "&TriggerModes::up_to(Amount::Fixed(3))",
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
    // "Choose up to one" is one mode more that does nothing.
    let up_to_one = said(&chooses(TAPS, " | CharmNum$ 1 | MinCharmNum$ 0", ""));
    assert!(!up_to_one.contains("choose ="), "{up_to_one}");
    assert!(up_to_one.contains("mode!(&[])"), "{up_to_one}");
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
