//! `cards/instants/mv_2/konstrari_charm.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::choice::CastModeKind;

fn konstrari_charm() -> CardIndex {
    card_index("40961b23-b153-434a-aeb9-b9c2ff613dcb")
}

/// Konstrari Charm of player 0 at `revision`, its mode `mode` chosen. Player 0
/// has a Grizzly Bears, player 1 a Hill Giant and a Wind Drake.
#[track_caller]
fn announced(revision: u16, mode: usize) -> (Engine<RegistryLookup>, [ObjectId; 3]) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[grizzly_bears()],
        &[index::HILL_GIANT, index::WIND_DRAKE],
        &[konstrari_charm()],
        &[],
    );
    let ids = [
        lk::obj(&e, lk::P0, grizzly_bears()),
        lk::obj(&e, lk::P1, index::HILL_GIANT),
        lk::obj(&e, lk::P1, index::WIND_DRAKE),
    ];
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, konstrari_charm());
    let Pending::ChooseCastMode { ref options, .. } = *e.pending() else {
        panic!("the mode was expected, got {:?}", e.pending());
    };
    assert_eq!(options.len(), 3, "choose one of three");
    let chosen = options
        .iter()
        .find(|option| matches!(option.kind, CastModeKind::Mode(at) if at == mode))
        .expect("the mode is offered");
    let chosen = PlayerAction::ChooseMode(usize::try_from(chosen.index).unwrap());
    e.apply(lk::P0, chosen).unwrap();
    (e, ids)
}

/// The targets the announced mode asks for.
#[track_caller]
fn offered(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let Pending::ChooseTargets { ref options, .. } = *e.pending() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    options.clone()
}

/// "Konstrari Charm deals 6 damage to target creature with flying."
#[test]
fn konstrari_charm_burns_only_a_creature_with_flying() {
    let (mut e, [bears, giant, drake]) = announced(RULES_REVISION, 0);
    assert_eq!(offered(&e), [drake]);
    lk::aim(&mut e, &[drake], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, drake), Zone::Graveyard);
    for spared in [bears, giant] {
        assert_eq!(lk::zone_of(&e, spared), Zone::Battlefield);
        assert_eq!(lk::damage_on(&e, spared), 0);
    }
}

/// "Put two +1/+1 counters on target creature. It gains trample until end of
/// turn": anybody's creature. The counters stay, the trample goes.
#[test]
fn konstrari_charm_grows_anybodys_creature() {
    for (which, grown) in [(0, (4, 4)), (1, (5, 5))] {
        let (mut e, ids) = announced(RULES_REVISION, 1);
        let menu = offered(&e);
        assert_eq!(menu.len(), 3, "{menu:?}");
        assert!(ids.iter().all(|id| menu.contains(id)));
        lk::aim(&mut e, &[ids[which]], &[]);
        lk::settle(&mut e);
        assert_eq!(pt(&e, ids[which]), grown);
        assert_eq!(counters_on(&e, ids[which], CounterKind::P1P1), 2);
        for (at, id) in ids.into_iter().enumerate() {
            let tramples = keywords(&e, id).contains(KeywordSet::TRAMPLE);
            assert_eq!(tramples, at == which);
        }

        pass_until(&mut e, |e| e.state().turn.active == lk::P1);
        assert_eq!(pt(&e, ids[which]), grown);
        assert!(!keywords(&e, ids[which]).contains(KeywordSet::TRAMPLE));
    }
}

/// "Add {C}{C}{C}", with nothing to aim.
#[test]
fn konstrari_charm_adds_three_colorless() {
    let (mut e, _) = announced(RULES_REVISION, 2);
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "paid for");
    lk::settle(&mut e);
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Colorless), 3);
    assert_eq!(lk::pool_total(&e, lk::P0), 3);
}

/// `COMPAT(rules_revision 8)`: below it the second mode offered only the
/// caster's own creature.
#[test]
fn below_revision_8_konstrari_charm_grows_only_an_own_creature() {
    let (mut e, [bears, giant, _]) = announced(7, 1);
    assert_eq!(offered(&e), [bears]);
    let refused = PlayerAction::ChooseTargets {
        objects: vec![giant],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, bears), (4, 4));
}
