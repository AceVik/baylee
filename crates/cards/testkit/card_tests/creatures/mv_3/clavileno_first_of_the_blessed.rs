//! `cards/creatures/mv_3/clavileno_first_of_the_blessed.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

use baylee_core::generated::subtypes;

fn clavileno() -> CardIndex {
    card_index("2b62a716-7831-4c76-8f2d-b99b04e33350")
}

/// Whether the object is a Demon now.
fn demon(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    let now = e.state().object(id).expect("object exists");
    let kinds = now.characteristics().subtypes;
    kinds.contains(subtypes::creature::DEMON) && kinds.contains(subtypes::creature::VAMPIRE)
}

/// "Whenever you attack, target attacking Vampire that isn't a Demon becomes a
/// Demon in addition to its other types. It gains "When this creature dies, draw
/// a card and create a tapped 4/3 white and black Vampire Demon creature token
/// with flying.""
#[test]
fn clavileno_makes_a_demon_of_an_attacking_vampire() {
    let own = [clavileno(), index::CHILD_OF_NIGHT, index::GRIZZLY_BEARS];
    let mut e = lk::game_at(RULES_REVISION, SEED, &own, &[], &[], &[]);
    let leader = lk::obj(&e, lk::P0, clavileno());
    let child = lk::obj(&e, lk::P0, index::CHILD_OF_NIGHT);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&child) && able.contains(&bears));
    let attackers = [child, bears].map(|id| (id, Defender::Player(lk::P1)));
    let attack = PlayerAction::DeclareAttackers {
        attackers: attackers.to_vec(),
    };
    e.apply(lk::P0, attack).unwrap();
    // Bears are no Vampire, and Clavileño did not attack.
    let menu = aim_at(&mut e, lk::P0, child);
    assert_eq!(menu, [child]);
    lk::settle(&mut e);
    assert!(demon(&e, child) && !demon(&e, leader));
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert!(demon(&e, child), "it has no end");
}

/// What the Demon gained is said at its death, however long after.
///
/// `COMPAT(rules_revision 8)`: below it the ability was gone before the death was
/// seen.
#[test]
fn the_demon_leaves_a_card_and_a_token_behind() {
    for revision in [7, RULES_REVISION] {
        let own = [clavileno(), index::CHILD_OF_NIGHT];
        let hand = [index::LIGHTNING_BOLT];
        let mut e = lk::game_at(revision, SEED, &own, &[], &hand, &[]);
        let child = lk::obj(&e, lk::P0, index::CHILD_OF_NIGHT);
        assert!(lk::attackers_offered(&mut e).contains(&child));
        let attack = PlayerAction::DeclareAttackers {
            attackers: vec![(child, Defender::Player(lk::P1))],
        };
        e.apply(lk::P0, attack).unwrap();
        aim_at(&mut e, lk::P0, child);
        lk::settle(&mut e);
        assert!(demon(&e, child));
        lk::next_main(&mut e, lk::P0);
        let held = lk::cards_in_hand(&e, lk::P0);
        assert!(lk::token_names(&e, lk::P0).is_empty());
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[child], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, child), Zone::Graveyard);
        let tokens = e.state().battlefield_seen().filter(|&id| {
            let object = e.state().object(id).expect("on the battlefield");
            object.token.is_some() && object.controller == lk::P0
        });
        let tokens: Vec<ObjectId> = tokens.collect();
        if revision < 8 {
            assert_eq!(lk::cards_in_hand(&e, lk::P0), held - 1, "the Bolt");
            assert!(tokens.is_empty());
            continue;
        }
        assert_eq!(lk::cards_in_hand(&e, lk::P0), held, "a card for the Bolt");
        assert_eq!(tokens.len(), 1);
        let token = e.state().object(tokens[0]).expect("the token");
        let now = token.characteristics();
        assert_eq!((now.power, now.toughness), (Some(4), Some(3)));
        assert!(now.keywords.contains(KeywordSet::FLYING));
        assert!(demon(&e, tokens[0]) && lk::tapped(&e, tokens[0]));
    }
}

/// A team attacks together (CR 805.10a): the teammate's Child of Night is an
/// attacking Vampire too.
///
/// `COMPAT(rules_revision 8)`: below it only the player's own were offered.
#[test]
fn clavileno_reaches_a_teammates_vampire_from_revision_8() {
    for revision in [7, RULES_REVISION] {
        let mut e = lk::team_game_at(revision, SEED, &[clavileno()], &[index::CHILD_OF_NIGHT]);
        let leader = lk::obj(&e, lk::P0, clavileno());
        let child = lk::obj(&e, lk::P1, index::CHILD_OF_NIGHT);
        lk::team_attack(&mut e, &[leader, child]);
        let taken = e.apply(
            lk::P0,
            PlayerAction::ChooseTargets {
                objects: vec![child],
                players: vec![],
            },
        );
        assert_eq!(taken.is_ok(), revision >= 8, "revision {revision}");
        if revision < 8 {
            assert_eq!(aim_at(&mut e, lk::P0, leader), [leader]);
        }
        lk::settle(&mut e);
        let demons = [leader, child].map(|id| demon(&e, id));
        assert_eq!(demons, [revision < 8, revision >= 8], "revision {revision}");
    }
}
