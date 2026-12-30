//! One creature dealt damage and only the other was dealt damage.
use super::legends_kit as lk;
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{HILL_GIANT, PRODIGAL_SORCERER};
use baylee_core::preset::RULES_REVISION;

/// Play both readings of the damage history, including the old card in replays.
#[track_caller]
pub fn play(
    spell: CardIndex,
    opponent: bool,
    mana: &[(ManaColor, u32)],
    mut check: impl FnMut(&mut Engine<RegistryLookup>, ObjectId, ObjectId),
) {
    for revision in [8, RULES_REVISION] {
        let board = &[PRODIGAL_SORCERER, HILL_GIANT];
        let (own, theirs, seat): (&[_], &[_], _) = if opponent {
            (&[], board, lk::P1)
        } else {
            (board, &[], lk::P0)
        };
        let mut e = lk::game_at(revision, SEED, own, theirs, &[spell], &[]);
        let source = lk::obj(&e, seat, PRODIGAL_SORCERER);
        let hit = lk::obj(&e, seat, HILL_GIANT);
        if opponent {
            lk::pass_once(&mut e);
        }
        lk::use_ability(&mut e, seat, PRODIGAL_SORCERER, 0, &[hit], &[]);
        assert_eq!(lk::damage_on(&e, hit), 1);
        lk::float(&mut e, lk::P0, mana);
        lk::cast_until_asked(&mut e, lk::P0, spell);
        let (affected, spared) = if revision == 8 {
            (hit, source)
        } else {
            (source, hit)
        };
        check(&mut e, affected, spared);
        assert_eq!(lk::zone_of(&e, spared), Zone::Battlefield);
    }
}

/// A targeted removal spell or trigger offers exactly one of the pair.
#[track_caller]
pub fn remove(e: &mut Engine<RegistryLookup>, affected: ObjectId, _: ObjectId) {
    assert!(
        matches!(e.pending(),Pending::ChooseTargets{options,..} if options.as_slice()==[affected]),
        "{:?}",
        e.pending()
    );
    lk::aim(e, &[affected], &[]);
    lk::settle(e);
    assert_eq!(lk::zone_of(e, affected), Zone::Graveyard);
}
