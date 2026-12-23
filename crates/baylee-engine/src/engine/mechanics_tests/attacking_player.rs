//! `Filter::AttackingPlayer` against made-up cards: "each creature you
//! control attacking a player", with that player named by the pass.

use super::*;
use baylee_cards_dsl::{Amount, Duration, Filter, Modifier, PlayerRel, static_ability};
use baylee_core::ids::Defender;

/// "{0}: For each opponent, creatures you control attacking that player get
/// +1/+0 until end of turn for each creature that player controls."
const CHARGE: u32 = 99_800;
/// "Creatures attacking an opponent of yours have flying."
const BANNER: u32 = 99_801;
/// Three 1/1 attackers.
const FIRST: u32 = 99_802;
const SECOND: u32 = 99_803;
const THIRD: u32 = 99_804;
/// A creature of the defenders.
const GUARD: u32 = 99_805;
/// A planeswalker of a defender.
const WALKER: u32 = 99_806;

static CHARGING: &[AbilityDef] = &[free(
    &[Effect::ForEachPlayer {
        players: PlayerRel::EachOpponent,
        effects: &[Effect::CaptureMatching {
            filter: &Filter::And(&[
                Filter::YOUR_CREATURE,
                Filter::AttackingPlayer(PlayerRel::EventPlayer),
            ]),
            then: &[Effect::PumpFilter {
                filter: &Filter::IsRemembered,
                controlled_by: None,
                power: Amount::ControlledCount {
                    who: PlayerRel::EventPlayer,
                    filter: &Filter::CREATURE,
                },
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn,
            }],
        }],
    }],
    None,
)];
static BANNERS: &[AbilityDef] = &[static_ability!(
    Filter::AttackingPlayer(PlayerRel::EachOpponent),
    Modifier::AddKeyword(KeywordSet::FLYING)
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut walker = face("Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(4);
    vec![
        plain(CHARGE, face("Charge", "{0}", TypeSet::ARTIFACT), CHARGING),
        plain(BANNER, face("Banner", "{0}", TypeSet::ARTIFACT), BANNERS),
        plain(FIRST, creature_face("First", "{0}", 1, 1), &[]),
        plain(SECOND, creature_face("Second", "{0}", 1, 1), &[]),
        plain(THIRD, creature_face("Third", "{0}", 1, 1), &[]),
        plain(GUARD, creature_face("Guard", "{0}", 1, 1), &[]),
        plain(WALKER, walker, &[]),
    ]
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn power(engine: &Bench, index: u32) -> i16 {
    let object = engine.state().object(on_board(engine, index));
    object.unwrap().characteristics().power.unwrap()
}

fn flies(engine: &Bench, index: u32) -> bool {
    let object = engine.state().object(on_board(engine, index));
    let keywords = object.unwrap().characteristics().keywords;
    keywords.contains(KeywordSet::FLYING)
}

/// Three seats: First attacks seat 1 (two creatures), Second seat 2 (one),
/// Third the planeswalker of seat 1.
fn attacked(seed: u64, extra: u32) -> Bench {
    let mut engine = bench(
        seed,
        cards(),
        [
            Seat::with(&[extra, FIRST, SECOND, THIRD]),
            Seat::with(&[GUARD, GUARD, WALKER]),
            Seat::with(&[GUARD]),
        ],
    );
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let walker = on_board(&engine, WALKER);
    let attackers = vec![
        (on_board(&engine, FIRST), Defender::Player(them())),
        (
            on_board(&engine, SECOND),
            Defender::Player(PlayerId::new(2)),
        ),
        (on_board(&engine, THIRD), Defender::Planeswalker(walker)),
    ];
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("they attack");
    engine
}

/// Each attacker is counted against the player it attacks, and one that
/// attacks a planeswalker attacks no player (CR 508.1b).
#[test]
fn each_attacker_goes_with_the_player_it_attacks() {
    let mut engine = attacked(800, CHARGE);
    let charge = on_board(&engine, CHARGE);
    activate(&mut engine, me(), charge, 0);
    settle(&mut engine, me());
    assert_eq!(power(&engine, FIRST), 1 + 2);
    assert_eq!(power(&engine, SECOND), 1 + 1);
    assert_eq!(power(&engine, THIRD), 1);
}

/// In a static ability the relation is read from its controller, and it ends
/// with the combat.
#[test]
fn a_static_ability_reads_it_from_its_controller() {
    let mut engine = attacked(801, BANNER);
    assert!(flies(&engine, FIRST) && flies(&engine, SECOND));
    assert!(!flies(&engine, THIRD));
    walk_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(!flies(&engine, FIRST));
}
