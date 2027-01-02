//! Tiered (`CR 702.183a`).

use super::{read, refused};

const TIERS: &str = "SVar:One:DB$ GainLife | PrecostDesc$ Low | ModeCost$ 0 | LifeAmount$ 1\n\
     SVar:Two:DB$ DealDamage | PrecostDesc$ High | ModeCost$ 2 R | ValidTgts$ Creature | NumDmg$ 3";

/// One mode is chosen, and its cost is added to the spell's.
#[test]
fn every_tier_has_its_cost() {
    let body = read(&format!(
        "Name:Step Up\nManaCost:R\nTypes:Instant\nK:Tiered\n\
         A:SP$ Charm | Choices$ One,Two\n{TIERS}"
    ));
    let said = body.abilities.join("\n");
    for needle in [
        "ModeCount::ONE",
        "additional_cost = Some(mana!(\"{0}\"))",
        "additional_cost = Some(mana!(\"{2}{R}\"))",
    ] {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[test]
fn a_tiered_spell_chooses_one() {
    // Two of them, no keyword, and a mode without a cost.
    for script in [
        format!(
            "Name:Step Up\nManaCost:R\nTypes:Instant\nK:Tiered\n\
             A:SP$ Charm | MinCharmNum$ 1 | CharmNum$ 2 | Choices$ One,Two\n{TIERS}"
        ),
        format!(
            "Name:Step Up\nManaCost:R\nTypes:Instant\n\
             A:SP$ Charm | Choices$ One,Two\n{TIERS}"
        ),
        "Name:Step Up\nManaCost:R\nTypes:Instant\nK:Tiered\n\
         A:SP$ Charm | Choices$ One,Two\n\
         SVar:One:DB$ GainLife | ModeCost$ 0 | LifeAmount$ 1\n\
         SVar:Two:DB$ GainLife | LifeAmount$ 3"
            .to_string(),
    ] {
        assert!(refused(&script), "{script}");
    }
}
