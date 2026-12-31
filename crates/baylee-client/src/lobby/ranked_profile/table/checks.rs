use super::{Book, Lang, Preview, RankArt, UiFonts, draw, face, palette};
use bevy::prelude::*;

#[test]
fn the_card_prints_the_figures_in_every_language() {
    use super::Phrase;
    for lang in Lang::ALL {
        let place = Phrase::PlayerCardPlace.fill(lang, &["14", "212"]);
        let record = Phrase::PlayerCardFigures.fill(lang, &["147", "87", "59"]);
        for number in ["14", "212"] {
            assert!(place.contains(number), "{lang:?} {place}");
        }
        for number in ["147", "87", "59"] {
            assert!(record.contains(number), "{lang:?} {record}");
        }
    }
}

#[test]
fn the_small_ink_clears_the_brightest_points_of_both_washes() {
    use super::draw::{DECK_WASH, PLAYER_WASH, lettering};
    let light = |color: Color| {
        let c = color.to_linear();
        0.2126_f32.mul_add(c.red, 0.7152_f32.mul_add(c.green, 0.0722 * c.blue))
    };
    let leagues = [
        "paper",
        "wood",
        "iron",
        "bronze",
        "silver",
        "gold",
        "platinum",
        "diamond",
        "master",
        "grandmaster",
        "champion",
    ];
    for player in leagues {
        let art = RankArt::frame(player, None, None).unwrap();
        let base = light(face::GROUND) * (1. - PLAYER_WASH) + light(art.metal()) * PLAYER_WASH;
        for ink in [lettering(art), face::MUTED, face::TAG, palette::DIALOG_INK] {
            assert!(
                (light(ink) + 0.05) / (base + 0.05) >= 4.5,
                "{player} {ink:?}"
            );
        }
        for deck in leagues {
            let mount = RankArt::deck_frame(deck, None, None).unwrap();
            let tile = base * (1. - DECK_WASH) + light(mount.gem()) * DECK_WASH;
            for ink in [lettering(mount), face::MUTED, palette::DIALOG_INK] {
                // White at the upper right is the maximum of the cover shader.
                let white = (0.037 + 0.061) / (1. + 0.085);
                assert!(
                    (light(ink) + 0.05) / (white + 0.05) >= 4.5,
                    "{deck} over white"
                );
                assert!(
                    (light(ink) + 0.05) / (tile + 0.05) >= 4.5,
                    "{player} {deck} {ink:?}"
                );
            }
        }
    }
}

#[test]
fn a_closed_or_pending_profile_adds_no_badges_or_figures() {
    let key = "Vale#beef";
    for closed in [false, true] {
        let mut book = Book::default();
        if closed {
            book.known.entry(key.into()).or_default().closed = true;
        }
        let mut card = Preview::person(key.into(), false);
        card.complete(&book, None, None);
        assert!(card.against.is_none() && card.streak.is_none());
        let mut world = World::new();
        let root = world.spawn_empty().id();
        draw::record(
            &mut world.commands(),
            root,
            &UiFonts::default(),
            Lang::En,
            1.,
            &card,
            Some(&book),
        );
        world.flush();
        assert_eq!(world.query::<&RankArt>().iter(&world).count(), 0);
        assert_eq!(world.query::<&Text>().iter(&world).count(), 0);
    }
    assert!(Preview::person(key.into(), true).key.is_none());
}

#[test]
fn two_columns_share_badge_baselines_and_player_guides() {
    use super::{Rating, Record, Track};
    use baylee_account::ranked::{League, PreviewSource, Rank};
    assert_eq!((face::LEFT, face::RIGHT), (20., 234.));
    for league in [League::Gold, League::Master, League::Champion] {
        let rating = Rating {
            rank: Rank {
                league,
                division: None,
                champion_place: None,
            },
            elo: 1750,
            placements: Some(10),
            record: Some([28, 12, 2]),
        };
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let card = Preview {
            record: Some(Record {
                player: Some(rating),
                deck: Some(rating),
                source: Some(PreviewSource::Recorded),
                ..default()
            }),
            ..default()
        };
        draw::record(
            &mut world.commands(),
            root,
            &UiFonts::default(),
            Lang::De,
            1.,
            &card,
            None,
        );
        world.flush();
        for (x, track) in [(20., Track::Player), (264., Track::Deck)] {
            assert!(
                world
                    .query::<(&Node, &RankArt)>()
                    .iter(&world)
                    .any(|(node, art)| node.left == px(x)
                        && node.top == px(96.)
                        && node.width == px(44.)
                        && Some(*art) == super::model::badge(rating.rank, track))
            );
            assert!(
                world
                    .query::<&Node>()
                    .iter(&world)
                    .any(|n| n.left == px(x + 51.) && n.top == px(96.))
            );
        }
        assert!(
            world
                .query::<&Node>()
                .iter(&world)
                .any(|n| n.left == px(20.) && n.width == px(214.) && n.top == px(165.))
        );
    }
}
