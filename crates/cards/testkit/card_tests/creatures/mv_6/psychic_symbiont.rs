use super::*;
use baylee_core::preset::RULES_REVISION;
use legends_kit::{self as lk, P0, P1};

#[test]
fn targeted_opponent_discards_before_the_draw() {
    let card = card_index("34439fb2-0272-4624-aa4c-9ea439b60489");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[card], &[island(), forest()]);
        lk::float(&mut e, P0, &[(ManaColor::Black, 5), (ManaColor::Blue, 1)]);
        lk::cast_until_asked(&mut e, P0, card);
        match e.pending() {
            Pending::ChoosePlayer { .. } => lk::aim_player(&mut e, P1),
            Pending::ChooseTargets { .. } => lk::aim(&mut e, &[], &[P1]),
            _ => {}
        }
        let (who, options) = lk::card_choice(&mut e);
        assert_eq!(who, P1);
        assert_eq!(lk::cards_in_hand(&e, P0), usize::from(revision < 9));
        lk::choose(&mut e, &options[..1]);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P0), 1);
    }
}
