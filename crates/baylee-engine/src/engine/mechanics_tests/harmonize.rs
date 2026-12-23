//! Harmonize with a printed cost (`Modifier::Harmonize`, CR 702.180a), said
//! by a card in its graveyard.

use super::*;
use baylee_cards_dsl::prelude::{spell, static_ability};
use baylee_cards_dsl::{Amount, Filter, Modifier, ZoneRef};
use baylee_core::mana::ManaColor;

const SONG: u32 = 9791;
const HYMN: u32 = 9792;
const OX: u32 = 9793;

static SONG_AB: &[AbilityDef] = &[
    spell!(&[Effect::gain_life(3)]),
    static_ability!(
        Filter::This,
        Modifier::Harmonize(ManaCost::parse("{4}{G}")),
        zone = ZoneRef::Graveyard
    ),
];
static HYMN_AB: &[AbilityDef] = &[
    spell!(&[Effect::GainLife { amount: Amount::X }]),
    static_ability!(
        Filter::This,
        Modifier::Harmonize(ManaCost::parse("{X}{G}")),
        zone = ZoneRef::Graveyard
    ),
];

/// A board with an ox of power 3 and `spell` in my graveyard.
fn board(spell: u32) -> (Bench, ObjectId) {
    let cards = vec![
        card(
            SONG,
            face("Song", "{1}{U}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            SONG_AB,
        ),
        card(
            HYMN,
            face("Hymn", "{X}{U}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            HYMN_AB,
        ),
        card(OX, creature_face("Ox", "{1}", 3, 3), KeywordSet::EMPTY, &[]),
    ];
    let mut engine = bench(
        9_791,
        cards,
        [Seat::with(&[OX]).holding(&[spell]), Seat::default()],
    );
    to_main(&mut engine, me());
    let id = the(&engine, ZoneLocation::Hand(me()), spell);
    move_to_graveyard(&mut engine, me(), id);
    engine.sync_static_effects();
    engine.refresh_offer();
    (engine, id)
}

fn offered(engine: &Bench, id: ObjectId) -> bool {
    offer(engine).1.castable.contains(&id)
}

/// Casts `id`, tapping the ox when `tap`, with every X at `x`.
fn cast(engine: &mut Bench, id: ObjectId, tap: bool, x: u32) {
    let ox = the(engine, ZoneLocation::Battlefield, OX);
    engine
        .apply(me(), PlayerAction::CastSpell { card: id })
        .expect("castable");
    for _ in 0..6 {
        let answer = match engine.pending() {
            Pending::ChooseNumber { .. } => PlayerAction::ChooseNumber(x),
            Pending::ChooseTargets { options, max, .. } => {
                assert_eq!((options.as_slice(), *max), (&[ox][..], 1));
                PlayerAction::ChooseTargets {
                    objects: if tap { vec![ox] } else { vec![] },
                    players: vec![],
                }
            }
            _ => break,
        };
        engine.apply(me(), answer).expect("a legal answer");
    }
    settle(engine, me());
}

/// The harmonize cost is paid, not the mana cost; the creature pays generic
/// mana only, and the spell is exiled as it leaves the stack.
#[test]
fn a_creature_pays_generic_mana_of_the_printed_harmonize_cost() {
    let (mut engine, song) = board(SONG);
    let before = life(&engine, me());
    add_pool(&mut engine, me(), ManaColor::Blue, 2);
    assert!(!offered(&engine, song), "no green mana");
    add_pool(&mut engine, me(), ManaColor::Green, 1);
    // {4}{G} less the ox's three is {1}{G}.
    assert!(offered(&engine, song));
    cast(&mut engine, song, true, 0);
    assert_eq!(life(&engine, me()), before + 3);
    let state = engine.state();
    assert_eq!(state.object(song).unwrap().zone, Zone::Exile);
    let ox = the(&engine, ZoneLocation::Battlefield, OX);
    assert!(
        engine
            .state()
            .object(ox)
            .unwrap()
            .status
            .contains(crate::object::Status::TAPPED)
    );
}

#[test]
fn the_creature_is_optional() {
    let (mut engine, song) = board(SONG);
    let before = life(&engine, me());
    add_pool(&mut engine, me(), ManaColor::Green, 5);
    cast(&mut engine, song, false, 0);
    assert_eq!(life(&engine, me()), before + 3);
    assert_eq!(engine.state().object(song).unwrap().zone, Zone::Exile);
}

/// The creature's power goes towards X as well.
#[test]
fn the_creature_pays_for_x() {
    let (mut engine, hymn) = board(HYMN);
    let before = life(&engine, me());
    add_pool(&mut engine, me(), ManaColor::Green, 2);
    cast(&mut engine, hymn, true, 4);
    assert_eq!(life(&engine, me()), before + 4);
}

/// The grant is the graveyard's: in hand the card has its own cost only.
#[test]
fn it_is_no_way_to_cast_it_from_the_hand() {
    let (mut engine, _) = board(SONG);
    let (mut other, _) = board(HYMN);
    for engine in [&mut engine, &mut other] {
        add_pool(engine, me(), ManaColor::Green, 1);
        let ways = offer(engine).1.cast_ways.clone();
        assert!(
            ways.iter()
                .all(|(id, _)| engine.state().object(*id).unwrap().zone == Zone::Graveyard)
        );
    }
}
