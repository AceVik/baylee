//! Printed requirements only. Color identity includes abilities, and
//! a fixed mana value can still admit multiple ways to pay.
use super::{BTreeSet, CardIndex, Result, ensure, printed};
use baylee_cards::deckgen::profile::count_mana_pips;
use baylee_core::mana::{ManaCost, ManaSymbol};
use baylee_train::card_revision::card;

mod lands;
mod sources;
mod survey;

fn fixed(cost: ManaCost) -> Option<[u8; 6]> {
    if cost.is_empty()
        || !cost.symbols().all(|symbol| {
            matches!(
                symbol,
                ManaSymbol::Generic(_)
                    | ManaSymbol::Colorless
                    | ManaSymbol::White
                    | ManaSymbol::Blue
                    | ManaSymbol::Black
                    | ManaSymbol::Red
                    | ManaSymbol::Green
            )
        })
    {
        return None;
    }
    let pips = count_mana_pips(&cost);
    let colored_and_colorless: u32 = pips.iter().copied().map(u32::from).sum();
    (cost.generic_total().checked_add(colored_and_colorless)? == cost.cmc()).then_some(pips)
}

/// Keep every original choice. A single unresolved cost masks the menu.
fn requirements(menu: &[CardIndex]) -> Result<Option<Vec<[u8; 6]>>> {
    ensure!(menu.len() >= 2 && menu.iter().collect::<BTreeSet<_>>().len() == menu.len());
    let mut matched = None;
    let mut costs = Vec::new();
    for &id in menu {
        let Some((mana, identity, _)) = printed::key(id) else {
            return Ok(None);
        };
        ensure!(*matched.get_or_insert((mana, identity)) == (mana, identity));
        let Some(cost) = card(id).and_then(|def| fixed(def.faces[0].mana_cost)) else {
            return Ok(None);
        };
        costs.push(cost);
    }
    Ok(Some(costs))
}

#[test]
fn pips_distinguish_equal_value_and_identity_without_imputing_alternative_costs() -> Result<()> {
    use baylee_core::generated::index::{
        GRIZZLY_BEARS, KALONIAN_TUSKER, NOBLE_HIERARCH, ORNITHOPTER,
    };
    let one = [0, 0, 0, 0, 1, 0];
    let two = [0, 0, 0, 0, 2, 0];
    assert_eq!(
        requirements(&[GRIZZLY_BEARS, KALONIAN_TUSKER])?,
        Some(vec![one, two])
    );
    assert_eq!(
        requirements(&[KALONIAN_TUSKER, GRIZZLY_BEARS])?,
        Some(vec![two, one])
    );
    assert!(requirements(&[GRIZZLY_BEARS, GRIZZLY_BEARS]).is_err());
    assert!(requirements(&[GRIZZLY_BEARS, NOBLE_HIERARCH]).is_err());
    assert_eq!(
        fixed(card(NOBLE_HIERARCH).unwrap().faces[0].mana_cost),
        Some(one)
    );
    assert_eq!(
        fixed(card(ORNITHOPTER).unwrap().faces[0].mana_cost),
        Some([0; 6])
    );
    assert_eq!(fixed(ManaCost::parse("{3}{C}")), Some([0, 0, 0, 0, 0, 1]));
    for cost in ["", "{X}{G}", "{G/W}", "{G/P}", "{2/G}", "{S}", "{G/W/P}"] {
        assert_eq!(fixed(ManaCost::parse(cost)), None, "{cost}");
    }
    Ok(())
}
