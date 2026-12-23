//! "The next [filter] spell you cast this turn ..."
//! (`Duration::UntilNextMatchingSpell`).

use super::*;
use baylee_cards_dsl::{AltCastPrice, AltCastZones, Duration, KeywordSet, Modifier, ZoneRef};

/// A free instant that gains a life, a free sorcery that does, and a body
/// for six mana.
const TRICK: u32 = 99_740;
const RITE: u32 = 99_741;
const COLOSSUS: u32 = 99_742;

/// "The next spell you cast this turn that matches `filter` …".
const fn promise(filter: &'static Filter, modifier: Modifier) -> Effect {
    Effect::AddGlobalTempModifier {
        filter,
        modifier,
        duration: Duration::UntilNextMatchingSpell,
    }
}

// No "you cast" in it: whose spell it is belongs to the promise.
const MINE_ON_STACK: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Stack),
    Filter::HasType(TypeSet::INSTANT),
]);
const CASCADE: AbilityDef = free(&[promise(&MINE_ON_STACK, Modifier::GrantCascade(1))], None);
const STORM: AbilityDef = free(
    &[promise(
        &MINE_ON_STACK,
        Modifier::AddKeyword(KeywordSet::STORM),
    )],
    None,
);
const FLASH: AbilityDef = free(
    &[promise(
        &Filter::HasType(TypeSet::SORCERY),
        Modifier::GrantFlash {
            who: PlayerRel::You,
            filter: &Filter::Any,
        },
    )],
    None,
);
const FREE: AbilityDef = free(
    &[promise(
        &Filter::CREATURE,
        Modifier::MayCastWithAltCost {
            who: PlayerRel::You,
            zones: AltCastZones::AnyPermitted,
            grant_zone_permission: false,
            allow_lands: false,
            with_flash: false,
            max_mana_value: None,
            once_per_turn: false,
            price: AltCastPrice::Mana(ManaCost::ZERO),
        },
    )],
    None,
);
const CHEAPER: AbilityDef = free(
    &[promise(
        &Filter::And(&[Filter::InZone(ZoneRef::Stack), Filter::CREATURE]),
        Modifier::SpellsCostLessByAmount(Amount::Players(PlayerRel::EachOpponent)),
    )],
    None,
);

/// My main phase with the permanent that has `ability`, `mine` in my hand and
/// `theirs` in the other.
fn table(ability: &'static [AbilityDef], mine: &[u32], theirs: &[u32]) -> (Bench, ObjectId) {
    static GAIN: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
    let engine_cards = vec![
        permanent("{0}", ability),
        card(
            TRICK,
            face("Trick", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            GAIN,
        ),
        card(
            RITE,
            face("Rite", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            GAIN,
        ),
        card(
            COLOSSUS,
            creature_face("Colossus", "{6}", 6, 6),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(
        7400,
        engine_cards,
        [
            Seat::with(&[SPELL]).holding(mine),
            Seat::default().holding(theirs),
        ],
    );
    to_main(&mut engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    (engine, source)
}

fn wait_for_it(engine: &mut Bench, source: ObjectId) {
    activate(engine, me(), source, 0);
    settle(engine, me());
}

/// Casts the first `index` in `seat`'s hand and leaves it on the stack.
#[track_caller]
fn cast_one(engine: &mut Bench, seat: PlayerId, index: u32) -> ObjectId {
    let held = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card: held })
        .expect("the spell is castable");
    held
}

fn stacked(engine: &Bench) -> usize {
    engine.state().zones.list(ZoneLocation::Stack).len()
}

fn castable(engine: &Bench, seat: PlayerId, index: u32) -> bool {
    let held = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine.compute_legal(seat).castable.contains(&held)
}

/// "The next instant spell you cast this turn has cascade": another spell and
/// another player's do not use it up, the first that matches triggers once,
/// and the one after it has nothing.
#[test]
fn the_next_matching_spell_has_cascade_and_the_one_after_it_does_not() {
    static CARD: &[AbilityDef] = &[CASCADE];
    let (mut engine, source) = table(CARD, &[TRICK, TRICK, RITE], &[TRICK]);
    wait_for_it(&mut engine, source);
    cast_one(&mut engine, me(), RITE);
    assert_eq!(stacked(&engine), 1, "a sorcery is no instant");
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("I pass");
    cast_one(&mut engine, them(), TRICK);
    assert_eq!(stacked(&engine), 2, "it is not their next spell");
    settle(&mut engine, me());
    cast_one(&mut engine, me(), TRICK);
    assert_eq!(stacked(&engine), 2, "the spell and its cascade");
    settle(&mut engine, me());
    cast_one(&mut engine, me(), TRICK);
    assert_eq!(stacked(&engine), 1, "the promise was kept");
}

/// Two promises are two instances (CR 702.85c), both kept by one spell.
#[test]
fn two_promises_are_kept_by_the_same_spell() {
    static CARD: &[AbilityDef] = &[CASCADE];
    let (mut engine, source) = table(CARD, &[TRICK, TRICK], &[]);
    wait_for_it(&mut engine, source);
    wait_for_it(&mut engine, source);
    cast_one(&mut engine, me(), TRICK);
    assert_eq!(stacked(&engine), 3, "the spell and two cascades");
    settle(&mut engine, me());
    cast_one(&mut engine, me(), TRICK);
    assert_eq!(stacked(&engine), 1);
}

/// A keyword: the spell cast next has storm, one that is on the stack already
/// does not get it, and the promise ends with the turn.
#[test]
fn a_keyword_waits_for_the_spell_and_ends_with_the_turn() {
    static CARD: &[AbilityDef] = &[STORM];
    let storm = |engine: &Bench, id: ObjectId| {
        engine
            .state()
            .object(id)
            .expect("still on the stack")
            .characteristics()
            .keywords
            .contains(KeywordSet::STORM)
    };
    let (mut engine, source) = table(CARD, &[TRICK, TRICK, TRICK, TRICK], &[]);
    let before = life(&engine, me());
    let early = cast_one(&mut engine, me(), TRICK);
    activate(&mut engine, me(), source, 0);
    walk_until(&mut engine, |e| stacked(e) == 1);
    assert!(!storm(&engine, early), "it was cast before");
    settle(&mut engine, me());
    let next = cast_one(&mut engine, me(), TRICK);
    assert!(storm(&engine, next));
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()) - before,
        3,
        "one copy for the first spell"
    );
    cast_one(&mut engine, me(), TRICK);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()) - before, 4, "no storm a second time");

    wait_for_it(&mut engine, source);
    let turn = engine.state().turn.number;
    walk_until(&mut engine, |e| {
        e.state().turn.number != turn
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    let late = cast_one(&mut engine, me(), TRICK);
    assert!(!storm(&engine, late), "this turn only");
}

/// "The next sorcery spell you cast this turn can be cast as though it had
/// flash": used up by the next sorcery, whenever that is cast.
#[test]
fn flash_is_lent_to_one_spell() {
    static CARD: &[AbilityDef] = &[FLASH];
    let (mut engine, source) = table(CARD, &[TRICK, RITE, RITE], &[]);
    cast_one(&mut engine, me(), TRICK);
    assert!(!castable(&engine, me(), RITE));
    activate(&mut engine, me(), source, 0);
    walk_until(&mut engine, |e| stacked(e) == 1);
    assert!(castable(&engine, me(), RITE), "over my instant");
    cast_one(&mut engine, me(), RITE);
    assert!(!castable(&engine, me(), RITE), "one sorcery");
}

/// "... can be cast without paying its mana cost" and "... costs {1} less for
/// each opponent": both are over once a creature has been cast.
#[test]
fn a_price_is_changed_for_one_spell() {
    static AT_NO_COST: &[AbilityDef] = &[FREE];
    static UNDAUNTED: &[AbilityDef] = &[CHEAPER];
    let (mut engine, source) = table(AT_NO_COST, &[TRICK, COLOSSUS, COLOSSUS], &[]);
    assert!(!castable(&engine, me(), COLOSSUS));
    wait_for_it(&mut engine, source);
    cast_one(&mut engine, me(), TRICK);
    settle(&mut engine, me());
    assert!(
        castable(&engine, me(), COLOSSUS),
        "an instant is no creature"
    );
    cast_one(&mut engine, me(), COLOSSUS);
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, COLOSSUS).len(),
        1
    );
    assert!(!castable(&engine, me(), COLOSSUS));

    let (mut engine, source) = table(UNDAUNTED, &[COLOSSUS, COLOSSUS], &[]);
    for _ in 0..5 {
        engine.state.players[usize::from(me().get())]
            .mana_pool
            .add(baylee_cards_dsl::ManaColor::Colorless, 1);
    }
    engine.pending = Pending::Priority {
        player: me(),
        legal: Box::new(engine.compute_legal(me())),
    };
    assert!(!castable(&engine, me(), COLOSSUS), "five of six mana");
    activate(&mut engine, me(), source, 0);
    walk_until(&mut engine, |e| stacked(e) == 0);
    assert!(castable(&engine, me(), COLOSSUS), "one opponent, one less");
}

/// "The next instant spell you cast this turn costs {1} less for each
/// opponent" and "has affinity for artifacts": the other player pays for
/// theirs what it says, with an opponent and an artifact of their own, and
/// casting it does not use the promise up.
#[test]
fn the_price_of_another_players_spell_stays() {
    const PRICED: u32 = 99_743;
    const RELIC: u32 = 99_744;
    static LESS: &[AbilityDef] = &[free(
        &[promise(
            &MINE_ON_STACK,
            Modifier::SpellsCostLessByAmount(Amount::Players(PlayerRel::EachOpponent)),
        )],
        None,
    )];
    static AFFINITY: &[AbilityDef] = &[free(
        &[promise(
            &MINE_ON_STACK,
            Modifier::GrantAffinity(&Filter::ARTIFACT),
        )],
        None,
    )];
    static GAIN: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
    for ability in [LESS, AFFINITY] {
        let mut engine = bench(
            7401,
            vec![
                permanent("{0}", ability),
                card(
                    PRICED,
                    face("Priced Trick", "{1}", TypeSet::INSTANT),
                    KeywordSet::EMPTY,
                    GAIN,
                ),
                card(
                    RELIC,
                    face("Relic", "{0}", TypeSet::ARTIFACT),
                    KeywordSet::EMPTY,
                    &[],
                ),
            ],
            [
                Seat::with(&[SPELL, RELIC]).holding(&[PRICED, PRICED]),
                Seat::with(&[RELIC]).holding(&[PRICED]),
            ],
        );
        to_main(&mut engine, me());
        let source = the(&engine, ZoneLocation::Battlefield, SPELL);
        assert!(!castable(&engine, me(), PRICED));
        wait_for_it(&mut engine, source);
        assert!(castable(&engine, me(), PRICED), "nothing left to pay");
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("I pass");
        assert!(!castable(&engine, them(), PRICED), "it is not their spell");
        settle(&mut engine, me());
        if !castable(&engine, me(), PRICED) {
            // Both passed, and the turn went on to my next step with priority.
            to_main(&mut engine, me());
        }
        assert!(castable(&engine, me(), PRICED));
        cast_one(&mut engine, me(), PRICED);
        settle(&mut engine, me());
        assert!(!castable(&engine, me(), PRICED), "the promise was kept");
    }
}
