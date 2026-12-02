//! `crates/cards/sets/2001/src/apc/haunted_angel.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::{index, subtypes};

fn haunted_angel() -> CardIndex {
    card_index("437be0ad-2dd1-42c8-bf62-5af95228b2f8")
}

/// Haunted Angel ({2}{W} 3/3 Angel, Flying):
/// "When this creature dies, exile it and each other player creates a 3/3
/// black Angel creature token with flying."
#[test]
fn haunted_angel_exiles_itself_on_death_and_gives_each_other_player_a_black_angel() {
    let (p0, p1, p2) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[haunted_angel()])
        .hand(0, &[index::LIGHTNING_BOLT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    let angel = lk::obj(&e, p0, haunted_angel());
    assert!(keywords(&e, angel).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, angel), (3, 3));

    lk::float(&mut e, p0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, p0, index::LIGHTNING_BOLT, &[angel], &[]);

    // Haunted Angel is exiled, not left in its owner's graveyard.
    assert!(on_battlefield(&e, p0, haunted_angel()).is_none());
    assert!(in_graveyard(&e, p0, haunted_angel()).is_none());
    assert!(
        e.state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .iter()
            .any(|&id| {
                e.state()
                    .object(id)
                    .is_some_and(|o| o.card.is_some_and(|c| c.index == haunted_angel()))
            }),
        "Haunted Angel is exiled when its dies trigger resolves"
    );

    // P0 creates no token; each other player (P1 and P2) creates one 3/3 black Angel with flying.
    let tokens_for = |seat: PlayerId| -> Vec<ObjectId> {
        e.state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|&id| {
                e.state()
                    .object(id)
                    .is_some_and(|o| o.controller == seat && o.card.is_none())
            })
            .collect()
    };
    assert!(
        tokens_for(p0).is_empty(),
        "controller creates no Angel token"
    );
    for seat in [p1, p2] {
        let tokens = tokens_for(seat);
        assert_eq!(tokens.len(), 1, "each other player creates one Angel token");
        let tok = tokens[0];
        let chars = e.state().object(tok).unwrap().characteristics();
        assert_eq!((chars.power, chars.toughness), (Some(3), Some(3)));
        assert_eq!(chars.colors, ColorSet::of(Color::Black));
        assert!(chars.keywords.contains(KeywordSet::FLYING));
        assert!(chars.subtypes.contains(subtypes::creature::ANGEL));
    }
}
