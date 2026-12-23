//! Kaya, Intangible Slayer: life, cards for a glance, and a ghost of what she
//! exiles.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9260ae3d-59bf-4e46-a13e-930754c3f0d2")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

/// Kaya alone against what the opponent has.
fn kaya(theirs: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[card()], theirs, &[], &[]);
    let kaya = kit::obj(&e, P0, card());
    wk::set_loyalty(&mut e, P0, kaya, 6);
    (e, kaya)
}

/// Hexproof, and "each opponent loses 3 life and you gain 3 life".
#[test]
fn plus_two_drains_and_she_is_no_ones_target() {
    let (mut e, kaya) = kaya(&[]);
    assert!(keywords_of(&e, kaya).contains(KeywordSet::HEXPROOF));
    wk::activate_object(&mut e, P0, kaya, 0);
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (23, 17));
    assert_eq!(wk::loyalty(&e, kaya), 8);
}

/// "You draw two cards. Then each opponent may scry 1." One does and puts the
/// card away, the other does not.
#[test]
fn zero_draws_two_and_each_opponent_decides_for_themselves() {
    let p2 = PlayerId::new(2);
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[card()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let kaya = kit::obj(&e, P0, card());
    wk::set_loyalty(&mut e, P0, kaya, 6);
    let before = kit::cards_in_hand(&e, P0);
    let tops = [P1, p2].map(|p| kit::top_of(&e, p, 1)[0]);
    wk::activate_object(&mut e, P0, kaya, 1);
    let mut asked = vec![];
    wk::drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::YesNo { player, .. } => {
            asked.push(*player);
            Some(PlayerAction::YesNo(*player == P1))
        }
        Pending::Arrange { player, cards, .. } => {
            assert_eq!((*player, cards.as_slice()), (P1, &tops[..1]));
            Some(look_answer(cards, cards))
        }
        _ => None,
    });
    assert_eq!(asked, [P1, p2]);
    assert_eq!(kit::cards_in_hand(&e, P0), before + 2);
    assert_ne!(kit::top_of(&e, P1, 1)[0], tops[0], "put on the bottom");
    assert_eq!(kit::top_of(&e, p2, 1)[0], tops[1]);
}

/// Exiles their `card` and answers the tokens I have then.
fn slay(card: CardIndex) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let (mut e, kaya) = kaya(&[card]);
    wk::activate_object(&mut e, P0, kaya, 2);
    let target = kit::obj(&e, P1, card);
    aim_at(&mut e, P0, target);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, target), Zone::Exile);
    let tokens = tokens_of(&e, P0);
    (e, tokens)
}

/// "Create a token that's a copy of it, except it's a 1/1 white Spirit
/// creature with flying in addition to its other types."
#[test]
fn a_creature_leaves_its_spirit_to_me() {
    let (e, tokens) = slay(index::CRAW_WURM);
    let [ghost] = tokens[..] else {
        panic!("one token: {tokens:?}")
    };
    assert_eq!(pt(&e, ghost), (1, 1));
    assert!(keywords_of(&e, ghost).contains(KeywordSet::FLYING));
    let white = ColorSet::from_slice(&[Color::White]);
    assert_eq!(wk::colors_of(&e, ghost), white, "no longer green");
    for subtype in [subtypes::creature::WURM, subtypes::creature::SPIRIT] {
        assert!(wk::has_subtype(&e, ghost, subtype));
    }
}

/// Glorious Anthem comes back as a creature that is still the Anthem.
#[test]
fn an_enchantment_becomes_a_spirit_and_still_works() {
    let anthem = index::GLORIOUS_ANTHEM;
    let (e, tokens) = slay(anthem);
    assert_eq!(pt(&e, tokens[0]), (2, 2), "a 1/1 under its own Anthem");
    let types = e.state().object(tokens[0]).unwrap().characteristics().types;
    assert!(types.contains(TypeSet::ENCHANTMENT.union(TypeSet::CREATURE)));
}

/// "If it wasn't an Aura": an Aura leaves nothing.
#[test]
fn an_aura_is_only_exiled() {
    let (bears, strength) = (index::GRIZZLY_BEARS, index::HOLY_STRENGTH);
    let mut e = kit::game_now(SEED, &[card()], &[bears], &[], &[strength]);
    let bears = kit::obj(&e, P1, bears);
    reach_their_main_phase(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P1, strength, &[bears], &[]);
    kit::settle(&mut e);
    reach_their_main_phase(&mut e, P0);
    let kaya = kit::obj(&e, P0, card());
    wk::set_loyalty(&mut e, P0, kaya, 6);
    let aura = kit::obj(&e, P1, strength);
    wk::activate_object(&mut e, P0, kaya, 2);
    aim_at(&mut e, P0, aura);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, aura), Zone::Exile);
    assert!(tokens_of(&e, P0).is_empty());
}
