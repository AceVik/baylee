//! Grants whose sentence is not the first quotation of its line, or is not
//! quoted at all.

use crate::lines::{LineShape, ability_shape, map};
use baylee_cards_dsl::{
    AbilityDef, Condition, Cost, Modifier, effect::Effect, filter::Filter, mana_ability,
    static_ability,
};
use baylee_core::mana::{ManaColor, ManaCost};

const DRAW: &[Effect] = &[Effect::draw(1)];
const RED: &[Effect] = &[Effect::mana(ManaColor::Red, 1)];

const fn grants(cost: Cost, effects: &'static [Effect], mana_ability: bool) -> Modifier {
    Modifier::GrantActivated {
        cost,
        effects,
        mana_ability,
    }
}

fn priced(mana: &str) -> Cost {
    Cost {
        mana: ManaCost::parse(mana),
        ..Cost::FREE
    }
}

/// One line may quote a trigger and an activation. The cost is the second
/// quotation's, and the first has none to compare.
#[test]
fn a_grant_may_be_the_second_quotation_of_its_line() {
    let line = "Equipped creature has \"Whenever you draw a card, scry 1\" and \
                \"{4}: Draw a card.\"";
    let grant = |mana| static_ability!(Filter::Any, grants(priced(mana), DRAW, false));
    assert_eq!(map(&[grant("{4}")], line).lines, [Some(0)]);
    assert_eq!(map(&[grant("{3}")], line).lines, [None]);
    // A quotation nobody closes is no quotation.
    let open = "Equipped creature has \"scry 1\" and \"{4}: Draw a card.";
    assert_eq!(map(&[grant("{4}")], open).lines, [None]);
}

/// "Max speed — …" prints the granted ability bare, so its line has that
/// ability's shape and the static that grants it has [`LineShape::Grant`].
#[test]
fn a_max_speed_grant_is_placed_on_its_own_sentence() {
    let text = "Start your engines!\n{T}: Add {R}.\nMax speed — {T}: Add {R}.\n\
                Max speed — {2}: Draw a card.";
    let fast = |modifier| {
        static_ability!(
            Filter::This,
            modifier,
            condition = Some(Condition::MaxSpeed)
        )
    };
    let own = mana_ability!(RED);
    let cards: [AbilityDef; 3] = [
        own,
        fast(grants(Cost::TAP, RED, true)),
        fast(grants(priced("{2}"), DRAW, false)),
    ];
    assert_eq!(ability_shape(&cards[1]), LineShape::Grant);
    assert_eq!(map(&cards, text).lines, [Some(1), Some(2), Some(3)]);

    // Another price, and a grant that no speed switches on, are not printed.
    let dearer = fast(grants(priced("{3}"), DRAW, false));
    let always = static_ability!(Filter::This, grants(priced("{2}"), DRAW, false));
    assert_eq!(map(&[dearer, always], text).lines, [None, None]);
}
