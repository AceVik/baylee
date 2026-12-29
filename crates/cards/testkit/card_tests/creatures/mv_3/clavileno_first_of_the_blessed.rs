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
/// with flying."" What it gains is not played here: it never triggers
/// (`docs/observed-faults.md` 97), and the card is held for it.
///
/// `COMPAT(rules_revision 8)`: below it the target had to be the player's own as
/// well. What attacks when that player does is, unless a teammate attacks too,
/// so the two revisions offer the same here.
#[test]
fn clavileno_makes_a_demon_of_an_attacking_vampire() {
    for revision in [7, RULES_REVISION] {
        let own = [clavileno(), index::CHILD_OF_NIGHT, index::GRIZZLY_BEARS];
        let mut e = lk::game_at(revision, SEED, &own, &[], &[], &[]);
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
        assert_eq!(menu, [child], "revision {revision}");
        lk::settle(&mut e);
        assert!(demon(&e, child) && !demon(&e, leader));
        pass_until(&mut e, |e| e.state().turn.active == lk::P1);
        assert!(demon(&e, child), "it has no end");
    }
}
