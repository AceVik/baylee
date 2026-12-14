//! Conservative, printed land mana only. A single physical land pays only
//! once even when several colours are printed or a spell has hybrid pips.
use baylee_cards_dsl::{AbilityDef, CardDef, simple_mana, tap_only};
use baylee_core::generated::subtypes::land;
use baylee_core::mana::{ManaColor, ManaCost, ManaSymbol};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Land {
    pub(super) colors: u8,
    pub(super) tapped: bool,
}

impl Land {
    pub(super) fn read(def: &CardDef, tapped: bool) -> Self {
        let face = &def.faces[0];
        let mut colors = 0;
        for (at, kind) in [
            land::PLAINS,
            land::ISLAND,
            land::SWAMP,
            land::MOUNTAIN,
            land::FOREST,
        ]
        .into_iter()
        .enumerate()
        {
            if face.subtypes.contains(&kind) {
                colors |= 1 << at;
            }
        }
        for ability in def.abilities_for_face(0) {
            if let AbilityDef::Activated { cost, effects, .. } = ability
                && tap_only(cost)
                && let Some(mana) = simple_mana(cost, effects)
                && mana.amount == 1
            {
                for color in mana.colors {
                    colors |= 1 << color.index();
                }
            }
        }
        Self { colors, tapped }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Cost {
    pub(super) value: usize,
    requirements: [u8; 4],
}

impl Cost {
    /// Variable, snow, life and two-brid costs need a rules choice. A blank
    /// face is not a zero-mana spell. No spell costing over four can fit.
    pub(super) fn read(cost: &ManaCost) -> Option<Self> {
        if cost.is_empty() || cost.cmc() > 4 {
            return None;
        }
        let mut requirements = [0; 4];
        let mut next = requirements.iter_mut();
        for symbol in cost.symbols() {
            let bit = |c: ManaColor| 1u8 << c.index();
            let mask = match symbol {
                ManaSymbol::Generic(_) => continue,
                ManaSymbol::White => bit(ManaColor::White),
                ManaSymbol::Blue => bit(ManaColor::Blue),
                ManaSymbol::Black => bit(ManaColor::Black),
                ManaSymbol::Red => bit(ManaColor::Red),
                ManaSymbol::Green => bit(ManaColor::Green),
                ManaSymbol::Colorless => bit(ManaColor::Colorless),
                ManaSymbol::Hybrid(pair) => {
                    bit(ManaColor::from_color(pair.first()))
                        | bit(ManaColor::from_color(pair.second()))
                }
                _ => return None,
            };
            *next.next()? = mask;
        }
        Some(Self {
            value: cost.cmc() as usize,
            requirements,
        })
    }

    pub(super) fn payable(self, sources: &[u8]) -> bool {
        sources.len() >= self.value && covers(&self.requirements, sources, 0)
    }
}

fn covers(pips: &[u8], sources: &[u8], used: u8) -> bool {
    let Some((&pip, rest)) = pips.split_first() else {
        return true;
    };
    pip == 0
        || sources.iter().enumerate().any(|(i, &color)| {
            used & (1 << i) == 0 && color & pip != 0 && covers(rest, sources, used | (1 << i))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hybrid_can_use_a_second_source_but_a_dual_cannot_pay_two_pips() {
        let dual = 3;
        let plains = 1;
        let forest = 16;
        let cost = Cost::read(&ManaCost::parse("{W/U}{U}")).unwrap();
        assert!(!cost.payable(&[dual, forest]));
        assert!(cost.payable(&[dual, plains]));
        assert!(
            Cost::read(&ManaCost::parse("{1}{U}"))
                .unwrap()
                .payable(&[forest, dual])
        );
        assert!(
            !Cost::read(&ManaCost::parse("{C}"))
                .unwrap()
                .payable(&[forest])
        );
        assert!(Cost::read(&ManaCost::parse("{X}{R}")).is_none());
        assert!(Cost::read(&ManaCost::ZERO).is_none());
        assert!(Cost::read(&ManaCost::parse("{0}")).unwrap().payable(&[]));
    }
}
