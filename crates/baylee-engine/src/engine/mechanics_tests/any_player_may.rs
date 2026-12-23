//! "Any player may [do this]. If a player does, …": everyone is asked,
//! knowing what was chosen before, and it all happens at once (CR 101.4; the
//! rulings on Clackbridge Troll, Vexing Devil and Argothian Wurm).

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::effect::AnyPlayerCost;
use baylee_cards_dsl::{Filter, Trigger, triggered};

const DEVIL: u32 = 7623;
const TROLL: u32 = 7624;
const MOURNER: u32 = 7625;
const WURM: u32 = 7626;

/// What follows is worth 3 life each time it happens.
static ONCE: &[Effect] = &[Effect::gain_life(3)];
static DEVIL_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::AnyPlayerMayPayCost {
        cost: AnyPlayerCost::OfOpponents(&AnyPlayerCost::DamageToYou(4)),
        on_payment: true,
        effects: ONCE,
    }],
    None,
)];
static TROLL_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::AnyPlayerMayPayCost {
        cost: AnyPlayerCost::OfOpponents(&AnyPlayerCost::Sacrifice {
            filter: &Filter::CREATURE,
            count: 1,
        }),
        on_payment: true,
        effects: ONCE,
    }],
    None,
)];
static WURM_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::AnyPlayerMayPayCost {
        cost: AnyPlayerCost::DamageToYou(4),
        on_payment: true,
        effects: ONCE,
    }],
    None,
)];
static ANOTHER: Filter = Filter::And(&[Filter::CREATURE, Filter::Another]);
/// It sees a creature that dies with it (CR 603.10a).
static MOURNER_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&ANOTHER),
    &[Effect::gain_life(10)]
)];

fn third() -> PlayerId {
    PlayerId::new(2)
}

fn table(tool: u32) -> Bench {
    let thing = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_623,
        vec![
            thing(DEVIL, "Devil", DEVIL_ABILITIES),
            thing(TROLL, "Troll", TROLL_ABILITIES),
            thing(WURM, "Wurm", WURM_ABILITIES),
            card(
                MOURNER,
                creature_face("Mourner", "{0}", 1, 1),
                KeywordSet::EMPTY,
                MOURNER_ABILITIES,
            ),
        ],
        [
            Seat::with(&[tool]).at(20),
            Seat::with(&[MOURNER]).at(20),
            Seat::with(&[MOURNER]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn begin(engine: &mut Bench, tool: u32) {
    let source = the(engine, ZoneLocation::Battlefield, tool);
    activate(engine, me(), source, 0);
    walk_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
}

/// The next player asked is `player`, who says this.
fn says(engine: &mut Bench, player: PlayerId, yes: bool) {
    assert!(
        matches!(engine.pending(), Pending::YesNo { player: asked, .. } if *asked == player),
        "{:?}",
        engine.pending()
    );
    engine
        .apply(player, PlayerAction::YesNo(yes))
        .expect("their question");
}

fn lives(engine: &Bench) -> [i32; 3] {
    [me(), them(), third()].map(|player| life(engine, player))
}

#[test]
fn both_opponents_take_it_and_it_happens_one_time() {
    let mut engine = table(DEVIL);
    begin(&mut engine, DEVIL);
    says(&mut engine, them(), true);
    assert_eq!(lives(&engine), [20, 20, 20], "not before the last answer");
    says(&mut engine, third(), true);
    settle(&mut engine, me());
    assert_eq!(lives(&engine), [23, 16, 16]);
}

#[test]
fn one_of_them_is_enough_and_none_is_not() {
    for (first, second, after) in [
        (true, false, [23, 16, 20]),
        (false, true, [23, 20, 16]),
        (false, false, [20, 20, 20]),
    ] {
        let mut engine = table(DEVIL);
        begin(&mut engine, DEVIL);
        says(&mut engine, them(), first);
        says(&mut engine, third(), second);
        settle(&mut engine, me());
        assert_eq!(lives(&engine), after);
    }
}

#[test]
fn what_they_sacrifice_goes_together() {
    let mut engine = table(TROLL);
    begin(&mut engine, TROLL);
    for player in [them(), third()] {
        says(&mut engine, player, true);
        let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
            panic!("which creature: {:?}", engine.pending());
        };
        assert_eq!(options.len(), 1, "their own only");
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, MOURNER).len(),
            2,
            "none is gone before the last choice"
        );
        engine
            .apply(player, PlayerAction::ChooseObjects { objects: options })
            .expect("theirs");
    }
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, MOURNER).is_empty());
    assert_eq!(lives(&engine), [23, 30, 30], "each saw the other die");
}

#[test]
fn an_older_game_stops_at_the_first_who_does() {
    for (revision, after) in [(5, [19, 20, 20]), (6, [19, 16, 20])] {
        let mut engine = table(WURM);
        engine.state.rules_revision = revision;
        begin(&mut engine, WURM);
        says(&mut engine, me(), true);
        if revision >= 6 {
            says(&mut engine, them(), true);
            says(&mut engine, third(), false);
        }
        settle(&mut engine, me());
        assert_eq!(lives(&engine), after, "revision {revision}");
    }
}
