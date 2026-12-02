//! `crates/cards/sets/2026-q2/src/soc/quintorius_history_chaser.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn quintorius_history_chaser() -> CardIndex {
    card_index("5c40a8d4-6969-4d71-aba5-5c7e4109b7d5")
}

fn liliana_death_mage() -> CardIndex {
    card_index("d654dd73-763d-4dfb-a30f-a058fd7f27a6")
}

#[test]
fn quintorius_history_chaser_commander_rummages_triggers_spirit_and_buffs() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, plains())
            .commander(0, &[quintorius_history_chaser()])
            .battlefield(0, &[liliana_death_mage(), thunder_spirit()])
            .hand(0, &[mountain(), gray_ogre()]),
    );
    let spirit = on_battlefield(&e, p0, thunder_spirit()).expect("Thunder Spirit");
    let discard_card = in_hand(&e, p0, mountain()).expect("Mountain");
    let grave_ogre = hand_to_graveyard(&mut e, p0, gray_ogre());

    let cmd = e.state().zones.list(ZoneLocation::Command(p0))[0];
    float_all_mana(&mut e, p0, 4);
    e.apply(p0, PlayerAction::CastSpell { card: cmd }).unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let normal = choose_cast_kind(&e, CastModeKind::Normal);
        e.apply(p0, PlayerAction::ChooseMode(normal)).unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    let quint = on_battlefield(&e, p0, quintorius_history_chaser()).expect("Quintorius");

    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut e, p0, quintorius_history_chaser(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![discard_card]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, quint, CounterKind::Loyalty), 6);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    assert_eq!(
        e.state().object(discard_card).expect("discarded").zone,
        Zone::Graveyard
    );

    activate(&mut e, p0, liliana_death_mage(), 0);
    choose_targets(&mut e, p0, vec![grave_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(grave_ogre).expect("returned").zone,
        Zone::Hand
    );
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 1);
    let spirit_token = tokens[0];
    assert_eq!(pt(&e, spirit_token), (3, 2));

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, quintorius_history_chaser(), 2);
    pass_until(&mut e, stack_is_empty);
    assert!(keywords(&e, spirit).contains(KeywordSet::DOUBLE_STRIKE));
    assert!(keywords(&e, spirit).contains(KeywordSet::VIGILANCE));
    assert!(keywords(&e, spirit_token).contains(KeywordSet::DOUBLE_STRIKE));
    assert!(keywords(&e, spirit_token).contains(KeywordSet::VIGILANCE));
}
