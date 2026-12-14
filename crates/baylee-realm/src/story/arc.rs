//! Both routes start at the last authored handover. The realm chooses every
//! objective and adds the actual speaker's localized name to each instruction.
use baylee_world_engine::{Profile, World};
use baylee_world_protocol::{Character, NpcRole, Quest, TALE_GOLD, TALE_IDS, Words, valid_chat};
use serde::{Deserialize, Serialize};

const CAST_LIMIT: usize = 6;

pub(super) struct Cast {
    ids: Vec<u16>,
    familiar: usize,
    song: bool,
}

// Only this deliberately small type can be sent to a writing model.
#[derive(Serialize)]
pub(super) struct Facts {
    start: u16,
    speakers: Vec<Speaker>,
    completed: usize,
    gold: u32,
}

#[derive(Serialize)]
struct Speaker {
    id: u16,
    met: bool,
    personality: Option<Words>,
    history: Option<Words>,
}

impl Facts {
    pub(super) fn ids(&self) -> Vec<u16> {
        self.speakers.iter().map(|speaker| speaker.id).collect()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Draft {
    steps: [Step; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    to: u16,
    title: Words,
    description: Words,
}

fn profile(world: &World, id: u16) -> Option<&Profile> {
    let (zone, _) = world.npc(id)?;
    world.zone(zone).profiles.iter().find(|row| row.id == id)
}

pub(super) fn plain(words: &Words, limit: usize) -> bool {
    words.valid(limit)
        && [&words.de, &words.en].into_iter().all(|text| {
            valid_chat(text)
                && text.chars().any(char::is_alphabetic)
                && text
                    .chars()
                    .all(|ch| ch.is_alphanumeric() || " .,!?-–—'’„“”\"…".contains(ch))
        })
}

impl Cast {
    pub(super) fn new(world: &World, c: &Character) -> Option<Self> {
        let start = world.quests().last()?.to;
        // Prefer familiar faces in first-contact order. Stable content IDs
        // fill any remaining roles, including on saves before met was tracked.
        let mut ids = vec![start];
        let speakers = world
            .regions()
            .iter()
            .flat_map(|&zone| world.zone(zone).npcs.iter().map(|npc| npc.id));
        for id in c.met.iter().copied().chain(speakers) {
            if !ids.contains(&id)
                && world
                    .npc(id)
                    .is_some_and(|(_, npc)| npc.role != NpcRole::Enemy)
            {
                ids.push(id);
                if ids.len() == CAST_LIMIT {
                    break;
                }
            }
        }
        if ids.len() < 2 {
            return None;
        }
        let seed = c.met.iter().chain(&c.completed).fold(c.gold, |n, &id| {
            n.wrapping_mul(31).wrapping_add(u32::from(id))
        });
        // Keep at least one remembered face on the route when possible.
        let familiar = ids[1..].iter().take_while(|id| c.met.contains(id)).count();
        let rotate = if familiar > 0 {
            familiar
        } else {
            ids.len() - 1
        };
        ids[1..=rotate].rotate_left(seed as usize % rotate);
        Some(Self {
            ids,
            familiar,
            song: seed.is_multiple_of(2),
        })
    }

    // Whitelist facts field by field. In particular neither Character nor
    // any player-entered text is serializable through this interface.
    pub(super) fn facts(&self, world: &World, c: &Character) -> Facts {
        let speakers = self
            .ids
            .iter()
            .map(|&id| {
                let bio = profile(world, id);
                Speaker {
                    id,
                    met: c.met.contains(&id),
                    personality: bio.map(|p| p.personality.clone()),
                    history: bio.map(|p| p.history.clone()),
                }
            })
            .collect();
        Facts {
            start: self.ids[0],
            speakers,
            completed: c.completed.len(),
            gold: c.gold,
        }
    }

    pub(super) fn approve(&self, world: &World, draft: Draft) -> Option<Vec<Quest>> {
        if self.familiar > 0
            && !draft
                .steps
                .iter()
                .any(|step| self.ids[1..=self.familiar].contains(&step.to))
        {
            return None;
        }
        for (i, step) in draft.steps.iter().enumerate() {
            if !self.ids.contains(&step.to)
                || !plain(&step.title, 64)
                || !plain(&step.description, 216)
                || draft.steps[..i].iter().any(|other| {
                    other.title == step.title || (self.ids.len() >= 3 && other.to == step.to)
                })
            {
                return None;
            }
        }
        self.assemble(world, draft.steps)
    }

    fn assemble(&self, world: &World, steps: [Step; 3]) -> Option<Vec<Quest>> {
        let mut from = self.ids[0];
        let mut quests = Vec::with_capacity(TALE_IDS.len());
        for (i, step) in steps.into_iter().enumerate() {
            let Step {
                to,
                title,
                mut description,
            } = step;
            let (_, target) = world.npc(to)?;
            if from == to || target.role == NpcRole::Enemy {
                return None;
            }
            description.de.push_str(" Sprich mit ");
            description.de.push_str(&target.name.de);
            description.de.push('.');
            description.en.push_str(" Speak to ");
            description.en.push_str(&target.name.en);
            description.en.push('.');
            let q = Quest {
                id: TALE_IDS[i],
                from,
                to,
                title,
                description,
                win: false,
                enemy: None,
                gold: TALE_GOLD[i],
                card: false,
            };
            if !q.valid() {
                return None;
            }
            quests.push(q);
            from = to;
        }
        Some(quests)
    }

    pub(super) fn fallback(&self, world: &World) -> Vec<Quest> {
        let a = self.ids[0];
        let b = self.ids[1];
        let route = self.ids.get(2).map_or([a, b, a, b], |&c| [a, b, c, a]);
        let chapters = if self.song { &SONG } else { &ATLAS };
        let steps = std::array::from_fn(|i| {
            let (de, en, body_de, body_en) = chapters[i];
            let mut description = Words {
                de: body_de.into(),
                en: body_en.into(),
            };
            if let Some(bio) = profile(world, route[i])
                && bio.history.valid(200)
            {
                description.de = format!("„{}“ {body_de}", bio.history.de);
                description.en = format!("“{}” {body_en}", bio.history.en);
            }
            Step {
                to: route[i + 1],
                title: Words {
                    de: de.into(),
                    en: en.into(),
                },
                description,
            }
        });
        self.assemble(world, steps).unwrap_or_default()
    }
}

// Each current speaker contributes their own remembered line. No authored
// profile is required for a version-one pack to play the same delivery.
const ATLAS: [(&str, &str, &str, &str); 3] = [
    (
        "Die erste Stecknadel",
        "The first pin",
        "Auf einer leeren Karte steckt eine rote Nadel. Wer erinnert sich an diesen Ort? Trage die Frage weiter.",
        "A red pin marks a blank map. Who remembers this place? Pass the question along.",
    ),
    (
        "Karten aus Worten",
        "A map in words",
        "Unter der Nadel kommt eine winzige Tasche zum Vorschein. Leg die erste Erinnerung hinein und sammle eine zweite.",
        "A tiny pocket opens beneath the pin. Tuck the first memory inside and collect another.",
    ),
    (
        "Die Rückseite",
        "On the reverse",
        "Dreh die Karte um. Die Erinnerungen verbinden sich zu einem Heimweg. Bring die fertige Karte zurück.",
        "Turn the map over. The memories trace a path home. Take the finished map back.",
    ),
];

const SONG: [(&str, &str, &str, &str); 3] = [
    (
        "Das stumme Notenblatt",
        "The silent score",
        "Ein Notenblatt trägt nur einen Fingerabdruck. Summe die erste Erinnerung und gib das Blatt weiter.",
        "A sheet of music bears only a thumbprint. Hum the first memory and pass the sheet along.",
    ),
    (
        "Zwei Stimmen",
        "Two voices",
        "Die Tinte antwortet auf vertraute Stimmen. Bitte um eine zweite Strophe für das Lied.",
        "The ink responds to familiar voices. Ask for a second verse to complete the song.",
    ),
    (
        "Ein Lied für zu Hause",
        "A song for home",
        "Drei Zeilen leuchten auf dem Papier. Bring das Lied nach Hause, bevor die Tinte wieder verblasst.",
        "Three lines glow on the paper. Carry the song home before the ink fades again.",
    ),
];
