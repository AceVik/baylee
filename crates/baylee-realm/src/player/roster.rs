//! A single authenticated link moves from selection to play exactly once.
//! While the editor is open the previous session has already been withdrawn.
//! The single writer cannot change one of these snapshots behind the editor.
use super::{Identity, Realm, ResultOf, progression};
use baylee_realm_store::Error;
use baylee_world_protocol::{
    Character, Command, Event, HERO_LIMIT, Hero, Notice, Point, ZONE_LIMIT, Zone, valid_name,
};
use tokio::time::Instant;
use uuid::Uuid;

pub(crate) struct Editor {
    pub(super) identity: Identity,
    characters: Vec<Character>,
}

impl Identity {
    pub(crate) fn character_name<'a>(&'a self, c: &'a Character) -> &'a str {
        if c.name.is_empty() {
            &self.name
        } else {
            &c.name
        }
    }

    // Historical snapshots have no name. Leave their serialized state alone.
    // Some legal gateway names start with digits or contain underscores.
    // Never let an account rename hide a different, explicitly named hero.
    fn legacy_name(&mut self, characters: &[Character]) {
        let taken = |name: &str| {
            let key = name.to_lowercase();
            characters.iter().any(|c| c.name.to_lowercase() == key)
        };
        if !valid_name(&self.name) || taken(&self.name) {
            for n in 1..=HERO_LIMIT + 1 {
                let name = format!("Hero {n}");
                if !taken(&name) {
                    self.name = name;
                    break;
                }
            }
        }
    }
}

impl Editor {
    fn project(&self) -> Event {
        if self.characters.is_empty() {
            return Event::Create;
        }
        Event::Roster(
            self.characters
                .iter()
                .map(|c| Hero {
                    id: c.id,
                    name: self.identity.character_name(c).to_owned(),
                    appearance: c.appearance,
                    starter: c.starter,
                    zone: c.zone,
                })
                .collect(),
        )
    }

    fn create(&self, command: Command, spawn: Point) -> Result<Character, Notice> {
        if self.characters.len() >= HERO_LIMIT {
            return Err(Notice::Unavailable);
        }
        let (name, appearance, starter) = match command {
            Command::CreateNamed {
                name,
                appearance,
                starter,
            } if valid_name(&name) => (name, appearance, starter),
            _ => return Err(Notice::Unavailable),
        };
        let key = name.to_lowercase();
        if self
            .characters
            .iter()
            .any(|c| self.identity.character_name(c).to_lowercase() == key)
        {
            return Err(Notice::Owned);
        }
        let mut c = progression::create(appearance, starter, spawn)?;
        c.name = name;
        Ok(c)
    }

    fn select(&self, id: Uuid) -> Result<&Character, Notice> {
        // Never look up a request's raw public ID among other players.
        self.characters
            .iter()
            .find(|c| c.id == id)
            .ok_or(Notice::Unavailable)
    }
}

impl Realm<'_> {
    pub(super) async fn choose_hero(
        &mut self,
        session: Uuid,
        mut identity: Identity,
        now: Instant,
    ) -> Result<(), Error> {
        if let Some((&encounter, _)) = self
            .pending
            .iter()
            .find(|(_, r)| r.owners.contains(&identity.owner))
        {
            // A reconnect during a duel must follow its exact frozen character.
            let c = self
                .db
                .reserved(&identity.owner, encounter)
                .await?
                .ok_or(Error::Corrupt)?;
            if self.full(c.zone) {
                return Err(Error::Capacity);
            }
            if c.name.is_empty() {
                let roster = self.db.roster(&identity.owner).await?;
                identity.legacy_name(&roster);
            }
            return self.enter(session, identity, c, now).await;
        }
        if self.editors.len() >= ZONE_LIMIT {
            return Err(Error::Capacity);
        }
        let characters = self.db.roster(&identity.owner).await?;
        identity.legacy_name(&characters);
        let editor = Editor {
            identity,
            characters,
        };
        self.send(session, editor.project());
        self.editors.insert(session, editor);
        Ok(())
    }

    pub(super) async fn select_hero(
        &mut self,
        session: Uuid,
        command: Command,
        now: Instant,
    ) -> ResultOf<()> {
        let editor = self.editors.get(&session).ok_or(Notice::Unavailable)?;
        let c = if let Command::Select(id) = command {
            let c = editor.select(id)?;
            if self.full(c.zone) || self.session_for(c.id).is_some() {
                return Err(Notice::Unavailable.into());
            }
            c.clone()
        } else {
            if self.full(Zone::Town) {
                return Err(Notice::Unavailable.into());
            }
            let c = editor.create(command, self.world.zone(Zone::Town).spawn)?;
            self.db.save(&editor.identity.owner, &c).await?;
            c
        };
        let editor = self.editors.remove(&session).ok_or(Notice::Unavailable)?;
        self.enter(session, editor.identity, c, now).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::Appearance;

    fn editor(name: &str, characters: Vec<Character>) -> Editor {
        let mut identity = Identity {
            owner: "a".repeat(64),
            name: name.to_owned(),
        };
        identity.legacy_name(&characters);
        Editor {
            identity,
            characters,
        }
    }

    fn named(name: &str) -> Command {
        Command::CreateNamed {
            name: name.to_owned(),
            appearance: Appearance::default(),
            starter: 1,
        }
    }

    #[test]
    fn npc_only_bodies_cannot_enter_through_direct_commands() {
        use baylee_world_protocol::People;
        let e = editor("Guest", vec![]);
        for people in People::ALL {
            let command = Command::CreateNamed {
                name: "Mara".into(),
                appearance: Appearance {
                    people,
                    ..Default::default()
                },
                starter: 1,
            };
            let result = e.create(command, Point::default());
            if people == People::Stoneborn {
                assert_eq!(result, Err(Notice::Unavailable));
            } else {
                assert_eq!(result.unwrap().appearance.people, people);
            }
        }
    }

    #[test]
    fn creation_and_selection_are_limited_to_the_links_private_roster() {
        let mut e = editor("Guest_004", vec![]);
        let spawn = Point::default();
        let legacy = Command::Create {
            appearance: Appearance::default(),
            starter: 0,
        };
        assert!(matches!(e.project(), Event::Create));
        assert_eq!(e.create(legacy.clone(), spawn), Err(Notice::Unavailable));
        for name in ["", " ", "A", " Kai ", "Bad#42"] {
            assert_eq!(e.create(named(name), spawn), Err(Notice::Unavailable));
        }
        assert_eq!(e.create(named("Mara"), spawn).unwrap().name, "Mara");
        // Previously stored characters without a name must remain selectable.
        let first = progression::create(Appearance::default(), 0, spawn).unwrap();
        assert!(first.name.is_empty());
        assert!(valid_name(e.identity.character_name(&first)));
        e.characters.push(first.clone());
        assert_eq!(e.select(first.id), Ok(&first));
        assert!(matches!(e.project(), Event::Roster(heroes) if heroes[0].name == "Hero 1"));
        assert_eq!(e.create(legacy, spawn), Err(Notice::Unavailable));
        assert_eq!(e.create(named("Hero 1"), spawn), Err(Notice::Owned));
        let mine = e.create(named("Lyra"), spawn).unwrap();
        let other = e.create(named("Lyra"), spawn).unwrap();
        e.characters.push(mine.clone());
        assert_eq!(e.create(named("LYRA"), spawn), Err(Notice::Owned));
        assert_eq!(e.select(other.id), Err(Notice::Unavailable));
        assert_eq!(e.select(mine.id), Ok(&mine));
        for n in e.characters.len()..HERO_LIMIT {
            let c = e.create(named(&format!("Traveler {n}")), spawn).unwrap();
            e.characters.push(c);
        }
        assert_eq!(e.create(named("Extra"), spawn), Err(Notice::Unavailable));
        assert!(e.project().valid());
    }

    #[test]
    fn an_account_rename_cannot_shadow_an_existing_hero_or_rewrite_an_old_snapshot() {
        let old = progression::create(Appearance::default(), 0, Point::default()).unwrap();
        let named = editor("Handle", vec![])
            .create(named("Ada"), Point::default())
            .unwrap();
        let e = editor("ADA", vec![old.clone(), named]);
        let Event::Roster(heroes) = e.project() else {
            panic!("expected a roster")
        };
        assert_eq!(heroes[1].name, "Ada");
        assert_ne!(heroes[0].name.to_lowercase(), "ada");
        assert!(e.project().valid());
        assert_eq!(e.select(old.id), Ok(&old));
        assert!(old.name.is_empty());
    }
}
