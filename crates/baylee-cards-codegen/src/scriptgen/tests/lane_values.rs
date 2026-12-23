//! What `lane_values` adds: each reading once as it is accepted, and once
//! with the sentence changed so that the same words no longer cover it.

use super::*;

const ETB: &str = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Go";

fn sorcery(name: &str, rest: &str) -> String {
    format!("Name:{name}\nManaCost:2 G\nTypes:Sorcery\n{rest}")
}

fn enters(name: &str, rest: &str) -> String {
    format!("Name:{name}\nManaCost:2 G\nTypes:Creature Wizard\nPT:2/2\n{ETB}\n{rest}")
}

fn holds(text: &str, parts: &[&str]) {
    let card = read(text);
    let all = format!("{}{}", card.statics, card.abilities.join("\n"));
    for part in parts {
        assert!(all.contains(part), "`{part}` is missing from:\n{all}");
    }
}

fn holds_with_tokens(text: &str, parts: &[&str]) {
    let card = read_with_tokens(text);
    let all = format!("{}{}", card.statics, card.abilities.join("\n"));
    for part in parts {
        assert!(all.contains(part), "`{part}` is missing from:\n{all}");
    }
}

fn refuses(text: &str) {
    assert!(refused(text), "must refuse:\n{text}");
}

#[test]
fn a_trigger_may_choose_up_to_one_mode() {
    let modes = "SVar:Hit:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 2\nSVar:Gain:DB$ GainLife | LifeAmount$ 2";
    holds(
        &enters(
            "Undecided Adept",
            &format!("SVar:Go:DB$ Charm | Choices$ Hit,Gain | MinCharmNum$ 0\n{modes}"),
        ),
        &["modal_triggered!(Trigger::ETB", "mode!(&[])"],
    );
    holds(
        &enters(
            "Greedy Adept",
            &format!(
                "SVar:Go:DB$ Charm | Choices$ Hit,Gain | MinCharmNum$ 0 | CharmNum$ 2\n{modes}"
            ),
        ),
        &["choose = &TriggerModes::up_to(Amount::Fixed(2))"],
    );
}

#[test]
fn two_kinds_of_counters_in_one_sentence() {
    holds(
        &sorcery(
            "Double Tending",
            "A:SP$ PutCounterAll | ValidCards$ Creature.YouCtrl | CounterType$ P1P1 | CounterNum$ 2 | ValidCards2$ Planeswalker.YouCtrl | CounterType2$ LOYALTY",
        ),
        &["CounterKind::P1P1", "CounterKind::Loyalty"],
    );
    refuses(&sorcery(
        "Half Tending",
        "A:SP$ PutCounterAll | ValidCards$ Creature.YouCtrl | CounterType$ P1P1 | CounterNum$ 2 | ValidCards2$ Planeswalker.YouCtrl",
    ));
    // The board alone knows nothing of what this resolution remembered.
    for valid in ["Creature.IsRemembered", "Creature.IsImprinted"] {
        refuses(&sorcery(
            "Lost Tending",
            &format!(
                "A:SP$ PutCounterAll | ValidCards$ {valid} | CounterType$ P1P1 | CounterNum$ 2 | ValidCards2$ Planeswalker.YouCtrl | CounterType2$ LOYALTY"
            ),
        ));
    }
}

#[test]
fn damage_in_one_sentence_stays_one_event() {
    // To a player and their creatures at once: no effect here says both halves
    // together on a target.
    for bad in [
        "A:SP$ DamageAll | ValidTgts$ Player | ValidPlayers$ Targeted | ValidCards$ Creature.TargetedPlayerCtrl | NumDmg$ 3",
        "A:SP$ EachDamage | ValidTgts$ Creature.OppCtrl | DefinedDamagers$ Valid Creature.YouCtrl | Defined$ Targeted | NumDmg$ Count$CardPower",
        "A:SP$ EachDamage | ValidCards$ Creature | EachToItself$ True | NumDmg$ Count$CardPower",
    ] {
        refuses(&sorcery("Split Fire", bad));
    }
}

#[test]
fn a_target_deals_the_damage_itself() {
    let blast = |cards: &str| {
        sorcery(
            "Borrowed Rage",
            &format!(
                "A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ Blast\n\
                 SVar:Blast:DB$ DamageAll | DamageSource$ ParentTarget | ValidCards$ {cards} | NumDmg$ X\n\
                 SVar:X:ParentTargeted$CardPower"
            ),
        )
    };
    holds(
        &blast("Creature.NotDefinedTargeted"),
        &[
            "Effect::ForEachTarget",
            "Effect::EventObjectDealsDamageEach { amount: Amount::TargetPower",
            "exclude_event_object: true",
        ],
    );
    refuses(&blast("Creature.TargetedPlayerCtrl"));
    // Damage passes over an artifact in silence; the sentence must not.
    refuses(&blast("Artifact.YouCtrl"));
    refuses(&blast("Creature.IsRemembered"));
}

#[test]
fn proliferating_a_counted_number_of_times() {
    holds(
        "Name:Endless Study\nManaCost:X U\nTypes:Sorcery\nA:SP$ Proliferate | Amount$ X\nSVar:X:Count$xPaid",
        &["Effect::Repeat { times: Amount::X, effects: &[Effect::Proliferate] }"],
    );
    refuses(
        "Name:Unsaid Study\nManaCost:X U\nTypes:Sorcery\nA:SP$ Proliferate | Amount$ X\nSVar:X:Count$SomethingUnheardOf",
    );
}

#[test]
fn a_counter_put_on_or_taken_off() {
    let jar = |defined: &str| {
        format!(
            "Name:Odd Jar\nManaCost:3\nTypes:Artifact\n\
             A:AB$ AddOrRemoveCounter | Cost$ 1 | Defined$ {defined} | CounterType$ CHARGE | CounterNum$ 1"
        )
    };
    holds(
        &jar("Self"),
        &[
            "Condition::CountersOnSelf(CounterKind::Charge, 1)",
            "Effect::ChooseOne",
            "Effect::RemoveCounterSelf { kind: CounterKind::Charge, n: 1 }",
        ],
    );
    refuses(&jar("Enchanted"));
}

#[test]
fn somebody_else_investigates() {
    holds_with_tokens(
        &sorcery(
            "Fair Verdict",
            "A:SP$ Destroy | ValidTgts$ Creature | SubAbility$ Clue\nSVar:Clue:DB$ Investigate | Defined$ TargetedController",
        ),
        &["Effect::CreateTokensFor { player: PlayerRel::ControllerOfTarget"],
    );
    assert!(refused_with_tokens(&sorcery(
        "Crowd Verdict",
        "A:SP$ Destroy | ValidTgts$ Creature | SubAbility$ Clue\nSVar:Clue:DB$ Investigate | Defined$ Player.NonTargeted",
    )));
}

#[test]
fn an_optional_counter_and_an_optional_clue() {
    holds_with_tokens(
        &enters("Curious Adept", "SVar:Go:DB$ Investigate | Optional$ True"),
        &["Effect::MayDo { effects: &["],
    );
    holds(
        &enters(
            "Modest Adept",
            "SVar:Go:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | Optional$ True",
        ),
        &["Effect::MayDo { effects: &[Effect::AddCounter"],
    );
    refuses(&enters(
        "Foreign Adept",
        "SVar:Go:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | Optional$ Opponent",
    ));
}

#[test]
fn life_totals_become_one_of_those_at_the_table() {
    let levelled = |x: &str| {
        sorcery(
            "Levelling",
            &format!("A:SP$ SetLife | Defined$ Player | LifeAmount$ X\nSVar:X:{x}"),
        )
    };
    holds(
        &levelled("PlayerCountPlayers$LowestLifeTotal"),
        &[
            "Effect::SetLifeTotal { who: PlayerRel::EachPlayer, amount: Amount::LifeTotal(PlayerRel::LeastLifeOrTied) }",
        ],
    );
    holds(
        &levelled("PlayerCountPlayers$HighestLifeTotal"),
        &["Amount::LifeTotal(PlayerRel::MostLifeOrTied)"],
    );
    refuses(&levelled("PlayerCountOpponents$LowestLifeTotal"));
}

#[test]
fn tokens_with_entry_words_of_their_own() {
    holds_with_tokens(
        &sorcery(
            "Shared Raid",
            "A:SP$ Token | ValidTgts$ Opponent | TokenOwner$ TargetedAndYou | TokenScript$ r_1_1_goblin",
        ),
        &["Effect::CreateTokensFor { player: PlayerRel::YouAndTargetOpponent"],
    );
    // "You and target player" may be you alone, which that relation is not.
    assert!(refused_with_tokens(&sorcery(
        "Loose Raid",
        "A:SP$ Token | ValidTgts$ Player | TokenOwner$ TargetedAndYou | TokenScript$ r_1_1_goblin",
    )));
    holds_with_tokens(
        &sorcery(
            "Sleepy Gift",
            "A:SP$ Token | ValidTgts$ Player | TokenOwner$ ThisTargetedPlayer | TokenTapped$ True | TokenScript$ r_1_1_goblin",
        ),
        &[
            "Effect::CreateTokenSized",
            "who: PlayerRel::Chosen, tapped: true",
        ],
    );
    assert!(refused_with_tokens(&sorcery(
        "Angry Gift",
        "A:SP$ Token | ValidTgts$ Player | TokenOwner$ ThisTargetedPlayer | TokenAttacking$ True | TokenScript$ r_1_1_goblin",
    )));
}

#[test]
fn amounts_of_night_and_of_counters_of_every_kind() {
    let bite = |x: &str| {
        sorcery(
            "Moon Bite",
            &format!("A:SP$ Pump | ValidTgts$ Creature | NumAtt$ +X\nSVar:X:{x}"),
        )
    };
    holds(
        &bite("Count$Night.4.1"),
        &[
            "Amount::IfCondition { condition: &Condition::IsNight, then: &Amount::Fixed(4), otherwise: &Amount::Fixed(1) }",
        ],
    );
    refuses(&bite("Count$Night.Many.1"));
    // The spell itself carries no counters.
    refuses(&bite("Count$CardCounters.ALL"));
    holds(
        "Name:Full Shelf\nManaCost:3\nTypes:Artifact\n\
             A:AB$ PumpAll | Cost$ T | ValidCards$ Creature.YouCtrl | NumAtt$ +X\nSVar:X:Count$CardCounters.ALL",
        &["Amount::TotalCountersOnSource"],
    );
}

#[test]
fn radiance_reaches_everything_that_shares_a_colour() {
    holds(
        &sorcery(
            "Bright Lesson",
            "A:SP$ DealDamage | ValidTgts$ Creature | Radiance$ True | NumDmg$ 2",
        ),
        &[
            "Effect::DealDamageEach { amount: Amount::Fixed(2)",
            "Filter::Or(&[Filter::Reference, Filter::SharesAColorWith(&Filter::Reference)])",
        ],
    );
    holds(
        &sorcery(
            "Warm Lesson",
            "A:SP$ Untap | ValidTgts$ Creature | Radiance$ True | SubAbility$ Grow\n\
             SVar:Grow:DB$ Pump | Defined$ ParentTarget | Radiance$ True | NumAtt$ +2",
        ),
        &["Effect::UntapAll", "Effect::PumpFilter"],
    );
    refuses(&sorcery(
        "Quiet Lesson",
        "A:SP$ Tap | ValidTgts$ Creature | Radiance$ True",
    ));
    refuses(&sorcery(
        "Double Lesson",
        "A:SP$ DealDamage | ValidTgts$ Creature | TargetMin$ 2 | TargetMax$ 2 | Radiance$ True | NumDmg$ 2",
    ));
}

#[test]
fn keywords_shared_out_one_by_one() {
    let drill = |words: &str| {
        format!(
            "Name:Drill Post\nManaCost:3 W\nTypes:Enchantment\n\
             T:Mode$ Phase | Phase$ BeginCombat | TriggerZones$ Battlefield | Execute$ Go\n\
             SVar:Go:DB$ PumpAll | ValidCards$ Creature.YouCtrl | KW$ {words} | SharedKeywordsZone$ Battlefield | SharedRestrictions$ Creature.YouCtrl"
        )
    };
    holds(
        &drill("Flying & Trample"),
        &[
            "Filter::HasKeyword(KeywordSet::FLYING)",
            "Filter::HasKeyword(KeywordSet::TRAMPLE)",
            "keywords: KeywordSet::TRAMPLE",
        ],
    );
    // Every landwalk is a keyword of its own.
    refuses(&drill("Flying & Landwalk"));
}

#[test]
fn a_counter_of_your_choice() {
    holds(
        &sorcery(
            "Careful Training",
            "A:SP$ PutCounter | ValidTgts$ Creature | CounterType$ Flying,Lifelink,P1P1",
        ),
        &[
            "Effect::PutCounterChoice { target: TargetSpec::Object(",
            "CounterKind::Lifelink",
        ],
    );
    refuses(&sorcery(
        "Careless Training",
        "A:SP$ PutCounter | ValidTgts$ Creature | CounterType$ Flying,Lifelink,P1P1 | RandomType$ True",
    ));
}

#[test]
fn an_unless_price_of_several_things() {
    let toll = |cost: &str| {
        enters(
            "Heavy Toll",
            &format!("SVar:Go:DB$ Sacrifice | UnlessCost$ {cost} | UnlessPayer$ You"),
        )
    };
    holds(
        &toll("Sac<3/Forest>"),
        &[
            "Effect::PlayerMaySacrificeNOr { player: PlayerRel::You",
            "count: 3",
        ],
    );
    holds(
        &toll("Discard<2/Card>"),
        &[
            "Condition::AmountAtLeast(Amount::HandSize(PlayerRel::You), 2)",
            "Effect::ChooseOne { choices: &[Effect::DiscardForPlayers { who: PlayerRel::You, count: 2 }, Effect::SacrificeSelf",
        ],
    );
    holds(
        &toll("SubCounter<2/CHARGE>"),
        &[
            "Condition::CountersOnSelf(CounterKind::Charge, 2)",
            "Effect::RemoveCounterSelf { kind: CounterKind::Charge, n: 2 }",
        ],
    );
    // Two of a kind, and two things at once, are one price of several objects.
    holds(
        &toll("Discard<2/Land>"),
        &["objects: Some((&CostPart::Discard(&Filter::LAND), 2)), life: 0,"],
    );
    holds(
        &toll("Discard<2/Card> PayLife<2>"),
        &["objects: Some((&CostPart::Discard(&Filter::Any), 2)), life: 2,"],
    );
    // One of two prices takes one `CostPart` each, and several things are none.
    let either = |cost: &str| {
        enters(
            "Double Toll",
            &format!(
                "SVar:Go:DB$ GenericChoice | Choices$ One,Other | TempRemember$ Chooser | Defined$ Opponent | AILogic$ PayUnlessCost\n\
                 SVar:One:DB$ DealDamage | NumDmg$ 3 | Defined$ Remembered | UnlessCost$ {cost} | UnlessPayer$ Remembered\n\
                 SVar:Other:DB$ DealDamage | NumDmg$ 3 | Defined$ Remembered | UnlessCost$ Discard<1/Card> | UnlessPayer$ Remembered"
            ),
        )
    };
    holds(
        &either("Sac<1/Permanent>"),
        &["Effect::PlayerMayPayOneOfCostsOr"],
    );
    refuses(&either("Sac<2/Permanent>"));
    refuses(&either("Discard<1/Random>"));
}

#[test]
fn drawing_as_the_price_of_a_trigger() {
    let deal = |cost: &str| {
        enters(
            "Hasty Deal",
            &format!("SVar:Go:AB$ LoseLife | Cost$ {cost} | LifeAmount$ 2"),
        )
    };
    holds(
        &deal("Draw<2/You>"),
        &["Effect::MayDo { effects: &[Effect::draw(2), Effect::LoseLife"],
    );
    // Drawing first and discarding for it is one offer, not two.
    let loot = read(&enters(
        "Nimble Deal",
        "SVar:Go:AB$ Discard | Cost$ Draw<1/You> | Defined$ You | Mode$ TgtChoose | NumCards$ 1",
    ));
    assert_eq!(loot.abilities[0].matches("Effect::draw(1)").count(), 1);
    refuses(&deal("Draw<2/Opponent>"));
    // As many as the source has counters, or had when it left.
    let counted = |count: &str| {
        enters(
            "Marked Deal",
            &format!(
                "SVar:Go:AB$ LoseLife | Cost$ Draw<X/You> | Defined$ You | LifeAmount$ X\nSVar:X:{count}"
            ),
        )
    };
    holds(
        &counted("Count$CardCounters.ALL"),
        &[
            "Effect::DrawCards { amount: Amount::TotalCountersOnSource }, Effect::LoseLife { amount: Amount::TotalCountersOnSource",
        ],
    );
    refuses(&counted("Count$CardCounters.UNKNOWN"));
}

#[test]
fn a_loyalty_ability_is_not_any_activated_ability() {
    let stop = |valid: &str| {
        sorcery(
            "Quiet Word",
            &format!("A:SP$ Counter | TargetType$ Activated | ValidTgts$ {valid}"),
        )
    };
    holds(&stop("Artifact"), &["Filter::ActivatedAbilityFrom("]);
    refuses(&stop("Planeswalker"));
}

#[test]
fn several_created_tokens_get_counters() {
    let song = |number: &str, after: &str| {
        sorcery(
            "Twin Song",
            &format!(
                "A:SP$ Token | TokenScript$ r_1_1_goblin | TokenAmount$ {number} | RememberTokens$ True | SubAbility$ DBCount\n\
                 SVar:DBCount:DB$ PutCounter | Defined$ Remembered | CounterType$ P1P1 | CounterNum$ 2 | {after}\n\
                 SVar:DBClean:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    holds_with_tokens(
        &song("2", "SubAbility$ DBClean"),
        &[
            "Effect::CreateTokenN {",
            "Effect::AddCounterCreatedTokens { kind: CounterKind::P1P1, amount: Amount::Fixed(2) }",
        ],
    );
    holds_with_tokens(
        &song(
            "1",
            "ConditionDefined$ Self | ConditionPresent$ Card.wasCastFromGraveyard | SubAbility$ DBClean",
        ),
        &["Effect::IfCastFromGraveyard { effects: &[Effect::AddCounterCreatedTokens {"],
    );
    holds_with_tokens(
        &song(
            "1",
            "ConditionDefined$ Self | ConditionPresent$ Card.wasCast+!wasCastFromYourHand | SubAbility$ DBClean",
        ),
        &["condition: Condition::CastFromOtherThanHand, then: &[Effect::AddCounterCreatedTokens {"],
    );
    assert!(refused_with_tokens(&song(
        "2",
        "ConditionDefined$ Remembered | ConditionPresent$ Card.white | SubAbility$ DBClean",
    )));
    assert!(refused_with_tokens(&song(
        "2",
        "SubAbility$ DBTap\nSVar:DBTap:DB$ Tap | Defined$ Remembered",
    )));
    // An earlier sentence's token gets none of the counters.
    assert!(refused_with_tokens(
        &song("2", "SubAbility$ DBClean").replace(
            "A:SP$ Token",
            "A:SP$ Token | TokenScript$ r_1_1_goblin | SubAbility$ DBMore\nSVar:DBMore:DB$ Token",
        )
    ));
}

#[test]
fn a_second_condition_holds_beside_the_first() {
    let slash = |more: &str| {
        sorcery(
            "Twin Banner",
            &format!(
                "A:SP$ PutCounter | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ 1 | ConditionPresent$ Artifact.YouCtrl | {more}"
            ),
        )
    };
    holds(
        &slash("ConditionPresent2$ Enchantment.YouCtrl"),
        &[
            "Effect::IfCondition { condition: Condition::BattlefieldCount(&",
            "then: &[Effect::IfCondition { condition: Condition::BattlefieldCount(&",
        ],
    );
    refuses(&slash(
        "ConditionPresent2$ Enchantment.YouCtrl | ConditionCompare2$ GE3",
    ));
    refuses(&slash("ConditionPresent2$ Enchantment.TargetedPlayerCtrl"));
}

#[test]
fn a_reanimated_creature_is_sacrificed_at_the_next_end_step() {
    let mockery = |first: &str, said: &str| {
        sorcery(
            "Brief Return",
            &format!(
                "A:SP$ {first} | SubAbility$ DBPump\n\
                 SVar:DBPump:DB$ Pump | Defined$ Targeted | KW$ Haste | AtEOT$ Sacrifice\n\
                 Oracle:{said}"
            ),
        )
    };
    let back =
        "ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouCtrl";
    let sacrifice = "Effect::AtNextEndStep { effects: &[Effect::SacrificeObject { target: TargetSpec::EventObject }] }";
    holds(
        &mockery(back, "It gains haste until end of turn."),
        &[
            sacrifice,
            "KeywordSet::HASTE, duration: Duration::UntilEndOfTurn",
        ],
    );
    holds(
        &mockery(back, "It gains haste."),
        &[
            sacrifice,
            "KeywordSet::HASTE, duration: Duration::Indefinitely",
        ],
    );
    // The delayed trigger follows one object, not two.
    refuses(&mockery(
        &format!("{back} | TargetMin$ 0 | TargetMax$ 2"),
        "They gain haste until end of turn.",
    ));
    refuses(&mockery("Tap | ValidTgts$ Creature.OppCtrl", ""));
    // Another sentence's "until end of turn" ends nothing here.
    holds(
        &mockery(
            back,
            "It gains haste. Creatures you control get +1/+0 until end of turn.",
        ),
        &["KeywordSet::HASTE, duration: Duration::Indefinitely"],
    );
    // No sentence that gives it, no end to read.
    refuses(&mockery(back, "It is hasty."));
    // The creature named must be the one that came back.
    refuses(&mockery(back, "It gains haste.").replace("Defined$ Targeted", "Defined$ Self"));
}

#[test]
fn a_delayed_sacrifice_says_who_does_it() {
    let watched = |said: &str| {
        format!(
            "Name:Snare\nManaCost:2\nTypes:Artifact\n\
             A:AB$ DelayedTrigger | Cost$ T | Mode$ Phase | Phase$ End of Turn | ValidTgts$ Creature | RememberObjects$ Targeted | Execute$ Gone | SpellDescription$ x\n\
             SVar:Gone:DB$ SacrificeAll | Defined$ DelayTriggerRemembered\n\
             Oracle:{said}"
        )
    };
    holds(
        &watched("Sacrifice that creature at the beginning of the next end step."),
        &["Effect::SacrificeObject { target: TargetSpec::EventObject }"],
    );
    holds(
        &watched("That creature's controller sacrifices it at the beginning of the next end step."),
        &["Effect::SacrificeEvent"],
    );
}

#[test]
fn a_choice_can_be_about_the_target() {
    let shape = |defined: &str| {
        sorcery(
            "Bend Shape",
            &format!(
                "A:SP$ GenericChoice | ValidTgts$ Creature | Defined$ {defined} | Choices$ DBUp,DBDown\n\
                 SVar:DBUp:DB$ Pump | Defined$ Targeted | NumAtt$ +2 | NumDef$ -2\n\
                 SVar:DBDown:DB$ Pump | Defined$ Targeted | NumAtt$ -2 | NumDef$ +2"
            ),
        )
    };
    holds(
        &shape("You"),
        &[
            "Effect::ChooseOne { choices: &[Effect::PumpTarget { power: Amount::Fixed(2), toughness: Amount::NegXFixed(2)",
            "Effect::PumpTarget { power: Amount::NegXFixed(2), toughness: Amount::Fixed(2)",
        ],
    );
    refuses(&shape("TargetedController"));
}

#[test]
fn the_controller_of_the_damaging_creature_may_pay() {
    let gift = |payer: &str| {
        format!(
            "Name:Blood Toll\nManaCost:2 B\nTypes:Enchantment\n{}",
            format_args!(
                "T:Mode$ DamageDone | ValidSource$ Creature | ValidTarget$ Opponent | CombatDamage$ True | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
                 SVar:TrigDraw:DB$ Draw | UnlessCost$ PayLife<1> | UnlessPayer$ {payer} | Defined$ TriggeredSourceController | UnlessSwitched$ True"
            ),
        )
    };
    holds(
        &gift("TriggeredSourceController"),
        &["Effect::PlayerMayPayLifeThen { player: PlayerRel::ControllerOfEvent"],
    );
    refuses(&gift("TriggeredSourceOwner"));
}

#[test]
fn a_remembered_target_is_the_target() {
    let trick = |flag: &str, first: &str, body: &str| {
        sorcery(
            "Marked Prey",
            &format!(
                "A:SP$ Pump | ValidTgts$ Creature | NumAtt$ -2 | {flag} | SubAbility$ DBNext\n\
                 SVar:DBNext:DB$ {first} | SubAbility$ DBClean\n\
                 SVar:DBMust:Mode$ {body}\n\
                 SVar:DBClean:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    let must = "MustAttack | ValidCreature$ Card.IsRemembered";
    let plain = "MustAttack | ValidCreature$ Card.Self";
    let effect = "Effect | StaticAbilities$ DBMust | RememberObjects$ Remembered";
    holds(
        &trick("RememberPumped$ True", effect, must),
        &[
            "Effect::ModifyTargets { modifier: Modifier::AttacksEachCombat, duration: Duration::UntilEndOfTurn }",
        ],
    );
    let tap = trick("RememberTargets$ True", "Tap | Defined$ Remembered", plain);
    assert_eq!(refusal_reason(&parse(&tap), &cats(), None), None);
    assert!(diagnose(&parse(&tap), &cats(), None).blockers.is_empty());
    holds(
        &trick("RememberTargets$ True", "Tap | Defined$ Remembered", plain),
        &["Effect::TapTarget"],
    );
    // Another target further down would take over the word.
    refuses(&trick(
        "RememberTargets$ True",
        "Tap | ValidTgts$ Creature.OppCtrl | SubAbility$ DBAgain\nSVar:DBAgain:DB$ Untap | Defined$ Remembered",
        plain,
    ));
    refuses(&trick(
        "RememberTargets$ True",
        "DestroyAll | ValidCards$ Creature.!IsRemembered",
        plain,
    ));
}

#[test]
fn each_created_token_gets_a_counter_of_your_choice() {
    let call = |more: &str| {
        sorcery(
            "Call of the Pair",
            &format!(
                "A:SP$ Token | TokenScript$ r_1_1_goblin | TokenAmount$ 2 | RememberTokens$ True | SubAbility$ DBCount\n\
                 SVar:DBCount:DB$ PutCounter | Defined$ Remembered | CounterType$ Reach,Trample | CounterNum$ 1 | {more}SubAbility$ DBClean\n\
                 SVar:DBClean:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    holds_with_tokens(
        &call("CounterTypePerDefined$ True | "),
        &[
            "Effect::RepeatEachObject { zone: ZoneSel::Battlefield, filter: &Filter::Any, only_found: true, then: &[Effect::PutCounterChoice { target: TargetSpec::EventObject",
        ],
    );
    // One question for all of them is another sentence.
    assert!(refused_with_tokens(&call("")));
}

#[test]
fn revealed_cards_make_creatures_bigger() {
    let talk = |valid: &str, power: &str| {
        enters(
            "Talkative Elder",
            &format!(
                "SVar:Go:DB$ PeekAndReveal | Defined$ Player | RememberRevealed$ True | SubAbility$ DBPump\n\
                 SVar:DBPump:DB$ PumpAll | ValidCards$ {valid} | NumAtt$ {power} | NumDef$ +X | SubAbility$ DBDraw\n\
                 SVar:DBDraw:DB$ Draw | Defined$ Player | SubAbility$ DBClean\n\
                 SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
                 SVar:X:Remembered$Valid Card.nonLand"
            ),
        )
    };
    holds(
        &talk("Creature.YouCtrl", "+X"),
        &[
            "Effect::PumpFilter { filter: &",
            "power: Amount::ThisWayBy { what: ThisWay::Revealed(",
        ],
    );
    refuses(&talk("Creature.IsRemembered", "+X"));
    refuses(&talk("Creature.YouCtrl", "-X"));
}

#[test]
fn every_creature_of_that_name_too() {
    let same = "ValidCards$ Targeted.sameName+Other";
    let shrink = |second: &str| {
        sorcery(
            "Name Rot",
            &format!(
                "A:SP$ Pump | ValidTgts$ Creature | NumAtt$ -2 | NumDef$ -2 | SubAbility$ DBAll\n\
                 SVar:DBAll:DB$ PumpAll | {second}"
            ),
        )
    };
    holds(
        &shrink(&format!("{same} | NumAtt$ -2 | NumDef$ -2")),
        &[
            "Filter::Or(&[Filter::IsRemembered, Filter::SharesNameWithRemembered])",
            "Effect::RememberTargetsThen { then: &[Effect::PumpFilter {",
        ],
    );
    let burn = |second: &str| {
        sorcery(
            "Name Burn",
            &format!(
                "A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 4 | DamageMap$ True | SubAbility$ DBAll\n\
                 SVar:DBAll:DB$ DamageAll | {second} | SubAbility$ DBDone\n\
                 SVar:DBDone:DB$ DamageResolve"
            ),
        )
    };
    holds(
        &burn(&format!("{same} | NumDmg$ 4")),
        &[
            "Effect::RememberTargetsThen { then: &[Effect::DealDamageEach { amount: Amount::Fixed(4)",
        ],
    );
    // Others that get something else are another sentence, and so are others
    // of any name.
    refuses(&shrink(&format!("{same} | NumAtt$ -1 | NumDef$ -2")));
    refuses(&burn(&format!("{same} | NumDmg$ 2")));
    refuses(&burn("ValidCards$ Targeted.sameName | NumDmg$ 4"));
}

#[test]
fn overload_replaces_target_in_every_instruction() {
    let slip = |static_line: &str| {
        sorcery(
            "Slip Past",
            &format!(
                "K:Overload:3 G\n\
                 A:SP$ Pump | ValidTgts$ Creature.YouCtrl | NumAtt$ +1 | RememberPumped$ True | SubAbility$ DBFree\n\
                 SVar:DBFree:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ Free | SubAbility$ DBClean\n\
                 SVar:Free:{static_line}\n\
                 SVar:DBClean:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    holds(
        &slip("Mode$ CantBlockBy | ValidAttacker$ Card.IsRemembered"),
        &[
            "mode!(&[Effect::PumpTarget {",
            "mode!(&[Effect::PumpFilter { filter: &",
            "Effect::continuous(&Filter::YOUR_CREATURE, Modifier::CantBeBlockedBy(&Filter::Any), Duration::UntilEndOfTurn)], cost_override",
        ],
    );
    // "Each creature attacks if able" is about the creatures of now, and a
    // continuous effect would also reach the ones that come later.
    refuses(&slip("Mode$ MustAttack | ValidCreature$ Card.IsRemembered"));
}

/// A permanent of `types` with one triggered line.
fn trigger_of(types: &str, name: &str, body: &str) -> String {
    format!("Name:{name}\nManaCost:2 G\nTypes:{types}\n{body}\nOracle:none.")
}

#[test]
fn damage_goes_to_what_the_creature_attacks() {
    let sting = |who: &str, rest: &str| {
        trigger_of(
            "Enchantment",
            "Marching Sting",
            &format!(
                "T:Mode$ Attacks | ValidCard$ {who} | TriggerZones$ Battlefield | Execute$ Sting | TriggerDescription$ x\n\
                 SVar:Sting:DB$ DealDamage | {rest}"
            ),
        )
    };
    let attacked = "Defined$ TriggeredDefender.Opponent & Valid Planeswalker.TriggeredDefender";
    holds(
        &sting("Creature.YouCtrl", &format!("{attacked} | NumDmg$ 1")),
        &[
            "Effect::DealDamageToAttackedBy { attacker: TargetSlot::EventObject, by_attacker: false, amount: Amount::Fixed(1) }",
        ],
    );
    holds(
        &sting(
            "Creature.YouCtrl",
            &format!("{attacked} | DamageSource$ TriggeredAttackerLKICopy | NumDmg$ 1"),
        ),
        &["by_attacker: true"],
    );
    // Half of "the player or planeswalker" is another sentence.
    refuses(&sting(
        "Creature.YouCtrl",
        "Defined$ Valid Planeswalker.TriggeredDefender | NumDmg$ 1",
    ));
    refuses(&sting(
        "Creature.YouCtrl",
        &format!("{attacked} | DamageSource$ Remembered | NumDmg$ 1"),
    ));
}

#[test]
fn excess_damage_goes_to_the_controller() {
    let spill = |rest: &str| {
        sorcery(
            "Overflow",
            &format!("A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 4 | {rest}"),
        )
    };
    holds(
        &spill("ExcessDamage$ TargetedController"),
        &[
            "Effect::DealDamageExcessToController { dealer: TargetSlot::This, to: TargetSlot::First, amount: Amount::Fixed(4), only_with_trample: false }",
        ],
    );
    refuses(&spill("ExcessDamage$ You"));
    let bite = |rest: &str| {
        sorcery(
            "Tusk Through",
            &format!(
                "A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ Bite\n\
                 SVar:Bite:DB$ DealDamage | ValidTgts$ Creature.YouDontCtrl | NumDmg$ X | DamageSource$ ParentTarget | ExcessDamage$ ThisTargetedController | {rest}\n\
                 SVar:X:ParentTargeted$CardPower"
            ),
        )
    };
    holds(
        &bite("ExcessDamageCondition$ Card.withTrample"),
        &[
            "dealer: TargetSlot::First, to: TargetSlot::Second, amount: Amount::TargetPower, only_with_trample: true",
        ],
    );
    refuses(&bite("ExcessDamageCondition$ Card.withDeathtouch"));
}

#[test]
fn the_enchanted_or_the_entering_creature_fights() {
    let aura = |who: &str| {
        trigger_of(
            "Enchantment Aura",
            "Fists of Moss",
            &format!(
                "K:Enchant:Creature.YouCtrl:creature you control\n\
                 T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Brawl | TriggerDescription$ x\n\
                 SVar:Brawl:DB$ Fight | Defined$ {who} | ValidTgts$ Creature.OppCtrl | TargetMin$ 0 | TargetMax$ 1"
            ),
        )
    };
    holds(
        &aura("Enchanted"),
        &["Effect::Fight { fighter: TargetSlot::Attached, foe: TargetSlot::First }"],
    );
    refuses(&aura("Remembered"));
    let host = |mode: &str| {
        trigger_of(
            "Enchantment",
            "Brawl Pit",
            &format!(
                "T:{mode} | TriggerZones$ Battlefield | Execute$ Brawl | TriggerDescription$ x\n\
                 SVar:Brawl:DB$ Fight | Defined$ TriggeredCardLKICopy | ValidTgts$ Creature.OppCtrl"
            ),
        )
    };
    holds(
        &host(
            "Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.YouCtrl",
        ),
        &["Effect::Fight { fighter: TargetSlot::EventObject, foe: TargetSlot::First }"],
    );
    // A step's trigger names no creature.
    refuses(&host("Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You"));
}

#[test]
fn a_token_named_after_a_card_is_that_card() {
    let badger = "Name:Moss Badger\nManaCost:1 G G\nTypes:Creature Wizard\nPT:2/2\nK:Trample\nAI:RemoveDeck:Random\nOracle:Trample";
    let ban = "Name:Hob's Ban\nManaCost:no cost\nTypes:Land\nK:Defender\nOracle:Defender";
    let ogre = "Name:Moss Ogre\nManaCost:1 G\nTypes:Creature Wizard\nPT:*/1+*\n\
                S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ Y\n\
                SVar:X:Count$ValidGraveyard Card$CardTypes\nSVar:Y:SVar$X/Plus.1\nOracle:x";
    let tokens = TokenLookup::held(&[
        ("card__moss_badger", badger),
        ("card__hobs_ban", ban),
        ("card__moss_ogre", ogre),
    ]);
    let caller = |rest: &str| {
        parse(&format!(
            "Name:Caller\nManaCost:2\nTypes:Artifact\nA:AB$ CopyPermanent | Cost$ T | {rest}"
        ))
    };
    let read = |rest: &str| {
        let script = caller(rest);
        transcode(&script, &cats(), Some(&tokens)).map(|body| body.abilities.join("\n"))
    };
    let one = read("DefinedName$ Moss Badger").expect("a named card's token");
    let constant = "generated_tokens::MOSS_BADGER_2_2_GREEN_TRAMPLE_CARD";
    assert!(one.contains(constant), "{one}");
    let ten = read("DefinedName$ Moss Badger | NumCopies$ 10").expect("ten of them");
    assert!(ten.contains("Amount::Fixed(10)"), "{ten}");
    let tapped = read("DefinedName$ Hob's Ban | TokenTapped$ True").expect("tapped");
    assert!(tapped.contains("tapped: true"), "{tapped}");
    // Nobody wrote this card, and nothing is known about it.
    assert!(read("DefinedName$ Moss Weasel").is_none());
    // The ledger is asked for the card's token as for any other.
    assert_eq!(
        crate::scriptgen::token_stems(&caller("DefinedName$ Moss Badger")),
        ["card__moss_badger"]
    );
    // A copy of a target stays one.
    let copied = read("ValidTgts$ Creature | Defined$ Targeted").expect("a copy");
    assert!(copied.contains("Effect::CreateTokenCopy"), "{copied}");

    let body = tokens
        .body("card__moss_badger", &cats())
        .expect("the token");
    for part in [
        "ColorSet::",
        "mana_cost: mana!(\"{1}{G}{G}\"),",
        "KeywordSet::TRAMPLE",
    ] {
        assert!(body.literal.contains(part), "{}", body.literal);
    }
    let ogre = tokens
        .body("card__moss_ogre", &cats())
        .expect("a size of its own");
    assert!(
        ogre.literal.contains("toughness_plus: 1"),
        "{}",
        ogre.literal
    );
    // Its rules box says what the card's does; a creature with keywords
    // alone needs no words.
    assert_eq!(ogre.card.as_deref(), Some("Moss Ogre"));
    let said = ogre
        .say("Moss Ogre's size is \"big\".")
        .expect("one ability");
    assert!(
        said.literal
            .contains("    words: &[\"Moss Ogre's size is \\\"big\\\".\"],\n    ..TokenDef"),
        "{}",
        said.literal
    );
    let plain = body.clone().say("Trample").expect("no ability");
    assert_eq!(plain.literal, body.literal);
    assert!(body.say("{T}: Add {G}.").is_none(), "another card's text");
    let land = tokens.body("card__hobs_ban", &cats()).expect("the land");
    assert!(!land.literal.contains("mana_cost"), "{}", land.literal);
}

/// Without a sentence for each of its abilities the token would show a count
/// instead of its rules, so such a card is not read.
#[test]
fn a_card_whose_text_does_not_fit_is_no_token() {
    let slug = |oracle: &str| {
        let slug = format!(
            "Name:Bog Slug\nManaCost:1 G\nTypes:Creature Wizard\nPT:1/1\n\
             A:AB$ Draw | Cost$ T | SpellDescription$ x\nOracle:{oracle}"
        );
        TokenLookup::held(&[("card__bog_slug", slug.as_str())]).body("card__bog_slug", &cats())
    };
    assert!(slug("Trample\\n{T}: Draw a card.").is_some());
    assert!(slug("Trample").is_none());
    assert!(slug("{T}: Draw a card.\\nBog Slug can't block.").is_none());
}

/// An artifact with one activated ability of the lines `body`.
fn gadget(name: &str, body: &str) -> String {
    trigger_of("Artifact", name, body)
}

#[test]
fn what_was_done_this_way_is_counted() {
    let paid = |def: &str| {
        gadget(
            "Costly Study",
            &format!(
                "A:AB$ Draw | Cost$ T | NumCards$ 2 | RememberDrawn$ AllReplaced | SubAbility$ Pay\n\
                 SVar:Pay:DB$ LoseLife | Defined$ You | LifeAmount$ Y | SubAbility$ Done\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True\n\
                 SVar:Y:{def}"
            ),
        )
    };
    holds(
        &paid("Remembered$Amount"),
        &["Effect::LoseLife { amount: Amount::ThisWay(ThisWay::Drawn), target: PlayerRel::You }"],
    );
    // What the cards are is more than how many there were.
    refuses(&paid("Remembered$CardManaCost"));
    let advice = |rest: &str| {
        gadget(
            "Kind Advice",
            &format!(
                "A:AB$ PutCounterAll | Cost$ T | ValidCards$ Creature.YouCtrl | CounterType$ P1P1 | CounterNum$ 1 | {rest} | SubAbility$ Then\n\
                 SVar:Then:DB$ Draw | ConditionCheckSVar$ X | ConditionSVarCompare$ GE2 | SubAbility$ Done\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True\n\
                 SVar:X:Count$RememberedNumber"
            ),
        )
    };
    holds(
        &advice("RememberAmount$ True"),
        &["Condition::AmountAtLeast(Amount::ThisWay(ThisWay::CountersPut(CounterKind::P1P1)), 2)"],
    );
    refuses(&advice("RememberAmount$ Some"));
}

#[test]
fn when_you_do_waits_for_the_counter() {
    let polish = |put: &str, line: &str| {
        gadget(
            "Polished Idol",
            &format!(
                "A:AB$ PutCounter | Cost$ T | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | {put} | SubAbility$ Do\n\
                 SVar:Do:DB$ ImmediateTrigger | {line} | Execute$ Burn | SubAbility$ Done\n\
                 SVar:Burn:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 2\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    let waits = &[
        "Effect::ReflexiveTrigger { when: ReflexiveWhen::ThisWay(ThisWay::CountersPut(CounterKind::P1P1)), once: true, condition: None",
    ];
    holds(
        &polish(
            "RememberPut$ True",
            "ConditionDefined$ Remembered | ConditionPresent$ Card",
        ),
        waits,
    );
    holds(
        &polish(
            "RememberAmount$ True",
            "TriggerAmount$ Count$RememberedNumber",
        ),
        waits,
    );
    // One trigger for each of something else is another sentence.
    refuses(&polish(
        "RememberAmount$ True",
        "TriggerAmount$ Count$CardCounters.P1P1",
    ));
    let feast = gadget(
        "Heavy Tome",
        "A:AB$ Draw | Cost$ T | NumCards$ 4 | RememberDrawn$ AllReplaced | SubAbility$ Do\n\
         SVar:Do:DB$ ImmediateTrigger | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE4 | Execute$ Burn | SubAbility$ Done\n\
         SVar:Burn:DB$ DealDamage | ValidTgts$ Any | NumDmg$ 2\n\
         SVar:Done:DB$ Cleanup | ClearRemembered$ True",
    );
    holds(
        &feast,
        &[
            "when: ReflexiveWhen::ThisWay(ThisWay::Drawn), once: true",
            "Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Drawn), 4)",
        ],
    );
}

#[test]
fn each_of_those_creatures_gets_the_counter() {
    let pack = |rest: &str| {
        trigger_of(
            "Enchantment",
            "Pack Lessons",
            &format!(
                "T:Mode$ DamageDoneOnce | CombatDamage$ True | ValidSource$ Creature.YouCtrl | ValidTarget$ Player | TriggerZones$ Battlefield | Execute$ Grow | TriggerDescription$ x\n\
                 SVar:Grow:DB$ {rest} | SubAbility$ More\n\
                 SVar:More:DB$ Draw"
            ),
        )
    };
    holds(
        &pack("PutCounter | Defined$ TriggeredSources | CounterType$ P1P1 | CounterNum$ 1"),
        &[
            "Trigger::GroupDealsCombatDamageToPlayer(&",
            "Effect::RepeatEachObject { zone: ZoneSel::Battlefield, filter: &Filter::Any, only_found: true, then: &[Effect::AddCounterFilter { filter: &Filter::Reference",
        ],
    );
    refuses(&pack("Pump | Defined$ TriggeredSources | NumAtt$ +1"));
}

#[test]
fn the_first_damage_of_the_turn() {
    let hero = |rest: &str| {
        trigger_of(
            "Creature Human",
            "Stubborn Hero",
            &format!(
                "PT:2/5\n\
                 T:Mode$ DamageDoneOnce | {rest} | TriggerZones$ Battlefield | Execute$ Grow | TriggerDescription$ x\n\
                 SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ X\n\
                 SVar:X:TriggerCount$DamageAmount"
            ),
        )
    };
    holds(
        &hero("ValidTarget$ Card.Self | FirstTime$ True"),
        &["Trigger::DealtDamageFirstTimeEachTurn(&Filter::This)"],
    );
    holds(
        &hero("ValidTarget$ Card.Self"),
        &["Trigger::DealtDamage(&Filter::This)"],
    );
    refuses(&hero("ValidTarget$ You | FirstTime$ True"));
    refuses(&hero("ValidTarget$ Card.Self | FirstTime$ Some"));
}

#[test]
fn another_counter_of_a_kind_it_has() {
    let more = |rest: &str| {
        gadget(
            "More of That",
            &format!(
                "A:AB$ PutCounter | Cost$ T | {rest} | CounterType$ ExistingCounter | CounterNum$ 1"
            ),
        )
    };
    holds(
        &more("ValidTgts$ Creature.YouCtrl"),
        &["choices: &[], amount: Amount::Fixed(1) }"],
    );
    refuses(&more("Defined$ Self"));
    refuses(&more("ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 2"));
    refuses(&more("ValidTgts$ Creature | OnlyNewKind$ True"));
}

#[test]
fn if_you_do_not_draw_a_card_this_way() {
    let tinker = |rest: &str| {
        gadget(
            "Tinker's Bench",
            &format!(
                "A:AB$ PeekAndReveal | Cost$ T | RevealOptional$ True | RememberRevealed$ True | NoPeek$ True | SubAbility$ Take\n\
                 SVar:Take:DB$ Draw | ConditionDefined$ Remembered | ConditionPresent$ Artifact | ConditionCompare$ GE1 | RememberDrawn$ True | SubAbility$ Else\n\
                 SVar:Else:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 2 | ConditionCheckSVar$ X | {rest} | SubAbility$ Done\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True\n\
                 SVar:X:Remembered$Valid Card.YouOwn+inZoneHand"
            ),
        )
    };
    holds(
        &tinker("ConditionSVarCompare$ EQ0"),
        &[
            "Effect::MayDo { effects: &[Effect::RevealTop {",
            "Effect::IfCondition { condition: Condition::Not(&Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Drawn), 1)), then: &[",
        ],
    );
    refuses(&tinker("ConditionSVarCompare$ GE1"));
}

#[test]
fn a_further_sentence_about_the_second_target() {
    let pounce = |rest: &str| {
        sorcery(
            "Startled Leap",
            &format!(
                "A:SP$ GainLife | ValidTgts$ Player | LifeAmount$ 2 | SubAbility$ Grow\n\
                 SVar:Grow:DB$ Pump | ValidTgts$ Creature | NumAtt$ +1 | SubAbility$ Then\n\
                 SVar:Then:DB$ {rest}"
            ),
        )
    };
    holds(
        &pounce("Untap | Defined$ ParentTarget"),
        &["Effect::WithSecondTarget(&[Effect::UntapTarget])"],
    );
    refuses(&pounce("Untap | Defined$ ParentTarget | UntapUpTo$ True"));
}

#[test]
fn a_counter_that_makes_a_creature_something_else() {
    let turn = |rest: &str| {
        gadget(
            "Fossil Lens",
            &format!(
                "A:AB$ PutCounter | Cost$ T | ValidTgts$ Creature | CounterType$ OIL | CounterNum$ 1 | RememberCards$ True | SubAbility$ Be\n\
                 SVar:Be:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ Turned | ForgetOnMoved$ Battlefield | ForgetCounter$ OIL | Duration$ Permanent | SubAbility$ Done\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True\n\
                 SVar:Turned:Mode$ Continuous | Affected$ Card.IsRemembered | SetPower$ 5 | SetToughness$ 5 | SetColor$ Green | {rest}"
            ),
        )
    };
    holds(
        &turn("AddType$ Wizard | RemoveCreatureTypes$ True"),
        &[
            "Modifier::ReplaceCreatureTypes(",
            "Modifier::SetColor(",
            "Duration::WhileCounterRemains(",
        ],
    );
    holds(&turn("AddType$ Wizard"), &["Modifier::AddSubtype("]);
    refuses(&turn("RemoveCreatureTypes$ True"));
}

#[test]
fn what_nobody_asks_about_is_not_remembered() {
    let dig = |rest: &str| {
        gadget(
            "Quiet Lens",
            &format!(
                "A:AB$ Dig | Cost$ T | DigNum$ 6 | ChangeNum$ 1 | Optional$ True | ChangeValid$ Creature | RememberChanged$ True | RestRandomOrder$ True{rest}"
            ),
        )
    };
    holds(&dig(""), &["Effect::"]);
    refuses(&dig(" | DestinationZone$ Exile"));
    refuses(&dig(
        " | SubAbility$ More\nSVar:More:DB$ GainLife | LifeAmount$ X\nSVar:X:Remembered$CardToughness.Odd",
    ));
}

#[test]
fn the_second_target_bites_the_first() {
    let grapple = |power: &str, end: &str| {
        sorcery(
            "Pinned Down",
            &format!(
                "A:SP$ Animate | ValidTgts$ Creature.OppCtrl | RemoveAllAbilities$ True | RememberTargets$ True | SubAbility$ Mine\n\
                 SVar:Mine:DB$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ Hit\n\
                 SVar:Hit:DB$ DealDamage | Defined$ Remembered | NumDmg$ X | DamageSource$ ParentTarget{end}\n\
                 SVar:X:{power}"
            ),
        )
    };
    holds(
        &grapple("ParentTargeted$CardPower", ""),
        &[
            "Effect::DamageEqualToPower { dealer: TargetSlot::Second, to: TargetSlot::First }",
            "second_targets = Some(",
        ],
    );
    refuses(&grapple("ParentTargeted$CardToughness", ""));
}

#[test]
fn some_spells_are_countered_to_exile() {
    let decree = |kind: &str| {
        sorcery(
            "Kept Word",
            &format!(
                "A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | ConditionCheckSVar$ X | ConditionSVarCompare$ EQ0 | SubAbility$ Keep\n\
                 SVar:Keep:DB$ Counter | Defined$ Targeted | Destination$ Exile | ConditionCheckSVar$ X | ConditionSVarCompare$ {kind} | RememberCountered$ True | SubAbility$ Cast\n\
                 SVar:Cast:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ Free | Duration$ Permanent | ForgetOnMoved$ Exile | SubAbility$ Done\n\
                 SVar:Free:Mode$ Continuous | MayPlay$ True | MayPlayWithoutManaCost$ True | Affected$ Card.IsRemembered+nonLand | AffectedZone$ Exile\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True\n\
                 SVar:X:Targeted$Valid Permanent"
            ),
        )
    };
    holds(
        &decree("GE1"),
        &[
            "Effect::IfTargetMatchesElse { filter: &",
            "then: &[Effect::CaptureAffected { first: &[Effect::CounterTargetSpellToExile]",
            "otherwise: &[Effect::CounterTargetSpell] }",
        ],
    );
    refuses(&decree("GE2"));
}

#[test]
fn a_card_exiled_from_the_hand_pays() {
    let saga = |cost: &str| {
        format!(
            "Name:Buried Tale\nManaCost:2 R\nTypes:Enchantment Saga\nK:Chapter:1:Tell\n\
             SVar:Tell:AB$ Draw | Cost$ {cost}\nOracle:none."
        )
    };
    holds(
        &saga("ExileFromHand<1/Card>"),
        &[
            "Effect::PlayerMayPayCostThen { player: PlayerRel::You, cost: &CostPart::ExileFromHand(&",
        ],
    );
    refuses(&saga("ExileFromHand<2/Card>"));
}

#[test]
fn a_planeswalker_deals_its_loyalty() {
    let blow = |stat: &str| {
        sorcery(
            "Stern Order",
            &format!(
                "A:SP$ TargetOnly | ValidTgts$ Planeswalker.YouCtrl | SubAbility$ Hit\n\
                 SVar:Hit:DB$ DealDamage | ValidTgts$ Creature.OppCtrl | NumDmg$ Y | DamageSource$ ParentTarget\n\
                 SVar:Y:ParentTargeted${stat}"
            ),
        )
    };
    holds(
        &blow("CardCounters.LOYALTY"),
        &[
            "Effect::ForEachTarget { effects: &[Effect::",
            "Effect::EventObjectDealsDamage { amount: Amount::EventCounters(CounterKind::Loyalty)",
        ],
    );
    refuses(&blow("CardCounters.NOSUCH"));
}

#[test]
fn colours_that_are_there_are_counted_once() {
    let hues = |cap: &str| {
        sorcery(
            "Two Hues",
            &format!(
                "A:SP$ Draw | NumCards$ X | LockInText$ True | SubAbility$ Gain\n\
                 SVar:Gain:DB$ GainLife | LockInText$ True | LifeAmount$ X\n\
                 SVar:X:SVar$W/Plus.U\n\
                 SVar:W:SVar$Whites/LimitMax.{cap}\n\
                 SVar:U:SVar$Blues/LimitMax.1\n\
                 SVar:Whites:SVar$WP/Plus.WS\n\
                 SVar:Blues:SVar$UP/Plus.US\n\
                 SVar:WP:Count$Valid Permanent.White+YouCtrl\n\
                 SVar:UP:Count$Valid Permanent.Blue+YouCtrl\n\
                 SVar:WS:Count$ThisTurnCast_Card.White+YouCtrl\n\
                 SVar:US:Count$ThisTurnCast_Card.Blue+YouCtrl"
            ),
        )
    };
    holds(
        &hues("1"),
        &[
            "Effect::DrawCards { amount: Amount::Sum { left: &Amount::IfCondition {",
            "Effect::GainLife { amount: Amount::Sum { left: &Amount::IfCondition {",
            "Amount::SpellsCastMatchingThisTurn {",
            "then: &Amount::Fixed(1), otherwise: &Amount::Fixed(0) }",
        ],
    );
    refuses(&hues("Z"));
}

#[test]
fn the_greatest_value_among_the_revealed_cards() {
    let fool = |amount: &str| {
        gadget(
            "Lucky Fool",
            &format!(
                "A:AB$ PeekAndReveal | Cost$ T | Defined$ Player | RememberRevealed$ True | SubAbility$ All\n\
                 SVar:All:DB$ Draw | Defined$ Player | SubAbility$ Choose\n\
                 SVar:Choose:DB$ ChoosePlayer | Defined$ You | Choices$ Player.Opponent | Random$ True | SubAbility$ Hit\n\
                 SVar:Hit:DB$ DealDamage | Defined$ ChosenPlayer | NumDmg$ X | SubAbility$ Done\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True | ClearChosenPlayer$ True\n\
                 SVar:X:{amount}"
            ),
        )
    };
    holds(
        &fool("Remembered$GreatestCardManaCost"),
        &[
            "Effect::ForEachPlayer { players: PlayerRel::EachPlayer, effects: &[Effect::RevealTop {",
            "Effect::ChoosePlayerAtRandom { among: PlayerRel::EachOpponent }",
            "Amount::ThisWay(ThisWay::GreatestRevealedManaValue)",
        ],
    );
    refuses(&fool("Remembered$GreatestCardPower"));
}

#[test]
fn life_for_the_first_time_each_turn() {
    let knight = |mode: &str, who: &str, first: &str| {
        gadget(
            "Rested Bell",
            &format!(
                "T:Mode$ {mode} | ValidPlayer$ {who} | TriggerZones$ Battlefield | FirstTime$ {first} | Execute$ Note\n\
                 SVar:Note:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1"
            ),
        )
    };
    holds(
        &knight("LifeGained", "You", "True"),
        &["Trigger::LifeFirstTimeEachTurn { who: PlayerRel::You, loses: false }"],
    );
    holds(
        &knight("LifeLost", "Opponent.Active", "True"),
        &[
            "Trigger::LifeFirstTimeEachTurn { who: PlayerRel::ActivePlayer, loses: true }",
            "Condition::OpponentsTurn",
        ],
    );
    refuses(&knight("LifeLost", "You", "False"));
}

#[test]
fn a_copy_until_your_next_turn() {
    let resonance = |rest: &str| {
        gadget(
            "Copying Bell",
            &format!("A:AB$ Clone | Cost$ 2 | {rest} | Duration$ UntilYourNextTurn"),
        )
    };
    holds(
        &resonance("ValidTgts$ Permanent.Other | GainThisAbility$ True"),
        &[
            "Effect::BecomeCopyUntilYourNextTurn { subject: TargetSlot::This, original: TargetSpec::Object(&",
            "original_is_second_target: false, mods: &[CopyMod::KeepResolvingAbility]",
        ],
    );
    // "Except his name is …, and he's a legendary Goblin Wizard creature."
    holds(
        &resonance(
            "ValidTgts$ Creature | NewName$ Copying Bell | AddTypes$ Legendary & Creature & Goblin & Wizard | RemoveCardTypes$ True | RemoveSubTypes$ True",
        ),
        &[
            "CopyMod::SetTypes(TypeSet::CREATURE)",
            "CopyMod::SetSubtypes(&[subtypes::creature::GOBLIN, subtypes::creature::WIZARD])",
        ],
    );
    refuses(&resonance(
        "ValidTgts$ Creature | CloneTarget$ Valid Creature.YouCtrl",
    ));
    // "Target Goblin becomes a copy of target creature …"
    let pair = |first: &str, clone: &str| {
        gadget(
            "Shaping Bell",
            &format!(
                "A:AB$ TargetOnly | Cost$ 2 | {first} | SubAbility$ Shape\n\
                 SVar:Shape:DB$ Clone | {clone} | Duration$ UntilYourNextTurn"
            ),
        )
    };
    holds(
        &pair(
            "ValidTgts$ Goblin",
            "ValidTgts$ Creature | CloneTarget$ ParentTarget",
        ),
        &[
            "Effect::BecomeCopyUntilYourNextTurn { subject: TargetSlot::First, original: TargetSpec::ThisObject, original_is_second_target: true, mods: &[] }",
        ],
    );
    // The first target is what the second becomes.
    holds(
        &pair(
            "ValidTgts$ Creature.Legendary",
            "Defined$ ParentTarget | ValidTgts$ Creature.YouCtrl | CloneTarget$ ThisTargetedCard",
        ),
        &[
            "Effect::BecomeCopyUntilYourNextTurn { subject: TargetSlot::Second, original: TargetSpec::",
        ],
    );
}
