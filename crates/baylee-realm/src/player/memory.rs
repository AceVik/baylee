//! An NPC knows only their own history with the current character. Never
//! interpolate an account handle, a chat message or a different hero's record.
use baylee_world_engine::World;
use baylee_world_protocol::{Character, Event, NpcRole, Words};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum Meeting {
    First,
    Return,
    Handover,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
enum Moment {
    Offer,
    InProgress,
    AwaitingDelivery,
    Thankful,
    ThankfulWithOffer,
    Challenge,
    Trade,
    Social,
}

/// This allowlist is the entire model input. The private story, inventory,
/// account, identity, chat and previous lines never enter a writing task.
#[derive(Serialize)]
pub(crate) struct Context {
    speaker: Words,
    role: NpcRole,
    personality: Option<Words>,
    history: Option<Words>,
    meeting: Meeting,
    moment: Moment,
    current: Option<Words>,
    remembered: Option<Words>,
    variation: u8,
}

impl Context {
    pub(crate) fn new(
        world: &World,
        hero: &Character,
        id: u16,
        meeting: Meeting,
        variation: u8,
    ) -> Option<Self> {
        let (zone, npc) = world.npc(id)?;
        let bio = world.zone(zone).profiles.iter().find(|p| p.id == id);
        let current = crate::progression::quest(world, hero).filter(|q| q.from == id || q.to == id);
        let offer = current.is_some_and(|q| q.from == id && hero.active.is_none());
        let moment = if meeting == Meeting::Handover {
            if offer {
                Moment::ThankfulWithOffer
            } else {
                Moment::Thankful
            }
        } else if offer {
            Moment::Offer
        } else if let Some(q) = current.filter(|q| hero.active == Some(q.id)) {
            if q.to == id && (!q.win || hero.won) {
                Moment::AwaitingDelivery
            } else {
                Moment::InProgress
            }
        } else {
            match npc.role {
                NpcRole::Enemy => Moment::Challenge,
                NpcRole::Merchant => Moment::Trade,
                _ => Moment::Social,
            }
        };
        let remembered = world
            .quests()
            .iter()
            .rev()
            .find(|q| (q.from == id || q.to == id) && hero.completed.contains(&q.id));
        Some(Self {
            speaker: npc.name.clone(),
            role: npc.role,
            personality: bio.map(|p| p.personality.clone()),
            history: bio.map(|p| p.history.clone()),
            meeting,
            moment,
            current: current
                .filter(|q| !baylee_world_protocol::TALE_IDS.contains(&q.id))
                .map(|q| q.title.clone()),
            remembered: remembered.map(|q| q.title.clone()),
            variation,
        })
    }

    pub(crate) fn opening(&self, id: u16) -> Event {
        if self.meeting == Meeting::Handover {
            return Event::Greeting {
                id,
                greeting: self.line(),
            };
        }
        if self.meeting == Meeting::First && self.moment != Moment::AwaitingDelivery {
            return Event::Dialogue(id);
        }
        Event::Reunion {
            id,
            greeting: self.line(),
        }
    }

    fn line(&self) -> Words {
        let take = self.variation % 3;
        if take == 0
            && let Some(title) = &self.remembered
            && matches!(self.moment, Moment::Offer | Moment::Social | Moment::Trade)
        {
            return Words {
                de: format!(
                    "Abenteurer! Wenn ich an „{}“ denke, muss ich immer noch lächeln.",
                    title.de
                ),
                en: format!("Adventurer! I still smile when I think of “{}”.", title.en),
            };
        }
        if take == 1
            && matches!(
                self.moment,
                Moment::Social | Moment::Trade | Moment::Challenge
            )
            && let Some(history) = &self.history
        {
            return history.clone();
        }
        self.authored(take)
    }

    fn authored(&self, take: u8) -> Words {
        let (de, en) = match (self.moment, take) {
            (Moment::ThankfulWithOffer, 0) => (
                "Was für eine Erleichterung! Bleib noch einen Moment. Da wäre noch etwas.",
                "What a relief! Stay a moment. There’s something else.",
            ),
            (Moment::ThankfulWithOffer, 1) => (
                "Danke, Abenteurer. Darf ich dich noch um einen Gefallen bitten?",
                "Thank you, adventurer. Could I ask one more favour?",
            ),
            (Moment::ThankfulWithOffer, _) => (
                "Jetzt kann ich wieder durchatmen. Hör dir das hier an.",
                "I can breathe again. Listen to this.",
            ),
            (Moment::Thankful, _) => (
                "Du hast Wort gehalten, Abenteurer. Das vergesse ich dir nicht.",
                "You kept your word, adventurer. I won’t forget that.",
            ),
            (Moment::AwaitingDelivery, 0) => (
                "Endlich! Ich habe schon die Schritte vor der Tür gezählt.",
                "At last! I’ve been counting every footstep outside.",
            ),
            (Moment::AwaitingDelivery, 1) => (
                "Du bist wohlauf! Mir fällt ein Stein vom Herzen.",
                "You’re safe! That’s a weight off my mind.",
            ),
            (Moment::AwaitingDelivery, _) => (
                "Sag schon, Abenteurer. Wie ist es dir ergangen?",
                "Tell me, adventurer. How did you fare?",
            ),
            (Moment::Offer, 0) => (
                "Gerade an dich habe ich gedacht, Abenteurer.",
                "I was just thinking of you, adventurer.",
            ),
            (Moment::Offer, 1) => (
                "Gut, dass du da bist. Mir lässt etwas keine Ruhe.",
                "I’m glad you’re here. Something’s been troubling me.",
            ),
            (Moment::Offer, _) => (
                "Du kennst die Wege. Kann ich auf dich zählen?",
                "You know the roads. Can I count on you?",
            ),
            (Moment::InProgress, 0) => (
                "Du bist noch unterwegs? Lass dich bloß nicht hetzen.",
                "Still on the road? Don’t let anyone rush you.",
            ),
            (Moment::InProgress, 1) => (
                "Ich gehe den Weg in Gedanken immer wieder mit dir.",
                "I keep tracing your route in my mind.",
            ),
            (Moment::InProgress, _) => (
                "Komm heil zurück, Abenteurer. Versprich es mir.",
                "Come back safe, adventurer. Promise me.",
            ),
            (Moment::Trade, 0) => (
                "Ha! Den Blick kenne ich. Was hat es dir angetan?",
                "Ha! I know that look. What caught your eye?",
            ),
            (Moment::Trade, 1) => (
                "Psst, Abenteurer. Für gute Kundschaft nehme ich mir Zeit.",
                "Psst, adventurer. I always make time for a good customer.",
            ),
            (Moment::Trade, _) => (
                "Zwischen all dem Glanz versteckt sich manches gute Stück.",
                "There are real treasures hiding among the trinkets.",
            ),
            (Moment::Challenge, 0) => (
                "Ich kenne deine Schritte, Abenteurer.",
                "I know your footsteps, adventurer.",
            ),
            (Moment::Challenge, 1) => (
                "So ruhig heute. Was führst du im Schilde?",
                "Awfully quiet today. What are you up to?",
            ),
            (Moment::Challenge, _) => (
                "Wieder hier? Diesmal passe ich besser auf.",
                "Back again? I’ll watch you more closely this time.",
            ),
            (Moment::Social, 0) => (
                "Willkommen zurück, Abenteurer! Was erzählen die Leute?",
                "Welcome back, adventurer! What news have you heard?",
            ),
            (Moment::Social, 1) => (
                "Wo hast du bloß gesteckt? Ich hab dich schon vermisst.",
                "Where have you been? I’ve missed having you around.",
            ),
            (Moment::Social, _) => (
                "Ach, du bist es! Hast du einen Augenblick?",
                "Oh, it’s you! Have you got a moment?",
            ),
        };
        Words {
            de: de.into(),
            en: en.into(),
        }
    }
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
        a.name = "PrivateHero".into();
        let greet = |hero: &Character, id| {
            Context::new(&world, hero, id, Meeting::Return, 0)
                .unwrap()
                .line()
        };
        let before = greet(&a, first.from);
        a.completed.push(first.id);
        let after = greet(&a, first.from);
        assert!(after.de.contains(&first.title.de));
        assert!(after.en.contains("Adventurer"));
        assert!(!after.en.contains(&a.name));
        assert_ne!(before, after);
        let merchant = greet(&a, 3);
        assert!(!merchant.de.contains(&first.title.de));
    }
}
