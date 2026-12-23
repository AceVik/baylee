//! `cards/creatures/mv_4/fugitive_druid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn fugitive_druid() -> CardIndex {
    card_index("e05f3236-dc82-4353-87ab-d26ae7caa0e7")
}

/// `caster` casts `spell` at player 0's Druid; returns how many cards player
/// 0's library lost by the time everything resolved.
fn drawn(revision: u16, caster: PlayerId, spell: CardIndex) -> usize {
    let mut hands: [&[CardIndex]; 2] = [&[], &[]];
    let held = [spell];
    hands[usize::from(caster.get())] = &held;
    let mut e = lk::game_at(
        revision,
        SEED,
        &[fugitive_druid(), gray_ogre()],
        &[],
        hands[0],
        hands[1],
    );
    if caster == lk::P1 {
        reach_their_main_phase(&mut e, lk::P1);
    }
    let druid = lk::obj(&e, lk::P0, fugitive_druid());
    let library = library_size(&e, lk::P0);
    lk::float(&mut e, caster, &ManaColor::ALL.map(|color| (color, 2)));
    lk::cast_at(&mut e, caster, spell, &[druid], &[]);
    library - library_size(&e, lk::P0)
}

/// "Whenever this creature becomes the target of an Aura spell, you draw a
/// card." Whoever casts the Aura, the Druid's controller draws; an instant
/// aimed at it draws nothing. Below revision 6 nothing did.
#[test]
fn fugitive_druid_draws_when_an_aura_spell_targets_it() {
    assert_eq!(drawn(RULES_REVISION, lk::P0, index::HOLY_STRENGTH), 1);
    assert_eq!(drawn(RULES_REVISION, lk::P1, index::HOLY_STRENGTH), 1);
    assert_eq!(drawn(RULES_REVISION, lk::P0, index::GIANT_GROWTH), 0);
    assert_eq!(drawn(5, lk::P0, index::HOLY_STRENGTH), 0);
}

/// "This creature": an Aura spell on another creature draws nothing, and the
/// draw comes before the Aura resolves.
#[test]
fn fugitive_druid_draws_for_itself_and_before_the_aura_resolves() {
    let mut e = lk::game_now(
        SEED,
        &[fugitive_druid(), gray_ogre()],
        &[],
        &[index::HOLY_STRENGTH, index::HOLY_STRENGTH],
        &[],
    );
    let library = library_size(&e, lk::P0);
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[ogre], &[]);
    assert_eq!(library_size(&e, lk::P0), library);

    let druid = lk::obj(&e, lk::P0, fugitive_druid());
    cast_with_floating(&mut e, lk::P0, index::HOLY_STRENGTH);
    lk::aim(&mut e, &[druid], &[]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    assert_eq!(library_size(&e, lk::P0), library - 1);
    assert!(on_stack(&e, index::HOLY_STRENGTH).is_some());
}
