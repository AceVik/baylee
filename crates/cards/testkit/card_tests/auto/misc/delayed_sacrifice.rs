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

/// How an opponent gets control of the permanent.
type Taking<'a> = &'a dyn Fn(&mut Game, ObjectId);

/// Plays `effect` at `revision`, has player 1 get the permanent it returns with
/// `taken` if there is one, and answers the zone the permanent is in once the
/// delayed ability of the end step has resolved.
#[track_caller]
fn zone_after_the_end_step(
    effect: &impl Fn(u16) -> (Game, ObjectId),
    revision: u16,
    taken: Option<Taking<'_>>,
) -> Zone {
    let (mut e, permanent) = effect(revision);
    let controller = |e: &Game| e.state().object(permanent).expect("it exists").controller;
    assert_eq!(lk::zone_of(&e, permanent), Zone::Battlefield);
    assert_eq!(controller(&e), P0, "the effect's controller has it");
    if let Some(take) = taken {
        take(&mut e, permanent);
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
    only_its_controller_sacrifices_what_was_taken(effect, an_opponent_takes);
}

/// The same with another way for player 1 to get the permanent.
#[track_caller]
fn only_its_controller_sacrifices_what_was_taken(
    effect: impl Fn(u16) -> (Game, ObjectId),
    take: impl Fn(&mut Game, ObjectId),
) {
    assert_eq!(
        zone_after_the_end_step(&effect, FIXED, None),
        Zone::Graveyard,
        "undisturbed, the ability's controller sacrifices it"
    );
    assert_eq!(
        zone_after_the_end_step(&effect, FIXED, Some(&take)),
        Zone::Battlefield,
        "the ability's controller cannot sacrifice what an opponent controls"
    );
    assert_eq!(
        zone_after_the_end_step(&effect, BEFORE, Some(&take)),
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
        let mut e = game(revision, &[], &[index::GRIZZLY_BEARS], &[come_back_wrong]);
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

/// "You may put an artifact card from your hand onto the battlefield. […]
/// Sacrifice it at the beginning of the next end step."
#[test]
fn arms_race_does_not_sacrifice_an_artifact_an_opponent_took() {
    let arms_race = card_index("e801c5bd-68e6-4a74-bed3-addd18db3b2b");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[arms_race], &[], &[index::ORNITHOPTER]);
        let artifact = in_hand(&e, P0, index::ORNITHOPTER).expect("in hand");
        activate(&mut e, P0, arms_race, 0);
        lk::resolve_with(&mut e, &[artifact]);
        (e, artifact)
    });
}

/// "Whenever this creature attacks, you may have it get +4/+0 until end of
/// turn. If you do, sacrifice it at the beginning of the next end step."
#[test]
fn attack_in_the_box_is_not_sacrificed_while_an_opponent_controls_it() {
    let toy = card_index("f0fd78bb-cb83-4dfa-a910-0334d225f87c");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[toy], &[], &[]);
        let attacker = lk::obj(&e, P0, toy);
        attack_alone(&mut e, attacker);
        lk::resolve_with(&mut e, &[]);
        assert_eq!(pt(&e, attacker), (6, 4));
        (e, attacker)
    });
}

/// "When this creature attacks or blocks, sacrifice it at the beginning of the
/// next end step."
#[test]
fn brackwater_elemental_is_not_sacrificed_while_an_opponent_controls_it() {
    let elemental = card_index("a8af4d61-1aed-415d-8d8e-7384194ee3e2");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[elemental], &[], &[]);
        let attacker = lk::obj(&e, P0, elemental);
        attack_alone(&mut e, attacker);
        lk::settle(&mut e);
        (e, attacker)
    });
}

/// The same trigger for a block, in player 1's turn: they have priority first
/// and take the blocker themselves.
#[test]
fn brackwater_elemental_that_blocked_is_not_sacrificed_while_an_opponent_controls_it() {
    let elemental = card_index("a8af4d61-1aed-415d-8d8e-7384194ee3e2");
    only_its_controller_sacrifices_what_was_taken(
        |revision| {
            let mut e = game(revision, &[elemental], &[index::GRIZZLY_BEARS], &[]);
            let blocker = lk::obj(&e, P0, elemental);
            let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
            pass_until(&mut e, |e| {
                e.state().turn.active == P1
                    && matches!(e.pending(), Pending::ChooseAttackers { .. })
            });
            lk::declare(&mut e, &[bears]);
            lk::block(&mut e, &[(blocker, bears)]);
            assert!(!stack_is_empty(&e), "it blocked");
            lk::settle(&mut e);
            (e, blocker)
        },
        |e, blocker| {
            lk::float(e, P1, &[(ManaColor::Colorless, 3), (ManaColor::Blue, 1)]);
            lk::cast_at(e, P1, index::RAY_OF_COMMAND, &[blocker], &[]);
        },
    );
}

/// "Return target creature card from your graveyard to the battlefield.
/// Sacrifice that creature at the beginning of the next end step."
#[test]
fn footsteps_of_the_goryo_does_not_sacrifice_a_creature_an_opponent_took() {
    let footsteps = card_index("d0e8d9f0-86e9-46b7-ba6f-2976ff9148d6");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[], &[], &[footsteps, index::GRIZZLY_BEARS]);
        let bears = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        lk::cast_at(&mut e, P0, footsteps, &[bears], &[]);
        (e, bears)
    });
}

/// "At the beginning of combat on your turn, you may have target creature you
/// control get +2/+0 and gain haste until end of turn. If you do, sacrifice it
/// at the beginning of the next end step."
#[test]
fn hazoret_s_favor_does_not_sacrifice_a_creature_an_opponent_took() {
    let favor = card_index("2071b712-2539-4797-8359-f9adb31889ae");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[favor, index::GRIZZLY_BEARS], &[], &[]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let _ = pass_until_targets(&mut e, P0);
        lk::resolve_with(&mut e, &[bears]);
        assert_eq!(pt(&e, bears), (4, 2));
        (e, bears)
    });
}

/// "Reveal the top card of your library. […] Otherwise, put that card onto the
/// battlefield. That creature gains haste. Sacrifice it at the beginning of the
/// next end step."
#[test]
fn impromptu_raid_does_not_sacrifice_a_creature_an_opponent_took() {
    let raid = card_index("f46fe37f-c552-44e6-9657-ff63dbbd0ccf");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[raid], &[], &[index::GRIZZLY_BEARS]);
        let bears = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        lk::use_ability(&mut e, P0, raid, 0, &[], &[]);
        (e, bears)
    });
}

/// "Return target artifact card with mana value 3 or less from your graveyard
/// to the battlefield. It gains haste. Sacrifice it at the beginning of the
/// next end step."
#[test]
fn kami_of_industry_does_not_sacrifice_an_artifact_an_opponent_took() {
    let kami = card_index("b308fa9a-3f69-4e59-9d4b-8007d9a2b1f1");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[], &[], &[kami, index::ORNITHOPTER]);
        let artifact = lk::into_graveyard(&mut e, P0, index::ORNITHOPTER);
        cast_with_floating(&mut e, P0, kami);
        lk::resolve_with(&mut e, &[artifact]);
        (e, artifact)
    });
}

/// "At the beginning of your upkeep, reveal the top card of your library. If
/// it's a creature card, put it onto the battlefield. That creature gains haste
/// until end of turn. Sacrifice it at the beginning of the next end step."
#[test]
fn killer_instinct_does_not_sacrifice_a_creature_an_opponent_took() {
    let instinct = card_index("bbf90463-280a-413e-b8a3-4577dcf11e54");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[instinct], &[], &[index::GRIZZLY_BEARS]);
        let bears = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        lk::next_main(&mut e, P0);
        (e, bears)
    });
}

/// "Gain control of target artifact. Untap it. It gains haste. At the beginning
/// of the next end step, sacrifice it."
#[test]
fn momo_s_heist_does_not_sacrifice_an_artifact_its_owner_took_back() {
    let heist = card_index("b8f05217-1f61-4d6d-be17-7fb15f1d1e32");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[], &[index::ORNITHOPTER], &[heist]);
        let artifact = lk::obj(&e, P1, index::ORNITHOPTER);
        lk::cast_at(&mut e, P0, heist, &[artifact], &[]);
        (e, artifact)
    });
}

/// "You may put a red creature card or an artifact creature card from your hand
/// onto the battlefield. Sacrifice it at the beginning of the next end step."
#[test]
fn purphoros_bronze_blooded_does_not_sacrifice_a_creature_an_opponent_took() {
    let purphoros = card_index("6728b9d0-d3ab-4ba3-af13-63cb83e0ed99");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[purphoros], &[], &[index::ORNITHOPTER]);
        let artifact = in_hand(&e, P0, index::ORNITHOPTER).expect("in hand");
        activate(&mut e, P0, purphoros, 2);
        lk::resolve_with(&mut e, &[artifact]);
        (e, artifact)
    });
}

/// "Gain control of target creature. Untap that creature. It gains haste until
/// end of turn. Sacrifice it at the beginning of the next end step."
#[test]
fn slave_of_bolas_does_not_sacrifice_a_creature_its_owner_took_back() {
    let slave = card_index("07190a8b-2a59-45b3-9fbf-505161698a9c");
    only_its_controller_sacrifices_it(|revision| {
        let mut e = game(revision, &[], &[index::GRIZZLY_BEARS], &[slave]);
        let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::cast_at(&mut e, P0, slave, &[bears], &[]);
        (e, bears)
    });
}

/// "You may put a planeswalker card from your hand onto the battlefield.
/// Sacrifice it at the beginning of the next end step." No creature, so player
/// 0 gives it away with Donate.
#[test]
fn planebound_accomplice_does_not_sacrifice_a_planeswalker_given_away() {
    let accomplice = card_index("01076e04-3106-4968-8ef4-b26fc3786699");
    let effect = |revision| {
        let mut e = game(
            revision,
            &[accomplice],
            &[],
            &[index::JACE_BELEREN, index::DONATE],
        );
        let jace = in_hand(&e, P0, index::JACE_BELEREN).expect("in hand");
        activate(&mut e, P0, accomplice, 0);
        lk::resolve_with(&mut e, &[jace]);
        (e, jace)
    };
    let donate = |e: &mut Game, permanent: ObjectId| {
        cast_with_floating(e, P0, index::DONATE);
        lk::aim_player(e, P1);
        lk::aim(e, &[permanent], &[]);
        lk::settle(e);
    };
    only_its_controller_sacrifices_what_was_taken(effect, donate);
}

/// "Create a token that's a copy of it. […] At the beginning of your next end
/// step, sacrifice it unless you pay {W}{U}{B}{R}{G}."
#[test]
fn ashling_the_limitless_does_not_sacrifice_a_token_an_opponent_took() {
    let ashling = card_index("77a9e7cf-76e9-4323-8504-a5b831de00be");
    let still_there = |revision: u16, stolen: bool| {
        let mut e = game(revision, &[ashling], &[], &[air_elemental()]);
        cast_with_floating(&mut e, P0, air_elemental());
        let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
            panic!("the hard cast or evoke, got {:?}", e.pending())
        };
        let evoke = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Permission(_)))
            .expect("Ashling grants evoke");
        e.apply(P0, PlayerAction::ChooseMode(evoke)).unwrap();
        lk::settle(&mut e);
        let token = e
            .state()
            .battlefield_seen()
            .find(|&id| e.state().object(id).is_some_and(|o| o.card.is_none()))
            .expect("the evoked Elemental was sacrificed and copied");
        if stolen {
            an_opponent_takes(&mut e, token);
            assert_eq!(e.state().object(token).unwrap().controller, P1);
        }
        pass_until(&mut e, |e| {
            e.state().turn.step == Step::End && !stack_is_empty(e)
        });
        while !stack_is_empty(&e) {
            if matches!(e.pending(), Pending::YesNo { .. }) {
                lk::yes_no(&mut e, false);
            } else {
                lk::pass_once(&mut e);
            }
        }
        e.state().battlefield_seen().any(|id| id == token)
    };
    assert!(!still_there(FIXED, false), "unpaid, it is sacrificed");
    assert!(still_there(FIXED, true), "an opponent controls it");
    assert!(!still_there(BEFORE, true), "as it was recorded");
}

/// Declares `attacker` as the only attacker and stops before its trigger
/// resolves.
#[track_caller]
fn attack_alone(e: &mut Game, attacker: ObjectId) {
    assert!(lk::attackers_offered(e).contains(&attacker));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(attacker, Defender::Player(P1))],
        },
    )
    .unwrap();
}

/// The opposite sentence: "except it has haste and 'At the beginning of the end
/// step, sacrifice this token'" gives the token the ability, so whoever
/// controls the token by then sacrifices it. Below rules revision 6 these cards
/// had a delayed ability of whoever made the token, which does nothing once an
/// opponent has taken it.
#[track_caller]
fn whoever_controls_the_token_sacrifices_it(effect: impl Fn(u16) -> Game) {
    let still_there = |revision: u16, stolen: bool| {
        let mut e = effect(revision);
        let token = e
            .state()
            .battlefield_seen()
            .find(|&id| e.state().object(id).is_some_and(|o| o.card.is_none()))
            .expect("the token copy");
        assert!(keywords(&e, token).contains(KeywordSet::HASTE));
        if stolen {
            an_opponent_takes(&mut e, token);
            assert_eq!(e.state().object(token).unwrap().controller, P1);
        }
        let there = |e: &Game| e.state().battlefield_seen().any(|id| id == token);
        pass_until(&mut e, |e| e.state().turn.step == Step::End);
        assert!(there(&e), "it stays until the end step");
        pass_until(&mut e, |e| e.state().turn.active == P1);
        there(&e)
    };
    assert!(!still_there(FIXED, false), "undisturbed");
    assert!(!still_there(FIXED, true), "the opponent sacrifices it");
    assert!(still_there(BEFORE, true), "as it was recorded");
}

/// "Create a token that's a copy of target creature you control, except it has
/// haste and 'At the beginning of the end step, sacrifice this token.'"
#[test]
fn electroduplicate_s_token_is_sacrificed_by_whoever_controls_it() {
    let electroduplicate = card_index("112f2b3f-32e7-40b1-b80e-0b99184a840c");
    whoever_controls_the_token_sacrifices_it(|revision| {
        let mut e = game(revision, &[index::GRIZZLY_BEARS], &[], &[electroduplicate]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::cast_at(&mut e, P0, electroduplicate, &[bears], &[]);
        e
    });
}

/// "+1: Create a token that's a copy of target creature you control, except it
/// has haste and 'At the beginning of the end step, sacrifice this token.'"
#[test]
fn chandra_flameshaper_s_token_is_sacrificed_by_whoever_controls_it() {
    let chandra = card_index("818f908c-9af6-4edc-bb0e-193bc830e2e4");
    whoever_controls_the_token_sacrifices_it(|revision| {
        let mut e = game(revision, &[chandra, index::GRIZZLY_BEARS], &[], &[]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::use_ability(&mut e, P0, chandra, 1, &[bears], &[]);
        e
    });
}

/// "Whenever a nontoken creature you control enters, you may pay {2}. If you do,
/// create a token that's a copy of that creature, except it has haste and 'At
/// the beginning of the end step, sacrifice this permanent.'"
#[test]
fn minion_reflector_s_token_is_sacrificed_by_whoever_controls_it() {
    let reflector = card_index("0124977f-06e6-430a-a874-f7d05883a97c");
    whoever_controls_the_token_sacrifices_it(|revision| {
        let mut e = game(revision, &[reflector], &[], &[index::GRIZZLY_BEARS]);
        cast_with_floating(&mut e, P0, index::GRIZZLY_BEARS);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, true);
        lk::settle(&mut e);
        e
    });
}

/// "Create a token that's a copy of target creature, except it has haste and 'At
/// the beginning of the end step, exile this token.'" The ability is part of
/// what a copy of the token copies (CR 707.9a), so that token is exiled too.
/// Below rules revision 6 only the first one was.
#[test]
fn a_copy_of_heat_shimmer_s_token_is_exiled_too() {
    let heat_shimmer = card_index("5c80d39e-f3af-4d24-bca0-19f0bd0f5082");
    let tokens = |e: &Game| -> Vec<ObjectId> {
        e.state()
            .battlefield_seen()
            .filter(|&id| e.state().object(id).is_some_and(|o| o.card.is_none()))
            .collect()
    };
    for (revision, left) in [(FIXED, 0), (BEFORE, 1)] {
        let mut e = game(
            revision,
            &[],
            &[index::GRIZZLY_BEARS],
            &[heat_shimmer, index::CACKLING_COUNTERPART],
        );
        let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::cast_at(&mut e, P0, heat_shimmer, &[bears], &[]);
        let first = tokens(&e);
        assert_eq!(first.len(), 1);
        assert!(keywords(&e, first[0]).contains(KeywordSet::HASTE));
        lk::cast_at(&mut e, P0, index::CACKLING_COUNTERPART, &first, &[]);
        assert_eq!(tokens(&e).len(), 2);
        pass_until(&mut e, |e| {
            e.state().turn.step == Step::End && !stack_is_empty(e)
        });
        lk::settle(&mut e);
        let there = tokens(&e);
        assert_eq!(there.len(), left, "at revision {revision}");
        assert!(!there.contains(&first[0]), "the first is exiled");
    }
}
