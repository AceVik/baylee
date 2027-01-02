//! The printed emblem card a card's emblem wears the picture of.
//!
//! An emblem is created by a card (usually a planeswalker's loyalty ability)
//! and carries the source card's name on the wire (`PublicObject::name`) with
//! no printing of its own (`PublicObject::card == None`). This table maps each
//! source card's dense [`CardIndex`] to the Scryfall identifier of its printed
//! emblem card.
//!
//! Only the public Scryfall identifier, set code and collector number are
//! stored here: no image, rules text or other field. When a card has no
//! printed emblem card (for example a playtest card), [`picture`] returns
//! `None` and the client falls back to the source card's own art.

use baylee_core::ids::CardIndex;

/// One source card and the printed emblem card its emblem wears.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EmblemPrinting {
    /// The source card's dense runtime index.
    pub card: CardIndex,
    /// The face name of the source card that creates this emblem (checked in
    /// tests, never matched at runtime).
    pub name: &'static str,
    /// Scryfall's identifier of the printed emblem card.
    pub scryfall_id: &'static str,
    /// The emblem printing's set code, for auditing.
    pub set: &'static str,
    /// The emblem printing's collector number, for auditing.
    pub number: &'static str,
}

/// Every printed emblem for cards in the compiled pool, sorted by [`CardIndex`].
pub static PRINTINGS: &[EmblemPrinting] = &[
    EmblemPrinting {
        card: CardIndex::new(9921),
        name: "Elspeth, Knight-Errant",
        scryfall_id: "6a62619f-a432-4314-b018-7eacda9252a7",
        set: "tmed",
        number: "G4",
    },
    EmblemPrinting {
        card: CardIndex::new(11371),
        name: "Koth of the Hammer",
        scryfall_id: "89afdaa4-3555-4adf-b3c4-63f905710c76",
        set: "tddi",
        number: "2",
    },
    EmblemPrinting {
        card: CardIndex::new(11480),
        name: "Venser, the Sojourner",
        scryfall_id: "c9ad6e7a-8ad8-4a35-b6c9-151720d88af9",
        set: "tddi",
        number: "1",
    },
    EmblemPrinting {
        card: CardIndex::new(13022),
        name: "Domri Rade",
        scryfall_id: "b9e8b1fe-7a73-4a04-84fa-f0e4696c9121",
        set: "trvr",
        number: "20",
    },
    EmblemPrinting {
        card: CardIndex::new(13333),
        name: "Garruk, Caller of Beasts",
        scryfall_id: "d16429cb-9b00-4411-9ffc-252b38ad0b8c",
        set: "tm14",
        number: "13",
    },
    EmblemPrinting {
        card: CardIndex::new(13506),
        name: "Elspeth, Sun's Champion",
        scryfall_id: "dffbc23b-23d3-4cc5-9ea2-fa3aab785ffe",
        set: "tcmm",
        number: "80",
    },
    EmblemPrinting {
        card: CardIndex::new(13794),
        name: "Kiora, the Crashing Wave",
        scryfall_id: "e45f7850-2ebb-4530-9859-f87b4e0e27be",
        set: "tbng",
        number: "11",
    },
    EmblemPrinting {
        card: CardIndex::new(14097),
        name: "Garruk, Apex Predator",
        scryfall_id: "5a6fa6ba-045a-43f8-8b04-579ffe24f927",
        set: "tm15",
        number: "14",
    },
    EmblemPrinting {
        card: CardIndex::new(14399),
        name: "Sarkhan, the Dragonspeaker",
        scryfall_id: "9d0430bc-5b7e-431e-a8d0-168f679fe79c",
        set: "tktk",
        number: "12",
    },
    EmblemPrinting {
        card: CardIndex::new(14418),
        name: "Sorin, Solemn Visitor",
        scryfall_id: "8f6e8950-5b1e-48b6-8d32-2a463455499d",
        set: "tktk",
        number: "13",
    },
    EmblemPrinting {
        card: CardIndex::new(14481),
        name: "Daretti, Scrap Savant",
        scryfall_id: "64ace1f4-51b5-4a6a-a730-859717efbd6d",
        set: "tcmm",
        number: "51",
    },
    EmblemPrinting {
        card: CardIndex::new(14507),
        name: "Ob Nixilis of the Black Oath",
        scryfall_id: "f3b4bd21-2ab7-48cf-bc46-b67093b99421",
        set: "tcmm",
        number: "52",
    },
    EmblemPrinting {
        card: CardIndex::new(14518),
        name: "Teferi, Temporal Archmage",
        scryfall_id: "72db0562-982a-43df-b7b3-4a51c4710757",
        set: "tcmm",
        number: "53",
    },
    EmblemPrinting {
        card: CardIndex::new(14924),
        name: "Jace, Telepath Unbound",
        scryfall_id: "458e37b1-a849-41ae-b63c-3e09ffd814e4",
        set: "tori",
        number: "12",
    },
    EmblemPrinting {
        card: CardIndex::new(15184),
        name: "Gideon, Ally of Zendikar",
        scryfall_id: "cd8be597-f402-4fb0-9135-897c4a0946f6",
        set: "tbfz",
        number: "12",
    },
    EmblemPrinting {
        card: CardIndex::new(15235),
        name: "Ob Nixilis Reignited",
        scryfall_id: "18a77885-c0de-4487-a920-6fb9ea9bc408",
        set: "tbfz",
        number: "13",
    },
    EmblemPrinting {
        card: CardIndex::new(15586),
        name: "Arlinn, Embraced by the Moon",
        scryfall_id: "89040321-0d64-4631-a80e-5bd585d6fa51",
        set: "tinr",
        number: "23",
    },
    EmblemPrinting {
        card: CardIndex::new(15699),
        name: "Jace, Unraveler of Secrets",
        scryfall_id: "e5797bac-bf43-4c96-9f84-60db130a15bb",
        set: "tinr",
        number: "25",
    },
    EmblemPrinting {
        card: CardIndex::new(15943),
        name: "Liliana, the Last Hope",
        scryfall_id: "fb88493c-293b-4b89-8571-712dcf110df5",
        set: "t2x2",
        number: "23",
    },
    EmblemPrinting {
        card: CardIndex::new(16006),
        name: "Tamiyo, Field Researcher",
        scryfall_id: "e01bb7a6-0aec-4c70-bb8c-05b3ad904944",
        set: "tinr",
        number: "26",
    },
    EmblemPrinting {
        card: CardIndex::new(16177),
        name: "Dovin Baan",
        scryfall_id: "a76ccde7-c78d-4f4a-9fe4-ad6986e2cb8e",
        set: "tkld",
        number: "12",
    },
    EmblemPrinting {
        card: CardIndex::new(16269),
        name: "Nissa, Vital Force",
        scryfall_id: "54986eaa-1bbb-4d34-ae09-fa7de2627ba0",
        set: "tkld",
        number: "11",
    },
    EmblemPrinting {
        card: CardIndex::new(16581),
        name: "Tezzeret the Schemer",
        scryfall_id: "5f136537-1ebe-4018-b406-44ef32ceef04",
        set: "taer",
        number: "4",
    },
    EmblemPrinting {
        card: CardIndex::new(17425),
        name: "Huatli, Radiant Champion",
        scryfall_id: "859f645b-24e0-4c34-ae82-ba0ae9854377",
        set: "trix",
        number: "5",
    },
    EmblemPrinting {
        card: CardIndex::new(17846),
        name: "Will Kenrith",
        scryfall_id: "606d6a38-e564-45d8-9be1-c83c15647711",
        set: "tbbd",
        number: "7",
    },
    EmblemPrinting {
        card: CardIndex::new(17889),
        name: "Ajani, Adversary of Tyrants",
        scryfall_id: "1c97e5b2-a024-4aa7-a9b8-45f441aad138",
        set: "tm19",
        number: "15",
    },
    EmblemPrinting {
        card: CardIndex::new(18038),
        name: "Tezzeret, Artifice Master",
        scryfall_id: "faa83538-e94d-4842-ba9c-812187ecfa0b",
        set: "tm19",
        number: "16",
    },
    EmblemPrinting {
        card: CardIndex::new(18054),
        name: "Vivien Reid",
        scryfall_id: "a804d502-1092-4ff3-93d9-d1b0ac0f07d5",
        set: "tfdn",
        number: "25",
    },
    EmblemPrinting {
        card: CardIndex::new(18129),
        name: "Ral, Izzet Viceroy",
        scryfall_id: "03580d3a-4c02-4f2e-b667-f82028ccde0b",
        set: "tgrn",
        number: "7",
    },
    EmblemPrinting {
        card: CardIndex::new(18774),
        name: "Nissa, Who Shakes the World",
        scryfall_id: "56b191fe-7a92-4d08-91a4-036699d08bc4",
        set: "twar",
        number: "19",
    },
    EmblemPrinting {
        card: CardIndex::new(19004),
        name: "Serra the Benevolent",
        scryfall_id: "87dbb0b0-d898-491a-8ed9-efefca04e6e6",
        set: "tmh1",
        number: "20",
    },
    EmblemPrinting {
        card: CardIndex::new(19068),
        name: "Wrenn and Six",
        scryfall_id: "35578c3f-e818-4887-83c4-dc3a89e28ed4",
        set: "t2x2",
        number: "24",
    },
    EmblemPrinting {
        card: CardIndex::new(19108),
        name: "Chandra, Awakened Inferno",
        scryfall_id: "775f2b3e-4e3b-4037-b7bb-117ababf8e51",
        set: "tm20",
        number: "11",
    },
    EmblemPrinting {
        card: CardIndex::new(19395),
        name: "Garruk, Cursed Huntsman",
        scryfall_id: "d6c65749-1774-4b36-891e-abf762c95cec",
        set: "teld",
        number: "19",
    },
    EmblemPrinting {
        card: CardIndex::new(20135),
        name: "Basri Ket",
        scryfall_id: "0d37b555-5931-4084-8f83-e9853e14eccf",
        set: "tm21",
        number: "16",
    },
    EmblemPrinting {
        card: CardIndex::new(21353),
        name: "Rowan, Scholar of Sparks",
        scryfall_id: "cc18b93e-b590-4fbb-be47-d63a25cde811",
        set: "tstx",
        number: "9",
    },
    EmblemPrinting {
        card: CardIndex::new(22341),
        name: "Wrenn and Seven",
        scryfall_id: "09890a52-06f6-4f43-954c-64af3578abe3",
        set: "tinr",
        number: "27",
    },
    EmblemPrinting {
        card: CardIndex::new(22853),
        name: "Kaito Shizuki",
        scryfall_id: "df296190-e51b-44a7-ae83-279fee3151a5",
        set: "tneo",
        number: "18",
    },
    EmblemPrinting {
        card: CardIndex::new(24895),
        name: "Saheeli, Filigree Master",
        scryfall_id: "9020571d-97fb-4f46-85ec-6cb3141bfc87",
        set: "tbro",
        number: "12",
    },
    EmblemPrinting {
        card: CardIndex::new(25731),
        name: "Teferi's Talent",
        scryfall_id: "a21250a0-8c87-4f0d-805b-5500a254dfbf",
        set: "tmoc",
        number: "44",
    },
    EmblemPrinting {
        card: CardIndex::new(25774),
        name: "Wrenn and Realmbreaker",
        scryfall_id: "0aa8ebb6-26dc-41eb-ae40-47c8e7b040a6",
        set: "tmom",
        number: "23",
    },
    EmblemPrinting {
        card: CardIndex::new(28391),
        name: "Tamiyo, Seasoned Scholar",
        scryfall_id: "c88e2bea-9c95-447e-bc9d-7d7f8ea40567",
        set: "tmh3",
        number: "35",
    },
    EmblemPrinting {
        card: CardIndex::new(28822),
        name: "Ral, Crackling Wit",
        scryfall_id: "2c4c9934-fe82-4560-b0bf-0ebc863ff0d1",
        set: "tblb",
        number: "30",
    },
    EmblemPrinting {
        card: CardIndex::new(29473),
        name: "Kaito, Cunning Infiltrator",
        scryfall_id: "bfe4b1d5-f252-48fe-b4a1-7fbbc2523cf1",
        set: "tfdn",
        number: "24",
    },
    EmblemPrinting {
        card: CardIndex::new(29608),
        name: "Chandra, Spark Hunter",
        scryfall_id: "343d2622-a5a6-4195-ab41-c6bd17e334a2",
        set: "tdft",
        number: "13",
    },
    EmblemPrinting {
        card: CardIndex::new(30861),
        name: "Tezzeret, Cruel Captain",
        scryfall_id: "b97ae026-a3d3-4130-bf6f-aeeb3a1ab520",
        set: "teoe",
        number: "11",
    },
    EmblemPrinting {
        card: CardIndex::new(31763),
        name: "Oko, Shadowmoor Scion",
        scryfall_id: "0d9d6611-bc46-4fc1-8e39-460f56236ceb",
        set: "tecl",
        number: "12",
    },
    EmblemPrinting {
        card: CardIndex::new(32362),
        name: "Professor Dellian Fel",
        scryfall_id: "5472cdbf-eec2-40fe-a1f5-1a4eb74126c0",
        set: "tsos",
        number: "13",
    },
    EmblemPrinting {
        card: CardIndex::new(33375),
        name: "Ajani Resolute",
        scryfall_id: "595a628e-218b-4df2-8bd2-d84ad22d302f",
        set: "tfra",
        number: "16",
    },
];

/// The printed emblem Scryfall identifier for `card`, if one is recorded.
#[must_use]
pub fn picture(card: CardIndex) -> Option<&'static str> {
    PRINTINGS
        .binary_search_by_key(&card.get(), |row| row.card.get())
        .ok()
        .map(|at| PRINTINGS[at].scryfall_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_are_in_card_index_order_and_unique() {
        for pair in PRINTINGS.windows(2) {
            assert!(
                pair[0].card.get() < pair[1].card.get(),
                "{} ({}) and {} ({}) are out of order or duplicate",
                pair[0].name,
                pair[0].card.get(),
                pair[1].name,
                pair[1].card.get(),
            );
        }
    }

    #[test]
    fn every_row_matches_a_compiled_card_face() {
        for row in PRINTINGS {
            let def = crate::by_index(row.card)
                .unwrap_or_else(|| panic!("{}: no card at index {}", row.name, row.card.get()));
            assert!(
                def.faces.iter().any(|face| face.name == row.name),
                "index {} does not carry a face named {}",
                row.card.get(),
                row.name
            );
        }
    }

    #[test]
    fn every_row_is_a_canonical_uuid_with_set_and_number() {
        for row in PRINTINGS {
            let parsed = uuid::Uuid::parse_str(row.scryfall_id)
                .unwrap_or_else(|e| panic!("{}: {} is no UUID: {e}", row.name, row.scryfall_id));
            assert_eq!(parsed.hyphenated().to_string(), row.scryfall_id);
            assert!(!parsed.is_nil());
            assert!(!row.set.is_empty() && !row.number.is_empty());
        }
    }

    #[test]
    fn no_two_emblems_share_a_printed_card() {
        let mut ids: Vec<&str> = PRINTINGS.iter().map(|row| row.scryfall_id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len());
    }

    #[test]
    fn venser_emblem_resolves_to_its_printed_emblem() {
        let venser = crate::all()
            .find(|c| c.faces[0].name == "Venser, the Sojourner")
            .expect("Venser in pool");
        assert_eq!(
            picture(venser.index),
            Some("c9ad6e7a-8ad8-4a35-b6c9-151720d88af9")
        );
        assert_eq!(picture(CardIndex::new(u32::MAX)), None);
    }
}
