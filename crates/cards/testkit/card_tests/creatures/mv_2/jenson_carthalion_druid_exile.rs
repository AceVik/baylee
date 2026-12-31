#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn scry_and_make_the_angel_even_if_the_five_colour_spell_is_countered() {
    use baylee_engine::choice::CastModeKind;
    for (revision, card) in [
        (8, index::FUSION_ELEMENTAL),
        (RULES_REVISION, index::FUSION_ELEMENTAL),
        (8, index::ESIKA_GOD_OF_THE_TREE),
        (RULES_REVISION, index::ESIKA_GOD_OF_THE_TREE),
    ] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::JENSON_CARTHALION_DRUID_EXILE],
            &[],
            &[card],
            &[counterspell()],
        );
        let spell = in_hand(&e, P0, card).unwrap();
        lk::float(&mut e, P0, &ManaColor::ALL.map(|c| (c, 2)));
        cast_with_floating(&mut e, P0, card);
        if card == index::ESIKA_GOD_OF_THE_TREE {
            let bridge = choose_cast_kind(&e, CastModeKind::Face(1));
            e.apply(P0, PlayerAction::ChooseMode(bridge)).unwrap();
        }
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
        cast_with_floating(&mut e, P1, counterspell());
        lk::aim(&mut e, &[spell], &[]);
        lk::go_on(&mut e);
        assert_eq!(lk::zone_of(&e, spell), Zone::Graveyard);
        let Pending::Arrange {
            player: P0, cards, ..
        } = e.pending()
        else {
            panic!("expected scry, got {:?}", e.pending())
        };
        assert_eq!(cards.len(), 1);
        e.apply(
            P0,
            PlayerAction::Arrange {
                piles: vec![cards.clone(), vec![]],
            },
        )
        .unwrap();
        lk::settle(&mut e);
        // The Prismatic Bridge is all colours, Esika in the graveyard only green.
        assert_eq!(
            tokens_of(&e, P0).len(),
            usize::from(revision >= 9 || card == index::FUSION_ELEMENTAL)
        );
    }
}
