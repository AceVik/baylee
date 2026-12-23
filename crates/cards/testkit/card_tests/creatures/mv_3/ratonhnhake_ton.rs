//! Ratonhnhaké꞉ton: hexproof and unblockable until it has dealt damage, and
//! an Assassin that takes up an Equipment card of your graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::zone::ZonePosition;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a37f8381-83a4-4b6b-8176-c90f6a61da74")
}

fn hexproof(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .unwrap()
        .characteristics()
        .keywords
        .contains(KeywordSet::HEXPROOF)
}

/// The tokens on the battlefield.
fn tokens(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let all = e.state().zones.list(ZoneLocation::Battlefield);
    all.iter()
        .copied()
        .filter(|id| e.state().object(*id).is_some_and(|o| !o.is_card()))
        .collect()
}

/// From the hand to the graveyard, as if it had been there before.
#[track_caller]
fn bury(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    let id = in_hand(e, seat, card).expect("the card is in hand");
    e.dev_state_mut(seat)
        .expect("the harness may set up")
        .move_object(
            id,
            ZoneLocation::Graveyard(seat),
            ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .expect("a hand card may be moved");
    e.refresh_offer();
    id
}

/// Walks to seat 0's next attack and declares `attackers`; returns the blocks
/// seat 1 is offered.
#[track_caller]
fn attack(
    e: &mut Engine<RegistryLookup>,
    attackers: &[ObjectId],
) -> Vec<baylee_engine::choice::BlockOption> {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P0),
    );
    kit::declare(e, attackers)
}

/// "As long as Ratonhnhaké꞉ton hasn't dealt damage yet, it has hexproof and
/// can't be blocked."
#[test]
fn hexproof_and_unblockable_until_it_has_dealt_damage() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(
        SEED,
        &[card(), bears],
        &[bears],
        &[],
        &[index::LIGHTNING_BOLT],
    );
    let (connor, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    let theirs = kit::obj(&e, P1, bears);
    assert!(hexproof(&e, connor));

    let blocks = attack(&mut e, &[connor, mine]);
    assert!(kit::may_block(&blocks, theirs, mine));
    assert!(!kit::may_block(&blocks, theirs, connor), "unblockable");
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 3 - 2);
    assert!(!hexproof(&e, connor), "it has dealt damage");
    kit::settle(&mut e);

    let blocks = attack(&mut e, &[connor]);
    assert!(kit::may_block(&blocks, theirs, connor), "the next turn too");
    assert!(!hexproof(&e, connor));
}

/// "Whenever Ratonhnhaké꞉ton deals combat damage to a player, create a 1/1
/// black Assassin creature token with menace. When you do, return target
/// Equipment card from your graveyard to the battlefield, then attach it to
/// that token."
#[test]
fn the_assassin_takes_up_an_equipment_card_of_your_graveyard() {
    let (axe, bolt) = (index::BONESPLITTER, index::LIGHTNING_BOLT);
    let blade = index::LEONIN_SCIMITAR;
    let mut e = kit::game_now(SEED, &[card()], &[], &[axe, blade, bolt], &[axe]);
    let connor = kit::obj(&e, P0, card());
    let mine = bury(&mut e, P0, axe);
    let other = bury(&mut e, P0, blade);
    bury(&mut e, P0, bolt);
    bury(&mut e, P1, axe);
    attack_alone(&mut e, connor);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player, options, ..
    } = e.pending()
    else {
        unreachable!()
    };
    let mut offered = options.clone();
    offered.sort_unstable();
    let mut wanted = vec![mine, other];
    wanted.sort_unstable();
    assert_eq!((*player, offered), (P0, wanted));
    let made = tokens(&e);
    assert_eq!(made.len(), 1, "the token is there before the target");
    assert_eq!(pt(&e, made[0]), (1, 1));
    kit::aim(&mut e, &[mine], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, other), Zone::Graveyard, "only the target");
    let assassin = e.state().object(made[0]).unwrap().characteristics();
    assert!(assassin.keywords.contains(KeywordSet::MENACE));
    assert!(assassin.colors.contains(baylee_core::color::Color::Black));
    assert_eq!(e.state().object(mine).unwrap().attached_to, Some(made[0]));
    assert_eq!(pt(&e, made[0]), (3, 1), "Bonesplitter's +2/+0");
}

/// Without an Equipment card there is no target, and the token stays.
#[test]
fn without_an_equipment_card_the_token_comes_alone() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let connor = kit::obj(&e, P0, card());
    attack_alone(&mut e, connor);
    kit::through_combat(&mut e);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(tokens(&e).len(), 1);
}

/// "Then attach it to that token": an Assassin that is gone by then is
/// attached to by nothing, and the Equipment comes back all the same.
#[test]
fn the_equipment_comes_back_though_the_assassin_is_gone() {
    let (axe, bolt) = (index::BONESPLITTER, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card()], &[], &[axe, bolt], &[]);
    let connor = kit::obj(&e, P0, card());
    let mine = bury(&mut e, P0, axe);
    attack_alone(&mut e, connor);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let made = tokens(&e);
    kit::aim(&mut e, &[mine], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &made, &[]);
    assert!(tokens(&e).is_empty(), "the bolt killed it");
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    assert_eq!(e.state().object(mine).unwrap().attached_to, None);
}

/// Attacks with it alone. Nothing can block, so no block is asked for.
#[track_caller]
fn attack_alone(e: &mut Engine<RegistryLookup>, attacker: ObjectId) {
    let able = kit::attackers_offered(e);
    assert!(able.contains(&attacker));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(attacker, Defender::Player(P1))],
        },
    )
    .unwrap();
}
