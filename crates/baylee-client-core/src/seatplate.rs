//! What a seat's plate and its chip say (the owner's requests of 08.10.2026).
//!
//! Two surfaces describe a seat: its **chip** in the players' strip at the
//! bottom left, and its **plate** on the table at its mat's outer edge. Both
//! are now the same few lines, in the same order, read from one place:
//!
//! 1. the name and the life, and a crown on the monarch (CR 726);
//! 2. the details: hand (and ∞ where no maximum hand size applies), library,
//!    graveyard and exile, then poison, energy and the worst single
//!    commander's damage when they are not zero, and the Ring last, once it
//!    has tempted the player (CR 701.54);
//! 3. on the plate only, the mana floating in the seat's pool, when there is
//!    any (and, on the seat's own plate in a payment window, what is still
//!    owed).
//!
//! Only what the view carries is said. Nothing is derived that the view
//! could disagree with — this module is a reading of
//! the view, no more, which is what lets both surfaces share it and a test
//! hold it without a renderer.

use baylee_core::ids::{ObjectId, PlayerId};
use baylee_view::PlayerView;

use crate::i18n::{Lang, Phrase};
use crate::manapool::Floating;

/// One item of a plate's second line, in the order it is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Detail {
    /// Cards in hand; `unlimited` when an effect removed the seat's maximum
    /// hand size, which the plate says with the ∞ mark alone.
    Hand {
        /// How many.
        count: u32,
        /// No maximum hand size.
        unlimited: bool,
    },
    /// Cards in the library.
    Library(u32),
    /// Cards in the graveyard.
    Graveyard(u32),
    /// Cards in public exile.
    Exile(u32),
    /// Poison counters (only when not zero).
    Poison(u16),
    /// Energy counters (only when not zero).
    Energy(u16),
    /// Radiation counters (only when nonzero).
    Rad(u16),
    /// Experience counters (only when nonzero).
    Experience(u16),
    /// Counters of a kind some card named, contract counters say.
    Named(baylee_view::CounterEntry),
    /// Speed after starting engines; four is max speed.
    Speed(u8),
    /// The most combat damage one commander has dealt the seat (only when
    /// not zero): the number CR 903.10a's twenty-one is counted against.
    Commander(u16),
    /// How many of the Ring's abilities are in force, one to four (only once
    /// the Ring has tempted the player). Always the last item: it comes in
    /// play, and what stood before it stays where it was.
    Ring(u8),
}

impl Detail {
    /// Poison at or over this is written in danger: three more is ten.
    pub const POISON_HIGH: u16 = 7;
    /// Commander damage at or over this is written in danger: five more is
    /// twenty-one.
    pub const COMMANDER_HIGH: u16 = 16;

    /// Whether this item is close to losing the seat the game.
    #[must_use]
    pub const fn dangerous(self) -> bool {
        match self {
            Self::Poison(n) => n >= Self::POISON_HIGH,
            Self::Commander(n) => n >= Self::COMMANDER_HIGH,
            _ => false,
        }
    }

    /// The number this item shows.
    #[must_use]
    pub fn number(self) -> String {
        match self {
            Self::Hand { count, .. }
            | Self::Library(count)
            | Self::Graveyard(count)
            | Self::Exile(count) => count.to_string(),
            Self::Speed(n) | Self::Ring(n) => n.to_string(),
            Self::Poison(n)
            | Self::Energy(n)
            | Self::Rad(n)
            | Self::Experience(n)
            | Self::Commander(n) => n.to_string(),
            Self::Named(held) => held.count.to_string(),
        }
    }

    /// The item said in words, for a tooltip and an accessible name.
    #[must_use]
    pub fn words(self, lang: Lang) -> String {
        let n = self.number();
        match self {
            Self::Hand { unlimited, .. } => {
                let hand = Phrase::PlateHand.fill(lang, &[&n]);
                if unlimited {
                    format!("{hand} ({})", Phrase::NoMaxHandSize.text(lang))
                } else {
                    hand
                }
            }
            Self::Library(_) => Phrase::PlateLibrary.fill(lang, &[&n]),
            Self::Graveyard(_) => Phrase::PlateGraveyard.fill(lang, &[&n]),
            Self::Exile(_) => Phrase::PlateExile.fill(lang, &[&n]),
            Self::Poison(_) => Phrase::PlatePoison.fill(lang, &[&n]),
            Self::Rad(_) => Phrase::PlateRad.fill(lang, &[&n]),
            Self::Energy(_) => Phrase::PlateEnergy.fill(lang, &[&n]),
            Self::Experience(_) => Phrase::PlateExperience.fill(lang, &[&n]),
            Self::Named(held) => {
                let n = usize::from(held.count);
                let name = crate::interaction::view_counter_label_counted(held.kind, lang, n);
                format!("{n} {name}")
            }
            Self::Speed(4) => Phrase::PlateMaxSpeed.text(lang).to_string(),
            Self::Speed(_) => Phrase::PlateSpeed.fill(lang, &[&n]),
            Self::Commander(_) => Phrase::PlateCommander.fill(lang, &[&n]),
            Self::Ring(_) => Phrase::RingPlate.fill(lang, &[&n]),
        }
    }
}

/// A player's Ring (CR 701.54), as the sheet behind the plate says it whole.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ring {
    /// How often it tempted the player, past the fourth ability too.
    pub temptations: u8,
    /// The creature that bears it, if one does.
    pub bearer: Option<ObjectId>,
}

impl Ring {
    /// How many of the four abilities are in force.
    #[must_use]
    pub const fn level(self) -> u8 {
        baylee_core::ring::level(self.temptations)
    }
}

/// Everything a seat's plate and chip say, read off one view.
#[derive(Clone, PartialEq, Debug)]
pub struct SeatPlate {
    /// Whose.
    pub player: PlayerId,
    /// Life total.
    pub life: i32,
    /// Whether this seat is the monarch (CR 726).
    pub monarch: bool,
    /// Whether this seat has the initiative (CR 725).
    pub initiative: bool,
    /// Whether the seat is out of the game.
    pub lost: bool,
    /// The second line, in drawing order.
    pub details: Vec<Detail>,
    /// The player's Ring, once it has tempted them. The second line says its
    /// level; the sheet behind the plate says the rest.
    pub ring: Option<Ring>,
    /// Dungeons completed this game (CR 309.7), said on that sheet alone.
    pub dungeons_completed: u8,
    /// The third line: what floats in the seat's pool, in WUBRG+C order and
    /// then the restricted mana. Empty when nothing floats.
    pub pool: Vec<Floating>,
}

impl SeatPlate {
    /// The plate of `player` in `view`, or `None` for a seat the view does
    /// not list.
    #[must_use]
    pub fn of(view: &PlayerView, player: PlayerId) -> Option<Self> {
        let seat = view.seat(player)?;
        let exile = view
            .exile
            .get(player.get() as usize)
            .map_or(0, |pile| u32::try_from(pile.len()).unwrap_or(u32::MAX));
        let commander = seat
            .commander_damage
            .iter()
            .map(|d| d.amount)
            .max()
            .unwrap_or(0);
        let mut details = vec![
            Detail::Hand {
                count: seat.hand_count,
                unlimited: seat.no_max_hand_size,
            },
            Detail::Library(seat.library_count),
            Detail::Graveyard(seat.graveyard_count),
            Detail::Exile(exile),
        ];
        for (n, detail) in [
            (seat.poison, Detail::Poison(seat.poison)),
            (seat.energy, Detail::Energy(seat.energy)),
            (seat.rad, Detail::Rad(seat.rad)),
            (seat.experience, Detail::Experience(seat.experience)),
            (commander, Detail::Commander(commander)),
        ] {
            if n > 0 {
                details.push(detail);
            }
        }
        details.extend(seat.named_counters.iter().copied().map(Detail::Named));
        if seat.speed > 0 {
            details.push(Detail::Speed(seat.speed));
        }
        let ring = (seat.ring_temptations > 0).then_some(Ring {
            temptations: seat.ring_temptations,
            bearer: seat.ring_bearer,
        });
        if let Some(ring) = ring {
            details.push(Detail::Ring(ring.level()));
        }
        Some(Self {
            player,
            life: seat.life,
            monarch: view.monarch == Some(player),
            initiative: view.initiative == Some(player),
            lost: seat.has_lost(),
            details,
            ring,
            dungeons_completed: seat.dungeons_completed,
            pool: crate::manapool::row(&seat.mana_pool),
        })
    }

    /// What the plate's one line has room for: everything while that is
    /// [`Self::ROOM`] things, and past it without the piles that lie on the
    /// table beside it and say their own number. The sheet and the plate's
    /// spoken name leave nothing out.
    #[must_use]
    pub fn on_the_line(&self) -> Vec<Detail> {
        let mut shown = self.details.clone();
        for pile in [
            |detail: &Detail| matches!(detail, Detail::Exile(_)),
            |detail: &Detail| matches!(detail, Detail::Graveyard(_)),
            |detail: &Detail| matches!(detail, Detail::Library(_)),
        ] {
            if shown.len() > Self::ROOM {
                shown.retain(|detail| !pile(detail));
            }
        }
        shown
    }

    /// See [`Self::on_the_line`].
    pub const ROOM: usize = 8;

    /// How many lines the table's plate draws: two, or three while mana
    /// floats.
    #[must_use]
    pub const fn lines(&self) -> u8 {
        if self.pool.is_empty() { 2 } else { 3 }
    }

    /// The whole plate in one sentence, for a tooltip and an accessible name:
    /// `name` (the seat as its rim calls it) first, then each fact.
    #[must_use]
    pub fn describe(&self, lang: Lang, name: &str) -> String {
        let mut parts = vec![name.to_string()];
        if self.monarch {
            parts.push(Phrase::PlateMonarch.text(lang).to_string());
        }
        if self.initiative {
            parts.push(Phrase::PlateInitiative.text(lang).to_string());
        }
        if self.lost {
            parts.push(Phrase::PlateLost.text(lang).to_string());
            return parts.join(" · ");
        }
        parts.push(Phrase::PlateLife.fill(lang, &[&self.life.to_string()]));
        parts.extend(self.details.iter().map(|d| d.words(lang)));
        if !self.pool.is_empty() {
            let mana: Vec<String> = self
                .pool
                .iter()
                .map(|f| {
                    let restricted = if f.restricted { "*" } else { "" };
                    format!("{}{restricted}×{}", letter(f.color), f.count)
                })
                .collect();
            parts.push(format!(
                "{}: {}",
                Phrase::ManaPool.text(lang),
                mana.join(" ")
            ));
        }
        parts.join(" · ")
    }
}

/// The letter a mana symbol is written with: `W U B R G C`.
const fn letter(color: baylee_core::mana::ManaColor) -> &'static str {
    use baylee_core::mana::ManaColor;
    match color {
        ManaColor::White => "W",
        ManaColor::Blue => "U",
        ManaColor::Black => "B",
        ManaColor::Red => "R",
        ManaColor::Green => "G",
        ManaColor::Colorless => "C",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::ViewBuilder;

    /// The line leaves out as many piles as it must and no counter.
    #[test]
    fn a_crowded_line_leaves_out_piles_only() {
        let mut view = ViewBuilder::new(2).build();
        let seat = &mut view.seats[1];
        (seat.poison, seat.energy, seat.rad, seat.experience) = (1, 2, 3, 4);
        let plate = |view: &PlayerView| SeatPlate::of(view, PlayerId::new(1)).unwrap();
        assert_eq!(plate(&view).on_the_line(), plate(&view).details);
        view.seats[1].ring_temptations = 2;
        let nine = plate(&view);
        assert_eq!(nine.details.len(), 9);
        let shown = nine.on_the_line();
        assert_eq!(shown.len(), SeatPlate::ROOM);
        assert!(
            !shown
                .iter()
                .any(|detail| matches!(detail, Detail::Exile(_)))
        );
        assert_eq!(shown.last(), Some(&Detail::Ring(2)));
    }

    #[test]
    fn speed_is_hidden_until_started_and_max_speed_is_explicit() {
        let mut view = ViewBuilder::new(2).build();
        let player = PlayerId::new(1);
        assert!(
            !SeatPlate::of(&view, player)
                .unwrap()
                .details
                .iter()
                .any(|d| matches!(d, Detail::Speed(_)))
        );
        for speed in 1..=4 {
            view.seats[1].speed = speed;
            let plate = SeatPlate::of(&view, player).unwrap();
            assert!(plate.details.contains(&Detail::Speed(speed)));
            let english = plate.describe(Lang::En, "Anna");
            let german = plate.describe(Lang::De, "Anna");
            if speed == 4 {
                assert!(english.contains("Max speed (4/4)"));
                assert!(german.contains("Maximaltempo (4/4)"));
            } else {
                assert!(english.contains(&format!("Speed {speed}/4")));
                assert!(german.contains(&format!("Tempo {speed}/4")));
            }
        }
    }

    #[test]
    fn a_counter_some_card_named_is_said_by_its_name() {
        let mut view = ViewBuilder::new(2).build();
        let player = PlayerId::new(1);
        let baylee_cards_dsl::CounterKind::Custom(contract) = baylee_cards_dsl::counters::CONTRACT
        else {
            unreachable!("a kind of its own");
        };
        let held = baylee_view::CounterEntry {
            kind: baylee_view::CounterKind::Custom(u32::from(contract)),
            count: 1,
        };
        view.seats[1].named_counters = vec![held];
        let plate = SeatPlate::of(&view, player).expect("seat 1");
        assert!(plate.details.contains(&Detail::Named(held)));
        let said = plate.describe(Lang::En, "Anna");
        assert!(said.contains("1 contract counter"), "{said}");
    }

    #[test]
    fn experience_is_said_once_a_player_has_some() {
        let mut view = ViewBuilder::new(2).build();
        let player = PlayerId::new(1);
        let held = |view: &PlayerView| {
            let plate = SeatPlate::of(view, player).expect("seat 1");
            let said = plate.describe(Lang::En, "Anna");
            (
                plate.details.contains(&Detail::Experience(3)),
                said.contains("3 experience"),
            )
        };
        assert_eq!(held(&view), (false, false));
        view.seats[1].experience = 3;
        assert_eq!(held(&view), (true, true));
    }

    /// The Ring comes last and only once it tempted the player, for every
    /// seat of a full table; past the fourth ability the line stays, and what
    /// is behind it still changes.
    #[test]
    fn the_ring_is_the_last_item_from_the_first_temptation() {
        let mut view = ViewBuilder::new(8).build();
        let ringless = |view: &PlayerView| {
            view.seats.iter().all(|seat| {
                let plate = SeatPlate::of(view, seat.player).expect("a seat");
                plate.ring.is_none() && !plate.details.iter().any(|d| matches!(d, Detail::Ring(_)))
            })
        };
        assert!(ringless(&view));
        let bearer = ObjectId::new(9, 0);
        for seat in &mut view.seats {
            seat.poison = 1;
            seat.speed = 4;
            seat.ring_temptations = 4;
            seat.ring_bearer = Some(bearer);
        }
        for seat in 0..8 {
            let plate = SeatPlate::of(&view, PlayerId::new(seat)).expect("a seat");
            assert_eq!(plate.details.last(), Some(&Detail::Ring(4)));
            assert!(
                plate
                    .describe(Lang::En, "Anna")
                    .ends_with("the Ring, level 4")
            );
            assert!(
                plate
                    .describe(Lang::De, "Anna")
                    .ends_with("der Ring, Stufe 4")
            );
        }
        let before = SeatPlate::of(&view, PlayerId::new(3)).unwrap();
        view.seats[3].ring_temptations = 5;
        view.seats[3].ring_bearer = None;
        let after = SeatPlate::of(&view, PlayerId::new(3)).unwrap();
        assert_eq!(before.details, after.details);
        assert_ne!(before, after, "a sheet standing open is told");
    }

    #[test]
    fn the_hand_says_unlimited_only_when_the_view_does() {
        let mut view = ViewBuilder::new(2).build();
        let plate = SeatPlate::of(&view, PlayerId::new(1)).expect("seat 1");
        assert_eq!(
            plate.details[0],
            Detail::Hand {
                count: 7,
                unlimited: false
            }
        );
        view.seats[1].no_max_hand_size = true;
        let plate = SeatPlate::of(&view, PlayerId::new(1)).expect("seat 1");
        assert_eq!(
            plate.details[0],
            Detail::Hand {
                count: 7,
                unlimited: true
            }
        );
        // The number is the count alone; the ∞ is a mark, never "7/∞".
        assert_eq!(plate.details[0].number(), "7");
    }

    #[test]
    fn the_crown_follows_the_monarch() {
        let mut view = ViewBuilder::new(3).build();
        let crowned = |view: &PlayerView| -> Vec<u8> {
            (0..3u8)
                .filter(|p| {
                    SeatPlate::of(view, PlayerId::new(*p))
                        .expect("a seat")
                        .monarch
                })
                .collect()
        };
        assert!(crowned(&view).is_empty(), "no monarch, no crown");
        view.monarch = Some(PlayerId::new(2));
        assert_eq!(crowned(&view), [2]);
        view.monarch = Some(PlayerId::new(0));
        assert_eq!(crowned(&view), [0], "the crown moves, it is not copied");
    }

    #[test]
    fn the_compass_follows_the_initiative() {
        let mut view = ViewBuilder::new(3).build();
        let holding = |view: &PlayerView| -> Vec<u8> {
            (0..3u8)
                .filter(|p| {
                    SeatPlate::of(view, PlayerId::new(*p))
                        .expect("a seat")
                        .initiative
                })
                .collect()
        };
        assert!(holding(&view).is_empty(), "no initiative at start");
        view.initiative = Some(PlayerId::new(1));
        assert_eq!(holding(&view), [1]);
        assert!(
            SeatPlate::of(&view, PlayerId::new(1))
                .unwrap()
                .describe(Lang::En, "Bo")
                .contains("Initiative")
        );
        view.initiative = Some(PlayerId::new(2));
        assert_eq!(holding(&view), [2]);
    }

    #[test]
    fn the_details_read_in_order_and_counters_only_when_they_count() {
        let mut view = ViewBuilder::new(2).build();
        let plate = SeatPlate::of(&view, PlayerId::new(1)).expect("seat 1");
        assert_eq!(
            plate.details,
            [
                Detail::Hand {
                    count: 7,
                    unlimited: false
                },
                Detail::Library(80),
                Detail::Graveyard(2),
                Detail::Exile(0),
            ]
        );
        view.seats[1].poison = 8;
        view.seats[1].energy = 3;
        view.seats[1]
            .commander_damage
            .push(baylee_view::CommanderDamage {
                source: baylee_core::ids::ObjectId::new(9, 0),
                amount: 11,
            });
        view.seats[1]
            .commander_damage
            .push(baylee_view::CommanderDamage {
                source: baylee_core::ids::ObjectId::new(10, 0),
                amount: 4,
            });
        let plate = SeatPlate::of(&view, PlayerId::new(1)).expect("seat 1");
        assert_eq!(
            &plate.details[4..],
            [Detail::Poison(8), Detail::Energy(3), Detail::Commander(11)]
        );
        assert!(Detail::Poison(8).dangerous());
        assert!(!Detail::Commander(11).dangerous());
    }

    #[test]
    fn a_third_line_stands_only_while_mana_floats() {
        let mut view = ViewBuilder::new(2).build();
        assert_eq!(SeatPlate::of(&view, PlayerId::new(1)).unwrap().lines(), 2);
        view.seats[1].mana_pool.green = 2;
        let plate = SeatPlate::of(&view, PlayerId::new(1)).unwrap();
        assert_eq!(plate.lines(), 3);
        assert_eq!(plate.pool[0].count, 2);
        assert!(
            plate.describe(Lang::De, "Anna").contains("Manavorrat"),
            "{}",
            plate.describe(Lang::De, "Anna")
        );
    }

    #[test]
    fn the_sentence_names_every_fact_it_draws() {
        let mut view = ViewBuilder::new(2).build();
        view.monarch = Some(PlayerId::new(1));
        view.seats[1].no_max_hand_size = true;
        let said = SeatPlate::of(&view, PlayerId::new(1))
            .unwrap()
            .describe(Lang::En, "Anna");
        for word in [
            "Anna",
            "Monarch",
            "40 life",
            "7 in hand",
            "No maximum hand size",
            "80 in library",
            "2 in graveyard",
            "0 in exile",
        ] {
            assert!(said.contains(word), "{word:?} missing from {said:?}");
        }
    }
}
