//! "You may cast this as though it had flash. If you cast it any time a sorcery
//! couldn't have been cast, the controller of the permanent it becomes
//! sacrifices it at the beginning of the next cleanup step."

use super::*;
use baylee_cards_dsl::{Filter, Modifier, PlayerRel, StaticRule, ZoneRef, static_ability};

const SHRINE: u32 = 9831;
const PEBBLE: u32 = 9832;

static SHRINE_AB: &[AbilityDef] = &[
    static_ability!(
        Filter::This,
        Modifier::GrantFlash {
            who: PlayerRel::You,
            filter: &Filter::This
        },
        zone = ZoneRef::NotBattlefield
    ),
    static_ability!(
        Filter::This,
        Modifier::Rule(StaticRule::SacrificedAfterFlash)
    ),
];

fn board() -> Bench {
    let cards = vec![
        card(
            SHRINE,
            face("Shrine", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            SHRINE_AB,
        ),
        card(
            PEBBLE,
            face("Pebble", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    bench(
        9_831,
        cards,
        [Seat::default(), Seat::default().holding(&[SHRINE, PEBBLE])],
    )
}

fn cast(engine: &mut Bench, seat: PlayerId) -> ObjectId {
    let shrine = the(engine, ZoneLocation::Hand(seat), SHRINE);
    engine
        .apply(seat, PlayerAction::CastSpell { card: shrine })
        .expect("castable");
    shrine
}

fn zone(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).unwrap().zone
}

/// Cast in another player's turn it stays until that turn's cleanup step.
#[test]
fn cast_like_an_instant_it_goes_at_the_next_cleanup_step() {
    let mut engine = board();
    to_main(&mut engine, me());
    engine.apply(me(), PlayerAction::PassPriority).unwrap();
    let shrine = cast(&mut engine, them());
    settle(&mut engine, them());
    assert_eq!(zone(&engine, shrine), Zone::Battlefield);
    to_main(&mut engine, them());
    assert_eq!(zone(&engine, shrine), Zone::Graveyard);
}

/// In its caster's own main phase it stays, unless it is cast over a spell on
/// the stack, where no sorcery could have been cast either.
#[test]
fn over_another_spell_it_is_sacrificed_too() {
    for over in [false, true] {
        let mut engine = board();
        to_main(&mut engine, them());
        if over {
            let pebble = the(&engine, ZoneLocation::Hand(them()), PEBBLE);
            engine
                .apply(them(), PlayerAction::CastSpell { card: pebble })
                .expect("castable");
        }
        let shrine = cast(&mut engine, them());
        settle(&mut engine, them());
        assert_eq!(zone(&engine, shrine), Zone::Battlefield);
        to_main(&mut engine, me());
        let expected = if over {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(zone(&engine, shrine), expected, "over a spell: {over}");
    }
}

/// Whoever controls it at that cleanup step sacrifices it, whoever cast it.
#[test]
fn its_new_controller_sacrifices_it() {
    let mut engine = board();
    to_main(&mut engine, me());
    engine.apply(me(), PlayerAction::PassPriority).unwrap();
    let shrine = cast(&mut engine, them());
    settle(&mut engine, them());
    engine
        .state
        .object_mut(shrine)
        .unwrap()
        .set_controller(me());
    engine.refresh_offer();
    to_main(&mut engine, them());
    assert_eq!(zone(&engine, shrine), Zone::Graveyard);
}
