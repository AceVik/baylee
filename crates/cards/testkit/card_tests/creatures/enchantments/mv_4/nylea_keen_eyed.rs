//! `creatures/enchantments/mv_4/nylea_keen_eyed.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn nylea() -> CardIndex {
    card_index("642bbdf6-9a8c-4158-83c8-d59feb49101b")
}

fn is_creature(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .expect("object exists")
        .characteristics()
        .types
        .contains(baylee_core::types::TypeSet::CREATURE)
}

fn castable(e: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> bool {
    let Pending::Priority { player, legal } = e.pending() else {
        panic!("expected priority, got {:?}", e.pending());
    };
    let id = in_hand(e, seat, card).expect("the card is in hand");
    *player == seat && legal.castable.contains(&id)
}

/// Activates "{2}{G}: Reveal the top card" and resolves it up to a question.
fn reveal(e: &mut Engine<RegistryLookup>) {
    lk::float(e, P0, &[(ManaColor::Colorless, 2), (ManaColor::Green, 1)]);
    activate(e, P0, nylea(), 2);
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
    });
}

fn top(e: &Engine<RegistryLookup>) -> ObjectId {
    *e.state()
        .zones
        .list(ZoneLocation::Library(P0))
        .last()
        .unwrap()
}

/// "As long as your devotion to green is less than five, Nylea isn't a
/// creature.": one from herself, three from Leatherback Baloth, one from
/// Llanowar Elves.
#[test]
fn nylea_is_a_creature_from_five_devotion_to_green() {
    let mut e = lk::game_now(
        SEED,
        &[nylea(), index::LEATHERBACK_BALOTH],
        &[],
        &[index::LLANOWAR_ELVES],
        &[],
    );
    let god = lk::obj(&e, P0, nylea());
    assert!(!is_creature(&e, god), "four is less than five");
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P0, index::LLANOWAR_ELVES, &[], &[]);
    assert!(is_creature(&e, god), "five is not");
}

/// "Creature spells you cast cost {1} less to cast.": yours, creatures only,
/// and generic mana only.
#[test]
fn nylea_makes_your_creature_spells_cost_one_less() {
    let mut e = lk::game_now(
        SEED,
        &[nylea()],
        &[],
        &[
            index::GRIZZLY_BEARS,
            index::LLANOWAR_ELVES,
            index::CULTIVATE,
        ],
        &[],
    );
    assert!(
        !castable(&e, P0, index::LLANOWAR_ELVES),
        "{{G}} stays {{G}}"
    );
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(
        castable(&e, P0, index::GRIZZLY_BEARS),
        "{{1}}{{G}} for {{G}}"
    );
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(
        !castable(&e, P0, index::CULTIVATE),
        "a sorcery costs {{2}}{{G}}"
    );
    lk::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    assert_eq!(lk::pool_total(&e, P0), 1, "one mana was spent");

    let mut e = lk::game_now(SEED, &[], &[nylea()], &[index::GRIZZLY_BEARS], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(
        !castable(&e, P0, index::GRIZZLY_BEARS),
        "an opponent's Nylea helps nobody else"
    );
}

/// A creature card goes to the hand, unasked.
#[test]
fn nylea_puts_a_revealed_creature_into_the_hand() {
    let mut e = lk::game_now(SEED, &[nylea()], &[], &[index::HILL_GIANT], &[]);
    let giant = lk::put_on_top(&mut e, P0, index::HILL_GIANT);
    reveal(&mut e);
    assert!(stack_is_empty(&e), "nothing is asked");
    assert_eq!(lk::zone_of(&e, giant), Zone::Hand);
}

/// Any other card may go to the graveyard, or stays on top.
#[test]
fn nylea_may_put_a_revealed_noncreature_into_the_graveyard() {
    for bury in [true, false] {
        let mut e = lk::game_now(SEED, &[nylea()], &[], &[], &[]);
        let land = top(&e);
        reveal(&mut e);
        let Pending::ChooseCards {
            player,
            options,
            min,
            ..
        } = e.pending().clone()
        else {
            panic!("the controller may choose, got {:?}", e.pending());
        };
        assert_eq!((player, options, min), (P0, vec![land], 0));
        e.apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: if bury { vec![land] } else { vec![] },
            },
        )
        .unwrap();
        lk::settle(&mut e);
        if bury {
            assert_eq!(lk::zone_of(&e, land), Zone::Graveyard);
        } else {
            assert_eq!(top(&e), land, "it stays on top");
        }
    }
}
