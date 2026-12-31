//! CR 401.4. Compare the streams, including their object handles and log
//! tails, with the same cards placed in a different order.
use super::*;
use crate::replay::{Check, Perspective, Verify, project};
use baylee_core::{ids::Defender, preset::RULES_REVISION};
use std::ops::ControlFlow;

fn attackers() -> Session {
    let mut preset = split_preset();
    preset.house_rules.rules_revision = RULES_REVISION;
    preset.house_rules.starting_player = Some(0);
    preset.seats[0].starting_battlefield = entries(
        &[("Grizzly Bears", 1), ("Gray Ogre", 1), ("Hill Giant", 1)],
        0,
    );
    preset.seats[1].starting_battlefield = entries(&[("Island", 5)], 1);
    preset.seats[0].starting_hand = Some(vec![]);
    preset.seats[1].starting_hand = Some(entries(&[("Aetherspouts", 1)], 1));
    let mut s = Session::new_recorded(&preset, crate::record::this_build()).unwrap();
    s.set_spectators(1);
    s.pump();
    let mut attacking = false;
    for _ in 0..100 {
        let (seat, action) = match s.pending() {
            Pending::ChooseAttackers {
                player: ME,
                attackers,
                ..
            } if attackers.len() == 3 => {
                attacking = true;
                (
                    ME,
                    PlayerAction::DeclareAttackers {
                        attackers: attackers
                            .iter()
                            .map(|&id| (id, Defender::Player(THEM)))
                            .collect(),
                    },
                )
            }
            Pending::Priority {
                player: THEM,
                legal,
            } if attacking => {
                if let Some(&source) = legal.mana_abilities.first() {
                    (THEM, PlayerAction::ActivateManaAbility { source })
                } else {
                    attacking = false;
                    let card = s.state().zones.list(ZoneLocation::Hand(THEM))[0];
                    (THEM, PlayerAction::CastSpell { card })
                }
            }
            Pending::Arrange { player: ME, .. } => return s,
            _ => timeout(&s).unwrap(),
        };
        s.act(seat, action).unwrap();
        s.pump();
    }
    panic!("expected the attackers to be ordered")
}

fn public_replay(s: &mut Session) -> Vec<Envelope> {
    s.act(THEM, PlayerAction::Concede).unwrap();
    let bytes = s.take_record();
    crate::record::replay_exact(&bytes).unwrap();
    let mut frames = vec![];
    let result = project(
        &bytes,
        vec!["A".into(), "B".into()],
        Perspective::Public,
        Verify::Stop,
        |m| {
            assert_eq!(m.check, Check::Exact);
            frames.extend(m.frames);
            ControlFlow::Continue(())
        },
    )
    .unwrap();
    assert!(result.diverged.is_none() && !frames.is_empty());
    frames
}

#[test]
fn aetherspouts_keeps_the_order_private_live_and_on_replay() {
    let mut a = attackers();
    let mut b = attackers();
    let find = |name| {
        a.state()
            .battlefield_seen()
            .find(|&id| {
                a.state()
                    .object(id)
                    .unwrap()
                    .card
                    .is_some_and(|c| c.index == named(name))
            })
            .unwrap()
    };
    let (bear, giant, ogre) = (find("Grizzly Bears"), find("Hill Giant"), find("Gray Ogre"));
    let arrange = |top| PlayerAction::Arrange {
        piles: vec![top, vec![ogre]],
    };
    let left = a.act(ME, arrange(vec![giant, bear])).unwrap();
    let right = b.act(ME, arrange(vec![bear, giant])).unwrap();
    assert_eq!(
        a.state().zones.list(ZoneLocation::Library(ME)).last(),
        Some(&giant)
    );
    assert_eq!(
        b.state().zones.list(ZoneLocation::Library(ME)).last(),
        Some(&bear)
    );
    for seat in [THEM, SPECTATOR] {
        assert_eq!(
            a.log.told(seat, 0, a.log.len()),
            b.log.told(seat, 0, b.log.len())
        );
        assert_eq!(to(&left, seat), to(&right, seat));
    }
    assert_eq!(a.snapshot(THEM), b.snapshot(THEM));
    assert_eq!(a.spectator_snapshot(), b.spectator_snapshot());
    assert_eq!(public_replay(&mut a), public_replay(&mut b));
}
