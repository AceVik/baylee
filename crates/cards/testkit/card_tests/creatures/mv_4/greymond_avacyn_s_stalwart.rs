//! Greymond: two abilities chosen as it enters for every Human you control,
//! and +2/+2 for them while there are four.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use kit::{P0, P1};

const VANGUARD: CardIndex = index::ELITE_VANGUARD;
const KNIGHT: CardIndex = index::WHITE_KNIGHT;
const CADET: CardIndex = index::EAGER_CADET;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ASKED: KeywordSet = KeywordSet::FIRST_STRIKE
    .union(KeywordSet::VIGILANCE)
    .union(KeywordSet::LIFELINK);

fn card() -> CardIndex {
    card_index("739a5220-50cd-4148-be58-1bbdeef2954e")
}

/// Which of the three abilities the permanent has.
fn abilities(e: &Engine<RegistryLookup>, id: ObjectId) -> KeywordSet {
    let object = e.state().object(id).expect("it is there");
    let has = object.characteristics().keywords;
    has.difference(has.difference(ASKED))
}

/// Seat 0 casts Greymond and chooses the pair with these words.
#[track_caller]
fn cast_choosing(e: &mut Engine<RegistryLookup>, words: &str) -> ObjectId {
    kit::float(e, P0, &[(ManaColor::White, 4)]);
    cast_with_floating(e, P0, card());
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, options.len()), (P0, 3));
    let chosen = options
        .iter()
        .position(|option| {
            let CastModeKind::Mode(mode) = option.kind else {
                panic!("a pair of abilities is a mode: {option:?}")
            };
            baylee_cards::lines::inline_mode_words(card(), 0, mode) == Some(words)
        })
        .expect("the pair is offered under its own words");
    e.apply(P0, PlayerAction::ChooseMode(chosen)).unwrap();
    kit::settle(e);
    kit::obj(e, P0, card())
}

/// "Humans you control have each of the chosen abilities": Greymond too, no
/// Bear, and no Human of an opponent.
#[test]
fn your_humans_have_the_two_chosen_abilities() {
    for (words, pair) in [
        (
            "First strike and vigilance",
            KeywordSet::FIRST_STRIKE.union(KeywordSet::VIGILANCE),
        ),
        (
            "First strike and lifelink",
            KeywordSet::FIRST_STRIKE.union(KeywordSet::LIFELINK),
        ),
        (
            "Vigilance and lifelink",
            KeywordSet::VIGILANCE.union(KeywordSet::LIFELINK),
        ),
    ] {
        let mut e = kit::game_now(SEED, &[VANGUARD, BEARS], &[VANGUARD], &[card()], &[]);
        let greymond = cast_choosing(&mut e, words);
        assert_eq!(abilities(&e, greymond), pair, "{words}");
        assert_eq!(abilities(&e, kit::obj(&e, P0, VANGUARD)), pair, "{words}");
        for (seat, other) in [(P0, BEARS), (P1, VANGUARD)] {
            let other = kit::obj(&e, seat, other);
            assert_eq!(abilities(&e, other), KeywordSet::EMPTY, "{words}");
        }
    }
}

/// "As long as you control four or more Humans, Humans you control get
/// +2/+2": three are too few, a Bear does not count, and it ends with the
/// fourth Human.
#[test]
fn four_humans_get_two_and_two() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(
        SEED,
        &[VANGUARD, KNIGHT, BEARS],
        &[VANGUARD],
        &[card(), CADET, bolt],
        &[],
    );
    let greymond = cast_choosing(&mut e, "Vigilance and lifelink");
    assert_eq!(pt(&e, greymond), (3, 4), "three Humans");
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, CADET, &[], &[]);
    let cadet = kit::obj(&e, P0, CADET);
    assert_eq!(pt(&e, greymond), (5, 6));
    assert_eq!(pt(&e, cadet), (3, 3));
    assert_eq!(pt(&e, kit::obj(&e, P0, BEARS)), (2, 2));
    assert_eq!(pt(&e, kit::obj(&e, P1, VANGUARD)), (2, 1));
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[cadet], &[]);
    assert_eq!(kit::zone_of(&e, cadet), Zone::Graveyard);
    assert_eq!(pt(&e, greymond), (3, 4), "three again");
}
