//! A rule about blocking also applies to a creature that entered later (CR 611.2c).
use super::legends_kit::{self as lk, P0, P1};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};

#[derive(Clone, Copy)]
pub enum Source {
    Loyalty,
    Activation,
    Monarch,
    Suspend,
    Metalcraft,
    Damage,
    Modal,
}

pub fn later(card: CardIndex, source: Source) {
    for revision in [8, RULES_REVISION] {
        let permanent = matches!(source, Source::Loyalty | Source::Activation);
        let mut board = vec![index::BONESPLITTER, index::MEMNITE, index::ORNITHOPTER];
        let mut hand = vec![index::RAGING_GOBLIN];
        if permanent {
            board.push(card);
        } else {
            hand.push(card);
        }
        let mut e = lk::game_at(
            revision,
            SEED,
            &board,
            &[index::GRIZZLY_BEARS],
            &hand,
            &[index::MEMNITE],
        );
        lk::float(&mut e, P0, &[(ManaColor::Blue, 8), (ManaColor::Red, 8)]);
        match source {
            Source::Activation => lk::use_ability(&mut e, P0, card, 1, &[], &[]),
            Source::Loyalty => {
                let walker = lk::obj(&e, P0, card);
                lk::set_counters(&mut e, walker, CounterKind::Loyalty, 8);
                lk::use_ability(&mut e, P0, card, 2, &[], &[]);
            }
            Source::Monarch => {
                lk::cast_at(&mut e, P0, card, &[], &[]);
                lk::next_main(&mut e, P0);
            }
            Source::Suspend => {
                let id = in_hand(&e, P0, card).unwrap();
                e.apply(P0, PlayerAction::Suspend { card: id }).unwrap();
                lk::set_counters(&mut e, id, CounterKind::Time, 1);
                pass_until(&mut e, |e| {
                    matches!(
                        e.pending(),
                        Pending::YesNo {
                            prompt: YesNoPrompt::CastWithoutPaying { .. },
                            ..
                        }
                    )
                });
                e.apply(P0, PlayerAction::YesNo(false)).unwrap();
                pass_until(&mut e, |e| {
                    e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
                });
            }
            Source::Metalcraft => lk::cast_at(&mut e, P0, card, &[], &[P1]),
            Source::Damage => lk::cast_at(&mut e, P0, card, &[], &[]),
            Source::Modal => lk::cast_modal(&mut e, P0, card, 2, 0, &[], &[]),
        }
        let cant_block = matches!(source, Source::Damage | Source::Metalcraft);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        if cant_block {
            assert!(keywords(&e, bear).contains(KeywordSet::CANT_BLOCK));
            let late = in_hand(&e, P1, index::MEMNITE).unwrap();
            e.dev_state_mut(P0)
                .unwrap()
                .move_object(
                    late,
                    ZoneLocation::Battlefield,
                    baylee_engine::zone::ZonePosition::Top,
                    baylee_engine::event::Cause::Effect,
                )
                .unwrap();
            e.refresh_offer();
            let attacker = lk::obj(&e, P0, index::ORNITHOPTER);
            assert!(lk::attackers_offered(&mut e).contains(&attacker));
            assert_eq!(
                keywords(&e, late).contains(KeywordSet::CANT_BLOCK),
                revision >= 9
            );
        } else {
            assert_eq!(
                keywords(&e, lk::obj(&e, P0, index::MEMNITE)).contains(KeywordSet::UNBLOCKABLE),
                revision >= 9 || !matches!(source, Source::Suspend)
            );
            lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
            lk::cast_at(&mut e, P0, index::RAGING_GOBLIN, &[], &[]);
            let late = lk::obj(&e, P0, index::RAGING_GOBLIN);
            let offer = lk::attack(&mut e, &[late]);
            assert_eq!(lk::may_block(&offer, bear, late), revision < 9);
        }
    }
}

pub fn two_myriads(card: CardIndex) {
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[card])
        .at_revision(RULES_REVISION)
        .start();
    keep_mulligans(&mut e);
    let source = lk::obj(&e, P0, card);
    assert!(lk::attackers_offered(&mut e).contains(&source));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(source, Defender::Player(P1))],
        },
    )
    .unwrap();
    assert_eq!(e.state().zones.list(ZoneLocation::Stack).len(), 2);
}
