//! The first picture a visitor sees: a Commander game of four in its ninth
//! turn, with an angel flying at each opponent.
//!
//! No attack can be blocked: the dragons face an angel with protection from
//! red, and nothing at the two other seats flies. So nobody dies, every card keeps its place, and the
//! loop closes as the combat's does.
use super::combat::{boards, fight, rail, struck};
use super::studio::{FRAME_TALL, Take, film_set, scene, stage};
use baylee_client_e2e::prelude::*;
use serde_json::json;

const BOARD: &str = "0:Plains;0:Eiganjo, Seat of the Empire;0:Emeria, the Sky Ruin;\
                     0:Secluded Steppe;0:Rogue's Passage;0:True Conviction;\
                     0:Akroma, Angel of Wrath;0:Avacyn, Angel of Hope;0:Serra Angel;\
                     0:Swiftfoot Boots;\
                     1:Mountain;1:Castle Embereth;1:Forgotten Cave;1:Smoldering Crater;\
                     1:Shivan Dragon;1:Volcanic Dragon;1:Two-Headed Dragon;1:Red Dragon;\
                     1:Furnace Whelp;1:Fire Diamond;\
                     1:Dragonspeaker Shaman;1:Anger;\
                     2:Forest;2:Island;2:Breeding Pool;2:Tranquil Thicket;\
                     2:Courser of Kruphix;2:Eternal Witness;\
                     2:Crucible of Worlds;2:Exploration;2:Llanowar Elves;2:Wood Elves;\
                     3:Swamp;3:Takenuma, Abandoned Mire;3:Bojuka Bog;3:Barren Moor;\
                     3:Massacre Wurm;3:Harvester of Souls;3:Dark Confidant;3:Nirkana Revenant;\
                     3:Ravenous Chupacabra;3:Charcoal Diamond;\
                     3:Zulaport Cutthroat;3:Blood Artist";
/// Dealt with the rest and shown where the turns before left them. Nothing
/// of it flies, so nothing of it could have met an angel, and the own card is
/// no creature, which the attack would ask about.
const BURIED: [&str; 7] = [
    "Swiftfoot Boots",
    "Dragonspeaker Shaman",
    "Anger",
    "Llanowar Elves",
    "Wood Elves",
    "Zulaport Cutthroat",
    "Blood Artist",
];
const HAND: &str = "0:Sun Titan;0:Wrath of God;0:Restoration Angel;\
                    1:Shivan Devastator;1:Faithless Looting;1:Mountain;\
                    2:Cultivate;2:Rampant Growth;2:Island;2:Forest;\
                    3:Damnation;3:Demonic Tutor;3:Swamp";
/// The boards a third larger than the ring lays them and drawn in towards
/// the middle, so that four of them fill the picture.
const FOUR: [(i32, i32, i32); 4] = [
    (2200, 0, 1200),
    (1600, 0, 1150),
    (0, -3500, 1300),
    (-1500, -800, 1200),
];
/// Who flies at whom.
const ATTACK: [(&str, u8, Option<&str>); 3] = [
    ("Akroma, Angel of Wrath", 1, None),
    ("Serra Angel", 2, None),
    ("Avacyn, Angel of Hope", 3, None),
];

#[test]
#[ignore = "films a scene for the website: BAYLEE_SITE_FILM"]
fn hero() {
    let set = |launch: Launch| {
        FRAME_TALL
            .of(rail(launch))
            .env(
                "BAYLEE_DEV_DECKS",
                "ring-lyra;ring-ryusei;ring-tatyova;ring-sheoldred",
            )
            .env("BAYLEE_DEV_SEAT_BOARD", BOARD)
            .env("BAYLEE_DEV_SEAT_HAND", HAND)
            .env("BAYLEE_DEV_SEAT_LIFE", "0:9;1:26;2:31;3:18")
            .setting("table", boards(4, &FOUR))
    };
    scene("hero", set, |client, studio| {
        client.play_local_table(4)?;
        let past = json!({
            "turns": 8,
            "names": ["", "Joren", "Liska", "Maelis"],
            "buried": BURIED,
        });
        film_set(client, &past)?;
        // Two seats wear an example design, two the client's own sleeve on
        // the bare table: the first picture shows what everybody has, too.
        let wear = json!([
            {"seat": 0, "sleeve": "crystal-peak", "playmat": "moonlit-falls"},
            {"seat": 2, "sleeve": "emerald-grove", "playmat": "dawn-terrace"},
        ]);
        stage(
            client,
            "advent",
            &json!({"action": "example_table", "wear": wear}),
        )?;
        fight(client, &ATTACK)?;
        let take = Take {
            seconds: 5.9,
            fps: 30,
            slower: 5,
        };
        studio.roll(client, take, |client, cue| {
            cue(1.2);
            client.press("Space")?;
            cue(2.7);
            client.press("Space")
        })?;
        struck(client)
    });
}
