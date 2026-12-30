//! `cards/sorceries/mv_3/epic_fight.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn epic_fight() -> CardIndex {
    card_index("4bdfc580-de51-445b-b170-8c6832e44704")
}

/// Epic Fight of player 0 with the modes of `set` (a bit for each), asking for
/// its first target. Player 0 has a Serra Angel, player 1 a Hill Giant.
#[track_caller]
fn announced(revision: u16, set: u8) -> (Engine<RegistryLookup>, [ObjectId; 2]) {
    let (own, other) = ([index::SERRA_ANGEL], [index::HILL_GIANT]);
    let mut e = lk::game_at(revision, SEED, &own, &other, &[epic_fight()], &[]);
    let ids = [
        lk::obj(&e, lk::P0, index::SERRA_ANGEL),
        lk::obj(&e, lk::P1, index::HILL_GIANT),
    ];
    let mana = [(ManaColor::Green, 1), (ManaColor::Colorless, 2)];
    lk::float(&mut e, lk::P0, &mana);
    cast_with_floating(&mut e, lk::P0, epic_fight());
    let ways = choose_modes(&mut e, lk::P0, set);
    assert_eq!(ways.len(), 3, "one or both: {ways:?}");
    (e, ids)
}

/// "Double target creature's power and toughness until end of turn": anybody's.
#[test]
fn epic_fight_doubles_anybodys_creature_for_the_turn() {
    for (which, printed, doubled) in [(0, (4, 4), (8, 8)), (1, (3, 3), (6, 6))] {
        let (mut e, ids) = announced(RULES_REVISION, 1);
        let menu = aim_at(&mut e, lk::P0, ids[which]);
        assert_eq!(menu.len(), 2, "{menu:?}");
        assert!(ids.iter().all(|id| menu.contains(id)));
        lk::settle(&mut e);
        assert_eq!(pt(&e, ids[which]), doubled);
        pass_until(&mut e, |e| e.state().turn.active == lk::P1);
        assert_eq!(pt(&e, ids[which]), printed);
    }
}

/// "Target creature you control fights target creature an opponent controls",
/// alone and after the first mode has doubled the opponent's creature: the
/// Giant then deals 6, and 4 are not enough for it.
#[test]
fn epic_fight_lets_an_own_creature_fight_an_opponents() {
    for (set, dies) in [(2, 1), (3, 0)] {
        let (mut e, ids) = announced(RULES_REVISION, set);
        if set == 3 {
            aim_at(&mut e, lk::P0, ids[1]);
        }
        assert_eq!(aim_at(&mut e, lk::P0, ids[0]), [ids[0]]);
        assert_eq!(aim_at(&mut e, lk::P0, ids[1]), [ids[1]]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, ids[dies]), Zone::Graveyard);
        assert_eq!(lk::zone_of(&e, ids[1 - dies]), Zone::Battlefield);
    }
}

/// `COMPAT(rules_revision 8)`: below it the first mode offered only the
/// caster's own creature.
#[test]
fn below_revision_8_epic_fight_doubles_only_an_own_creature() {
    let (mut e, [angel, giant]) = announced(7, 1);
    let refused = PlayerAction::ChooseTargets {
        objects: vec![giant],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    assert_eq!(aim_at(&mut e, lk::P0, angel), [angel]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, angel), (8, 8));
}
