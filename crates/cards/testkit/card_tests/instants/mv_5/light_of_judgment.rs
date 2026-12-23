//! Light of Judgment: burns the bearer, and one thing it bears.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const LIGHT: CardIndex = index::LIGHT_OF_JUDGMENT;
const WURM: CardIndex = index::CRAW_WURM;
const AXE: CardIndex = index::BONESPLITTER;

/// "Light of Judgment deals 6 damage to target creature. Destroy up to one
/// Equipment attached to that creature": one of the two it carries, and not
/// the one that lies beside it.
#[test]
fn one_attached_equipment_goes_with_the_bearer() {
    let mut e = kit::game_now(SEED, &[], &[WURM, AXE, AXE, AXE], &[LIGHT], &[]);
    let wurm = kit::obj(&e, P1, WURM);
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    let mut axes = state.zones.list(ZoneLocation::Battlefield).to_vec();
    axes.retain(|id| *id != wurm && state.object(*id).unwrap().controller == P1);
    for axe in &axes[..2] {
        state.attach(*axe, wurm);
    }
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    kit::announce(&mut e, P0, LIGHT, 0, 0, &[wurm], &[]);
    let (player, mut offered) = kit::card_choice(&mut e);
    offered.sort_unstable();
    let mut worn = axes[..2].to_vec();
    worn.sort_unstable();
    assert_eq!((player, offered), (P0, worn));
    kit::choose(&mut e, &axes[..1]);
    kit::settle(&mut e);
    let zones: Vec<_> = axes.iter().map(|id| kit::zone_of(&e, *id)).collect();
    assert_eq!(
        zones,
        [Zone::Graveyard, Zone::Battlefield, Zone::Battlefield]
    );
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
}
