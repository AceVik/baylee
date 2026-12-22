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
    refuses(&enters(
        "Greedy Adept",
        &format!("SVar:Go:DB$ Charm | Choices$ Hit,Gain | MinCharmNum$ 0 | CharmNum$ 2\n{modes}"),
    ));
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
    // Not any two cards, and not two things at once.
    refuses(&toll("Discard<2/Land>"));
    refuses(&toll("Discard<2/Card> PayLife<2>"));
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
