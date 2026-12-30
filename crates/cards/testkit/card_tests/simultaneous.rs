//! CR 101.4. The next player chooses before the first player's card moves.
use super::legends_kit::{self as lk, P0, P1};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::preset::{HouseRules, RULES_REVISION};

pub fn sacrifice(card: CardIndex) {
    for revision in [8, RULES_REVISION] {
        let board = [gray_ogre(), serra_angel()];
        let mut e = lk::game_at(revision, SEED, &board, &board, &[card], &[]);
        let a = on_battlefield(&e, P0, gray_ogre()).unwrap();
        let b = on_battlefield(&e, P1, serra_angel()).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Black, 3), (ManaColor::Green, 1)]);
        cast_with_floating(&mut e, P0, card);
        lk::go_on(&mut e);
        lk::choose(&mut e, &[a]);
        assert!(matches!(
            e.pending(),
            Pending::ChooseCards { player: P1, .. }
        ));
        assert_eq!(
            lk::zone_of(&e, a),
            if revision >= 9 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        lk::choose(&mut e, &[b]);
        assert_eq!(lk::zone_of(&e, a), Zone::Graveyard);
        assert_eq!(lk::zone_of(&e, b), Zone::Graveyard);
    }
}

/// "If you sacrificed a creature this way, you may return another permanent
/// card from your graveyard": the offer comes after every player has
/// sacrificed, leaves out the card just sacrificed, and is not made to a
/// caster who had nothing to sacrifice.
pub fn sacrifice_returns_another(card: CardIndex, to: Zone) {
    for revision in [8, RULES_REVISION] {
        for sacrifices in [true, false] {
            let mine: &[CardIndex] = if sacrifices { &[gray_ogre()] } else { &[] };
            let mut e = lk::game_at(
                revision,
                SEED,
                mine,
                &[gray_ogre(), serra_angel()],
                &[card, serra_angel()],
                &[],
            );
            let buried = lk::into_graveyard(&mut e, P0, serra_angel());
            let theirs = on_battlefield(&e, P1, serra_angel()).unwrap();
            lk::float(&mut e, P0, &[(ManaColor::Black, 3), (ManaColor::Green, 1)]);
            cast_with_floating(&mut e, P0, card);
            lk::go_on(&mut e);
            let own = on_battlefield(&e, P0, gray_ogre());
            if matches!(e.pending(), Pending::ChooseCards { player: P0, .. }) {
                lk::choose(&mut e, own.as_slice());
            }
            lk::choose(&mut e, &[theirs]);
            assert_eq!(lk::zone_of(&e, theirs), Zone::Graveyard);
            if let Some(own) = own {
                assert_eq!(lk::zone_of(&e, own), Zone::Graveyard);
                let Pending::ChooseCards {
                    player,
                    options,
                    min,
                    max,
                    ..
                } = e.pending()
                else {
                    panic!("rev {revision}: no card offered, got {:?}", e.pending());
                };
                assert_eq!((*player, *min, *max), (P0, 0, 1));
                assert_eq!(options, &[buried], "another permanent card");
                lk::choose(&mut e, &[buried]);
            }
            pass_until(&mut e, stack_is_empty);
            assert_eq!(
                lk::zone_of(&e, buried),
                if sacrifices { to } else { Zone::Graveyard },
                "rev {revision}, sacrificed: {sacrifices}"
            );
        }
    }
}

#[derive(Clone, Copy)]
pub enum Hand {
    Ghoul,
    Bolas,
    Swords,
    Liliana,
}

pub fn hand(card: CardIndex, action: Hand) {
    let both = matches!(action, Hand::Swords | Hand::Liliana);
    let spell = matches!(action, Hand::Swords | Hand::Ghoul);
    let discard = matches!(action, Hand::Liliana);
    let count = if matches!(action, Hand::Bolas | Hand::Swords) {
        2
    } else {
        1
    };
    let seats = if both { 2 } else { 3 };
    for revision in [8, RULES_REVISION] {
        let lands = [mountain(), island(), plains()];
        let mut me = lands.to_vec();
        let mut board = vec![gray_ogre()];
        if spell {
            me.push(card);
        } else {
            board.push(card);
        }
        let mut table = Duel::table(SEED, forest(), seats)
            .hand(0, &me)
            .battlefield(0, &board)
            .hand(1, &lands)
            .house_rules(HouseRules {
                rules_revision: revision,
                ..HouseRules::default()
            });
        if !both {
            table = table.hand(2, &lands);
        }
        let mut e = table.start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        if spell {
            lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
            cast_with_floating(&mut e, P0, card);
            lk::go_on(&mut e);
            if matches!(action, Hand::Ghoul) {
                let victim = on_battlefield(&e, P0, gray_ogre()).unwrap();
                lk::choose(&mut e, &[victim]);
            }
        } else {
            activate(&mut e, P0, card, u32::from(!discard));
        }
        lk::go_on(&mut e);
        let mut picked = Vec::new();
        for player in if both {
            [P0, P1]
        } else {
            [P1, PlayerId::new(2)]
        } {
            let Pending::ChooseCards {
                player: asked,
                options,
                min,
                max,
                ..
            } = e.pending()
            else {
                panic!("expected a hand choice, got {:?}", e.pending());
            };
            assert_eq!((*asked, *min, *max), (player, count, count));
            let ids = options[..usize::from(count)].to_vec();
            for &id in &picked {
                assert_eq!(
                    lk::zone_of(&e, id),
                    if revision >= 9 || discard {
                        Zone::Hand
                    } else {
                        Zone::Exile
                    }
                );
            }
            lk::choose(&mut e, &ids);
            picked.extend(ids);
        }
        for id in picked {
            assert_eq!(
                lk::zone_of(&e, id),
                if discard {
                    Zone::Graveyard
                } else {
                    Zone::Exile
                }
            );
        }
    }
}
