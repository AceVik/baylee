//! An NPC knows only their own history with the current character. Never
//! interpolate an account handle, a chat message or a different hero's record.
use baylee_world_engine::World;
use baylee_world_protocol::{Character, Event, Words};

pub(super) fn greet(world: &World, hero: &Character, name: &str, id: u16) -> Event {
    let area = world.zone(hero.zone);
    let Some(profile) = area.profiles.iter().find(|p| p.id == id) else {
        return Event::Dialogue(id);
    };
    let past = world
        .quests()
        .iter()
        .rev()
        .find(|q| (q.from == id || q.to == id) && hero.completed.contains(&q.id));
    let greeting = if let Some(q) = past {
        Words {
            de: format!(
                "Willkommen zurück, {name}. Ich weiß noch, wie du mir bei „{}“ geholfen hast.",
                q.title.de
            ),
            en: format!(
                "Welcome back, {name}. I still remember your help with “{}”.",
                q.title.en
            ),
        }
    } else {
        Words {
            de: format!("{name}, du bist zurück! {}", profile.history.de),
            en: format!("{name}, you're back! {}", profile.history.en),
        }
    };
    Event::Reunion { id, greeting }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Appearance, Point};
    #[test]
    fn only_a_shared_quest_is_remembered() {
        let world = World::builtin().unwrap();
        let mut a = crate::progression::create(Appearance::default(), 0, Point::default()).unwrap();
        let first = &world.quests()[0];
        let Event::Reunion {
            greeting: before, ..
        } = greet(&world, &a, "Mara", first.from)
        else {
            panic!("missing profile")
        };
        a.completed.push(first.id);
        let Event::Reunion {
            greeting: after, ..
        } = greet(&world, &a, "Mara", first.from)
        else {
            unreachable!()
        };
        assert!(after.de.contains(&first.title.de));
        assert!(after.en.contains("Mara"));
        assert_ne!(before, after);
        let Event::Reunion {
            greeting: merchant, ..
        } = greet(&world, &a, "Mara", 3)
        else {
            unreachable!()
        };
        assert!(!merchant.de.contains(&first.title.de));
    }
}
