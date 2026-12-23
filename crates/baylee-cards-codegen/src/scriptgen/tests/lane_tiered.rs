//! Tiered, and what tripling says (`scriptgen/lane_tiered.rs`).

use super::{read, refused};

const TIERS: &str = "Name:Test Tiers\nManaCost:G\nTypes:Instant\nK:Tiered\n\
    A:SP$ Charm | Choices$ DBLow,DBMid,DBHigh\n\
    SVar:DBLow:DB$ GainLife | PrecostDesc$ Low | ModeCost$ 0 | LifeAmount$ 2\n\
    SVar:DBMid:DB$ Pump | PrecostDesc$ Mid | ModeCost$ 2 | ValidTgts$ Creature \
    | NumAtt$ Double | NumDef$ Double\n\
    SVar:DBHigh:DB$ Pump | PrecostDesc$ High | ModeCost$ 5 G | ValidTgts$ Creature \
    | NumAtt$ Triple | NumDef$ Triple";

#[test]
fn a_tiered_spell_is_one_mode_for_the_cost_it_prints() {
    let card = read(TIERS);
    let text = format!("{:?}", card.abilities);
    for part in [
        "AbilityDef::ModalSpell { choose: ModeCount::ONE",
        "Effect::gain_life(2)], additional_cost = Some(mana!(\\\"{0}\\\"))",
        "power: Amount::TargetPower, toughness: Amount::TargetToughness",
        "additional_cost = Some(mana!(\\\"{2}\\\"))",
        "power: Amount::Times { base: &Amount::TargetPower, factor: 2 }, \
         toughness: Amount::Times { base: &Amount::TargetToughness, factor: 2 }",
        "additional_cost = Some(mana!(\\\"{5}{G}\\\"))",
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
    // No keyword of its own: the modes say all of it.
    assert!(card.keywords.is_empty(), "{:?}", card.keywords);
}

#[test]
fn a_tiered_spell_that_says_otherwise_is_refused() {
    for (from, to) in [
        ("K:Tiered\n", ""),
        ("K:Tiered\n", "K:Tiered\nK:Tiered\n"),
        ("K:Tiered\n", "K:Tiered\nK:Spree\n"),
        ("DBHigh\n", "DBHigh | CharmNum$ 2\n"),
        ("DBHigh\n", "DBHigh | MinCharmNum$ 1 | CharmNum$ 3\n"),
        ("ModeCost$ 2 | ", ""),
        ("ModeCost$ 2", "ModeCost$ X"),
        ("ModeCost$ 2", "ModeCost$ PayLife<2>"),
        (
            "A:SP$ Charm | Choices$ DBLow,DBMid,DBHigh",
            "A:SP$ Draw | NumCards$ 1",
        ),
    ] {
        assert!(TIERS.contains(from));
        assert!(refused(&TIERS.replacen(from, to, 1)), "{from} as {to}");
    }
}
