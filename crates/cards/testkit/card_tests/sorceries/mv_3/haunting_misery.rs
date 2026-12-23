//! `cards/sorceries/mv_3/haunting_misery.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn haunting_misery() -> CardIndex {
    card_index("8db6651b-c368-46fd-b9c2-69a4d6562246")
}

/// Player 0 with the spell in hand, three black mana, and a Grizzly Bears, a
/// Hill Giant, a Gray Ogre and a Forest in the graveyard.
fn table(revision: u16) -> (Engine<RegistryLookup>, Vec<ObjectId>, ObjectId) {
    let creatures = [index::GRIZZLY_BEARS, index::HILL_GIANT, gray_ogre()];
    let mut hand = vec![haunting_misery(), forest()];
    hand.extend(creatures);
    let mut e = lk::game_at(revision, SEED, &[], &[index::HILL_GIANT], &hand, &[]);
    let dead = creatures
        .iter()
        .map(|c| hand_to_graveyard(&mut e, lk::P0, *c))
        .collect();
    let land = hand_to_graveyard(&mut e, lk::P0, forest());
    e.refresh_offer();
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    (e, dead, land)
}

/// "As an additional cost to cast this spell, exile X creature cards from your
/// graveyard. Haunting Misery deals X damage to target player or
/// planeswalker." X is announced, that many creature cards (never the land)
/// are exiled before the spell resolves, and the target takes X.
#[test]
fn haunting_misery_deals_as_much_as_it_exiles() {
    for x in [0_usize, 2, 3] {
        let (mut e, dead, land) = table(RULES_REVISION);
        let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
        cast_with_floating(&mut e, lk::P0, haunting_misery());
        let mut announced = false;
        for _ in 0..8 {
            match e.pending().clone() {
                Pending::ChooseNumber { min, max, .. } => {
                    assert_eq!((min, max), (0, 3), "as many as there are");
                    announced = true;
                    e.apply(
                        lk::P0,
                        PlayerAction::ChooseNumber(u32::try_from(x).unwrap()),
                    )
                    .unwrap();
                }
                Pending::ChooseTargets { options, .. } => {
                    assert!(!options.contains(&giant), "no creature is a target");
                    lk::aim(&mut e, &[], &[lk::P1]);
                }
                Pending::ChooseCards {
                    options, min, max, ..
                } => {
                    assert!(!options.contains(&land), "creature cards only");
                    let take: Vec<ObjectId> = dead[..x]
                        .iter()
                        .copied()
                        .filter(|c| options.contains(c))
                        .take(usize::from(max))
                        .collect();
                    assert!(take.len() >= usize::from(min));
                    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: take })
                        .unwrap();
                }
                _ => break,
            }
        }
        assert!(announced, "X is announced");
        assert!(on_stack(&e, haunting_misery()).is_some());
        assert!(
            dead[..x].iter().all(|c| lk::zone_of(&e, *c) == Zone::Exile),
            "a cost, paid before it resolves"
        );
        lk::settle(&mut e);
        assert!(
            dead[x..]
                .iter()
                .all(|c| lk::zone_of(&e, *c) == Zone::Graveyard)
        );
        assert_eq!(lk::zone_of(&e, land), Zone::Graveyard);
        let hurt = 20 - i32::try_from(x).unwrap();
        assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (20, hurt));
    }
}

/// Below revision 6 X was always one.
#[test]
fn haunting_misery_exiled_one_card_before() {
    let (mut e, dead, _) = table(5);
    cast_with_floating(&mut e, lk::P0, haunting_misery());
    lk::aim(&mut e, &[], &[lk::P1]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![dead[0]],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19);
}
