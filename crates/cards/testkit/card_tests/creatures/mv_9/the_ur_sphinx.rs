//! `cards/creatures/mv_9/the_ur_sphinx.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const P2: PlayerId = PlayerId::new(2);

fn the_ur_sphinx() -> CardIndex {
    card_index("4a3fdb8e-4699-4bd9-84e6-3cc7fea0e1ef")
}

fn offered(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { legal, .. } if legal.castable.contains(&card))
}

/// The milled cards player 0 is asked to cast one of, in the order of their
/// ids.
fn free_casts(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let Pending::ChooseCards {
        player: P0,
        mut options,
        min: 0,
        max: 1,
        prompt: ChoicePrompt::PlayFromExile,
        ..
    } = e.pending().clone()
    else {
        panic!("one free cast was expected, got {:?}", e.pending());
    };
    options.sort_unstable();
    options
}

fn sorted(mut cards: Vec<ObjectId>) -> Vec<ObjectId> {
    cards.sort_unstable();
    cards
}

fn in_graveyard_of(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    e.state().zones.list(ZoneLocation::Graveyard(seat)).len()
}

/// Attacks player 1 with all of `attackers` and lets what it triggers
/// resolve up to the first question.
fn attack(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|id| able.contains(id)), "{able:?}");
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: attackers
                .iter()
                .map(|id| (*id, Defender::Player(P1)))
                .collect(),
        },
    )
    .unwrap();
    pass_until(e, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
            || (stack_is_empty(e) && e.state().turn.step != Step::DeclareAttackers)
    });
}

/// From the command zone as from the battlefield it makes other Sphinx spells
/// of its controller cost {1} less, and nothing else: not itself, not another
/// creature, not an opponent's Sphinx, and no coloured mana.
#[test]
fn eminence_works_from_the_command_zone_and_the_battlefield() {
    for commands in [true, false] {
        let mut table = Duel::new(SEED, plains())
            .hand(
                0,
                &[index::STOIC_SPHINX, index::AIR_ELEMENTAL, the_ur_sphinx()],
            )
            .hand(1, &[index::STOIC_SPHINX])
            .at_revision(baylee_core::preset::RULES_REVISION);
        table = if commands {
            table.commander(0, &[the_ur_sphinx()])
        } else {
            table.battlefield(0, &[the_ur_sphinx()])
        };
        let mut e = table.start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let stoic = in_hand(&e, P0, index::STOIC_SPHINX).unwrap();
        let air = in_hand(&e, P0, index::AIR_ELEMENTAL).unwrap();
        // {2}{U}{U} for three mana, two of them blue.
        kit::float(
            &mut e,
            P0,
            &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
        );
        assert!(!offered(&e, stoic), "the blue mana is still owed");
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        assert!(offered(&e, stoic));
        assert!(!offered(&e, air), "{{3}}{{U}}{{U}} and no Sphinx");
        cast_with_floating(&mut e, P0, index::STOIC_SPHINX);
        assert_eq!(kit::pool_total(&e, P0), 1);
        kit::settle(&mut e);
        // Nine mana for itself, wherever the other one is.
        kit::float(
            &mut e,
            P0,
            &[
                (ManaColor::White, 1),
                (ManaColor::Blue, 1),
                (ManaColor::Black, 1),
                (ManaColor::Colorless, 4),
            ],
        );
        let own = if commands {
            e.state().zones.list(ZoneLocation::Command(P0))[0]
        } else {
            in_hand(&e, P0, the_ur_sphinx()).unwrap()
        };
        assert_eq!(kit::pool_total(&e, P0), 8);
        assert_eq!(
            offered(&e, own),
            !commands,
            "another one on the battlefield makes this one cheaper, never itself"
        );
        kit::pass_once(&mut e);
        let theirs = in_hand(&e, P1, index::STOIC_SPHINX).unwrap();
        kit::float(
            &mut e,
            P1,
            &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
        );
        assert!(!offered(&e, theirs));
    }
}

/// Two Sphinxes attack beside a Bear: everyone mills two. One milled card of
/// each player may be cast, without paying, and not one that was in the
/// graveyard before. The player who casts them picks the order, whoever
/// milled them (CR 608.2g). Their card is cast by you and goes to their
/// graveyard.
#[test]
fn each_player_mills_and_you_may_cast_one_of_each() {
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(
            0,
            &[
                the_ur_sphinx(),
                index::SERUM_SOVEREIGN,
                index::GRIZZLY_BEARS,
            ],
        )
        .hand(0, &[index::GRIZZLY_BEARS, index::SHOCK, index::DIVINATION])
        .hand(
            1,
            &[index::LIGHTNING_BOLT, index::SERRA_ANGEL, index::DIVINATION],
        )
        .hand(2, &[index::GRIZZLY_BEARS])
        .at_revision(baylee_core::preset::RULES_REVISION)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let old = kit::into_graveyard(&mut e, P0, index::DIVINATION);
    let their_old = kit::into_graveyard(&mut e, P1, index::DIVINATION);
    let bears = kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    let shock = kit::put_on_top(&mut e, P0, index::SHOCK);
    let angel = kit::put_on_top(&mut e, P1, index::SERRA_ANGEL);
    let bolt = kit::put_on_top(&mut e, P1, index::LIGHTNING_BOLT);
    let third = kit::put_on_top(&mut e, P2, index::GRIZZLY_BEARS);
    let attackers = [
        kit::obj(&e, P0, the_ur_sphinx()),
        kit::obj(&e, P0, index::SERUM_SOVEREIGN),
        kit::obj(&e, P0, index::GRIZZLY_BEARS),
    ];
    attack(&mut e, &attackers);
    assert_eq!(in_graveyard_of(&e, P0), 3);
    assert_eq!(in_graveyard_of(&e, P1), 3);
    assert_eq!(in_graveyard_of(&e, P2), 2);
    let all = free_casts(&e);
    assert!(!all.contains(&old) && !all.contains(&their_old));
    assert_eq!(
        all,
        sorted(vec![bears, shock, angel, bolt, third]),
        "a land can't be cast"
    );
    kit::choose(&mut e, &[bolt]);
    kit::aim(&mut e, &[], &[P1]);
    assert_eq!(
        free_casts(&e),
        sorted(vec![bears, shock, third]),
        "none of that player's any more"
    );
    kit::choose(&mut e, &[third]);
    assert_eq!(free_casts(&e), sorted(vec![bears, shock]));
    kit::choose(&mut e, &[bears]);
    assert_eq!(kit::pool_total(&e, P0), 0);
    assert_eq!(kit::life(&e, P1), 20, "they wait on the stack");
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit::life(&e, P1), 17);
    assert!(
        e.state()
            .zones
            .list(ZoneLocation::Graveyard(P1))
            .contains(&bolt)
    );
    for creature in [bears, third] {
        let o = e.state().object(creature).unwrap();
        assert_eq!((o.zone, o.controller), (Zone::Battlefield, P0));
    }
    assert_eq!(kit::zone_of(&e, shock), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
}

/// The order is worth something: my Counterspell has no target until their
/// Bears are on the stack.
#[test]
fn a_card_waits_for_what_is_cast_before_it() {
    let mut e = kit::game_now(
        SEED,
        &[the_ur_sphinx()],
        &[],
        &[index::COUNTERSPELL],
        &[index::GRIZZLY_BEARS],
    );
    let counterspell = kit::put_on_top(&mut e, P0, index::COUNTERSPELL);
    let bears = kit::put_on_top(&mut e, P1, index::GRIZZLY_BEARS);
    let sphinx = kit::obj(&e, P0, the_ur_sphinx());
    attack(&mut e, &[sphinx]);
    assert_eq!(free_casts(&e), [bears]);
    kit::choose(&mut e, &[bears]);
    assert_eq!(free_casts(&e), [counterspell]);
    kit::choose(&mut e, &[counterspell]);
    kit::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
}

/// It may be declined, and no Sphinx attacking is no
/// trigger. A Sphinx attacking without The Ur-Sphinx is enough.
#[test]
fn declining_and_other_attackers() {
    let mut e = kit::game_now(
        SEED,
        &[
            the_ur_sphinx(),
            index::SERUM_SOVEREIGN,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[index::GRIZZLY_BEARS],
        &[index::SHOCK],
    );
    let bears = kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    let bear = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    attack(&mut e, &[bear]);
    assert_eq!((in_graveyard_of(&e, P0), in_graveyard_of(&e, P1)), (0, 0));
    kit::next_main(&mut e, P0);
    let _ = bears;
    let sovereign = kit::obj(&e, P0, index::SERUM_SOVEREIGN);
    let shock = kit::put_on_top(&mut e, P1, index::SHOCK);
    attack(&mut e, &[sovereign]);
    assert_eq!((in_graveyard_of(&e, P0), in_graveyard_of(&e, P1)), (1, 1));
    assert_eq!(free_casts(&e), [shock], "my one card is a Forest");
    kit::choose(&mut e, &[]);
    pass_until(&mut e, |e| e.state().turn.step != Step::DeclareAttackers);
    assert_eq!(kit::zone_of(&e, shock), Zone::Graveyard);
}

/// Only eminence works from the command zone: a Sphinx attacking without The
/// Ur-Sphinx on the battlefield mills nobody.
#[test]
fn nobody_mills_for_it_in_the_command_zone() {
    let mut e = Duel::new(SEED, plains())
        .commander(0, &[the_ur_sphinx()])
        .battlefield(0, &[index::SERUM_SOVEREIGN])
        .at_revision(baylee_core::preset::RULES_REVISION)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let sovereign = kit::obj(&e, P0, index::SERUM_SOVEREIGN);
    attack(&mut e, &[sovereign]);
    assert_eq!((in_graveyard_of(&e, P0), in_graveyard_of(&e, P1)), (0, 0));
}

/// A card that Rest in Peace sends to exile instead was still milled
/// (CR 701.17c) and may be cast from there.
#[test]
fn a_milled_card_is_found_in_exile() {
    let mut e = kit::game_now(
        SEED,
        &[the_ur_sphinx(), index::REST_IN_PEACE],
        &[],
        &[],
        &[index::GRIZZLY_BEARS],
    );
    let bears = kit::put_on_top(&mut e, P1, index::GRIZZLY_BEARS);
    let sphinx = kit::obj(&e, P0, the_ur_sphinx());
    attack(&mut e, &[sphinx]);
    assert_eq!(kit::zone_of(&e, bears), Zone::Exile);
    assert_eq!(free_casts(&e), [bears]);
    kit::choose(&mut e, &[bears]);
    pass_until(&mut e, stack_is_empty);
    let o = e.state().object(bears).unwrap();
    assert_eq!((o.zone, o.controller), (Zone::Battlefield, P0));
}

/// Cast without paying its mana cost, X is 0 and an additional cost is owed
/// all the same (ruling): with no creature to sacrifice Fling is not offered,
/// and with one it takes it.
#[test]
fn x_is_zero_and_additional_costs_are_owed() {
    let mut e = kit::game_now(
        SEED,
        &[the_ur_sphinx()],
        &[],
        &[index::BLAZE],
        &[index::FLING],
    );
    let blaze = kit::put_on_top(&mut e, P0, index::BLAZE);
    let fling = kit::put_on_top(&mut e, P1, index::FLING);
    let sphinx = kit::obj(&e, P0, the_ur_sphinx());
    attack(&mut e, &[sphinx]);
    assert_eq!(free_casts(&e), sorted(vec![blaze, fling]));
    kit::choose(&mut e, &[blaze]);
    kit::aim(&mut e, &[], &[P1]);
    assert_eq!(free_casts(&e), [fling]);
    kit::choose(&mut e, &[fling]);
    for _ in 0..3 {
        match e.pending().clone() {
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[], &[P1]),
            Pending::ChooseCards { .. } => kit::choose(&mut e, &[sphinx]),
            _ => break,
        }
    }
    assert_eq!(kit::zone_of(&e, sphinx), Zone::Graveyard);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit::life(&e, P1), 10, "ten from Fling, none from Blaze");
}

/// A Sphinx put onto the battlefield attacking never attacked (ruling).
#[test]
fn a_sphinx_entering_attacking_is_no_attack() {
    let mut e = kit::game_now(
        SEED,
        &[the_ur_sphinx(), index::RAPH_MIKEY_TROUBLEMAKERS],
        &[],
        &[index::SERUM_SOVEREIGN],
        &[],
    );
    let sphinx = kit::put_on_top(&mut e, P0, index::SERUM_SOVEREIGN);
    let turtles = kit::obj(&e, P0, index::RAPH_MIKEY_TROUBLEMAKERS);
    attack(&mut e, &[turtles]);
    assert_eq!(kit::zone_of(&e, sphinx), Zone::Battlefield);
    assert!(e.state().combat.is_attacking(sphinx));
    assert_eq!((in_graveyard_of(&e, P0), in_graveyard_of(&e, P1)), (0, 0));
}

/// The card may be cast as any spell it can be, here the Adventure of a
/// Giant.
#[test]
fn a_milled_card_may_be_cast_as_its_adventure() {
    let mut e = kit::game_now(
        SEED,
        &[the_ur_sphinx()],
        &[],
        &[],
        &[index::BONECRUSHER_GIANT],
    );
    let giant = kit::put_on_top(&mut e, P1, index::BONECRUSHER_GIANT);
    let sphinx = kit::obj(&e, P0, the_ur_sphinx());
    attack(&mut e, &[sphinx]);
    assert_eq!(free_casts(&e), [giant]);
    kit::choose(&mut e, &[giant]);
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        panic!("which half is cast, got {:?}", e.pending());
    };
    let stomp = options
        .iter()
        .find(|o| o.kind == baylee_engine::choice::CastModeKind::Face(1))
        .expect("the Adventure is offered");
    e.apply(
        P0,
        PlayerAction::ChooseMode(usize::try_from(stomp.index).unwrap()),
    )
    .unwrap();
    kit::aim(&mut e, &[], &[P1]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit::life(&e, P1), 18);
    assert_eq!(kit::zone_of(&e, giant), Zone::Exile, "on its Adventure");
}

/// Flying, 10/10.
#[test]
fn it_flies() {
    let mut e = kit::game_now(
        SEED,
        &[the_ur_sphinx()],
        &[index::GRIZZLY_BEARS, index::AIR_ELEMENTAL],
        &[],
        &[],
    );
    let sphinx = kit::obj(&e, P0, the_ur_sphinx());
    assert_eq!(pt(&e, sphinx), (10, 10));
    let offer = kit::attack(&mut e, &[sphinx]);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let air = kit::obj(&e, P1, index::AIR_ELEMENTAL);
    assert!(!kit::may_block(&offer, bears, sphinx));
    assert!(kit::may_block(&offer, air, sphinx));
}
