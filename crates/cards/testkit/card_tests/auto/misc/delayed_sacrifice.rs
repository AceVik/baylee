//! "Sacrifice it at the beginning of the next end step", played while another
//! player controls the permanent.
//!
//! A player can sacrifice only a permanent they control (CR 701.21a), and the
//! delayed ability is controlled by whoever controlled the spell or ability
//! that made it (CR 603.7d-e). So when an opponent takes the permanent first,
//! nobody sacrifices it. Below rules revision 6 these cards had whoever
//! controlled the permanent sacrifice it; each is played at both sides of the
//! fix, and once undisturbed.
//!
//! Krovikan Vampire, whose sacrifice waits for something else than an end
//! step, is played in its own file.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use lk::{P0, P1};

/// The last revision with the old definitions, and the first without them.
const BEFORE: u16 = 5;
const FIXED: u16 = 6;

type Game = Engine<RegistryLookup>;

/// A duel at `revision` in player 0's main phase with mana for everything;
/// player 1 holds the card that takes the permanent.
#[track_caller]
fn game(
    revision: u16,
    p0_board: &[CardIndex],
    p1_board: &[CardIndex],
    p0_hand: &[CardIndex],
) -> Game {
    let mut e = lk::game_at(
        revision,
        SEED,
        p0_board,
        p1_board,
        p0_hand,
        &[index::RAY_OF_COMMAND],
    );
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    e
}

/// Player 1 takes the creature with Ray of Command.
#[track_caller]
fn an_opponent_takes(e: &mut Game, creature: ObjectId) {
    lk::pass_once(e);
    lk::float(e, P1, &[(ManaColor::Colorless, 3), (ManaColor::Blue, 1)]);
    lk::cast_at(e, P1, index::RAY_OF_COMMAND, &[creature], &[]);
}

/// Plays `effect` at `revision`, lets player 1 take the permanent it returns
/// if `stolen`, and answers the zone the permanent is in once the delayed
/// ability of the end step has resolved.
#[track_caller]
fn zone_after_the_end_step(
    effect: &impl Fn(u16) -> (Game, ObjectId),
    revision: u16,
    stolen: bool,
) -> Zone {
    let (mut e, permanent) = effect(revision);
    let controller = |e: &Game| e.state().object(permanent).expect("it exists").controller;
    assert_eq!(lk::zone_of(&e, permanent), Zone::Battlefield);
    assert_eq!(controller(&e), P0, "the effect's controller has it");
    if stolen {
        an_opponent_takes(&mut e, permanent);
        assert_eq!(controller(&e), P1, "the opponent took it");
    }
    pass_until(&mut e, |e| {
        e.state().turn.step == Step::End && !stack_is_empty(e)
    });
    assert_eq!(
        lk::zone_of(&e, permanent),
        Zone::Battlefield,
        "the sacrifice waits for the delayed ability"
    );
    lk::settle(&mut e);
    lk::zone_of(&e, permanent)
}

/// The three games every card here is played in.
#[track_caller]
fn only_its_controller_sacrifices_it(effect: impl Fn(u16) -> (Game, ObjectId)) {
    assert_eq!(
        zone_after_the_end_step(&effect, FIXED, false),
        Zone::Graveyard,
        "undisturbed, the ability's controller sacrifices it"
    );
    assert_eq!(
        zone_after_the_end_step(&effect, FIXED, true),
        Zone::Battlefield,
        "the ability's controller cannot sacrifice what an opponent controls"
    );
    assert_eq!(
        zone_after_the_end_step(&effect, BEFORE, true),
        Zone::Graveyard,
        "a game from before the fix plays on as it was recorded"
    );
}

/// "Gain control of target creature until end of turn. […] Sacrifice it at the
/// beginning of the next end step if it has mana value 3 or less."
#[test]
fn angrath_the_flame_chained_does_not_sacrifice_a_creature_its_owner_took_back() {
    let angrath = card_index("092ceffb-1ee4-452c-b15e-5b79267d42a6");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[angrath], &[llanowar_elves()], &[]);
        let elves = lk::obj(&e, P1, llanowar_elves());
        lk::use_ability(&mut e, P0, angrath, 1, &[elves], &[]);
        (e, elves)
    });
}

/// "Return target creature card from your graveyard to the battlefield. […] At
/// the beginning of the next end step, sacrifice it."
#[test]
fn apprentice_necromancer_does_not_sacrifice_a_creature_an_opponent_took() {
    let necromancer = card_index("d1a6aa5f-2ad6-4bc7-82f0-4262f66af730");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[necromancer], &[], &[index::GRIZZLY_BEARS]);
        let bears = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        lk::use_ability(&mut e, P0, necromancer, 0, &[bears], &[]);
        (e, bears)
    });
}

/// "This artifact becomes an X/X Construct artifact creature. Sacrifice it at
/// the beginning of the next end step."
#[test]
fn chimeric_coils_is_not_sacrificed_while_an_opponent_controls_it() {
    let coils = card_index("dd42b9eb-c341-4712-88ee-fce38aace663");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[coils], &[], &[]);
        let artifact = lk::obj(&e, P0, coils);
        activate(&mut e, P0, coils, 0);
        lk::drive(&mut e, &[], true, 3);
        lk::settle(&mut e);
        assert_eq!(pt(&e, artifact), (3, 3));
        (e, artifact)
    });
}

/// "Return it to the battlefield under your control. Sacrifice it at the
/// beginning of your next end step."
#[test]
fn come_back_wrong_does_not_sacrifice_a_creature_its_owner_took_back() {
    let come_back_wrong = card_index("2a9783c5-084b-4cd3-b7fa-ae9d7fed51d1");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(
            revision,
            &[],
            &[index::GRIZZLY_BEARS],
            &[come_back_wrong],
        );
        let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::cast_at(&mut e, P0, come_back_wrong, &[bears], &[]);
        (e, bears)
    });
}

/// "This creature gets +1/+1 until end of turn. Sacrifice it at the beginning
/// of the next end step."
#[test]
fn deathknell_kami_is_not_sacrificed_while_an_opponent_controls_it() {
    let kami = card_index("4d324f8c-2139-4910-b3c3-731a2e820d6b");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[kami], &[], &[]);
        let creature = lk::obj(&e, P0, kami);
        lk::use_ability(&mut e, P0, kami, 1, &[], &[]);
        assert_eq!(pt(&e, creature), (1, 2));
        (e, creature)
    });
}

/// "Target creature you control gains trample and gets +X/+0, where X is its
/// power. Sacrifice it at the beginning of the next end step."
#[test]
fn fatal_frenzy_does_not_sacrifice_a_creature_an_opponent_took() {
    let frenzy = card_index("332ccaac-e3f2-4c49-824b-ebbef8a81447");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[index::GRIZZLY_BEARS], &[], &[frenzy]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::cast_at(&mut e, P0, frenzy, &[bears], &[]);
        assert_eq!(pt(&e, bears), (4, 2));
        (e, bears)
    });
}

/// "You may put an Elemental creature card from your hand onto the battlefield.
/// […] Sacrifice it at the beginning of the next end step."
#[test]
fn incandescent_soulstoke_does_not_sacrifice_an_elemental_an_opponent_took() {
    let soulstoke = card_index("934bd9f9-937b-4c6b-a849-012ae6bd3321");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[soulstoke], &[], &[earth_elemental()]);
        let elemental = in_hand(&e, P0, earth_elemental()).expect("in hand");
        activate(&mut e, P0, soulstoke, 1);
        lk::resolve_with(&mut e, &[elemental]);
        (e, elemental)
    });
}

/// "You may have target creature you control get +X/+X until end of turn […] If
/// you do, sacrifice that creature at the beginning of the next end step."
#[test]
fn junkyo_bell_does_not_sacrifice_a_creature_an_opponent_took() {
    let bell = card_index("2935b603-d459-4f50-b244-0746febaaacd");
    only_its_controller_sacrifices_it(|revision| {
        let e = lk::game_at_with(
            revision,
            SEED,
            &[bell, index::GRIZZLY_BEARS],
            &[],
            &[],
            &[index::RAY_OF_COMMAND],
            |e| {
                let bears = lk::obj(e, P0, index::GRIZZLY_BEARS);
                lk::drive(e, &[bears], true, 0);
            },
        );
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        assert_eq!(pt(&e, bears), (3, 3), "one creature counts itself");
        (e, bears)
    });
}

/// "Target creature you control gains flying until end of turn. Sacrifice it at
/// the beginning of the next end step."
#[test]
fn krovikan_elementalist_does_not_sacrifice_a_creature_an_opponent_took() {
    let elementalist = card_index("43e6fc44-8b23-4bff-91da-936019efe84b");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[elementalist, index::GRIZZLY_BEARS], &[], &[]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::use_ability(&mut e, P0, elementalist, 1, &[bears], &[]);
        assert!(keywords(&e, bears).contains(KeywordSet::FLYING));
        (e, bears)
    });
}

/// "Turn target face-down creature you control face up. At the beginning of the
/// next end step, sacrifice it."
#[test]
fn skirk_alarmist_does_not_sacrifice_a_creature_an_opponent_took() {
    let alarmist = card_index("a7d20fb0-005b-4bcc-9592-cdbd3fbdd43a");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[alarmist], &[], &[index::SKIRK_COMMANDO]);
        let commando = in_hand(&e, P0, index::SKIRK_COMMANDO).expect("in hand");
        cast_with_floating(&mut e, P0, index::SKIRK_COMMANDO);
        let face_down = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(P0, PlayerAction::ChooseMode(face_down)).unwrap();
        lk::settle(&mut e);
        assert_eq!(pt(&e, commando), (2, 2), "face down");
        lk::use_ability(&mut e, P0, alarmist, 0, &[commando], &[]);
        assert_eq!(pt(&e, commando), (2, 1), "face up");
        (e, commando)
    });
}

/// "You may put a creature card from your hand onto the battlefield. […]
/// Sacrifice the creature at the beginning of the next end step."
#[test]
fn sneak_attack_does_not_sacrifice_a_creature_an_opponent_took() {
    let sneak_attack = card_index("e7aee670-e6ac-4b3a-b3d1-7b7013db8f3d");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[sneak_attack], &[], &[earth_elemental()]);
        let elemental = in_hand(&e, P0, earth_elemental()).expect("in hand");
        activate(&mut e, P0, sneak_attack, 0);
        lk::resolve_with(&mut e, &[elemental]);
        (e, elemental)
    });
}

/// "Target creature you control gets +X/+0 until end of turn […] Sacrifice that
/// creature at the beginning of the next end step."
#[test]
fn soulshriek_does_not_sacrifice_a_creature_an_opponent_took() {
    let soulshriek = card_index("77ae796e-fc56-47b9-b8a0-97e24fbd60f7");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[index::GRIZZLY_BEARS], &[], &[soulshriek]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::cast_at(&mut e, P0, soulshriek, &[bears], &[]);
        (e, bears)
    });
}

/// "You may put a creature card from your hand onto the battlefield. […]
/// Sacrifice that creature at the beginning of the next end step."
#[test]
fn through_the_breach_does_not_sacrifice_a_creature_an_opponent_took() {
    let breach = card_index("c207aaee-0b67-4520-ad02-2c289228be2a");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[], &[], &[breach, earth_elemental()]);
        let elemental = in_hand(&e, P0, earth_elemental()).expect("in hand");
        cast_with_floating(&mut e, P0, breach);
        lk::resolve_with(&mut e, &[elemental]);
        (e, elemental)
    });
}
