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

    // A granted ability of the same timestamp would be lost with the rest.
    assert!(refused(
        "Name:Odd Field\nManaCost:1 U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         S:Mode$ Continuous | AffectedDefined$ Enchanted | RemoveAllAbilities$ True | AddKeyword$ Defender | AddAbility$ Mana\n\
         SVar:Mana:AB$ Mana | Cost$ T | Produced$ C"
    ));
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
