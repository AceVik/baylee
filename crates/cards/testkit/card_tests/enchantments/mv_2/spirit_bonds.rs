//! `cards/enchantments/mv_2/spirit_bonds.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn spirit_bonds() -> CardIndex {
    card_index("f41ea1b5-2c31-43fa-b142-244add1efd35")
}

/// Spirit Bonds and a Spirit beside Grizzly Bears, the ability asking for its
/// target; player 1 has a Hill Giant. Returns Bears, Spirit and Giant, and what
/// is offered.
#[track_caller]
fn aiming(revision: u16) -> (Engine<RegistryLookup>, [ObjectId; 3], Vec<ObjectId>) {
    let board = [
        spirit_bonds(),
        index::GRIZZLY_BEARS,
        index::HUNDRED_TALON_KAMI,
    ];
    let mut e = lk::game_at(revision, SEED, &board, &[index::HILL_GIANT], &[], &[]);
    let ids = [
        lk::obj(&e, lk::P0, index::GRIZZLY_BEARS),
        lk::obj(&e, lk::P0, index::HUNDRED_TALON_KAMI),
        lk::obj(&e, lk::P1, index::HILL_GIANT),
    ];
    let mana = [(ManaColor::White, 1), (ManaColor::Colorless, 1)];
    lk::float(&mut e, lk::P0, &mana);
    activate(&mut e, lk::P0, spirit_bonds(), 1);
    let Pending::ChooseTargets { ref options, .. } = *e.pending() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    let options = options.clone();
    (e, ids, options)
}

/// Aims the ability and pays for it with the Spirit.
#[track_caller]
fn paid(e: &mut Engine<RegistryLookup>, spirit: ObjectId, target: ObjectId) {
    lk::aim(e, &[target], &[]);
    lk::choose(e, &[spirit]);
    assert_eq!(lk::zone_of(e, spirit), Zone::Graveyard);
    lk::settle(e);
}

/// "Whenever a nontoken creature you control enters, you may pay {W}. If you
/// do, create a 1/1 white Spirit creature token with flying."
#[test]
fn spirit_bonds_makes_a_spirit_for_each_nontoken_creature_paid_for() {
    for pays in [true, false] {
        let hand = [index::SAVANNAH_LIONS];
        let mut e = lk::game_at(RULES_REVISION, SEED, &[spirit_bonds()], &[], &hand, &[]);
        let mana = [(ManaColor::White, 2)];
        lk::float(&mut e, lk::P0, &mana);
        lk::cast_until_asked(&mut e, lk::P0, index::SAVANNAH_LIONS);
        lk::may(&mut e, lk::P0, pays);
        // The Spirit is a token: it asks for no second one.
        assert!(stack_is_empty(&e));
        let spirits = lk::token_names(&e, lk::P0);
        assert_eq!(spirits, vec!["Spirit"; usize::from(pays)]);
    }
}

/// "Target non-Spirit creature gains indestructible until end of turn":
/// anybody's, and for this turn.
#[test]
fn spirit_bonds_protects_anybodys_creature_that_is_no_spirit() {
    let (mut e, [bears, spirit, giant], menu) = aiming(RULES_REVISION);
    assert_eq!(menu.len(), 2, "{menu:?}");
    assert!(menu.contains(&bears) && menu.contains(&giant));
    paid(&mut e, spirit, giant);
    assert!(keywords(&e, giant).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(!keywords(&e, bears).contains(KeywordSet::INDESTRUCTIBLE));
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert!(!keywords(&e, giant).contains(KeywordSet::INDESTRUCTIBLE));
}

/// `COMPAT(rules_revision 8)`: below it only its controller's creature was
/// offered.
#[test]
fn below_revision_8_spirit_bonds_protects_only_an_own_creature() {
    let (mut e, [bears, spirit, giant], menu) = aiming(7);
    assert_eq!(menu, [bears]);
    let refused = PlayerAction::ChooseTargets {
        objects: vec![giant],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    paid(&mut e, spirit, bears);
    assert!(keywords(&e, bears).contains(KeywordSet::INDESTRUCTIBLE));
}
