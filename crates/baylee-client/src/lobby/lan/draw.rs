//! The LAN party's sheet on screen, drawn anew when what it says changes.

use super::{Act, Desk, Entry, ORDER, SEATS, words};
use crate::hud::{UiFonts, glyph, tf_bold};
use crate::lobby::{LobbyState, Press, header::kit_metrics};
use crate::shellkit::focus::{ShellField, Stop};
use crate::shellkit::{
    InputClass, Platform, ShellMetrics, Viewport,
    controls::{self, Kit, Live, Weight},
    metrics::px_fixed,
    surfaces::{self, SheetHeader, SheetWidth},
    text, tokens,
};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_party_client::room::{PartyView, Sitter, TableState, TableView};
use baylee_party_client::{Door, Firewall, InTheWay, Inside, Page, Question, Standing, Way};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use std::net::Ipv4Addr;

/// The scrim the sheet stands on.
#[derive(Component)]
pub(super) struct Root;

/// What the sheet was drawn from.
#[derive(PartialEq)]
pub(super) struct Drawn {
    lang: Lang,
    over_table: bool,
    metrics: ShellMetrics,
    page: Option<Page>,
    seats: u8,
    missing: Option<Phrase>,
}

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn draw(
    mut commands: Commands,
    state: Res<LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Res<UiFonts>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    input: Option<Res<InputClass>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    mut focus: Option<ResMut<InputFocus>>,
    fields: Query<&Entry>,
    roots: Query<Entity, With<Root>>,
    mut drawn: Local<Option<Drawn>>,
) {
    let phase = phase.map_or(crate::DuelPhase::Closed, |phase| *phase.get());
    let over_table = phase == crate::DuelPhase::Playing && state.lan.over_table;
    let shown = over_table || (state.lan.open && phase == crate::DuelPhase::Closed);
    if !(shown && super::offered(&state)) {
        if drawn.take().is_some() {
            for root in &roots {
                commands.entity(root).try_despawn();
            }
        }
        return;
    }
    let (width, height) = windows
        .iter()
        .next()
        .map_or((1024.0, 720.0), |w| (w.width(), w.height()));
    let step = settings.as_deref().map_or_default(|s| s.text_size);
    let input = input.as_deref().copied().unwrap_or_default();
    let metrics = if over_table {
        // The table's own scale is on already.
        let viewport = Viewport {
            width,
            height,
            platform: Platform::current(),
            input,
        };
        ShellMetrics::under(viewport, step, ui.map_or(1.0, |ui| ui.0))
    } else {
        kit_metrics(width, height, step, input)
    };
    // Between two changes only the window can ask for another sheet, so the
    // page is not copied to compare it.
    let looks = |old: &Drawn| old.metrics == metrics && old.over_table == over_table;
    if !state.is_changed() && drawn.as_ref().is_some_and(looks) {
        return;
    }
    let now = Drawn {
        lang: state.lobby.lang(),
        over_table,
        metrics,
        page: page(&state).cloned(),
        seats: state.lan.seats(),
        missing: state.lan.missing,
    };
    if drawn.as_ref() == Some(&now) {
        return;
    }
    // The caret stays in its field where the new sheet has it too.
    let caret = focus.as_deref().and_then(InputFocus::get);
    let caret = caret.and_then(|field| fields.get(field).ok()).copied();
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    let mut sheet = Sheet {
        kit: Kit {
            fonts: &fonts,
            m: now.metrics,
            language: now.lang,
        },
        lang: now.lang,
        desk: &state.lan,
        over_table,
        body: Vec::new(),
        foot: Vec::new(),
        entries: Vec::new(),
        commands: &mut commands,
    };
    sheet.write(now.page.as_ref());
    let entries = std::mem::take(&mut sheet.entries);
    sheet.stand();
    let first = entries.iter().find(|(entry, _)| Some(*entry) == caret);
    let first = first.or_else(|| {
        let empty = |(entry, _): &&(Entry, Entity)| state.lan.typed(*entry).is_empty();
        entries.iter().find(empty)
    });
    if let (Some((_, field)), Some(focus)) = (first, focus.as_deref_mut()) {
        focus.set(*field, FocusCause::Navigated);
    }
    *drawn = Some(now);
}

fn page(state: &LobbyState) -> Option<&Page> {
    let party = state.offline.as_ref()?.lan.as_ref()?;
    Some(party.page())
}

/// What guests type. A driven client keeps its party on this computer, where
/// there is no network to name.
fn address(door: &Door) -> Option<Ipv4Addr> {
    let here = cfg!(feature = "dev-control") && door.networks.is_empty();
    door.address().or(here.then_some(Ipv4Addr::LOCALHOST))
}

/// The chair somebody left at a running game that waits for them: its table's
/// number, and the chair.
fn left_alone(party: &PartyView, person: u32) -> Option<(u8, u8)> {
    if party.person(person).is_none_or(|person| person.here) {
        return None;
    }
    let playing = |table: &&TableView| table.state == TableState::Playing;
    party.tables.iter().filter(playing).find_map(|table| {
        let chair = table.chair_of(person)?;
        let waits = !table.chairs.get(usize::from(chair))?.stand_in;
        waits.then_some((table.number, chair))
    })
}

/// The sheet while it is written, from its head down.
struct Sheet<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    kit: Kit<'a>,
    lang: Lang,
    desk: &'a Desk,
    /// Whether a game goes on under it.
    over_table: bool,
    body: Vec<Entity>,
    foot: Vec<Entity>,
    entries: Vec<(Entry, Entity)>,
}

impl Sheet<'_, '_, '_> {
    fn write(&mut self, page: Option<&Page>) {
        let said = page.and_then(|page| words::page(page, self.lang));
        match page {
            None => self.ways(),
            Some(Page::Inside(inside)) => self.inside(inside),
            Some(Page::Answered(answered)) => {
                let hosts = [answered.host.as_str(), answered.party.as_str()];
                let hosts = Phrase::LanHosts.fill(self.lang, &hosts);
                self.say(&hosts, tokens::INK);
                self.quiet(Phrase::LanHostSees);
                if answered.standing == Standing::Open {
                    self.entry(Entry::Name, "name", glyph::PERSON, Phrase::LanYourName);
                    self.entry(Entry::Code, "code", glyph::LOCK, Phrase::LanCode);
                }
                self.problem(said);
                self.back();
                match answered.standing {
                    Standing::Open if answered.checking => {
                        let why = Phrase::LanChecking;
                        self.main(Phrase::LanComeIn, Act::ComeIn, "come-in", Some(why));
                    }
                    Standing::Open => self.main(Phrase::LanComeIn, Act::ComeIn, "come-in", None),
                    Standing::Wait(_) => {}
                    Standing::Locked | Standing::Full | Standing::Version => {
                        self.main(Phrase::UpdateTryAgain, Act::Again, "again", None);
                    }
                }
            }
            Some(Page::Over(_)) => {
                self.say(&said.unwrap_or_default(), tokens::INK);
                self.main(Phrase::ShellClose, Act::Leave, "leave", None);
            }
            Some(page @ (Page::NoAnswer(_) | Page::NotOpen(_))) => {
                self.say(&said.unwrap_or_default(), tokens::INK);
                self.back();
                if *page != Page::NotOpen(baylee_party_client::NotOpen::System) {
                    self.main(Phrase::UpdateTryAgain, Act::Again, "again", None);
                }
            }
            Some(Page::Firewall(step)) => self.firewall(*step),
            Some(Page::Knocking | Page::Opening) => {
                self.say(&said.unwrap_or_default(), tokens::INK);
                self.back();
            }
        }
    }

    /// The step before a party where the system lets nobody in yet.
    fn firewall(&mut self, step: Firewall) {
        let (said, means) = words::firewall(step);
        for phrase in said {
            self.say(phrase.text(self.lang), tokens::INK);
        }
        if let Some(means) = means {
            self.quiet(means);
        }
        let to_allow = matches!(step.rule, InTheWay::Missing | InTheWay::Blocked);
        match step.question {
            Question::Asking => self.back(),
            Question::NotYet | Question::No if to_allow => {
                let later = Phrase::LinkNotNow;
                self.footer(later, Weight::Secondary, Act::Leave, "leave", None);
                self.main(Phrase::LanAllow, Act::Allow, "allow", None);
            }
            Question::NotYet | Question::No => {
                self.back();
                self.main(Phrase::UpdateTryAgain, Act::Again, "again", None);
            }
        }
    }

    /// No party yet: to open one, or to join one.
    fn ways(&mut self) {
        self.entry(Entry::Name, "name", glyph::PERSON, Phrase::LanYourName);
        self.problem(None);
        self.caption(Phrase::LanOpenCaption);
        if super::hosts() {
            self.entry(Entry::Party, "party", glyph::TAG, Phrase::LanPartyName);
            let row = self.row();
            let label = Phrase::DraftSeats.text(self.lang);
            let label =
                controls::label(self.commands, self.kit, label, self.kit.m.text, tokens::INK);
            let sizes = SEATS.map(|seats| seats.to_string());
            let sizes: Vec<&str> = sizes.iter().map(String::as_str).collect();
            let picked = SEATS.iter().position(|seats| *seats == self.desk.seats());
            let choice = controls::segmented_compact(
                self.commands,
                self.kit,
                &sizes,
                picked.unwrap_or_default(),
                |at| {
                    (
                        Press::Lan(Act::Seats(SEATS[at])),
                        Stop::item(ORDER.name, "seats", u8::try_from(at).unwrap_or_default()),
                    )
                },
            );
            self.commands.entity(row).add_children(&[label, choice]);
            self.wide(Phrase::LanOpen, Act::Open, "open");
        } else {
            self.quiet(Phrase::LanNotHere);
        }
        self.rule();
        self.caption(Phrase::LanJoinCaption);
        self.entry(Entry::Address, "address", glyph::LINK, Phrase::LanAddress);
        self.wide(Phrase::LanLook, Act::Look, "look");
    }

    fn inside(&mut self, inside: &Inside) {
        let party = &inside.party;
        let host = party.person(party.host).map(|host| host.name.as_str());
        if inside.calling {
            let waits = Phrase::LanCalling.fill(self.lang, &[host.unwrap_or_default()]);
            self.say(&waits, tokens::GOLD);
        }
        if let Some(same) = &inside.same {
            let ask = [same.name.as_str(), &same.address.to_string()];
            let ask = Phrase::LanSame.fill(self.lang, &ask);
            self.say(&ask, tokens::INK);
            let row = self.row();
            for (phrase, yes) in [(Phrase::ActAnswerYes, true), (Phrase::ActAnswerNo, false)] {
                self.small(row, phrase, Act::Same(yes), ("same", u8::from(!yes)));
            }
            self.rule();
        }
        if let Some(door) = &inside.door {
            self.door(door, party.people.len() < 2);
        } else {
            let hosts = [host.unwrap_or_default(), party.name.as_str()];
            let hosts = Phrase::LanHosts.fill(self.lang, &hosts);
            self.say(&hosts, tokens::INK);
            self.quiet(Phrase::LanHostSees);
            self.quiet(Phrase::LanDeckShown);
        }
        let mut seated = false;
        for table in &party.tables {
            seated |= table.chair_of(party.you).is_some();
            let row = self.row();
            let number = table.number.to_string();
            let name = Phrase::LanTable.fill(self.lang, &[&number]);
            let name = format!("{name} · {}", words::table(table.state, self.lang));
            self.cell(row, &name, tokens::INK);
            let free = table.chairs.iter().any(|c| c.sitter == Sitter::Nobody);
            if free && table.state == TableState::Gathering && table.chair_of(party.you).is_none() {
                let at = ("sit", table.number);
                self.small(row, Phrase::LanSit, Act::Sit(table.number), at);
            }
        }
        self.caption(Phrase::LanPeople);
        let mut left = false;
        for (at, person) in (0..).zip(&party.people) {
            let row = self.row();
            let name = if person.here {
                person.name.clone()
            } else {
                Phrase::LanAway.fill(self.lang, &[&person.name])
            };
            let ink = if person.here {
                tokens::INK
            } else {
                tokens::MUTED
            };
            self.cell(row, &name, ink);
            if inside.hosting() && person.id != party.you {
                if let Some((table, chair)) = left_alone(party, person.id) {
                    let act = Act::LetHousePlay(table, chair);
                    self.small(row, Phrase::LanLetHousePlay, act, ("house", at));
                    left = true;
                }
                self.small(
                    row,
                    Phrase::LanRemove,
                    Act::Remove(person.id),
                    ("people", at),
                );
            }
        }
        if left {
            self.say(Phrase::LanAwayWaits.text(self.lang), tokens::GOLD);
        }
        if self.over_table {
            self.main(Phrase::LanToTable, Act::Close, "close", None);
            return;
        }
        if inside.hosting() {
            self.quiet(Phrase::LanEndsWith);
        }
        let (leave, weight) = if inside.hosting() {
            (Phrase::LanEnd, Weight::Danger)
        } else {
            (Phrase::LanLeave, Weight::Secondary)
        };
        self.footer(leave, weight, Act::Leave, "leave", None);
        if seated {
            self.main(Phrase::LanToTable, Act::Close, "close", None);
        }
    }

    /// What guests type, and who may come in.
    fn door(&mut self, door: &Door, alone: bool) {
        for said in words::door(door, alone, self.lang) {
            self.say(&said, tokens::GOLD);
        }
        if let (Some(address), Way::Open(code), None) = (address(door), &door.way, door.wall) {
            self.quiet(Phrase::LanReadOut);
            for line in [address.to_string(), code.0.clone()] {
                let line = self
                    .commands
                    .spawn((
                        Text::new(line),
                        tf_bold(self.kit.fonts, self.kit.m.head * 1.3),
                        TextColor(tokens::GOLD),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ))
                    .id();
                self.body.push(line);
            }
        }
        if door.networks.len() > 1 || door.address().is_none() {
            for (at, network) in (0..).zip(&door.networks) {
                let row = self.row();
                let mut name = format!("{} · {}", network.name, network.address);
                if network.tunnel {
                    name = format!("{name} · {}", Phrase::LanVpn.text(self.lang));
                }
                let ink = if network.open {
                    tokens::GOLD
                } else {
                    tokens::INK
                };
                self.cell(row, &name, ink);
                if !network.open {
                    let act = Act::Network(at);
                    self.small(row, Phrase::LanChooseThis, act, ("networks", at));
                }
            }
            if door.networks.iter().any(|network| network.tunnel) {
                self.quiet(Phrase::LanVpnMeans);
            }
        }
        // Behind a wall the door is locked, and neither button would change that.
        if door.wall.is_some() {
            self.rule();
            return;
        }
        let row = self.row();
        let shut = matches!(door.way, Way::Locked | Way::Guessed);
        if shut {
            self.small(row, Phrase::LanUnlock, Act::Lock(false), ("door", 0));
        } else {
            self.small(row, Phrase::LanLock, Act::Lock(true), ("door", 0));
            self.small(row, Phrase::LanNewCode, Act::NewCode, ("door", 1));
        }
        self.rule();
    }

    fn say(&mut self, said: &str, ink: Color) {
        let line = text::wrapping(self.commands, self.kit, said, self.kit.m.text, ink);
        self.body.push(line);
    }

    fn quiet(&mut self, phrase: Phrase) {
        let said = phrase.text(self.lang);
        let line = text::wrapping(
            self.commands,
            self.kit,
            said,
            self.kit.m.small,
            tokens::MUTED,
        );
        self.body.push(line);
    }

    /// What is missing or was refused, if anything is.
    fn problem(&mut self, said: Option<String>) {
        let missing = self
            .desk
            .missing
            .map(|phrase| phrase.text(self.lang).to_owned());
        if let Some(said) = missing.or(said) {
            self.say(&said, tokens::GOLD);
        }
    }

    fn caption(&mut self, phrase: Phrase) {
        let words = phrase.text(self.lang).to_uppercase();
        let caption = controls::label(
            self.commands,
            self.kit,
            &words,
            self.kit.m.small,
            tokens::GOLD,
        );
        self.body.push(caption);
    }

    fn rule(&mut self) {
        let rule = self
            .commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: px_fixed(1.0),
                    flex_shrink: 0.0,
                    margin: UiRect::vertical(self.kit.m.px(4.0)),
                    ..default()
                },
                BackgroundColor(tokens::BORDER),
                Pickable::IGNORE,
            ))
            .id();
        self.body.push(rule);
    }

    fn entry(&mut self, entry: Entry, stop: &'static str, icon: char, hint: Phrase) {
        let hint = hint.text(self.lang);
        let typed = self.desk.typed[entry as usize].as_str();
        let field = controls::field(
            self.commands,
            self.kit,
            icon,
            typed,
            hint,
            (
                entry,
                Press::Lan(Act::Type(entry)),
                ShellField::new(typed, hint),
                Stop::new(ORDER.name, stop),
            ),
        );
        self.entries.push((entry, field));
        self.body.push(field);
    }

    /// A line with something to press at its end.
    fn row(&mut self) -> Entity {
        let row = self
            .commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: self.kit.m.px(8.0),
                    row_gap: self.kit.m.px(4.0),
                    flex_wrap: FlexWrap::Wrap,
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        self.body.push(row);
        row
    }

    fn cell(&mut self, row: Entity, said: &str, ink: Color) {
        let cell = text::wrapping(self.commands, self.kit, said, self.kit.m.text, ink);
        self.commands.entity(row).add_child(cell);
    }

    fn small(&mut self, row: Entity, phrase: Phrase, act: Act, (stop, at): (&'static str, u8)) {
        let button = controls::button(
            self.commands,
            self.kit,
            phrase.text(self.lang),
            Weight::Secondary,
            Live::Yes,
            None,
            (Press::Lan(act), Stop::item(ORDER.name, stop, at)),
        );
        self.commands.entity(row).add_child(button);
    }

    /// A button as wide as the sheet.
    fn wide(&mut self, phrase: Phrase, act: Act, stop: &'static str) {
        let button = controls::button(
            self.commands,
            self.kit,
            phrase.text(self.lang),
            Weight::Primary,
            Live::Yes,
            None,
            (Press::Lan(act), Stop::new(ORDER.name, stop)),
        );
        self.commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut node| node.width = Val::Percent(100.0));
        self.body.push(button);
    }

    fn back(&mut self) {
        self.footer(Phrase::Back, Weight::Secondary, Act::Leave, "leave", None);
    }

    fn main(&mut self, phrase: Phrase, act: Act, stop: &'static str, why: Option<Phrase>) {
        self.footer(phrase, Weight::Primary, act, stop, why);
    }

    fn footer(
        &mut self,
        phrase: Phrase,
        weight: Weight,
        act: Act,
        stop: &'static str,
        why: Option<Phrase>,
    ) {
        let live = why.map_or(Live::Yes, |why| Live::No(why.text(self.lang)));
        let button = controls::button(
            self.commands,
            self.kit,
            phrase.text(self.lang),
            weight,
            live,
            None,
            (Press::Lan(act), Stop::new(ORDER.name, stop)),
        );
        self.foot.push(button);
    }

    /// Stands the sheet on its scrim.
    fn stand(self) {
        let header = SheetHeader::new(Phrase::LanTitle.text(self.lang))
            .icon(glyph::LINK)
            .subtitle(Phrase::LanLead.text(self.lang))
            .close((Press::Lan(Act::Close), Stop::new(ORDER.name, "close")));
        let surface = surfaces::sheet_box_headed(
            self.commands,
            self.kit,
            SheetWidth::Small,
            header,
            &self.body,
            &self.foot,
            (),
        );
        self.commands
            .entity(surface)
            .insert(Press::Lan(Act::Nothing));
        let root = surfaces::scrim(
            self.commands,
            self.kit,
            tokens::z::SHEET + 1,
            Press::Lan(Act::Close),
            surface,
        );
        self.commands.entity(root).insert(Root);
    }
}
