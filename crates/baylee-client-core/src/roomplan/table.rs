//! A copy of the room that takes the host's presses as the room does.

use super::lines::{BanList, Listed};
use crate::lobby::play::{format_of, held};
use crate::lobby::{GameSummary, SeatKind};
use baylee_core::preset::{AIProfile, RoomSeatSetup, RoomSetup};
use baylee_protocol::seating::{
    Occupant, Outcome, SeatAction, SeatCommand, SeatLayout, Seating, TeamNameCommand, TeamNames,
};

/// The level a chair given to the house plays at when nobody names one.
pub(super) const LEVEL: &str = "steady";

/// Who has a chair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Nobody.
    Nobody,
    /// A person.
    Person,
    /// The house AI.
    House,
    /// A language model, a companion program, or a chair kept for one. The
    /// room does not move these.
    Model,
}

/// One chair and who has it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // what a listing says of a chair
pub struct Chair {
    /// The seat, from 0, they had when the copy was made: how a step names
    /// them, wherever they sit now.
    pub who: u8,
    /// What they are.
    pub kind: Kind,
    /// A person's name as the table shows it; empty for anyone else.
    pub name: String,
    /// The house AI's level.
    pub level: Option<String>,
    /// Whether they arrange the room.
    pub host: bool,
    /// Whether that is the player reading this.
    pub you: bool,
    /// Their team, from 1; 0 without one.
    pub team: u8,
    /// Whether they said they are ready.
    pub ready: bool,
    /// Whether a deck is chosen.
    pub deck: bool,
    /// The decks the host gave them, where this client knows which.
    pub decks: Option<Vec<String>>,
    /// Whether a program this client connected itself plays here: it is let
    /// go where it was connected.
    pub paired: bool,
    /// The player who brought the program that plays here, where one did.
    pub brought: Option<String>,
    /// Whether the server lets the host remove who sits here.
    pub removable: bool,
}

impl Chair {
    /// Whoever sits here stands up. The team is the room's and stays.
    fn leave(&mut self) {
        self.kind = Kind::Nobody;
        self.name.clear();
        self.ready = false;
        self.deck = false;
        self.decks = None;
        self.paired = false;
        self.brought = None;
        self.removable = false;
    }
}

/// The room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// Which.
    pub id: String,
    /// Its chairs in order.
    pub chairs: Vec<Chair>,
    /// Its name.
    pub name: String,
    /// Rules and what each chair starts with, one entry a chair.
    pub setup: RoomSetup,
    /// The ban list as the listing has it.
    pub list: Option<Listed>,
    /// The format of the host's deck, as the listing has it.
    pub played: String,
    /// The formats the table admits by name; none where it goes by its
    /// host's deck or takes any.
    pub admits: Vec<String>,
    /// What the teams are called.
    pub labels: TeamNames,
    /// Which seats are fixed and what is being asked; none where this room
    /// does not move anybody.
    pub places: Option<SeatLayout>,
    /// A table in this process: its empty chairs wait for a companion, and
    /// people cannot join it.
    pub local: bool,
}

/// One press of the host's, with seats counted from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    /// Drop a question two people have open about their seats.
    Cancel {
        /// Whose move it is.
        from: u8,
        /// Where to.
        to: u8,
    },
    /// Seat whoever is on `from` on `to`, and the other way round.
    Place {
        /// The seat now.
        from: u8,
        /// The seat then.
        to: u8,
    },
    /// Their starting positions go with them.
    Follow {
        /// The seat now.
        from: u8,
        /// The seat then.
        to: u8,
    },
    /// Hold a seat, or let it go.
    Fix {
        /// Which.
        seat: u8,
        /// Hold or let go.
        fixed: bool,
    },
    /// Put a seat on a team.
    Team {
        /// Which.
        seat: u8,
        /// The team, 0 for none.
        team: u8,
    },
    /// A player leaves by the host's word.
    Remove {
        /// Where they sit.
        seat: u8,
        /// Their whole name, as the host read it. The server removes nobody
        /// else.
        player: String,
    },
    /// Nobody there any more.
    Open {
        /// Which.
        seat: u8,
    },
    /// The house AI there, at a level.
    House {
        /// Which.
        seat: u8,
        /// The level's key.
        level: &'static str,
    },
    /// A model the gateway runs.
    Model {
        /// Which.
        seat: u8,
        /// Its id in the gateway's offer.
        profile: String,
    },
    /// The room's name, chairs, rules and starting positions at once.
    Configure {
        /// How many chairs.
        chairs: usize,
        /// The name.
        name: String,
        /// The rest.
        setup: Box<RoomSetup>,
    },
    /// The decks of a chair.
    Decks {
        /// Which.
        seat: u8,
        /// Their ids; none gives an AI back what it plays by itself.
        decks: Vec<String>,
        /// The format of the host's own, which the table then goes by; empty
        /// for an AI's.
        format: String,
    },
    /// The ban list, or none.
    BanList {
        /// It.
        list: Option<BanList>,
    },
    /// A team's name; empty for its number.
    TeamName {
        /// Which.
        team: u8,
        /// It.
        name: String,
    },
    /// Copy the invitation.
    Invite,
    /// Give the room away.
    Host {
        /// To whom.
        seat: u8,
    },
    /// Start.
    Begin,
}

/// A list whose name one of the two does not know is taken for the same.
fn same_list(a: Option<&Listed>, b: Option<&Listed>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            a.builtin == b.builtin && (a.name == b.name || a.name.is_empty() || b.name.is_empty())
        }
        (a, b) => a.is_none() && b.is_none(),
    }
}

impl Table {
    /// The room as a listing shows it.
    #[must_use]
    pub fn of(game: &GameSummary, local: bool) -> Self {
        let mut setup = game.setup.clone();
        setup
            .seats
            .resize_with(game.seats.len(), RoomSeatSetup::default);
        let chairs = game.seats.iter().enumerate().map(|(at, seat)| {
            let model = seat.delegated_by.is_some()
                || seat.mcp_offer.is_some_and(|offer| offer.approved)
                || seat
                    .hosted
                    .as_ref()
                    .is_some_and(crate::lobby::hosted::HostedChair::standing);
            let kind = if model {
                Kind::Model
            } else if seat.kind == SeatKind::Ai {
                Kind::House
            } else if seat.taken {
                Kind::Person
            } else {
                Kind::Nobody
            };
            Chair {
                who: u8::try_from(at).unwrap_or(u8::MAX),
                kind,
                name: seat
                    .player
                    .clone()
                    .filter(|_| kind == Kind::Person)
                    .unwrap_or_default(),
                level: seat.ai.clone().filter(|_| kind == Kind::House),
                host: seat.host,
                you: seat.you,
                team: seat.team.unwrap_or(0),
                ready: seat.ready,
                deck: !seat.deck.is_empty(),
                decks: None,
                paired: false,
                brought: seat.delegated_by.clone(),
                removable: seat.removable && kind == Kind::Person,
            }
        });
        Self {
            id: game.id.clone(),
            chairs: chairs.collect(),
            name: game.name.clone(),
            setup,
            list: game.rules.list.as_ref().map(|list| Listed {
                builtin: list.builtin,
                name: list.name.clone().unwrap_or_default(),
            }),
            played: game
                .seats
                .iter()
                .find(|seat| seat.host)
                .map_or_default(|seat| seat.format.clone()),
            admits: (game.rules.all().formats.iter())
                .map(|one| one.format.clone())
                .collect(),
            labels: game.team_name_book().cloned().unwrap_or_default(),
            places: game.places.clone(),
            local,
        }
    }

    /// `now` with everybody named as here, so that a step still means who it
    /// meant: people by who they are wherever they sit, an AI or an empty
    /// chair by its seat. Whoever is new gets a name no step has.
    #[must_use]
    pub fn follow(&self, mut now: Self) -> Self {
        let mut added = self.next_who();
        let mut taken = Vec::new();
        for (at, chair) in now.chairs.iter_mut().enumerate() {
            let same = self.chairs.iter().enumerate().find(|(seat, before)| {
                !taken.contains(&before.who)
                    && (before.kind, before.you) == (chair.kind, chair.you)
                    && before.name == chair.name
                    && (chair.kind == Kind::Person || *seat == at)
            });
            chair.who = if let Some((_, before)) = same {
                before.who
            } else {
                added += 1;
                added - 1
            };
            taken.push(chair.who);
        }
        now
    }

    /// Whether `seen` is this room: the same people, AIs, teams, fixed seats,
    /// rules and names in the same places. Who is ready and what they play is
    /// their own and changes nothing here.
    #[must_use]
    pub fn agrees(&self, seen: &Self) -> bool {
        self.id == seen.id
            && self.chairs.len() == seen.chairs.len()
            && self.name == seen.name
            && self.setup == seen.setup
            && same_list(self.list.as_ref(), seen.list.as_ref())
            && self.fixed() == seen.fixed()
            && (1..=8).all(|team| self.labels.get(team) == seen.labels.get(team))
            && self.chairs.iter().zip(&seen.chairs).all(|(a, b)| {
                (a.kind, a.host, a.you, a.team) == (b.kind, b.host, b.you, b.team)
                    && a.name == b.name
                    && a.level == b.level
            })
    }

    /// The formats this table takes decks of; none where it takes any.
    #[must_use]
    pub fn held(&self) -> Vec<String> {
        // Two-Headed Giant says itself what its decks are.
        if !self.admits.is_empty() && !self.setup.two_headed_giant {
            return self.admits.clone();
        }
        let host = self.chairs.iter().find(|chair| chair.host);
        let host = host.map(|chair| (self.played.as_str(), chair.deck));
        let one = held(format_of(&self.setup, self.chairs.len(), host));
        one.map(str::to_owned).into_iter().collect()
    }

    fn fixed(&self) -> u8 {
        self.places.as_ref().map_or(0, |places| places.locked)
    }

    /// Whether a seat is fixed.
    #[must_use]
    pub fn pinned(&self, seat: u8) -> bool {
        self.places
            .as_ref()
            .is_some_and(|places| places.pinned(seat))
    }

    /// Where somebody sits now.
    #[must_use]
    pub fn seat_of(&self, who: u8) -> Option<u8> {
        let at = self.chairs.iter().position(|chair| chair.who == who)?;
        u8::try_from(at).ok()
    }

    /// Who sits at a seat.
    #[must_use]
    pub fn chair(&self, seat: u8) -> Option<&Chair> {
        self.chairs.get(usize::from(seat))
    }

    /// How the next chair added is named: after every seat there was.
    pub(super) fn next_who(&self) -> u8 {
        let last = self.chairs.iter().map(|chair| chair.who + 1).max();
        last.unwrap_or(0)
            .max(u8::try_from(self.chairs.len()).unwrap_or(8))
    }

    /// Whether the room can move who is there, or seat somebody there.
    #[must_use]
    pub fn movable(&self, chair: &Chair) -> bool {
        match chair.kind {
            Kind::Model => false,
            Kind::Nobody => !self.local,
            Kind::Person | Kind::House => true,
        }
    }

    fn occupants(&self) -> Vec<Occupant> {
        self.chairs
            .iter()
            .map(|chair| match chair.kind {
                Kind::Nobody if !self.local => Occupant::Open,
                Kind::Nobody | Kind::Model => Occupant::Bound,
                Kind::Person => Occupant::Player,
                Kind::House => Occupant::House,
            })
            .collect()
    }

    /// The seating command a press stands for, against the room's present
    /// revision; none for a press that is no move.
    #[must_use]
    pub fn command(&self, press: &Press) -> Option<SeatCommand> {
        let (from, to, action) = match *press {
            Press::Cancel { from, to } => (from, to, SeatAction::Cancel),
            Press::Place { from, to } => (from, to, SeatAction::Place),
            Press::Follow { from, to } => (from, to, SeatAction::Follow),
            Press::Fix { seat, fixed: true } => (seat, seat, SeatAction::Lock),
            Press::Fix { seat, fixed: false } => (seat, seat, SeatAction::Unlock),
            _ => return None,
        };
        Some(SeatCommand {
            revision: self.places.as_ref()?.revision,
            from,
            to,
            action,
        })
    }

    fn seating(&mut self, command: SeatCommand) -> Option<()> {
        let chairs = self.occupants();
        let actor = self.chairs.iter().position(|chair| chair.you)?;
        let outcome = self.places.as_mut()?.apply(
            Seating {
                actor: u8::try_from(actor).ok()?,
                host: true,
                chairs: &chairs,
            },
            command,
            &mut self.setup.seats,
        )?;
        if outcome == Outcome::Exchange {
            // Teams stay on the chairs; everything else goes with its owner.
            let (a, b) = (usize::from(command.from), usize::from(command.to));
            let teams = (self.chairs[a].team, self.chairs[b].team);
            self.chairs.swap(a, b);
            self.chairs[a].team = teams.0;
            self.chairs[b].team = teams.1;
        }
        if outcome != Outcome::Layout {
            self.unready();
        }
        Some(())
    }

    fn unready(&mut self) {
        for chair in &mut self.chairs {
            chair.ready &= chair.kind != Kind::Person;
        }
    }

    fn teams_moved(&mut self) {
        self.labels.membership_changed(
            self.chairs
                .iter()
                .map(|chair| chair.team)
                .filter(|team| *team > 0),
        );
    }

    /// Takes `press` as the room would. None where the room would refuse it;
    /// the copy is then of no more use.
    #[must_use]
    pub fn press(&mut self, press: &Press) -> Option<()> {
        if let Some(command) = self.command(press) {
            return self.seating(command);
        }
        match press {
            Press::Team { seat, team } => {
                let chair = self.chairs.get_mut(usize::from(*seat))?;
                if chair.team == *team || *team > 8 {
                    return None;
                }
                chair.team = *team;
                if let Some(places) = &mut self.places {
                    places.changed();
                }
                self.teams_moved();
                self.unready();
            }
            Press::Remove { seat, player } => {
                let at = usize::from(*seat);
                let chair = self.chairs.get(at)?;
                if !chair.removable || chair.you || player.is_empty() || chair.name != *player {
                    return None;
                }
                // As if they had stood up: everybody else stays ready, and a
                // program they brought goes with them.
                for chair in &mut self.chairs {
                    if chair.name == *player || chair.brought.as_ref() == Some(player) {
                        chair.leave();
                    }
                }
                if let Some(places) = &mut self.places {
                    places.vacate(at);
                }
            }
            Press::Open { seat } => {
                let local = self.local;
                let chair = self.chairs.get_mut(usize::from(*seat))?;
                if local || matches!(chair.kind, Kind::Person | Kind::Nobody) {
                    return None;
                }
                self.emptied(*seat, Kind::Nobody, None);
            }
            Press::House { seat, level } => {
                AIProfile::named(level)?;
                let chair = self.chairs.get_mut(usize::from(*seat))?;
                match chair.kind {
                    Kind::Person => return None,
                    Kind::House if chair.level.as_deref() == Some(*level) => return None,
                    Kind::House => {
                        chair.level = Some((*level).to_owned());
                        if let Some(places) = &mut self.places {
                            places.changed();
                        }
                        self.unready();
                    }
                    Kind::Nobody | Kind::Model => {
                        self.emptied(*seat, Kind::House, Some((*level).to_owned()));
                    }
                }
            }
            Press::Model { seat, .. } => {
                if self.chairs.get(usize::from(*seat))?.kind != Kind::Nobody || self.local {
                    return None;
                }
                self.emptied(*seat, Kind::Model, None);
            }
            Press::Configure {
                chairs,
                name,
                setup,
            } => return self.configure(*chairs, name, setup),
            Press::Decks {
                seat,
                decks,
                format,
            } => {
                let chair = self.chairs.get_mut(usize::from(*seat))?;
                let own = chair.you;
                if chair.kind == Kind::Person && !own || own && decks.len() != 1 {
                    return None;
                }
                chair.deck = true;
                chair.decks = Some(decks.clone());
                if own {
                    // A host with a deck counts as ready.
                    chair.ready = chair.host;
                    self.played.clone_from(format);
                }
            }
            Press::BanList { list } => {
                self.list = list.as_ref().map(|list| list.listed.clone());
                self.unready();
            }
            Press::TeamName { team, name } => {
                let command = TeamNameCommand {
                    revision: self.labels.revision,
                    team: *team,
                    name: name.clone(),
                };
                let teams: Vec<u8> = self.chairs.iter().map(|chair| chair.team).collect();
                self.labels.rename(&command, teams.into_iter()).ok()?;
            }
            Press::Host { seat } => {
                let next = self.chairs.get(usize::from(*seat))?;
                if next.kind != Kind::Person || next.host {
                    return None;
                }
                for (at, chair) in self.chairs.iter_mut().enumerate() {
                    chair.host = at == usize::from(*seat);
                }
            }
            Press::Invite | Press::Begin => {}
            // Seating commands, taken above where the room moves people.
            Press::Cancel { .. }
            | Press::Place { .. }
            | Press::Follow { .. }
            | Press::Fix { .. } => return None,
        }
        Some(())
    }

    /// A chair changes hands by the host's word: whoever is there now goes,
    /// and what the chair starts with stays on it.
    fn emptied(&mut self, seat: u8, kind: Kind, level: Option<String>) {
        let at = usize::from(seat);
        let chair = &mut self.chairs[at];
        chair.kind = kind;
        chair.level = level;
        chair.name.clear();
        chair.brought = None;
        chair.removable = false;
        chair.ready = kind == Kind::House;
        // An AI that has just come may be given what it had last time, so
        // what it plays is not known.
        chair.decks = None;
        chair.deck = kind == Kind::House;
        if let Some(places) = &mut self.places {
            places.vacate(at);
        }
        self.unready();
    }

    fn configure(&mut self, chairs: usize, name: &str, setup: &RoomSetup) -> Option<()> {
        setup.validate(chairs).ok()?;
        if name.chars().count() > 60
            || self
                .chairs
                .iter()
                .skip(chairs)
                .any(|chair| chair.kind == Kind::Person)
        {
            return None;
        }
        let mut next = setup.clone();
        next.seats.resize_with(chairs, RoomSeatSetup::default);
        let before = self.chairs.len();
        let changed = next != self.setup || before != chairs;
        if changed && let Some(places) = &mut self.places {
            places.changed();
            places.locked &= u8::MAX >> (8 - chairs.min(8));
        }
        let mut added = self.next_who();
        self.chairs.truncate(chairs);
        while self.chairs.len() < chairs {
            let who = added;
            added += 1;
            self.chairs.push(Chair {
                who,
                kind: if self.local {
                    Kind::House
                } else {
                    Kind::Nobody
                },
                name: String::new(),
                level: self.local.then(|| LEVEL.to_owned()),
                host: false,
                you: false,
                team: 0,
                ready: self.local,
                deck: self.local,
                decks: None,
                paired: false,
                brought: None,
                removable: false,
            });
        }
        let mut teams: Vec<Option<u8>> = self
            .chairs
            .iter()
            .map(|chair| (chair.team > 0).then_some(chair.team))
            .collect();
        self.labels.configure(
            before,
            self.setup.two_headed_giant,
            next.two_headed_giant,
            teams.iter_mut(),
        );
        for (chair, team) in self.chairs.iter_mut().zip(teams) {
            chair.team = team.unwrap_or(0);
        }
        name.clone_into(&mut self.name);
        self.setup = next;
        if changed {
            self.unready();
        }
        Some(())
    }
}
