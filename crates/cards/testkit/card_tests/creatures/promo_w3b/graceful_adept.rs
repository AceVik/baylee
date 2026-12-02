//! `crates/cards/sets/2004/src/chk/graceful_adept.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn graceful_adept() -> CardIndex {
    card_index("684b2026-1589-4f59-bd72-5795fae44c1c")
}

/// Graceful Adept ({2}{U} 1/3 Human Wizard):
/// "You have no maximum hand size."
#[test]
fn graceful_adept_removes_cleanup_discard_for_its_controller_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let nine_cards = [
        island(),
        island(),
        island(),
        island(),
        island(),
        island(),
        island(),
        island(),
        island(),
    ];

    for adept in [false, true] {
        let mut builder = Duel::new(SEED + u64::from(adept), island()).hand(0, &nine_cards);
        if adept {
            builder = builder.battlefield(0, &[graceful_adept()]);
        }
        let mut e = builder.start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, p0);

        let mut asked = None;
        for _ in 0..400 {
            match e.pending().clone() {
                Pending::DiscardChoice { player, count } if player == p0 => {
                    asked = Some((count, hand_size(&e, p0)));
                    break;
                }
                Pending::Priority { player, .. } => {
                    e.apply(player, PlayerAction::PassPriority).unwrap();
                }
                Pending::ChooseAttackers { player, .. } => {
                    e.apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                        .unwrap();
                }
                _ => break,
            }
            if e.state().turn.active != p0 {
                break;
            }
        }

        if adept {
            assert_eq!(asked, None, "no cleanup discard with Graceful Adept");
            assert!(hand_size(&e, p0) > 7);
        } else {
            let (count, at_cleanup) = asked.expect("control must discard down to 7");
            assert_eq!(usize::from(count), at_cleanup - 7);
        }
    }

    // Opponent still discards down to 7 on their cleanup even while P0 controls Graceful Adept.
    let mut e = Duel::new(SEED + 2, island())
        .battlefield(0, &[graceful_adept()])
        .hand(1, &nine_cards)
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, p1);
    let mut p1_asked = None;
    for _ in 0..400 {
        match e.pending().clone() {
            Pending::DiscardChoice { player, count } if player == p1 => {
                p1_asked = Some(count);
                break;
            }
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                e.apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            _ => break,
        }
        if e.state().turn.active != p1 {
            break;
        }
    }
    assert!(
        p1_asked.is_some_and(|c| c >= 2),
        "Graceful Adept applies only to its controller"
    );
}
