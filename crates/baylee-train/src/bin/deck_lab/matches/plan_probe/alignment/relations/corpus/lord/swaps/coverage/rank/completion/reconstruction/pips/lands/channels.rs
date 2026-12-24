//! Inventory of mana symbols outside the fixed main-deck features.
//! One symbol may point to several colours. Presence is neither a count
//! of required sources nor proof that a cost can or will be paid.
use super::{CardIndex, card, printed_cost};
use baylee_cards::{deckgen::profile::count_mana_pips, dsl::AbilityDef};
use baylee_core::mana::{ManaCost, ManaSymbol};
use std::collections::BTreeSet;

mod zones;
pub(super) use zones::{Inventory, Places};

/// Evidence for the removed land's color outside the fixed main costs
/// covered by draw windows and reserves. Absence in these inspected
/// fields is not a guarantee about costs in card text or play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OtherDemand {
    Observed,
    Unresolved,
    NotObserved,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Special {
    Variable,
    Hybrid,
    Phyrexian,
    Snow,
    Other,
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Symbols {
    present: [bool; 6],
    special: BTreeSet<Special>,
}

impl Symbols {
    fn include(&mut self, mana: ManaCost) {
        for (seen, count) in self.present.iter_mut().zip(count_mana_pips(&mana)) {
            *seen |= count != 0;
        }
        for symbol in mana.symbols() {
            match symbol {
                ManaSymbol::Variable(_) => {
                    self.special.insert(Special::Variable);
                }
                ManaSymbol::Hybrid(_) | ManaSymbol::TwoOrColor(_) => {
                    self.special.insert(Special::Hybrid);
                }
                ManaSymbol::Phyrexian(_) => {
                    self.special.insert(Special::Phyrexian);
                }
                ManaSymbol::HybridPhyrexian(_) => {
                    self.special.extend([Special::Hybrid, Special::Phyrexian]);
                }
                ManaSymbol::Snow => {
                    self.special.insert(Special::Snow);
                }
                ManaSymbol::Infinite | ManaSymbol::HalfGeneric => {
                    self.special.insert(Special::Other);
                }
                ManaSymbol::Generic(_)
                | ManaSymbol::White
                | ManaSymbol::Blue
                | ManaSymbol::Black
                | ManaSymbol::Red
                | ManaSymbol::Green
                | ManaSymbol::Colorless => {}
            }
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Channel {
    entries: usize,
    symbols: Symbols,
}

impl Channel {
    fn add(&mut self, cost: ManaCost) {
        // Count even a route with no mana payment, e.g. pitching a card.
        self.entries += 1;
        self.symbols.include(cost);
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Channels {
    fixed: Option<([u8; 6], u32)>,
    printed: Symbols,
    alternate: Channel,
    optional: Channel,
    activation: Channel,
    mandatory_parts: usize,
}

/// Inspect each single face once, including lands with paid abilities.
/// Only the listed DSL fields are inventoried. Costs in modes, effects,
/// face-down actions, reductions and other conditional payments remain
/// outside these channels. Never substitute them for the printed cost.
fn inspect(id: CardIndex) -> Option<Channels> {
    let def = card(id)?;
    let [face] = def.faces else { return None };
    if !def.is_fully_read() {
        return None;
    }
    let mut out = Channels {
        fixed: printed_cost(id),
        mandatory_parts: face.mandatory_additional_costs.len(),
        ..Channels::default()
    };
    out.printed.include(face.mana_cost);
    for alt in face.alternative_costs {
        out.alternate.add(alt.cost.mana);
    }
    for mana in [
        face.flashback,
        face.foretell,
        face.miracle,
        face.beam_me_up,
        face.dash,
        face.freerunning,
        face.mutate,
        face.mayhem,
        face.impending.map(|(_, mana)| mana),
        face.prototype.map(|a| a.cost),
        face.escape.map(|a| a.cost),
        face.emerge.map(|a| a.cost),
    ]
    .into_iter()
    .flatten()
    {
        out.alternate.add(mana);
    }
    for cost in [face.blitz, face.bestow, face.madness, face.warp]
        .into_iter()
        .flatten()
    {
        out.alternate.add(cost.mana);
    }
    for cost in face.additional_costs {
        out.optional.add(cost.mana);
    }
    for cost in [
        face.optional_cost,
        face.buyback,
        face.entwine,
        face.squad,
        face.offspring,
    ]
    .into_iter()
    .flatten()
    {
        out.optional.add(cost.mana);
    }
    for mana in [face.replicate, face.multikicker].into_iter().flatten() {
        out.optional.add(mana);
    }
    for ability in def.abilities_for_face(0) {
        if let AbilityDef::Activated { cost, .. }
        | AbilityDef::ActivatedConditional { cost, .. }
        | AbilityDef::ModalActivated { cost, .. } = ability
        {
            out.activation.add(cost.mana);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        BIRDS_OF_PARADISE, CELESTIAL_COLONNADE, DELVER_OF_SECRETS, ELDRAZI_DISPLACER, FIREBALL,
        FORCE_OF_WILL, GITAXIAN_PROBE, HACKROBAT, KITCHEN_FINKS, LINGERING_SOULS, SPROUTING_GOBLIN,
        THORNSCAPE_BATTLEMAGE, TOXIC_DELUGE,
    };

    #[test]
    fn printed_price_survives_alternatives_and_nonmana_payments() {
        let pitch = inspect(FORCE_OF_WILL).unwrap();
        assert_eq!(pitch.fixed, Some(([0, 2, 0, 0, 0, 0], 5)));
        assert_eq!(pitch.alternate.entries, 1);
        assert_eq!(pitch.alternate.symbols, Symbols::default());
        let souls = inspect(LINGERING_SOULS).unwrap();
        assert_eq!(souls.fixed, Some(([1, 0, 0, 0, 0, 0], 3)));
        assert_eq!(
            souls.alternate.symbols.present,
            [false, false, true, false, false, false]
        );
        let life = inspect(TOXIC_DELUGE).unwrap();
        assert_eq!((life.mandatory_parts, life.optional.entries), (1, 0));
        assert!(life.printed.special.is_empty());
    }

    #[test]
    fn optional_and_activated_costs_may_overlap() {
        let goblin = inspect(SPROUTING_GOBLIN).unwrap();
        assert_eq!(goblin.fixed, Some(([0, 0, 0, 1, 0, 0], 2)));
        assert_eq!(
            goblin.optional.symbols.present,
            [false, false, false, false, true, false]
        );
        assert_eq!(goblin.activation.symbols, goblin.printed);
        let kicker = inspect(THORNSCAPE_BATTLEMAGE).unwrap();
        assert_eq!(kicker.optional.entries, 2);
        assert_eq!(
            kicker.optional.symbols.present,
            [true, false, false, true, false, false]
        );
        let spectacle = inspect(HACKROBAT).unwrap();
        assert_eq!(
            (spectacle.alternate.entries, spectacle.activation.entries),
            (1, 2)
        );
        assert_eq!(spectacle.alternate.symbols, spectacle.activation.symbols);
    }

    #[test]
    fn mana_output_is_not_activation_input() {
        let bird = inspect(BIRDS_OF_PARADISE).unwrap();
        assert_eq!(bird.activation.symbols, Symbols::default());
        let land = inspect(CELESTIAL_COLONNADE).unwrap();
        assert_eq!(land.fixed, None);
        assert_eq!(
            land.activation.symbols.present,
            [true, true, false, false, false, false]
        );
        let blink = inspect(ELDRAZI_DISPLACER).unwrap();
        assert_eq!(
            blink.activation.symbols.present,
            [false, false, false, false, false, true]
        );
    }

    #[test]
    fn nonfixed_spell_is_visible_without_changing_the_baseline() {
        let x = inspect(FIREBALL).unwrap();
        assert!(
            x.printed.special.contains(&Special::Variable)
                && x.printed.present[3]
                && x.fixed.is_none()
        );
        for (id, kind) in [
            (KITCHEN_FINKS, Special::Hybrid),
            (GITAXIAN_PROBE, Special::Phyrexian),
        ] {
            let item = inspect(id).unwrap();
            assert_eq!(item.printed.special, BTreeSet::from([kind]));
            assert!(item.fixed.is_none());
        }
        let mut mixed = Symbols::default();
        mixed.include(ManaCost::parse("{S}{G/W/P}"));
        assert_eq!(
            mixed.special,
            BTreeSet::from([Special::Hybrid, Special::Phyrexian, Special::Snow])
        );
        assert!(inspect(DELVER_OF_SECRETS).is_none());
        assert!(inspect(CardIndex::new(u32::MAX)).is_none());
    }
}
