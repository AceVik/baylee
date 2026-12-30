//! What was granted when the permanent left, before the next instruction.

use super::*;
use baylee_core::generated::index;

pub(super) const TOOL: u32 = 99_857;

#[test]
fn a_departed_bear_misses_the_next_death() {
    let gain = now_and_before(&[BEAR, PRIEST], |e| {
        let bear = on_board(e, BEAR);
        suffers(e, bear, &[(GIVER, MOURNS), (HAND, DESTROY_THEN_ALL)]);
    });
    assert_eq!(gain, (0, 0));
}

/// Run the spell's instructions behind a free activation.
fn spell(index: CardIndex) -> &'static [AbilityDef] {
    let [AbilityDef::Spell { effects, .. }] = baylee_cards::by_index(index).unwrap().abilities
    else {
        panic!("one spell");
    };
    Box::leak(Box::new([free(effects, None)]))
}

#[test]
fn a_returning_cleric_does_not_make_the_vial_see_an_earlier_death() {
    let vial = index::RELIC_VIAL.get();
    let mut e = board_with(
        RULES_REVISION,
        &[vial, BEAR, PRIEST],
        &[],
        spell(index::LIVING_DEATH),
    );
    let priest = on_board(&e, PRIEST);
    does(&mut e, HAND, DESTROY, Some(priest));
    let before = gained(&e);
    does(&mut e, TOOL, 0, None);
    assert_eq!(on_board(&e, PRIEST), priest);
    the(&e, ZoneLocation::Graveyard(me()), BEAR);
    assert_eq!(gained(&e) - before, 0);
}

#[test]
fn a_later_theft_does_not_take_a_trigger() {
    static TAKE: &[AbilityDef] = &[free(
        &[
            Effect::destroy_all(&BEARS),
            says(Modifier::GainControl, Duration::Indefinitely),
        ],
        TARGET,
    )];
    let mut e = board_with(RULES_REVISION, &[BEAR], &[PRIEST], TAKE);
    let priest = on_board(&e, PRIEST);
    suffers(&mut e, priest, &[(GIVER, MOURNS), (TOOL, 0)]);
    assert_eq!(e.state.object(priest).unwrap().controller, me());
    assert_eq!((life(&e, me()), life(&e, them())), (20, 21));
}

#[test]
fn the_staff_untaps_its_surviving_wearer() {
    static WIPE: &[AbilityDef] = &[free(&[Effect::destroy_all(&Filter::ARTIFACT)], None)];
    let staff = index::THORNBITE_STAFF.get();
    for artifacts in [[staff, index::MEMNITE.get()], [index::MEMNITE.get(), staff]] {
        let mut e = board_with(
            RULES_REVISION,
            &[BEAR, artifacts[0], artifacts[1]],
            &[],
            WIPE,
        );
        let (staff, bear) = (on_board(&e, staff), on_board(&e, BEAR));
        e.state.attach(staff, bear);
        assert!(e.state.set_tapped(bear, true));
        e.refresh_offer();
        does(&mut e, TOOL, 0, None);
        assert!(
            !e.state
                .object(bear)
                .unwrap()
                .status
                .contains(crate::object::Status::TAPPED)
        );
    }
}

#[test]
fn the_weavers_partner_doubles_her_own_death_trigger() {
    let (weaver, partner) = (index::DOOM_WEAVER.get(), index::TEYSA_KARLOV.get());
    let mut e = board(RULES_REVISION, &[weaver, partner]);
    let (weaver, partner) = (on_board(&e, weaver), on_board(&e, partner));
    assert!(e.state.pair_creatures(me(), weaver, None, partner, None));
    e.refresh_offer();
    let hand = |e: &Bench| e.state.zones.list(ZoneLocation::Hand(me())).len();
    let before = hand(&e);
    does(&mut e, HAND, DESTROY, Some(partner));
    assert_eq!(triggered(&e, partner), 2);
    assert_eq!(hand(&e) - before, 4);
}

#[test]
fn two_identical_grants_trigger_independently() {
    static BOTH: &[AbilityDef] = &[
        static_ability!(Filter::This, Modifier::GrantTriggeredDefinition(&MOURNING)),
        RELICS[0],
    ];
    let mut e = board_with(RULES_REVISION, &[PRIEST, BEAR], &[], BOTH);
    let priest = on_board(&e, PRIEST);
    does(&mut e, HAND, DESTROY, Some(priest));
    assert_eq!(gained(&e), 2);
    let bear = on_board(&e, BEAR);
    does(&mut e, HAND, DESTROY, Some(bear));
    assert_eq!(gained(&e), 3);
}

#[test]
fn each_personal_grant_walks_the_wipe_only_once() {
    use crate::trigger::ended_grants::DEPARTURE_VISITS;
    const COUNT: usize = 12;
    let mut e = board(RULES_REVISION, &[BEAR; COUNT]);
    for bear in objects(&e, ZoneLocation::Battlefield, BEAR) {
        does(&mut e, GIVER, DIES, Some(bear));
    }
    DEPARTURE_VISITS.set(0);
    does(&mut e, HAND, DESTROY_ALL, None);
    assert_eq!(gained(&e), i32::try_from(COUNT).unwrap());
    let visits = DEPARTURE_VISITS.get();
    assert!(
        visits <= COUNT * COUNT,
        "{visits} visits for {COUNT} grants"
    );
}

#[test]
fn terminal_velocity_uses_the_mana_value_before_the_blink() {
    use baylee_core::mana::ManaColor;
    let damage = |face_down| {
        let hand = card(
            HAND,
            face("Hand", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            DEEDS,
        );
        let cards = [
            index::CRAW_WURM,
            index::TERMINAL_VELOCITY,
            index::EPHEMERATE,
        ]
        .map(CardIndex::get);
        let seat = Seat::with(&[HAND]).holding(&cards);
        let mut e = bench_at(RULES_REVISION, 840, vec![hand], [seat, Seat::default()]);
        to_main(&mut e, me());
        let [wurm, velocity, blink] = cards.map(|card| the(&e, ZoneLocation::Hand(me()), card));
        e.state.players[0].mana_pool.add(ManaColor::Red, 6);
        e.refresh_offer();
        e.apply(me(), PlayerAction::CastSpell { card: velocity })
            .unwrap();
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        e.apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![wurm],
            },
        )
        .unwrap();
        settle(&mut e, me());
        if face_down {
            does(&mut e, HAND, TURN_DOWN, Some(wurm));
        }
        let value = e.state.object(wurm).unwrap().characteristics().mana_value();
        assert_eq!(value, if face_down { 0 } else { 6 });
        e.state.players[0].mana_pool.add(ManaColor::White, 1);
        e.refresh_offer();
        e.apply(me(), PlayerAction::CastSpell { card: blink })
            .unwrap();
        e.apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![wurm],
                players: vec![],
            },
        )
        .unwrap();
        settle(&mut e, me());
        let events = e.journal().entries();
        assert_eq!(
            events
                .iter()
                .filter(|entry| matches!(entry.event,
                    crate::event::GameEvent::AbilityTriggered { source, .. } if source == wurm
                ))
                .count(),
            1
        );
        events
            .iter()
            .filter_map(|entry| match entry.event {
                crate::event::GameEvent::DamageDealt {
                    source: Some(source),
                    amount,
                    ..
                } if source == wurm => Some(amount),
                _ => None,
            })
            .sum::<u32>()
    };
    assert_eq!([damage(false), damage(true)], [6, 0]);
}

#[test]
fn a_departing_suppressor_still_prevents_the_trigger() {
    static SILENT: &[AbilityDef] = &[AbilityDef::Replacement(ReplacementRule::TriggerSuppress {
        source_filter: &Filter::CREATURE,
        event: baylee_cards_dsl::TriggerEventKind::Any,
    })];
    let mut e = board_with(RULES_REVISION, &[BEAR], &[], SILENT);
    let bear = on_board(&e, BEAR);
    does(&mut e, GIVER, DIES, Some(bear));
    does(&mut e, HAND, DESTROY_EVERYTHING, None);
    assert_eq!(gained(&e), 0);
}

/// The first Cleric dies, then the Bear dies while the grant is off. A
/// surviving creature becomes a Cleric before the last instruction.
#[test]
fn a_grant_that_returns_misses_the_death_in_between() {
    static AGAIN: &[AbilityDef] = &[free(
        &[
            Effect::destroy_all(&CLERICS),
            Effect::destroy_all(&BEARS),
            says(Modifier::AddSubtype(CLERIC), Duration::Indefinitely),
            DESTROY_CREATURES,
        ],
        TARGET,
    )];
    let mut e = board_with(RULES_REVISION, &[RELIC, PRIEST, BEAR, MARTYR], &[], AGAIN);
    let martyr = on_board(&e, MARTYR);
    does(&mut e, TOOL, 0, Some(martyr));
    assert_eq!(gained(&e), 2);
}
