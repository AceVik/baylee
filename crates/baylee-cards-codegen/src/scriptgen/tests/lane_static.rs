//! Lane "static": the wordings `lane_static.rs` reads, and beside each the
//! nearest sentence it must go on refusing.

use super::*;

#[test]
fn a_copy_on_entry_carries_every_copiable_exception() {
    let giant = read(
        "Name:Mirror Giant\nManaCost:5 U\nTypes:Creature Shapeshifter\nPT:7/7\n\
         K:ETBReplacement:Copy:DBCopy:Optional\n\
         SVar:DBCopy:DB$ Clone | Choices$ Creature.Other | SetPower$ 7 | SetToughness$ 7 | NonLegendary$ True",
    );
    assert_eq!(giant.abilities.len(), 1, "{giant:?}");
    assert!(
        giant.abilities[0].starts_with("AbilityDef::CopyOnEnter { target: TargetSpec::Object(&")
            && giant.abilities[0].contains("CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)")
            && giant.abilities[0].contains("CopyMod::SetPT(7, 7)"),
        "{}",
        giant.abilities[0]
    );

    let double = read(
        "Name:Grave Mirror\nManaCost:4 U\nTypes:Creature Shapeshifter\nPT:0/0\n\
         K:ETBReplacement:Copy:DBCopy:Optional\n\
         SVar:DBCopy:DB$ Clone | Choices$ Creature.Other | ChoiceZone$ Graveyard | IntoPlayTapped$ True",
    );
    assert!(
        double.abilities[0]
            .contains("TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::EachPlayer)")
            && double.abilities[0].contains("CopyMod::EnterTapped"),
        "{}",
        double.abilities[0]
    );
    let own = read(
        "Name:Own Grave Mirror\nManaCost:4 U\nTypes:Creature Shapeshifter\nPT:0/0\n\
         K:ETBReplacement:Copy:DBCopy:Optional\n\
         SVar:DBCopy:DB$ Clone | Choices$ Creature.Other+YouOwn | ChoiceZone$ Graveyard",
    );
    assert!(
        own.abilities[0].contains("TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You)"),
        "{}",
        own.abilities[0]
    );

    // A copy that goes on to act on what it copied, one that takes computed
    // numbers, one that must copy, and a choice from another zone.
    for clause in [
        "Choices$ Creature.Other | RememberCloneOrigin$ True",
        "Choices$ Creature.Other | SetPower$ X | SetToughness$ X",
        "Choices$ Creature.Other | SetPower$ 7",
        "Choices$ Creature.Other | ChoiceZone$ Exile",
        "Choices$ Creature.Other | GainThisAbility$ True",
    ] {
        assert!(
            refused(&format!(
                "Name:Odd Mirror\nManaCost:4 U\nTypes:Creature Shapeshifter\nPT:0/0\n\
                 K:ETBReplacement:Copy:DBCopy:Optional\n\
                 SVar:X:Count$CardPower\nSVar:DBCopy:DB$ Clone | {clause}"
            )),
            "{clause}"
        );
    }
}

#[test]
fn hybrid_mana_is_paid_in_disguise_and_cumulative_upkeep() {
    let walker =
        read("Name:Hidden Walker\nManaCost:2 B\nTypes:Creature Ogre\nPT:3/3\nK:Disguise:2 BR BR");
    assert_eq!(
        walker.disguise.as_deref(),
        Some("Some(mana!(\"{2}{B/R}{B/R}\"))")
    );
    let keeper = read(
        "Name:Cold Keeper\nManaCost:2 W\nTypes:Creature Giant\nPT:3/3\nK:Cumulative upkeep:WU",
    );
    assert!(
        keeper.abilities[0].contains("each: mana!(\"{W/U}\")")
            && keeper.abilities[0].contains("unpaid: &[Effect::SacrificeSelf]"),
        "{}",
        keeper.abilities[0]
    );

    for keyword in [
        "Disguise:2 WW",
        "Disguise:Discard<1/Card>",
        "Cumulative upkeep:Draw<1/You>",
    ] {
        assert!(
            refused(&format!(
                "Name:Odd Walker\nManaCost:2 B\nTypes:Creature Ogre\nPT:3/3\nK:{keyword}"
            )),
            "{keyword}"
        );
    }
}

#[test]
fn a_keyword_stands_beside_the_loss_of_all_other_abilities() {
    let field = read(
        "Name:Still Field\nManaCost:1 U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         S:Mode$ Continuous | AffectedDefined$ Enchanted | SetPower$ 0 | SetToughness$ 2 | RemoveAllAbilities$ True | AddKeyword$ Defender",
    );
    let at = |needle: &str| {
        field
            .abilities
            .iter()
            .position(|a| a.contains(needle))
            .unwrap_or_else(|| panic!("{needle}: {:?}", field.abilities))
    };
    // Printed order is the order of one timestamp: the loss, then the gift.
    assert!(at("Modifier::LoseAllAbilities") < at("Modifier::AddKeyword(KeywordSet::DEFENDER)"));
    assert_eq!(
        field
            .abilities
            .iter()
            .filter(|a| a.contains("LoseAllAbilities"))
            .count(),
        1
    );

    // A granted ability of the same timestamp stands beside the loss of the
    // others.
    let granted = read(
        "Name:Odd Field\nManaCost:1 U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         S:Mode$ Continuous | AffectedDefined$ Enchanted | RemoveAllAbilities$ True | AddKeyword$ Defender | AddAbility$ Mana\n\
         SVar:Mana:AB$ Mana | Cost$ T | Produced$ C",
    );
    assert!(
        granted
            .abilities
            .iter()
            .any(|a| a.contains("Modifier::LoseAllOtherAbilities")),
        "{:?}",
        granted.abilities
    );
}

#[test]
fn an_entering_permanent_takes_the_counter_its_controller_chooses() {
    let nipper = read(
        "Name:Choice Nipper\nManaCost:2 B\nTypes:Creature Beast\nPT:2/1\n\
         K:ETBReplacement:Other:CounterChoice\n\
         SVar:CounterChoice:DB$ PutCounter | ETB$ True | CounterType$ Deathtouch,First Strike",
    );
    assert_eq!(
        nipper.enter_modifiers,
        [
            "EnterModifier::ChooseShape(&[&[CopyMod::AddCounter(CounterKind::Deathtouch, 1)], \
          &[CopyMod::AddCounter(CounterKind::FirstStrike, 1)]])"
        ]
    );
    let dancer = read(
        "Name:Choice Dancer\nManaCost:1 B B\nTypes:Creature Nightmare\nPT:3/3\n\
         K:ETBReplacement:Other:CounterChoice\n\
         SVar:CounterChoice:DB$ PutCounter | ETB$ True | CounterType$ Menace,Deathtouch,Lifelink | ChooseDifferent$ 2",
    );
    assert_eq!(
        dancer.enter_modifiers[0].matches("&[CopyMod").count(),
        3,
        "{:?}",
        dancer.enter_modifiers
    );
    let animus = read(
        "Name:Dusty Spirit\nManaCost:1 W\nTypes:Creature Spirit\nPT:2/3\n\
         K:ETBReplacement:Other:Two\n\
         SVar:Two:DB$ PutCounter | ETB$ True | CounterNum$ 2 | CounterType$ P1P1 | ConditionCheckSVar$ X | ConditionSVarCompare$ GE5 | SubAbility$ Link\n\
         SVar:Link:DB$ PutCounter | ETB$ True | CounterType$ Lifelink | ConditionCheckSVar$ X | ConditionSVarCompare$ GE5\n\
         SVar:X:Count$Valid Land.YouCtrl+untapped",
    );
    assert_eq!(animus.enter_modifiers.len(), 2, "{animus:?}");
    assert!(
        animus.enter_modifiers[0].contains("count: Amount::Fixed(2)")
            && animus.enter_modifiers[1].contains("CounterKind::Lifelink"),
        "{:?}",
        animus.enter_modifiers
    );

    // Paid for with a permanent, an unconditional chain, a third pick.
    for body in [
        "CounterType$ P1P1 | UnlessCost$ Return<1/Permanent.nonLand> | UnlessSwitched$ True | UnlessPayer$ You",
        "CounterType$ P1P1",
        "CounterType$ Menace,Deathtouch | ChooseDifferent$ 3",
        "CounterType$ Menace,Deathtouch | ChooseDifferent$ 2",
        "CounterType$ Menace,Deathtouch | Defined$ Targeted",
    ] {
        assert!(
            refused(&format!(
                "Name:Odd Nipper\nManaCost:2 B\nTypes:Creature Beast\nPT:2/1\n\
                 K:ETBReplacement:Other:Choice\nSVar:Choice:DB$ PutCounter | ETB$ True | {body}"
            )),
            "{body}"
        );
    }
}

#[test]
fn keyword_lines_that_are_one_static_or_one_reduction() {
    let verdict = read(
        "Name:Shared Verdict\nManaCost:6 W\nTypes:Sorcery\nK:Undaunted\n\
         A:SP$ DestroyAll | ValidCards$ Creature",
    );
    assert_eq!(
        verdict.cost_reduction.as_deref(),
        Some(
            "Some(CostReduction::PerCount { amount: Amount::Players(PlayerRel::EachOpponent), each: 1 })"
        )
    );
    let hydra = read(
        "Name:Sealed Hydra\nManaCost:5 G\nTypes:Creature Hydra\nPT:5/5\nK:Protection from everything",
    );
    assert_eq!(
        hydra.abilities,
        ["static_ability!(Filter::This, Modifier::ProtectionFrom(&Filter::Any))"]
    );
    let guard = read(
        "Name:Dawn Guard\nManaCost:1 W\nTypes:Creature Human\nPT:1/1\n\
         K:Prevent all combat damage that would be dealt to CARDNAME.",
    );
    assert_eq!(
        guard.abilities,
        ["static_ability!(Filter::This, Modifier::PreventDamageToIt)"]
    );
    // Noncombat damage, and a protection nothing names.
    for line in [
        "K:Prevent all damage that would be dealt to CARDNAME by things.",
        "K:Protection from everything else",
    ] {
        assert!(
            refused(&format!(
                "Name:Odd Guard\nManaCost:1 W\nTypes:Creature Human\nPT:1/1\n{line}"
            )),
            "{line}"
        );
    }
}

#[test]
fn an_affinity_may_say_its_objects_twice() {
    let winder = read(
        "Name:Scrap Winder\nManaCost:5 U\nTypes:Creature Serpent\nPT:5/6\n\
         K:Affinity:Permanent.token:token",
    );
    assert!(
        winder
            .cost_reduction
            .as_deref()
            .is_some_and(|cost| cost.contains("Amount::CountOf") && cost.contains("each: 1")),
        "{winder:?}"
    );
    assert!(refused(
        "Name:Odd Winder\nManaCost:5 U\nTypes:Creature Serpent\nPT:5/6\n\
         K:Affinity:Permanent.token:MaxReduce$ 2"
    ));
}

#[test]
fn x_and_other_parts_stand_in_flashback_and_flash_costs() {
    let play = read(
        "Name:Twice Burned\nManaCost:X R\nTypes:Sorcery\nK:Flashback:X R R\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ X\nSVar:X:Count$xPaid",
    );
    assert_eq!(
        play.flashback.as_deref(),
        Some("Some(mana!(\"{X}{R}{R}\"))")
    );
    // X of the flashback cost is not what the card counts.
    assert!(refused(
        "Name:Odd Burn\nManaCost:1 R\nTypes:Sorcery\nK:Flashback:X R R\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ X\nSVar:X:Count$Valid Creature.YouCtrl"
    ));

    let exhale = read(
        "Name:Wyrm Breath\nManaCost:1 R\nTypes:Sorcery\nK:MayFlashCost:Behold<1/Goblin>\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 4",
    );
    assert!(
        exhale.optional_cost_grants_flash
            && exhale
                .optional_cost
                .as_deref()
                .is_some_and(|cost| cost.contains("Behold(&")),
        "{exhale:?}"
    );
    assert!(refused(
        "Name:Odd Breath\nManaCost:1 R\nTypes:Sorcery\nK:MayFlashCost:Mill<3>\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 4"
    ));
}

#[test]
fn a_card_is_cast_from_two_zones_and_has_a_keyword_in_one() {
    let goblin = read(
        "Name:Undying Goblin\nManaCost:1 R\nTypes:Creature Goblin\nPT:2/1\n\
         S:Mode$ Continuous | Affected$ Card.Self | MayPlay$ True | \
         AffectedZone$ Exile,Graveyard | EffectZone$ Exile,Graveyard",
    );
    assert_eq!(goblin.abilities.len(), 2, "{goblin:?}");
    assert!(
        goblin.abilities[0].contains("AltCastZones::Zones(&[ZoneRef::Exile])")
            && goblin.abilities[0].ends_with("zone = ZoneRef::Exile)"),
        "{}",
        goblin.abilities[0]
    );
    assert_eq!(
        goblin.abilities[1],
        "static_ability!(Filter::This, Modifier::CastSpellsFromGraveyard, zone = ZoneRef::Graveyard)"
    );

    let spawning = read(
        "Name:Sick Spawning\nManaCost:2 G\nTypes:Sorcery\nA:SP$ Draw | NumCards$ 1\n\
         S:Mode$ Continuous | Affected$ Card.Self | CheckSVar$ X | SVarCompare$ GE3 | \
         EffectZone$ Graveyard | AffectedZone$ Graveyard | AddKeyword$ Flashback:2 G\n\
         SVar:X:PlayerCountOpponents$HighestCounters.Poison",
    );
    assert_eq!(
        spawning.abilities.last().map(String::as_str),
        Some(
            "static_ability!(Filter::And(&[Filter::This, Filter::InZone(ZoneRef::Graveyard)]), \
             Modifier::GrantsFlashbackCost(mana!(\"{2}{G}\")), zone = ZoneRef::Graveyard, \
             condition = Some(Condition::OpponentPoisonAtLeast(3)))"
        )
    );

    let mage = read(
        "Name:Two Tone Mage\nManaCost:U R\nTypes:Creature Wizard\nPT:2/2\n\
         S:Mode$ Continuous | Affected$ Instant.YouCtrl,Sorcery.YouCtrl | \
         AffectedZone$ Graveyard,Stack | AddKeyword$ Jump-start",
    );
    assert!(
        mage.abilities[0].contains("Modifier::GrantsJumpStart"),
        "{}",
        mage.abilities[0]
    );

    let scout = read(
        "Name:Many Hued Scout\nManaCost:2 G\nTypes:Creature Scout\nPT:2/4\n\
         S:Mode$ Continuous | EffectZone$ All | Affected$ Card.Self | \
         CharacteristicDefining$ False | SetColor$ All",
    );
    assert!(
        scout
            .abilities
            .iter()
            .any(|a| a.contains("Modifier::SetColor(") && a.contains("zone = ")),
        "{scout:?}"
    );

    for line in [
        // One zone more than the two, and a limit neither half carries.
        "Affected$ Card.Self | MayPlay$ True | AffectedZone$ Exile,Graveyard,Hand | EffectZone$ Exile,Graveyard,Hand",
        "Affected$ Card.Self | MayPlay$ True | AffectedZone$ Exile,Graveyard | EffectZone$ Exile,Graveyard | MayPlayLimit$ 2",
        // A flashback cost that is not mana, and jump-start on the stack only.
        "Affected$ Card.Self | EffectZone$ Graveyard | AffectedZone$ Graveyard | AddKeyword$ Flashback:Sac<1/Creature>",
        "Affected$ Instant.YouCtrl | AffectedZone$ Graveyard,Hand | AddKeyword$ Jump-start",
        // All colours only while something holds.
        "EffectZone$ All | Affected$ Card.Self | CharacteristicDefining$ False | SetColor$ All | AddPower$ 1",
    ] {
        assert!(
            refused(&format!(
                "Name:Odd Goblin\nManaCost:1 R\nTypes:Creature Goblin\nPT:2/1\nS:Mode$ Continuous | {line}"
            )),
            "{line}"
        );
    }
}

#[test]
fn cards_exiled_with_a_permanent_are_linked_to_be_played() {
    let theater = |body: &str| {
        format!(
            "Name:Night Theater\nManaCost:1 B R\nTypes:Enchantment\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigExile\n\
             SVar:TrigExile:{body}\n\
             S:Mode$ Continuous | Affected$ Card.ExiledWithSource | AffectedZone$ Exile | MayPlay$ True"
        )
    };
    let read_one = read(&theater(
        "DB$ Dig | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile",
    ));
    assert!(
        read_one.abilities[0].contains(
            "Effect::RevealUntilThen { library: PlayerRel::You, filter: &Filter::Any, \
             count: Amount::Fixed(1), max_revealed: Some(Amount::Fixed(1)), \
             exile_while_revealing: true, found: RevealUntilFound::ExileLinked, \
             rest: RevealUntilRest::StayInLibrary, then: &[] }]"
        ) && read_one.abilities[1].contains("AltCastZones::LinkedExile"),
        "{read_one:?}"
    );
    // Each player's top card: the linked form empties one library only.
    // And an exile with something after it that could read what it moved.
    for body in [
        "DB$ Dig | Defined$ Player | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile",
        "DB$ Dig | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | SubAbility$ DBGain\n\
         SVar:DBGain:DB$ GainLife | LifeAmount$ 1",
    ] {
        assert!(refused(&theater(body)), "{body}");
    }

    // Without a static that asks for it, the exile stays as it was.
    let plain = read(
        "Name:Plain Theater\nManaCost:1 B R\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigExile\n\
         SVar:TrigExile:DB$ Dig | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile",
    );
    assert!(
        plain.abilities[0].contains("Effect::ExileTop {"),
        "{}",
        plain.abilities[0]
    );
}

#[test]
fn several_creature_types_replace_the_others_and_every_counter_counts() {
    let aura = |types: &str| {
        format!(
            "Name:Oni Mask\nManaCost:2 B\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
             S:Mode$ Continuous | Affected$ Creature.EnchantedBy | AddType$ {types} | RemoveCreatureTypes$ True"
        )
    };
    let both = read(&aura("Goblin & Wizard"));
    let modifiers: Vec<&str> = both
        .abilities
        .iter()
        .filter(|a| a.contains("static_ability!"))
        .map(String::as_str)
        .collect();
    assert_eq!(
        modifiers,
        [
            "static_ability!(Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]), Modifier::ReplaceCreatureTypes(subtypes::creature::GOBLIN))",
            "static_ability!(Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]), Modifier::AddSubtype(subtypes::creature::WIZARD))",
        ]
    );
    // A land type among them is not a creature type to become.
    assert!(refused(&aura("Goblin & Island")));

    let mayor = |kind: &str| {
        format!(
            "Name:Counter Mayor\nManaCost:2 B\nTypes:Creature Zombie\nPT:2/1\n\
             S:Mode$ Continuous | Affected$ Creature.Goblin+Other+YouCtrl | AddPower$ X | AddToughness$ X\n\
             SVar:X:Count$CardCounters.{kind}"
        )
    };
    assert!(
        read(&mayor("ALL")).abilities[0].contains(
            "Modifier::ModifyPTByCount(PtCount::TotalCountersAmong { filter: &Filter::This, kind: None })"
        )
    );
    assert!(refused(&mayor("NOSUCHKIND")));
}

#[test]
fn a_land_type_produces_another_colour_and_the_top_card_is_looked_at_once() {
    let twist = |body: &str| {
        format!(
            "Name:Bent Reality\nManaCost:U U U\nTypes:Enchantment\n\
             R:Event$ ProduceMana | ActiveZones$ Battlefield | ValidCard$ Forest | ReplaceWith$ ProduceR | Secondary$ True\n\
             SVar:ProduceR:DB$ ReplaceMana | {body}"
        )
    };
    let bent = read(&twist("ReplaceType$ R"));
    assert_eq!(
        bent.abilities,
        [
            "static_ability!(Filter::HasSubtype(subtypes::land::FOREST), Modifier::TappedManaInstead(TappedProduction::Type(ManaColor::Red)))"
        ]
    );
    // The amount as well, any colour, and twice as much.
    for (body, production) in [
        (
            "ReplaceMana$ B",
            "One { color: ManaColor::Black, at_least: 1 }",
        ),
        ("ReplaceType$ Any", "ColorOfChoice"),
        ("ReplaceAmount$ 2", "Times(2)"),
    ] {
        let bent = read(&twist(body));
        assert!(
            bent.abilities[0].contains(&format!("TappedProduction::{production})")),
            "{bent:?}"
        );
    }
    for body in [
        "ReplaceMana$ Q",
        "ReplaceAmount$ Z",
        "ReplaceType$ R | ReplaceOnly$ C",
    ] {
        assert!(refused(&twist(body)), "{body}");
    }

    let hothouse = |first: &str| {
        format!(
            "Name:Glass House\nManaCost:3 G\nTypes:Enchantment\n{first}\
             S:Mode$ Continuous | Affected$ Land.TopLibrary+YouCtrl,Creature.TopLibrary+YouCtrl | \
             AffectedZone$ Library | MayLookAt$ You | MayPlay$ True"
        )
    };
    let house = read(&hothouse(
        "S:Mode$ Continuous | Affected$ Card.TopLibrary+YouCtrl | AffectedZone$ Library | MayLookAt$ You\n",
    ));
    assert_eq!(house.abilities.len(), 2, "{house:?}");
    assert!(
        house.abilities[0].contains("Modifier::LookAtLibraryTop")
            && house.abilities[1].contains("AltCastZones::TopOfLibrary"),
        "{house:?}"
    );
    // Alone, it is a look at some top cards only.
    assert!(refused(&hothouse("")));
}

#[test]
fn a_ward_is_priced_in_mana_and_life_together() {
    let warlock = |price: &str| {
        format!("Name:Costly Warlock\nManaCost:3 B\nTypes:Creature Wizard\nPT:3/3\nK:Ward:{price}")
    };
    assert_eq!(
        read(&warlock("2 PayLife<2>")).abilities,
        [
            "triggered!(Trigger::Ward, &[Effect::PlayerMayPayManaAndLifeEachThenElse { \
             player: PlayerRel::ControllerOfTarget, mana: mana!(\"{2}\"), life: 2, \
             times: Amount::Fixed(1), paid: &[], \
             unpaid: &[Effect::CounterTargetSpellOrAbility] }])"
        ]
    );
    // Either price instead of both, and a part neither mana nor life.
    for price in ["PayLife<X>:2", "2 Discard<1/Card>", "2 PayLife<X>"] {
        assert!(refused(&warlock(price)), "{price}");
    }
}

#[test]
fn exact_counts_and_twice_x_are_read_as_printed() {
    let trap = |compare: &str| {
        format!(
            "Name:Lone Trap\nManaCost:2 W\nTypes:Instant Trap\n\
             S:Mode$ AlternativeCost | ValidSA$ Spell.Self | EffectZone$ All | Cost$ W | \
             IsPresent$ Creature.attacking | PresentCompare$ {compare}\n\
             A:SP$ Destroy | ValidTgts$ Creature.attacking\n\
             Oracle:If exactly one creature is attacking, you may pay {{W}} rather than pay this spell's mana cost."
        )
    };
    let one = format!("{:?}", read(&trap("EQ1")));
    assert!(
        one.contains("op: AmountCmp::Equal, right: &Amount::Fixed(1)")
            && one.contains("zone: ZoneSel::Battlefield"),
        "{one}"
    );
    assert!(refused(&trap("NE1")));
    // "A creature is attacking" is written with the same count.
    assert!(refused(&trap("EQ1").replace("exactly one", "a")));
    let each = trap("EQ1").replace(
        "IsPresent$ Creature.attacking",
        "IsPresent$ Creature.OppCtrl",
    );
    assert!(refused(&each));

    let tax = |double: &str| {
        format!(
            "Name:Double Tax\nManaCost:X U U\nTypes:Instant\n\
             A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | UnlessCost$ XX\n\
             SVar:X:Count$xPaid\nSVar:XX:SVar$X/{double}"
        )
    };
    let twice = read(&tax("Twice"));
    assert!(
        twice.abilities[0].contains("mana: Amount::DoubleX"),
        "{}",
        twice.abilities[0]
    );
    assert!(refused(&tax("Thrice")));
}

#[test]
fn entries_and_land_types_that_take_more_than_a_number() {
    let golem = |n: &str| {
        format!(
            "Name:Prism Golem\nManaCost:6\nTypes:Artifact Creature Golem\nPT:0/0\nK:Modular:{n}"
        )
    };
    let prism = read(&golem("Sunburst"));
    assert_eq!(prism.enter_modifiers, ["EnterModifier::Sunburst"]);
    assert_eq!(prism.keywords, ["KeywordSet::MODULAR"]);
    assert!(refused(&golem("X")));

    let immortal = |words: &str| {
        format!(
            "Name:Tomb Immortal\nManaCost:3 B\nTypes:Artifact Creature Wizard\nPT:3/3\n\
             K:etbCounter:P1P1:X:{words}\n\
             SVar:X:Count$ThisTurnEntered_Graveyard_from_Battlefield_Creature"
        )
    };
    let tomb = read(&immortal(
        "Reborn — CARDNAME enters with a +1/+1 counter on it for each creature that died this turn.",
    ));
    assert_eq!(
        tomb.enter_modifiers,
        [
            "EnterModifier::WithCounters { kind: CounterKind::P1P1, amount: Amount::CreaturesDiedThisTurn }"
        ]
    );
    assert!(refused(&immortal(
        "If you cast it, CARDNAME enters with a +1/+1 counter on it unless none died, for each creature that died this turn."
    )));

    let growth = |types: &str| {
        format!(
            "Name:Rank Growth\nManaCost:G\nTypes:Enchantment Aura\nK:Enchant:Land\n\
             S:Mode$ Continuous | Affected$ Land.EnchantedBy | AddType$ {types} | RemoveLandTypes$ True"
        )
    };
    let lush = read(&growth("Mountain & Forest & Island"));
    let modifiers: Vec<bool> = lush
        .abilities
        .iter()
        .filter(|a| a.starts_with("static_ability!"))
        .zip([
            "Modifier::SetLandType(subtypes::land::MOUNTAIN)",
            "Modifier::AddSubtype(subtypes::land::FOREST)",
            "Modifier::AddSubtype(subtypes::land::ISLAND)",
        ])
        .map(|(ability, modifier)| ability.contains(modifier))
        .collect();
    assert_eq!(modifiers, [true, true, true], "{lush:?}");
    // A type that is not a basic land type brings no mana ability.
    assert!(refused(&growth("Mountain & Goblin")));
}

#[test]
fn a_play_waits_for_a_sacrifice_of_the_named_kind() {
    let brusher = |count: &str| {
        format!(
            "Name:Shell Brusher\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\n\
             S:Mode$ Continuous | Affected$ Card.Self | AddPower$ 1 | CheckSVar$ X\n\
             SVar:X:{count}"
        )
    };
    let shell = read(&brusher(
        "PlayerCountPropertyYou$SacrificedThisTurn Permanent.!token",
    ));
    assert!(
        shell.abilities[0].contains(
            "Condition::AmountAtLeast(Amount::PermanentsSacrificedThisTurn { who: PlayerRel::You"
        ),
        "{}",
        shell.abilities[0]
    );
    // Every player's sacrifices are another count.
    assert!(refused(&brusher(
        "PlayerCountPlayers$SacrificedThisTurn Permanent.!token"
    )));
}

#[test]
fn a_vehicle_bends_fire_and_a_grant_lists_its_parts_by_comma() {
    let tank = |types: &str| {
        format!("Name:Cinder Tank\nManaCost:2 R\nTypes:{types}\nPT:3/3\nK:Firebending:1")
    };
    assert_eq!(
        read(&tank("Artifact Vehicle")).keywords,
        ["KeywordSet::FIREBENDING"]
    );
    assert!(refused(&tank("Artifact")));

    let rested = |list: &str| {
        format!(
            "Name:Good Sleep\nManaCost:1 G\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
             S:Mode$ Continuous | Affected$ Creature.EnchantedBy | AddTrigger$ Wake | AddSVar$ {list}\n\
             SVar:Wake:Mode$ Untaps | ValidCard$ Card.Self | Execute$ DBGain | TriggerZones$ Battlefield\n\
             SVar:DBGain:DB$ GainLife | LifeAmount$ 2 | SubAbility$ DBDraw\n\
             SVar:DBDraw:DB$ Draw | NumCards$ 1"
        )
    };
    let sleep = format!("{:?}", read(&rested("DBGain,DBDraw")));
    assert!(
        sleep.contains("&[Effect::gain_life(2), Effect::draw(1)]"),
        "{sleep}"
    );
    assert!(refused(&rested("DBGain,DBNothing")));
}

#[test]
fn demonstrate_and_ripple_are_cast_triggers() {
    let spell = |line: &str| {
        format!("Name:Loud Lesson\nManaCost:2 U\nTypes:Sorcery\nK:{line}\nA:SP$ Draw | NumCards$ 1")
    };
    assert_eq!(
        read(&spell("Demonstrate")).keywords,
        ["KeywordSet::DEMONSTRATE"]
    );
    assert_eq!(
        read(&spell("Ripple:4")).abilities[0],
        "triggered!(Trigger::SpellCast(&Filter::This), &[Effect::Ripple(4)])"
    );
    for line in ["Ripple", "Ripple:0", "Ripple:X", "Demonstrate:2"] {
        assert!(refused(&spell(line)), "{line}");
    }
}

#[test]
fn abilities_of_cards_exiled_with_this_link_the_exile() {
    let mimic = |donor: &str, exile: &str| {
        format!(
            "Name:Grave Mimic\nManaCost:2 B\nTypes:Creature Wizard\nPT:2/2\n\
             S:Mode$ Continuous | AffectedDefined$ Self | EffectZone$ Battlefield | \
             GainsAbilitiesOf$ {donor} | GainsAbilitiesOfZones$ Exile\n\
             A:AB$ ChangeZone | Cost$ 4 B B | {exile} | Destination$ Exile | SubAbility$ DBCounter\n\
             SVar:DBCounter:DB$ PutCounter | CounterType$ P1P1 | CounterNum$ 1 | Defined$ Self"
        )
    };
    let creature = "ValidTgts$ Creature | Origin$ Battlefield";
    let own = read(&mimic("Creature.ExiledWithSource", creature));
    assert!(
        own.abilities[0].contains(
            "Modifier::GainActivatedAbilitiesOf { filter: &Filter::CREATURE, \
             zone: AbilityDonorZone::LinkedExile }"
        ),
        "{}",
        own.abilities[0]
    );
    assert!(
        own.abilities[1].contains("&[Effect::exile_linked(TargetSpec::Object(&Filter::CREATURE)), Effect::AddCounterFilter")
            && own.abilities[1].ends_with("target = Some(TargetSpec::Object(&Filter::CREATURE)))"),
        "{}",
        own.abilities[1]
    );
    let from_graveyard = read(&mimic(
        "Creature.ExiledWithSource",
        "ValidTgts$ Creature.YouOwn | Origin$ Graveyard",
    ));
    assert!(
        from_graveyard.abilities[1].contains("Effect::exile_linked(TargetSpec::CardInGraveyard("),
        "{}",
        from_graveyard.abilities[1]
    );
    // Named by the words, as most of these cards do.
    let worded = mimic("Creature.ExiledWithSource", creature)
        + "\nOracle:This has all activated abilities of all creature cards exiled with it.";
    assert_eq!(read(&worded).abilities, own.abilities);
    // A second exile would leave open which of the two is meant.
    let second = mimic("Creature.ExiledWithSource", creature)
        + "\nA:AB$ ChangeZone | Cost$ 1 | ValidTgts$ Artifact | Origin$ Battlefield | Destination$ Exile";
    assert!(refused(&second));
    assert!(refused(&mimic(
        "Creature.ExiledWithSource",
        "Defined$ TopOfLibrary | Origin$ Library"
    )));
    assert!(refused(&mimic(
        "Creature.ExiledWithSource+YouOwn",
        creature
    )));
}

#[test]
fn a_granted_keyword_that_triggers_is_granted_as_its_trigger() {
    let lord = |words: &str, rest: &str| {
        format!(
            "Name:Drill Master\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\n\
             S:Mode$ Continuous | Affected$ Creature.Goblin+YouCtrl | AddKeyword$ {words}{rest}"
        )
    };
    let provoking = read(&lord("Provoke", ""));
    assert!(
        provoking.abilities[0].contains("Modifier::AddKeyword(KeywordSet::PROVOKE)"),
        "{}",
        provoking.abilities[0]
    );
    assert!(provoking.keywords.is_empty(), "{provoking:?}");

    let fire = read(&lord("Firebending:2", ""));
    assert!(
        fire.statics.contains(
            "triggered!(Trigger::Attacks(&Filter::This), &[Effect::Firebend(Amount::Fixed(2))])"
        ),
        "{fire:?}"
    );
    assert!(
        fire.abilities
            .iter()
            .any(|a| a.contains("Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_")),
        "{fire:?}"
    );
    // The lord itself is not given what it gives.
    assert!(fire.keywords.is_empty(), "{fire:?}");
    assert!(
        fire.abilities.iter().all(|a| !a.starts_with("triggered!(")),
        "{fire:?}"
    );

    // `X` as the power of whatever has the keyword is the bearer's own.
    let power = read(&lord("Mobilize:X", "\nSVar:X:Count$CardPower"));
    assert!(
        power
            .statics
            .contains("Effect::Mobilize(Amount::SourcePower)"),
        "{power:?}"
    );
    // Counters on the lord are not counters on the creature it names.
    assert!(refused(&lord(
        "Annihilator:X",
        "\nSVar:X:Count$CardCounters.P1P1"
    )));
    let own = read(
        "Name:Lone Drill\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Annihilator:X\n\
         SVar:X:Count$CardCounters.P1P1",
    );
    assert!(
        own.statics.contains(
            "filter: &Filter::Any, amount: Amount::CountersOnSource(CounterKind::P1P1) }"
        ),
        "{own:?}"
    );
    let horde = read(
        "Name:Lone Duelist\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Bushido:X\n\
         SVar:X:Count$Valid Creature.attacking",
    );
    assert!(
        horde
            .statics
            .contains("Trigger::BlocksOrBecomesBlockedByOneOrMore(&Filter::CREATURE)"),
        "{horde:?}"
    );
    for words in ["Firebending:0", "Fabricate:X", "Bushido:X", "Mobilize:Y"] {
        assert!(refused(&lord(words, "")), "{words}");
    }
}

#[test]
fn a_count_of_counters_may_be_tripled_or_follow_a_constant() {
    let plating = |count: &str| {
        format!(
            "Name:Frost Plating\nManaCost:2 W\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
             S:Mode$ Continuous | AffectedDefined$ Enchanted | Affected$ Creature | \
             AddPower$ X | AddToughness$ X\nSVar:X:Count$CardCounters.{count}"
        )
    };
    let tripled = read(&plating("AGE/Thrice"));
    assert!(
        tripled.abilities.iter().any(|a| a.contains(
            "Modifier::ModifyPTByAmount { power: Amount::Times { base: \
             &Amount::CountersOnSource(counters::AGE), factor: 3 }, toughness: Amount::Times {"
        )),
        "{tripled:?}"
    );
    assert!(refused(&plating("AGE/HalfUp")));

    let ooze = |number: &str| {
        format!(
            "Name:Slow Ooze\nManaCost:G\nTypes:Creature Goblin\nPT:1+*/1+*\n\
             S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ Y | SetToughness$ Y\n\
             SVar:Y:{number}\nSVar:X:Count$CardCounters.AGE/Times.2"
        )
    };
    let grown = read(&ooze("Number$1/Plus.X"));
    assert!(
        grown.abilities[0].contains(
            "PtCount::Plus { base: &PtCount::Twice(&PtCount::CountersOnThis(counters::AGE)), \
             offset: 1 }"
        ),
        "{}",
        grown.abilities[0]
    );
    for number in ["Number$1/Plus.Z", "Number$1/Times.X", "Number$X/Plus.X"] {
        assert!(refused(&ooze(number)), "{number}");
    }
}

#[test]
fn a_ban_on_sacrifice_may_name_the_battlefield_and_a_step() {
    let hoarder = |zone: &str| {
        format!(
            "Name:Token Hoarder\nManaCost:2 B\nTypes:Creature Goblin\nPT:2/2\n\
             S:Mode$ Continuous | Affected$ Creature.token+YouCtrl | AddStaticAbility$ Keep | \
             Condition$ PlayerTurn | Phases$ End of Turn\n\
             SVar:Keep:Mode$ CantSacrifice | ValidCard$ Card.Self | ActiveZones$ {zone}"
        )
    };
    let kept = read(&hoarder("Battlefield"));
    assert!(
        kept.abilities[0].contains("&Modifier::CantBeSacrificed { opponents_only: false }")
            && kept.abilities[0].contains("Condition::YourTurn")
            && kept.abilities[0].contains("Condition::DuringStep(StepKind::End)"),
        "{}",
        kept.abilities[0]
    );
    assert!(refused(&hoarder("Graveyard")));
}

#[test]
fn a_card_says_how_many_copies_a_deck_can_have() {
    let rats = |line: &str| {
        format!("Name:Many Rats\nManaCost:1 B B\nTypes:Creature Goblin\nPT:2/2\nK:{line}")
    };
    let any = read(&rats("A deck can have any number of cards named CARDNAME."));
    assert_eq!(any.copies.as_deref(), Some("CopyLimit::Any"));
    assert!(any.abilities.is_empty(), "{:?}", any.abilities);
    let nine = read(&rats(
        "DeckLimit:9:A deck can have up to nine cards named CARDNAME.",
    ));
    assert_eq!(nine.copies.as_deref(), Some("CopyLimit::UpTo(9)"));

    for line in [
        "DeckLimit:7:A deck can have up to nine cards named CARDNAME.",
        "DeckLimit:0:This card is banned.",
        "DeckLimit:1:A deck can have only one card named Many Rats.",
        "DeckLimit:9:A deck can have up to nine cards named Other Rats.",
        "A deck can have any number of cards named Other Rats.",
    ] {
        assert!(refused(&rats(line)), "{line}");
    }
}

#[test]
fn a_permanent_enters_tapped_if_it_is_not_your_turn() {
    let crab = |tap: &str| {
        format!(
            "Name:Tide Goblin\nManaCost:5 U\nTypes:Creature Goblin\nPT:5/5\nK:Flash\n\
             K:ETBReplacement:Other:LandTapped\nSVar:LandTapped:DB$ {tap}"
        )
    };
    let read = |tap: &str| read(&crab(tap)).enter_modifiers;
    assert_eq!(
        read("Tap | Defined$ Self | ETB$ True | ConditionPlayerTurn$ False"),
        ["EnterModifier::TappedUnlessCondition(Condition::YourTurn)"]
    );
    assert_eq!(
        read("Tap | Defined$ Self | ETB$ True"),
        ["EnterModifier::Tapped"]
    );
    for tap in [
        "Tap | Defined$ Self | ConditionPlayerTurn$ False",
        "Tap | Defined$ Enchanted | ETB$ True",
        "Tap | Defined$ Self | ETB$ True | ConditionPhases$ Main1",
        "Untap | Defined$ Self | ETB$ True",
    ] {
        assert!(refused(&crab(tap)), "{tap}");
    }
}

#[test]
fn a_kicked_creature_enters_with_two_kinds_of_counters() {
    let pouncer = |second: &str| {
        format!(
            "Name:Void Goblin\nManaCost:1 R\nTypes:Creature Goblin\nPT:3/1\nK:Kicker:2 C\n\
             K:ETBReplacement:Other:DBCounters:Mandatory::Card.Self+kicked\n\
             SVar:DBCounters:DB$ PutCounter | ETB$ True | Defined$ Self | CounterType$ P1P1 | \
             CounterNum$ 2 | SubAbility$ DBMore\n\
             SVar:DBMore:DB$ {second} | SubAbility$ DBAnimate\n\
             SVar:DBAnimate:DB$ Animate | Defined$ Self | Keywords$ Haste | Duration$ Permanent"
        )
    };
    let both = read(&pouncer(
        "PutCounter | ETB$ True | Defined$ Self | CounterType$ Trample",
    ));
    assert_eq!(
        both.enter_modifiers,
        [
            "EnterModifier::WithCountersIf { kind: CounterKind::Trample, \
             count: Amount::Fixed(1), condition: Condition::KickedWith(0) }",
            "EnterModifier::IfKicked { index: None, counters: 2, \
             modifiers: &[Modifier::AddKeyword(KeywordSet::HASTE)] }",
        ]
    );
    for second in [
        "PutCounter | Defined$ Self | CounterType$ Trample",
        "PutCounter | ETB$ True | Defined$ Targeted | CounterType$ Trample",
        "PutCounter | ETB$ True | Defined$ Self | CounterType$ Trample,Flying",
        "PutCounter | ETB$ True | Defined$ Self | CounterType$ Trample | CounterNum$ X",
        "Draw | NumCards$ 1",
    ] {
        assert!(refused(&pouncer(second)), "{second}");
    }
}

#[test]
fn a_creature_stays_tapped_until_its_story_is_told() {
    let bard = |flag: &str| {
        format!(
            "Name:Goblin Bard\nManaCost:2 R\nTypes:Creature Goblin\nPT:5/3\n\
             R:Event$ Untap | ValidCard$ Card.Self | ValidStepTurnToController$ You | \
             Layer$ CantHappen | {flag}"
        )
    };
    assert_eq!(
        read(&bard("EnduringStory$ False")).abilities,
        ["static_ability!(Filter::This, Modifier::DoesNotUntap, \
             condition = Some(Condition::Not(&Condition::EnduringStory)))"]
    );
    assert_eq!(
        read(&bard("EnduringStory$ True")).abilities,
        ["static_ability!(Filter::This, Modifier::DoesNotUntap, \
             condition = Some(Condition::EnduringStory))"]
    );
    assert!(refused(&bard("EnduringStory$ False | CheckSVar$ X")));
}

#[test]
fn a_creature_gives_absorb_to_its_kind() {
    let sliver = |keyword: &str| {
        format!(
            "Name:Goblin Shell\nManaCost:4 W\nTypes:Creature Goblin\nPT:3/3\n\
             S:Mode$ Continuous | Affected$ Creature.Goblin | AddKeyword$ {keyword}"
        )
    };
    let two = read(&sliver("Absorb:2"));
    assert_eq!(two.abilities.len(), 1, "{:?}", two.abilities);
    assert!(
        two.abilities[0].contains(
            "Modifier::GrantStatic { filter: &Filter::This, \
             modifier: &Modifier::PreventDamageToAffectedPerSource { \
             sources: &Filter::Any, combat_only: false, amount: Amount::Fixed(2) } }"
        ),
        "{}",
        two.abilities[0]
    );
    for keyword in ["Absorb:0", "Absorb:X", "Absorb"] {
        assert!(refused(&sliver(keyword)), "{keyword}");
    }
}

#[test]
fn an_equipment_gives_one_trigger_for_both_sides_of_a_block() {
    let shield = |blocked: &str, blocks: &str| {
        format!(
            "Name:Goblin Shield\nManaCost:2\nTypes:Artifact Equipment\nK:Equip:2\n\
             S:Mode$ Continuous | AffectedDefined$ Equipped | AddTrigger$ TrigBlocked & TrigBlocks\n\
             SVar:TrigBlocked:Mode$ AttackerBlockedByCreature | ValidCard$ Card.Self | \
             ValidBlocker$ {blocked} | Execute$ KillBlocker | TriggerZones$ Battlefield\n\
             SVar:TrigBlocks:Mode$ AttackerBlockedByCreature | ValidCard$ {blocks} | \
             ValidBlocker$ Card.Self | Execute$ KillAttacker | TriggerZones$ Battlefield | Secondary$ True\n\
             SVar:KillBlocker:DB$ Destroy | Defined$ TriggeredBlockerLKICopy\n\
             SVar:KillAttacker:DB$ Destroy | Defined$ TriggeredAttackerLKICopy"
        )
    };
    let paired = read(&shield(
        "Creature.withDeathtouch",
        "Creature.withDeathtouch",
    ));
    assert_eq!(
        paired.statics.matches("AbilityDef = triggered!(").count(),
        1,
        "{}",
        paired.statics
    );
    assert!(
        paired
            .statics
            .contains("Trigger::BlocksOrBecomesBlockedBy(&")
            && paired.abilities.iter().any(|ability| ability
                .contains("Filter::AttachedToBySource, Modifier::GrantTriggeredDefinition(&")),
        "{paired:?}"
    );
    // Two sentences about different creatures are two abilities, and neither
    // is the paired one.
    assert!(refused(&shield(
        "Creature.withDeathtouch",
        "Creature.withFlying"
    )));
}

#[test]
fn a_chosen_mode_doubles_attack_triggers() {
    let siege = |cause: &str| {
        format!(
            "Name:Goblin Siege\nManaCost:1 R W\nTypes:Enchantment\n\
             K:ETBReplacement:Other:SiegeChoice\n\
             SVar:SiegeChoice:DB$ GenericChoice | Choices$ Left,Right | Defined$ You | \
             SetChosenMode$ True | ShowChoice$ ExceptSelf\n\
             SVar:Left:DB$ Nothing | SpellDescription$ Left\n\
             SVar:Right:DB$ Nothing | SpellDescription$ Right\n\
             S:Mode$ Continuous | AffectedDefined$ Self | Affected$ Card.ChosenModeLeft | \
             AddStaticAbility$ Doubled\n\
             S:Mode$ Continuous | AffectedDefined$ Self | Affected$ Card.ChosenModeRight | \
             AddTrigger$ Upkeep\n\
             SVar:Doubled:Mode$ Panharmonicon | ValidMode$ {cause} | ValidCard$ Permanent.YouCtrl | \
             ValidCause$ Creature | Secondary$ True\n\
             SVar:Upkeep:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | \
             Execute$ TrigDraw\n\
             SVar:TrigDraw:DB$ Draw"
        )
    };
    let attacks = read(&siege(
        "Attacks,AttackersDeclared,AttackersDeclaredOneTarget",
    ));
    assert!(
        attacks.abilities.iter().any(|ability| ability.contains(
            "cause: TriggerCause::Attack(&Filter::CREATURE), \
             condition: Some(Condition::ChosenMode(0)) })"
        )),
        "{:?}",
        attacks.abilities
    );
    let enters = read(&siege("ChangesZone | Destination$ Battlefield"));
    assert!(
        enters
            .abilities
            .iter()
            .any(|ability| ability.contains("condition: Some(Condition::ChosenMode(0)) })")),
        "{:?}",
        enters.abilities
    );
    assert!(refused(&siege("Explored")));
}

#[test]
fn a_card_is_cast_from_its_graveyard_after_another_creature_died() {
    let lich = |died: &str| {
        format!(
            "Name:Goblin Lich\nManaCost:2 B B\nTypes:Creature Goblin\nPT:5/2\n\
             S:Mode$ Continuous | Affected$ Card.Self | EffectZone$ Graveyard | \
             AffectedZone$ Graveyard | MayPlay$ True | CheckSVar$ X\n\
             SVar:X:Count$ThisTurnEntered_Graveyard_from_Battlefield_{died}"
        )
    };
    let named = read(&lich("Creature.!namedMordenkai; Goblin Lich"));
    let text = format!("{} {}", named.abilities.join(" "), named.statics);
    assert!(
        text.contains("Filter::Not(&Filter::Named(\"Mordenkai, Goblin Lich\"))")
            && text.contains("from: Some(ZoneRef::Battlefield), to: ZoneRef::Graveyard"),
        "{text}"
    );
    for died in [
        "Creature.sharesNameWith Mordenkai; Goblin",
        "Creature;Goblin",
    ] {
        assert!(refused(&lich(died)), "{died}");
    }
}
