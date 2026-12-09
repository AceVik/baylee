//! `sets/2013/src/gtc/aetherize.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn aetherize() -> CardIndex {
    card_index("7c779721-cd1b-4696-9ae9-68ccc284ed2a")
}

/// Aetherize (`7c779721-cd1b-4696-9ae9-68ccc284ed2a`) — {3}{U} Instant:
/// "Return all attacking creatures to their owner's hand."
#[test]
fn aetherize_returns_only_attacking_creatures_to_hand() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::SAVANNAH_LIONS],
        &[],
        &[aetherize()],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let lions = lk::obj(&e, P1, index::SAVANNAH_LIONS);

    // P0 attacks with Bears only; Giant stays back.
    lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[]);
    // P0 passes in DeclareBlockers so P1 receives priority before combat damage.
    lk::pass_once(&mut e);

    lk::float(&mut e, P1, &[(ManaColor::Blue, 4)]);
    lk::cast_at(&mut e, P1, aetherize(), &[], &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Hand, "attacker bounced");
    assert_eq!(
        lk::zone_of(&e, giant),
        Zone::Battlefield,
        "non-attacker stays"
    );
    assert_eq!(lk::zone_of(&e, lions), Zone::Battlefield, "defender stays");
    assert_eq!(
        lk::life(&e, P1),
        20,
        "bounced attacker deals no combat damage"
    );
}
