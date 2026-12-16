use super::{
    Appearance, Gender, Key, People, UpdateEvent, app, bounds, client, hero, key, layout, press,
    show,
};
use bevy::prelude::*;

#[test]
fn origin_and_commander_text_follow_the_live_selection() {
    use baylee_client_core::{Lang, Phrase};
    use baylee_client_table::settings::ClientSettings;
    use baylee_world_protocol::decks::expedition;

    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "en".into();
    show(&mut game, UpdateEvent::Create);
    let origins = [
        (People::Human, Phrase::OriginHuman, Phrase::StoryHuman),
        (People::Catfolk, Phrase::OriginCatfolk, Phrase::StoryCatfolk),
        (People::Elf, Phrase::OriginElf, Phrase::StoryElf),
        (People::Dwarf, Phrase::OriginDwarf, Phrase::StoryDwarf),
        (People::Foxfolk, Phrase::OriginFoxfolk, Phrase::StoryFoxfolk),
        (
            People::Riverfolk,
            Phrase::OriginRiverfolk,
            Phrase::StoryRiverfolk,
        ),
        (People::Vampire, Phrase::OriginVampire, Phrase::StoryVampire),
    ];
    for (index, people) in (0u8..).zip(People::PLAYABLE) {
        press(&mut game, "people", index);
        let world = game.world_mut();
        let mut labels = world.query::<&Text>();
        for (origin, place, story) in origins {
            for value in [place, story] {
                assert_eq!(
                    labels
                        .iter(world)
                        .any(|line| line.0 == value.text(Lang::En)),
                    origin == people
                );
            }
        }
    }
    for slot in 0..3 {
        let leader = expedition::CARDS[usize::from(expedition::commander(slot).unwrap())];
        let world = game.world_mut();
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .any(|line| line.0 == leader)
        );
        press(&mut game, "deck-after", 0);
    }
    assert!(client(&game).outbox.is_empty());
}

#[test]
fn cosmetic_roll_and_reset_leave_the_identity_and_deck_alone() {
    let mut game = app();
    show(&mut game, UpdateEvent::Create);
    press(&mut game, "hero-name", 0);
    key(&mut game, Key::Character("Mira".into()));
    press(&mut game, "deck-after", 0);
    for gender in [Gender::Masculine, Gender::Feminine] {
        for (index, people) in (0u8..).zip(People::PLAYABLE) {
            press(&mut game, "people", index);
            press(&mut game, "look-random", 0);
            let proposal = client(&game).appearance;
            assert!(proposal.valid_player());
            assert_eq!(proposal.people, people);
            assert_eq!(proposal.gender, gender);
            assert!(proposal.age >= Appearance::MIN_AGE);
            press(&mut game, "look-reset", 0);
            assert_eq!(
                client(&game).appearance,
                Appearance {
                    people,
                    gender,
                    ..default()
                }
            );
            assert_eq!(client(&game).name, "Mira");
            assert_eq!(client(&game).starter, 1);
        }
        press(&mut game, "gender", 1);
    }
    assert!(client(&game).outbox.is_empty());
}

#[test]
fn a_clear_stage_separates_mirrored_sides_on_both_screens() {
    use baylee_client_kit::Role;
    for size in [UVec2::new(1280, 720), UVec2::new(3840, 2160)] {
        let mut game = layout(size);
        for event in [UpdateEvent::Create, UpdateEvent::Roster(vec![hero("Hera")])] {
            show(&mut game, event);
            game.update();
            game.update();
            let screen = size.as_vec2();
            let world = game.world_mut();
            let mut sides = world
                .query::<(Entity, &Role)>()
                .iter(world)
                .filter(|&(_, role)| *role == Role::Panel)
                .map(|(entity, _)| bounds(world, entity))
                .filter(|rect| rect.height() > screen.y * 0.45)
                .collect::<Vec<_>>();
            sides.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
            let [left, right] = sides.as_slice() else {
                panic!("{sides:?}")
            };
            assert!((left.min.y - right.min.y).abs() <= 1.);
            assert!((left.height() - right.height()).abs() <= 1.);
            assert!((left.width() - right.width()).abs() <= 1.);
            assert!((left.min.x + right.max.x - screen.x).abs() <= 1.);
            assert!(left.max.x < screen.x * 0.34 && right.min.x > screen.x * 0.66);
        }
    }
}
