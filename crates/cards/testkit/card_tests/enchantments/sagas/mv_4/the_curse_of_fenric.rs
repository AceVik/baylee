use super::*;
use baylee_core::{
    generated::{index, subtypes::creature},
    preset::RULES_REVISION,
};
use legends_kit::{self as lk, P0, P1};

#[test]
fn chapter_two_replaces_the_prior_types() {
    let card = card_index("ef7fce1b-0d95-4f92-a8ad-09d9756fa0e4");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[index::ORNITHOPTER], &[card], &[]);
        let host = lk::obj(&e, P1, index::ORNITHOPTER);
        lk::float(&mut e, P0, &[(ManaColor::White, 3), (ManaColor::Green, 1)]);
        cast_with_floating(&mut e, P0, card);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[], &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[host], &[]);
        lk::settle(&mut e);
        let c = e.state().object(host).unwrap().characteristics();
        assert_eq!(pt(&e, host), (6, 6));
        assert!(c.subtypes.contains(creature::HORROR));
        assert!(!keywords(&e, host).contains(KeywordSet::FLYING));
        assert_eq!(c.types.contains(TypeSet::ARTIFACT), revision < 9);
    }
}

/// "Target Mutant" is any permanent of that type (CR 109.2, 308.2): Firdoch
/// Core is every creature type and no creature. Below rules revision 10 only
/// creatures were found.
#[test]
fn chapter_three_finds_a_mutant_that_is_no_creature() {
    let card = card_index("ef7fce1b-0d95-4f92-a8ad-09d9756fa0e4");
    for (revision, found) in [(9, false), (10, true)] {
        let mine = [index::FIRDOCH_CORE, index::GRIZZLY_BEARS];
        let theirs = [index::ORNITHOPTER];
        let mut e = lk::game_at(revision, SEED, &mine, &theirs, &[card], &[]);
        let core = lk::obj(&e, P0, index::FIRDOCH_CORE);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let bird = lk::obj(&e, P1, index::ORNITHOPTER);
        lk::float(&mut e, P0, &[(ManaColor::White, 3), (ManaColor::Green, 1)]);
        cast_with_floating(&mut e, P0, card);
        let asked =
            |e: &Engine<RegistryLookup>| matches!(e.pending(), Pending::ChooseTargets { .. });
        pass_until(&mut e, asked);
        lk::aim(&mut e, &[bears], &[]);
        // The other player's creature is a question of its own.
        lk::aim(&mut e, &[], &[]);
        pass_until(&mut e, asked);
        lk::aim(&mut e, &[bird], &[]);
        pass_until(&mut e, asked);
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            unreachable!("pass_until stopped on nothing else");
        };
        assert_eq!(options.contains(&core), found, "revision {revision}");
        let token = options.iter().copied().find(|id| *id != core).unwrap();
        lk::aim(&mut e, &[token], &[]);
        if asked(&e) {
            lk::aim(&mut e, &[bird], &[]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bird), Zone::Graveyard, "deathtouch");
    }
}
