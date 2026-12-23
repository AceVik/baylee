//! "You may create a token that's a copy of a nonlegendary enchantment you
//! control. Do this only once each turn." (Calix, Guided by Fate): with
//! nothing to copy there is nothing to say yes to (CR 608.2d), so nobody is
//! asked and the turn's one go stays.

use super::*;
use baylee_cards_dsl::{Amount, CopyCleanup, Filter, PlayerRel, Trigger, spell, triggered};
use baylee_core::types::SupertypeSet;

/// "Whenever you gain life, you may create a token that's a copy of a
/// nonlegendary enchantment you control. Do this only once each turn."
const WEAVER: u32 = 9730;
/// "{0} instant: You gain 3 life."
const DRAUGHT: u32 = 9731;
/// A {0} enchantment.
const SHROUD: u32 = 9732;
/// A legendary enchantment.
const SHRINE: u32 = 9733;

static CHOICE: Filter = Filter::And(&[
    Filter::ENCHANTMENT,
    Filter::Not(&Filter::HasSupertype(SupertypeSet::LEGENDARY)),
    Filter::ControlledByYou,
]);
static WEAVER_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::GainsLife(PlayerRel::You),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::ChooseAndCreateTokenCopy {
            filter: &CHOICE,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::None,
        }],
    }]
)];
static DRAUGHT_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::gain_life(3)])];

/// Casts one `index` from my hand, says yes to every question, and returns
/// how often I was asked and how many Shrouds I control then.
fn cast(engine: &mut Bench, index: u32) -> (usize, usize) {
    let spell = objects(engine, ZoneLocation::Hand(me()), index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .unwrap();
    let mut asked = 0;
    loop {
        walk_until(engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
                || (e.state().zones.stack_is_empty()
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == me()))
        });
        if !matches!(engine.pending(), Pending::YesNo { .. }) {
            break;
        }
        asked += 1;
        engine.apply(me(), PlayerAction::YesNo(true)).unwrap();
    }
    let state = engine.state();
    let shrouds = state
        .battlefield_view()
        .into_iter()
        .filter_map(|id| state.object(id))
        .filter(|object| state.names.get(object.characteristics().name) == "Shroud")
        .count();
    (asked, shrouds)
}

#[test]
fn nothing_to_copy_asks_nothing_and_keeps_the_go() {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let shrine = FaceDef {
        supertypes: SupertypeSet::LEGENDARY,
        ..face("Shrine", "{2}", TypeSet::ENCHANTMENT)
    };
    let mut engine = bench_now(
        3530,
        vec![
            of(
                WEAVER,
                face("Weaver", "{2}", TypeSet::ARTIFACT),
                WEAVER_ABILITIES,
            ),
            of(
                DRAUGHT,
                face("Draught", "{0}", TypeSet::INSTANT),
                DRAUGHT_ABILITIES,
            ),
            of(SHROUD, face("Shroud", "{0}", TypeSet::ENCHANTMENT), &[]),
            of(SHRINE, shrine, &[]),
        ],
        [
            Seat::with(&[WEAVER, SHRINE]).holding(&[DRAUGHT, DRAUGHT, DRAUGHT, SHROUD]),
            Seat::with(&[SHROUD]),
        ],
    );
    to_main(&mut engine, me());
    let theirs = 1;
    assert_eq!(cast(&mut engine, DRAUGHT), (0, theirs), "a legend only");
    assert_eq!(cast(&mut engine, SHROUD), (0, theirs + 1));
    assert_eq!(
        cast(&mut engine, DRAUGHT),
        (1, theirs + 2),
        "the go was kept"
    );
    assert_eq!(
        cast(&mut engine, DRAUGHT),
        (0, theirs + 2),
        "and is used now"
    );
}
