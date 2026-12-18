//! The graph is drawn in a stable local coordinate space. Its topology
//! always comes from the shared catalogue, never from the artwork.
#[allow(
    clippy::wildcard_imports,
    reason = "the canopy's shared vocabulary, as in hud/sheet.rs"
)]
use super::*;
use std::f32::consts::FRAC_PI_3;

pub(super) const EXTENT: Vec2 = Vec2::new(1200., 720.);

#[allow(clippy::enum_glob_use, reason = "each ring names its talents")]
pub(super) fn point(node: Talent) -> Vec2 {
    use Talent::*;
    let (radius, offset) = match node {
        Foresight | Hardy | Provisions | Lucky | Haggling | Tracking => (0.214, 0.),
        SecondChance | Recovery | Companion | GoldFinder | Barter | LightStep => (0.41, -0.293),
        Preparation | Unyielding | Treasure | CardHunter | Diplomacy | Stealth => (0.41, 0.293),
        Echo => (0.27, -0.524),
        Signature | InnerStrength | Bond | Portal => (0.615, -0.156),
        ExpandedMind | Scholar | Contacts => (0.615, 0.156),
        MysticSocket | SurvivalSocket | SummoningSocket | FateSocket | TradeSocket
        | ExplorationSocket => (0.478, 0.),
        Insight | Mending | Pack | Prosperity | Appraisal | Sprint => (0.617, -0.388),
        Clarity | Endurance | Offering | Curiosity | Influence | Ambush => (0.617, 0.388),
        Oracle | Lifebloom | Wildcall | Windfall | Silks | Horizon => (0.828, -0.284),
        Memory | Bulwark | Hoard | Archivist | Embassy | Moonwalk => (0.828, 0.284),
        Starlight | Resolve | Pact | Omen | Caravan | Pathfinder => (0.754, 0.),
        Sanctuary | Kinship | Fortune | Patronage | Wayfarer | Stargazer => (0.855, FRAC_PI_3 / 2.),
        Archmage | Immortal | Beastlord | Destiny | Guildmaster | Trailblazer => (1., 0.),
    };
    let angle = (f32::from(node.tree() as u8) - 2.) * FRAC_PI_3 + offset;
    Vec2::from_angle(angle) * radius * Vec2::new(542., 365.)
}

pub(super) fn diameter(node: Talent) -> f32 {
    if node.discounts().is_some() {
        68.
    } else if node.prerequisite().is_none() {
        54.
    } else if node.is_socket() || node.second_parent().is_some() {
        46.
    } else {
        39.
    }
}

pub(in crate::hud::growth) fn path(selected: Talent) -> [bool; Talent::ALL.len()] {
    fn trace(node: Talent, route: &mut [bool]) {
        if std::mem::replace(&mut route[node as usize], true) {
            return;
        }
        for parent in node.prerequisite().into_iter().chain(node.second_parent()) {
            trace(parent, route);
        }
    }
    let mut route = [false; Talent::ALL.len()];
    trace(selected, &mut route);
    route
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_sides_of_a_bridge_are_lit_without_unrelated_nodes() {
        let path = path(Talent::Stargazer);
        for node in [
            Talent::Tracking,
            Talent::Stealth,
            Talent::Ambush,
            Talent::Foresight,
            Talent::SecondChance,
            Talent::Insight,
            Talent::Stargazer,
        ] {
            assert!(path[node as usize]);
        }
        assert_eq!(path.iter().filter(|v| **v).count(), 7);
    }

    #[test]
    fn nodes_fit_and_their_hit_boxes_do_not_intersect() {
        for node in Talent::ALL {
            let at = point(node);
            assert!(
                (at.abs() + Vec2::splat(diameter(node) * 0.5))
                    .cmplt(EXTENT * 0.5)
                    .all(),
                "{node:?}"
            );
            for other in &Talent::ALL[..node as usize] {
                let apart = (at - point(*other)).abs().max_element();
                assert!(
                    apart >= f32::midpoint(diameter(node), diameter(*other)),
                    "{node:?} {other:?} {apart}"
                );
            }
        }
    }
}
