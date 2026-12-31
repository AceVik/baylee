use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_kicked_copies_share_one_food() {
    let card = card_index("007d08e8-4db2-47d1-ba39-8bb8efa491a1");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEREGRIN_TOOK],
            &[index::GRIZZLY_BEARS, index::HILL_GIANT],
            &[card],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Blue, 7), (ManaColor::Black, 2)]);
        cast_with_floating(&mut e, P0, card);
        let Pending::ChooseCastMode { options, .. } = e.pending() else {
            panic!("expected kicker")
        };
        let slot = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Kicked))
            .unwrap();
        e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
        lk::aim_player(&mut e, P1);
        lk::settle(&mut e);
        assert_eq!(lk::foods(&e, P0), food);
        assert_eq!(tokens_of(&e, P0).len(), food + 2);
    }
}
