use baylee_client_core::lobby::play::{TableDraft, Template};
use baylee_core::preset::{
    ArchenemySettings, EmperorRange, EmperorSettings, GameType, HiddenTeamsSettings, LoopPolicy,
    RoomSetup, SpecialGameType, TableModes, TraitorSettings,
};

pub(super) const FORMATS: [&str; 5] = ["standard", "pioneer", "modern", "commander", "highlander"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    Room(GameType),
    Official,
    Draft,
    Sealed,
}

impl Kind {
    pub fn all() -> impl Iterator<Item = Self> {
        GameType::ALL
            .into_iter()
            .map(Self::Room)
            .chain([Self::Official, Self::Draft, Self::Sealed])
    }

    pub fn game(self) -> GameType {
        match self {
            Self::Room(game) => game,
            Self::Official => GameType::Emperor,
            Self::Draft | Self::Sealed => GameType::Duel,
        }
    }

    pub fn limited(self) -> bool {
        matches!(self, Self::Draft | Self::Sealed)
    }

    pub fn name(self) -> String {
        match self {
            Self::Room(GameType::Emperor) => "EmperorWide".into(),
            Self::Official => "EmperorOfficial".into(),
            Self::Room(game) => format!("{game:?}"),
            Self::Draft | Self::Sealed => format!("{self:?}"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Case {
    pub kind: Kind,
    pub seats: usize,
    pub mask: u8,
    pub format: &'static str,
}

impl Case {
    pub fn modes(self) -> TableModes {
        let mut modes = TableModes::supported();
        if self.mask & 1 == 0 {
            modes.planechase = None;
        }
        modes.five_lands = self.mask & 2 != 0;
        modes.same_deck = self.mask & 4 != 0;
        modes
    }

    pub fn switches(self) -> &'static str {
        ["-", "P", "L", "PL", "S", "PS", "LS", "PLS"][usize::from(self.mask)]
    }

    pub fn setup(self) -> RoomSetup {
        let game = self.kind.game();
        let commander = self.format == "commander";
        let template = match (game, commander) {
            (GameType::TwoHeadedGiant, _) => Template::TwoHeadedGiant,
            (_, true) => Template::Commander,
            _ => Template::Duel,
        };
        let mut draft = TableDraft::of(template, self.seats);
        if game == GameType::TwoHeadedGiant && commander {
            draft.life = 60;
        }
        draft.game_type = match game {
            GameType::Star => Some(SpecialGameType::Star),
            GameType::Traitor => Some(SpecialGameType::Traitor(TraitorSettings::default())),
            GameType::HiddenTeams => Some(SpecialGameType::HiddenTeams(HiddenTeamsSettings {
                sizes: [self.seats.div_ceil(2), self.seats / 2]
                    .map(|n| u8::try_from(n).unwrap())
                    .to_vec(),
                top_cards: 10,
            })),
            GameType::Emperor => Some(SpecialGameType::Emperor(EmperorSettings {
                range: if self.kind == Kind::Official {
                    EmperorRange::Official
                } else {
                    EmperorRange::Wide
                },
            })),
            GameType::Archenemy => Some(SpecialGameType::Archenemy(ArchenemySettings::default())),
            _ => None,
        };
        if self.kind == Kind::Official {
            draft.loop_policy = LoopPolicy::CompRulesDraw;
        }
        draft.modes = self.modes();
        draft.setup()
    }

    pub fn allowed(self) -> bool {
        if self.kind.limited() {
            return self.format == "limited"
                && self.mask == 0
                && (2..=8).contains(&self.seats)
                && (self.kind == Kind::Sealed || self.seats.is_multiple_of(2));
        }
        let game = self.kind.game();
        let setup = self.setup();
        FORMATS.contains(&self.format)
            && game.seat_bounds().contains(&self.seats)
            && (self.format != "commander" || game.rules().commander)
            && TableModes::supported().supports(&setup.modes)
            && setup.validate_for_host(self.seats).is_ok()
            && GameType::validate_room(&setup, self.seats, game == GameType::Teams) == Ok(game)
    }
}

fn rows() -> impl Iterator<Item = Case> {
    Kind::all().flat_map(|kind| {
        (2..=8).flat_map(move |seats| {
            FORMATS
                .into_iter()
                .chain(["limited"])
                .map(move |format| Case {
                    kind,
                    seats,
                    mask: 0,
                    format,
                })
        })
    })
}

pub(super) fn allowed() -> Vec<Case> {
    rows()
        .flat_map(|case| (0..8).map(move |mask| Case { mask, ..case }))
        .filter(|case| case.allowed())
        .collect()
}

#[test]
#[ignore = "print the Markdown table, including refused combinations"]
fn print_table() {
    use std::fmt::Write as _;
    println!("| Kind | Chairs | Format | Off | P | L | PL | S | PS | LS | PLS |");
    println!("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for row in rows() {
        let mut line = format!("| {} | {} | {} |", row.kind.name(), row.seats, row.format);
        for mask in 0..8 {
            let case = Case { mask, ..row };
            let answer = if case.allowed() {
                "yes"
            } else if (case.kind == Kind::Draft && !case.seats.is_multiple_of(2))
                || (!case.kind.limited() && !case.kind.game().seat_bounds().contains(&case.seats))
            {
                "chairs"
            } else if case.kind.limited() != (case.format == "limited") {
                "format"
            } else if case.kind.limited() {
                "pod"
            } else {
                assert!(case.kind == Kind::Official && mask & 1 == 1);
                "range"
            };
            write!(line, " {answer} |").unwrap();
        }
        println!("{line}");
    }
}

#[test]
fn the_room_and_the_preset_agree_on_the_matrix() {
    use baylee_cards::decks::{apply_room_setup, preset_for_all};
    use baylee_core::preset::HouseRules;
    let cases = allowed();
    assert_eq!(cases.iter().filter(|case| case.kind.limited()).count(), 11);
    assert_eq!(cases.len(), 1271);
    for kind in Kind::all().filter(|k| !k.limited()) {
        for seats in 2..=8 {
            for format in FORMATS {
                let deck = super::room::host_list(Case {
                    kind,
                    seats,
                    mask: 0,
                    format,
                });
                if kind == Kind::Official {
                    let indices = deck.main.iter().chain(&deck.commanders).map(|c| c.index);
                    assert_eq!(
                        baylee_engine::emperor::unavailable(indices, baylee_cards::by_index),
                        None
                    );
                }
                for mask in 0..8 {
                    let case = Case {
                        kind,
                        seats,
                        mask,
                        format,
                    };
                    let mut preset = preset_for_all(1, &vec![&deck; seats]);
                    preset.house_rules = HouseRules::new_table();
                    for (seat, team) in preset
                        .seats
                        .iter_mut()
                        .zip(kind.game().initial_teams(seats).unwrap_or_default())
                    {
                        seat.team = team;
                    }
                    let setup = case.setup();
                    assert_eq!(setup.modes, case.modes());
                    // Give the engine the requested kind even when the room
                    // would refuse it before constructing a preset.
                    preset.house_rules.game_type.clone_from(&setup.game_type);
                    preset.house_rules.two_headed_giant = setup.two_headed_giant;
                    preset.house_rules.loop_policy = setup.loop_policy.unwrap();
                    preset.house_rules.modes = case.modes();
                    let engine = GameType::validate_seats(&preset) == Ok(kind.game());
                    let room = setup.validate_for_host(seats).is_ok()
                        && GameType::validate_room(&setup, seats, kind.game() == GameType::Teams)
                            == Ok(kind.game());
                    assert_eq!(room, case.allowed(), "room {case:?}");
                    assert_eq!(engine, room, "engine {case:?}");
                    if room {
                        preset.house_rules = HouseRules::new_table();
                        apply_room_setup(&mut preset, &setup).unwrap();
                        preset.validate().unwrap();
                    }
                }
            }
        }
    }
}

#[test]
fn pod_sizes_agree_with_the_dealer() {
    use baylee_cards::draft::{DraftSet, DraftSource};
    use baylee_draft::{Draft, draft_sets};
    let set = draft_sets(|_| true)
        .sets
        .into_iter()
        .find(DraftSet::full_size)
        .unwrap()
        .code;
    for (kind, source) in [
        (Kind::Draft, DraftSource::Booster { set: "DRK".into() }),
        (Kind::Sealed, DraftSource::Sealed { set }),
    ] {
        for seats in 2..=8 {
            let case = Case {
                kind,
                seats,
                mask: 0,
                format: "limited",
            };
            let dealt = Draft::new(&source, vec![false; seats], 1);
            assert_eq!(case.allowed(), dealt.is_ok(), "{case:?}");
        }
    }
}
