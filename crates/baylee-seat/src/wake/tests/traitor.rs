//! Two deals with the same hands, turn order and plays. Only the cards
//! under two seats change. Neither a pause nor a wake may tell them apart.
use super::*;
use baylee_core::preset::{HouseRules, Role, SpecialGameType, TraitorSettings};
use baylee_engine::choice::{GrantedActionKind, PriorityHold, timeout_answer};
use baylee_engine::engine::Engine;
use baylee_gamehost::{RegistryLookup, SeatContext, player_view};

fn window(own: bool, spell: bool, playable: bool) -> [(PlayerView, Pending); 2] {
    let deck = baylee_cards::decks::from_lines("sea", &["60 Island".into()], &[], &[]).unwrap();
    let mut preset = baylee_cards::decks::preset_for_all(11, &[&deck; 5]);
    preset.house_rules = HouseRules {
        game_type: Some(SpecialGameType::Traitor(TraitorSettings::default())),
        ..HouseRules::for_a_table()
    };
    let deal = Engine::new(&preset, RegistryLookup).unwrap();
    let seat = |role| {
        (0..5)
            .map(PlayerId::new)
            .find(|&id| deal.state.own_role(id) == Some(role))
            .unwrap()
    };
    let (me, other, baron) = (seat(Role::Traitor), seat(Role::Peasant), seat(Role::Baron));
    for (id, chair) in (0..5).map(PlayerId::new).zip(&mut preset.seats) {
        chair.starting_hand = Some(vec![played::entry("Opt")]);
        if id == baron || (id == me && playable) {
            chair.starting_battlefield = vec![played::entry("Island")];
        }
    }
    [false, true].map(|swap| {
        let mut game = Engine::new(&preset, RegistryLookup).unwrap();
        if swap {
            game.state.swap_traitor_for_tests(other);
        }
        // Even with the engine hold set, both face-down seats must get
        // the same windows to decide locally.
        game.apply(
            me,
            PlayerAction::SetPriorityHold(PriorityHold::PassWhenNothingToDo),
        )
        .unwrap();
        for _ in 0..500 {
            let pending = game.pending();
            let player = pending.asked().unwrap();
            let mut action = timeout_answer(pending).unwrap_or(PlayerAction::PassPriority);
            if let Pending::Priority { legal, .. } = pending
                && (player == baron || player == me)
            {
                let ctx = SeatContext {
                    awaiting: Some(player),
                    ..SeatContext::default()
                };
                let view = player_view(&game.state, player, 0, Some(pending), &ctx, &[]);
                if view.step == Step::Upkeep && (view.active == me) == own {
                    if player == me && spell != view.stack.is_empty() {
                        return (view, pending.clone());
                    }
                    if player == baron && spell && view.stack.is_empty() {
                        action = if let Some(&source) = legal.mana_abilities.first() {
                            PlayerAction::ActivateManaAbility { source }
                        } else {
                            PlayerAction::CastSpell {
                                card: legal.castable[0],
                            }
                        };
                    }
                }
            }
            game.apply(player, action).unwrap();
        }
        panic!("no priority in upkeep");
    })
}

fn verdicts(view: &PlayerView, pending: &Pending) -> (AutoAnswer, [Verdict; 3]) {
    let Pending::Priority { legal, .. } = pending else {
        unreachable!()
    };
    let at = Situation {
        mine: true,
        active_is_mine: view.active == view.seat,
        phase: view.phase,
        step: view.step,
        opposing_stack: !view.stack.is_empty(),
        stack: !view.stack.is_empty(),
        item_stack: false,
        offering: !reachable(view, legal).is_empty(),
        owing: false,
    };
    let mut filter = WakeFilter::new(&[
        (RailSide::Mine, RailRow::Main1),
        (RailSide::Mine, RailRow::Upkeep),
        (RailSide::Theirs, RailRow::Upkeep),
    ]);
    let answer = automation::auto_answer(pending, at, &filter.orders, &filter.rules, None);
    let ordinary = filter.judge(view, pending, &[]);
    let orders = Orders {
        until: Some(Until::EndOfTurn),
        react: React::All,
    };
    filter.apply_orders(None, Some(orders), 0, view, &[]);
    let waiting = filter.judge(view, pending, &[]);
    filter.apply_orders(None, None, 1, view, &[]);
    (
        answer,
        [ordinary, waiting, filter.judge(view, pending, &[])],
    )
}

#[test]
fn hidden_teams_change_no_stop_pass_or_wake_in_any_priority_window_before_reveal() {
    let deck = baylee_cards::decks::from_lines("sea", &["60 Island".into()], &[], &[]).unwrap();
    let mut preset = baylee_cards::decks::preset_for_all(11, &[&deck; 6]);
    preset.house_rules = HouseRules {
        game_type: Some(SpecialGameType::HiddenTeams(
            baylee_core::preset::HiddenTeamsSettings {
                sizes: vec![2, 2, 2],
                top_cards: 1,
            },
        )),
        ..HouseRules::for_a_table()
    };
    let fresh = || Engine::new(&preset, RegistryLookup).unwrap();
    let (mut a, mut b) = (fresh(), fresh());
    let play = |pending: &Pending| match pending {
        Pending::Priority { legal, .. } if !legal.lands.is_empty() => PlayerAction::PlayLand {
            card: legal.lands[0],
        },
        _ => timeout_answer(pending).unwrap(),
    };
    // Choose the latest two differing seats. They cannot change any earlier
    // priority, including windows after other players have turned face up.
    let mut preview = fresh();
    let mut order = Vec::new();
    for _ in 0..800 {
        let p = preview.pending().asked().unwrap();
        let action = play(preview.pending());
        preview.apply(p, action).unwrap();
        for seat in (0..6).map(PlayerId::new) {
            if preview.state.revealed_team(seat).is_some() && !order.contains(&seat) {
                order.push(seat);
            }
        }
        if order.len() == 6 {
            break;
        }
    }
    let last = order[5];
    let other = order
        .into_iter()
        .rev()
        .find(|&p| preview.state.revealed_team(p) != preview.state.revealed_team(last))
        .unwrap();
    b.state.swap_hidden_teams_for_tests(other, last);
    let mut windows = 0;
    for _ in 0..800 {
        let seat = a.pending().asked().unwrap();
        assert_eq!(
            baylee_core::wire::encode(a.pending()),
            baylee_core::wire::encode(b.pending())
        );
        if let Pending::Priority { legal, .. } = a.pending() {
            let ctx = SeatContext {
                awaiting: Some(seat),
                ..SeatContext::default()
            };
            let [left, right] =
                [&a, &b].map(|g| player_view(&g.state, seat, 0, Some(g.pending()), &ctx, &[]));
            assert_eq!(left, right);
            assert_eq!(offering(&left, legal), offering(&right, legal));
            assert_eq!(verdicts(&left, a.pending()), verdicts(&right, b.pending()));
            windows += 1;
        }
        let action = play(a.pending());
        a.apply(seat, action.clone()).unwrap();
        b.apply(seat, action).unwrap();
        if a.state.revealed_team(other).is_some() {
            assert_ne!(a.state.revealed_team(other), b.state.revealed_team(other));
            assert!(windows > 20);
            return;
        }
    }
    panic!("no reveal");
}

#[test]
fn a_face_down_role_changes_neither_the_client_pass_nor_the_model_wake() {
    for own in [false, true] {
        for spell in [false, true] {
            for playable in [false, true] {
                let [(mut a, mut menu), (mut b, plain)] = window(own, spell, playable);
                assert_eq!(a.my_role, Some(Role::Traitor));
                assert_eq!(b.my_role, Some(Role::Peasant));
                let left = verdicts(&a, &menu);
                let right = verdicts(&b, &plain);
                assert_eq!(left, right, "own {own}, spell {spell}, playable {playable}");
                let expected = if playable {
                    AutoAnswer::None
                } else {
                    AutoAnswer::Pass
                };
                assert_eq!(left.0, expected, "own {own}, spell {spell}, {plain:?}");
                assert_eq!(matches!(left.1[0], Verdict::Wake(_)), playable, "{plain:?}");
                assert_eq!(left.1[2], Verdict::Planned);
                a.my_role = None;
                b.my_role = None;
                assert_eq!(a, b);
                let Pending::Priority { legal, .. } = &mut menu else {
                    unreachable!()
                };
                if !playable {
                    assert!(!offering(&a, legal));
                    assert!(nothing_but_mana(&a, legal));
                }
                let before = legal.granted_actions.len();
                legal
                    .granted_actions
                    .retain(|g| !matches!(g.effect, GrantedActionKind::RevealTraitor { .. }));
                assert!(legal.granted_actions.len() < before);
                assert_eq!(
                    baylee_core::wire::encode(&menu),
                    baylee_core::wire::encode(&plain)
                );
            }
        }
    }
}

#[test]
fn a_forced_action_stops_the_client_and_wakes_the_model_even_with_a_plan_or_until() {
    let [(mut view, mut pending), _] = window(false, true, false);
    view.table
        .as_mut()
        .unwrap()
        .roles
        .as_mut()
        .unwrap()
        .revealed = Some(view.seat);
    let Pending::Priority { legal, .. } = &mut pending else {
        unreachable!()
    };
    let grant = &mut legal.granted_actions[0];
    let (Some(choice), counter) = grant.effect.traitor_choice().unwrap() else {
        unreachable!()
    };
    grant.effect = GrantedActionKind::ForcedTraitor { choice, counter };
    assert!(offering(&view, legal));
    let (answer, wakes) = verdicts(&view, &pending);
    assert_eq!(answer, AutoAnswer::None);
    assert!(wakes.into_iter().all(|w| matches!(w, Verdict::Wake(_))));
}

#[test]
fn a_paid_roll_stops_the_model_but_does_not_hold_the_client() {
    use baylee_cards_dsl::{SpecialActionCost, SpecialActionTiming};
    use baylee_core::ids::GrantedActionId;
    use baylee_engine::choice::GrantedActionOffer;
    let (mut view, mut legal) = table(&["Island"], &[]);
    view.phase = Phase::FirstMain;
    view.step = Step::Main;
    legal.granted_actions.push(GrantedActionOffer {
        id: GrantedActionId::PLANAR_ROLL,
        source: DamageSourceRef {
            object: o(2),
            version: 0,
        },
        ability: None,
        timing: SpecialActionTiming::Priority,
        cost: SpecialActionCost::Mana(ManaCost::from_symbol_generic(1)),
        effect: GrantedActionKind::RollPlanarDie,
    });
    assert!(offering(&view, &legal));
    assert!(!nothing_but_mana(&view, &legal));
    let (answer, [wake, ..]) = verdicts(&view, &priority(legal.clone()));
    assert_eq!(answer, AutoAnswer::Pass);
    assert!(matches!(wake, Verdict::Wake(_)));
    legal.granted_actions[0].effect = GrantedActionKind::CancelDelayedLifeLoss { amount: 1 };
    assert_eq!(verdicts(&view, &priority(legal)).0, AutoAnswer::None);
}
