//! The Create-table page: a table that builds itself. On the left the table
//! from above with its name, its password and its seats; on the right four
//! questions in order, what is played, with which decks, what is added and
//! the details, folded to one line; at the foot the table in one sentence and
//! the button that opens it. A narrower window stands the same parts under
//! each other. **Edit rules** over a room is the same page without the
//! parts only a new table has.

#[allow(clippy::wildcard_imports)] // the Play screen's own vocabulary
use super::*;
mod inputs;
pub(in crate::lobby) mod last;
pub(in crate::lobby) mod marks;
pub(in crate::lobby) mod questions;
pub(in crate::lobby) mod seats;
pub(in crate::lobby) mod strip;
use crate::lobby::form::{self, Tone};
use baylee_client_core::assistant::Filled;
use baylee_core::preset::{LoopPolicy, TableMode};
use client_core::lobby::tablerules::{bans_said, terms_of};

/// The page's width in two columns, in the kit's units.
const WIDE: f32 = 1180.;
/// The left column: the table.
const TABLE: f32 = 360.;
/// How tall the page stands at most: what it holds with every row it can
/// unfold but the details, which scroll.
const TALL: f32 = 752.;

/// Whether the form stands its captions over their controls: the frames
/// `lobby::form` stacks.
fn stacked(kit: Kit) -> bool {
    matches!(kit.m.frame, ShellFrame::Phone | ShellFrame::Compact)
}

/// Whether the page stands on a phone held sideways: the table and the button
/// left, the questions right.
fn on_a_phone(kit: Kit) -> bool {
    kit.m.frame == ShellFrame::Phone
}

/// Whether the page has its two columns.
fn split(kit: Kit) -> bool {
    matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast) && !kit.m.touch()
}

fn column(commands: &mut Commands, gap: Val, parts: &[Entity]) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: gap,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(parts)
        .id()
}

/// A caption over its control in the narrow left column, and beside it
/// everywhere else.
fn labelled(
    commands: &mut Commands,
    kit: Kit,
    over: bool,
    caption: &[Entity],
    content: &[Entity],
) -> Entity {
    if !over {
        return form::row_with(commands, kit, caption, content);
    }
    let title = form::beside(commands, kit, caption);
    let mut parts = vec![title];
    parts.extend_from_slice(content);
    column(commands, kit.m.px(4.), &parts)
}

/// The page's parts, drawn from one draft.
struct Page<'a> {
    kit: Kit<'a>,
    metrics: Metrics,
    state: &'a LobbyState,
    draft: &'a TableDraft,
    editing: bool,
    columns: bool,
}

impl<'a> Page<'a> {
    /// What a caption is written with: a small line over its field in the
    /// table's column, the form's own size beside one.
    fn quiet(&self) -> Kit<'a> {
        let mut kit = self.kit;
        if self.columns {
            kit.m.text = kit.m.small;
        }
        kit
    }

    fn marked(
        &self,
        commands: &mut Commands,
        kit: Kit,
        text: Phrase,
        field: Filled,
    ) -> Vec<Entity> {
        create_assist::caption(
            commands,
            kit,
            self.kit.lang(),
            text.text(self.kit.lang()),
            create_assist::marked(self.state, field),
        )
    }

    /// The table's name, its password and its seats.
    fn identity(&self, commands: &mut Commands) -> Vec<Entity> {
        let mut rows = self.names(commands);
        rows.push(self.seat_count(commands));
        rows
    }

    /// The table's name and its password.
    fn names(&self, commands: &mut Commands) -> Vec<Entity> {
        let (kit, lobby) = (self.kit, &self.state.lobby);
        let lang = kit.lang();
        let field = |commands: &mut Commands, field, mask, lead, hint| {
            text_field(
                commands,
                kit.fonts,
                self.metrics,
                "",
                &FieldLook {
                    buffer: lobby.buffer(field),
                    focused: lobby.focus() == field && lobby.typing_here(),
                    mask,
                    press: Press::Shared(SharedPress::Focus(field)),
                    lead,
                    hint,
                    tail: None,
                },
            )
        };
        let name = field(commands, Field::RoomName, None, None, None);
        orders::field(commands, name, &orders::CREATE, "name");
        // Beside the password it is as high as that is with its eye.
        commands
            .entity(name)
            .entry::<Node>()
            .and_modify(|mut n| n.flex_grow = 1.);
        let caption = self.marked(commands, self.quiet(), Phrase::SheetName, Filled::Name);
        let mut rows = vec![labelled(commands, kit, self.columns, &caption, &[name])];
        if self.state.can_play_online() {
            let password = field(
                commands,
                Field::RoomPassword,
                Some(Masked {
                    field: Some(Field::RoomPassword),
                    shown: lobby.showing(Field::RoomPassword),
                }),
                Some(crate::hud::glyph::LOCK),
                Some(Phrase::SheetNoPassword.text(lang)),
            );
            orders::field(commands, password, &orders::CREATE, "password");
            let access = form::caption(commands, self.quiet(), Phrase::PlayPassword.text(lang));
            rows.push(labelled(
                commands,
                kit,
                self.columns,
                &[access],
                &[password],
            ));
        }
        rows
    }

    /// The table's name as a phone says it over the table: a line that opens
    /// the two fields, with a lock where it has a password.
    fn name_line(&self, commands: &mut Commands) -> Entity {
        let (kit, lobby) = (self.kit, &self.state.lobby);
        let name = lobby.field(Field::RoomName);
        let name = if name.trim().is_empty() {
            Phrase::SheetName.text(kit.lang())
        } else {
            name
        };
        let name = controls::label(commands, kit, name, kit.m.text, tokens::INK);
        commands.entity(name).insert((
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 1.,
                min_width: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
        ));
        let locked = !lobby.field(Field::RoomPassword).is_empty();
        let marks = [locked.then_some(crate::hud::glyph::LOCK), Some('\u{f304}')];
        let mut parts = vec![name];
        for mark in marks.into_iter().flatten() {
            let mark = commands
                .spawn((
                    Text::new(mark.to_string()),
                    crate::hud::icon_tf(kit.fonts, kit.m.small),
                    TextColor(tokens::ACCENT),
                    Pickable::IGNORE,
                ))
                .id();
            parts.push(mark);
        }
        let press = Press::Play(PlayPress::Naming);
        let line = quiet_line(commands, kit, &parts, press);
        commands
            .entity(line)
            .insert(NamesFolded(!self.state.play.naming));
        orders::stop(commands, line, &orders::CREATE, "naming");
        line
    }

    /// How many chairs: every number the lobby knows, and dimmed with the
    /// reason the ones the type does not take.
    fn seat_count(&self, commands: &mut Commands) -> Entity {
        let (kit, draft) = (self.kit, self.draft);
        let lang = kit.lang();
        let mut caption = self.marked(
            commands,
            self.quiet(),
            Phrase::SeatsCaption,
            Filled::Players,
        );
        let row = draft.kind.row();
        let minimum = minimum(self.state);
        // A phone asks for them further down.
        let stop = if on_a_phone(kit) { "chairs" } else { "players" };
        let mut content = Vec::new();
        if kit.m.frame == ShellFrame::Compact {
            // Seven counts do not fit an upright page; a phone held sideways
            // has the width, and one tap instead of six.
            let players = controls::stepper(
                commands,
                kit,
                &draft.players.to_string(),
                Press::Play(PlayPress::StepPlayers(false)),
                Press::Play(PlayPress::StepPlayers(true)),
            );
            let shut = [
                !draft
                    .kind
                    .seats()
                    .any(|n| n >= minimum && n < draft.players),
                false,
                !draft
                    .kind
                    .seats()
                    .any(|n| n >= minimum && n > draft.players),
            ];
            let why = if minimum > client_core::lobby::MIN_CHAIRS {
                Phrase::SeatsOccupied.text(lang)
            } else {
                row.about.text(lang)
            };
            shut_segments(commands, kit, players, &shut, why);
            orders::items_of(commands, players, &orders::CREATE, stop);
            content.push(players);
        } else {
            let counts: Vec<usize> = (minimum..=client_core::lobby::MAX_CHAIRS).collect();
            let words: Vec<String> = counts.iter().map(usize::to_string).collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let chosen = counts.iter().position(|n| *n == draft.players);
            let players =
                controls::segmented(commands, kit, &words, chosen.unwrap_or(words.len()), |at| {
                    Press::Play(PlayPress::Players(counts[at]))
                });
            let shut: Vec<bool> = counts
                .iter()
                .map(|n| draft.kind.game(*n).is_none())
                .collect();
            let least = draft.kind.seats().min().unwrap_or_default();
            let most = draft.kind.seats().max().unwrap_or_default();
            let takes = if least == most {
                most.to_string()
            } else {
                format!("{least}\u{2013}{most}")
            };
            let why = Phrase::SeatsTaken.fill(lang, &[row.name.text(lang), &takes]);
            shut_segments(commands, kit, players, &shut, &why);
            orders::items_of(commands, players, &orders::CREATE, stop);
            content.push(players);
        }
        if minimum > client_core::lobby::MIN_CHAIRS {
            content.push(form::said(
                commands,
                kit,
                Tone::Plain,
                Phrase::SeatsOccupied.text(lang),
            ));
        }
        if let Some(wished) = draft.wished.players {
            let said =
                Phrase::SeatsForced.fill(lang, &[&wished.to_string(), &draft.players.to_string()]);
            if self.columns {
                // At the end of the caption's line, where it takes no room.
                let said = controls::label(commands, kit, &said, kit.m.small, tokens::ACCENT);
                commands.entity(said).insert(Node {
                    margin: UiRect::left(Val::Auto),
                    flex_shrink: 0.,
                    ..default()
                });
                caption.push(said);
            } else {
                content.push(form::said(commands, kit, Tone::Plain, &said));
            }
        }
        labelled(commands, kit, self.columns, &caption, &content)
    }

    /// The details in one line: life, mulligans, clock, watching, bans.
    fn details_said(&self) -> String {
        let (lang, state, draft) = (self.kit.lang(), self.state, self.draft);
        let mut said = vec![
            Phrase::SaidLife.fill(lang, &[&draft.life.to_string()]),
            Phrase::RulesMulligans.fill_count(lang, usize::from(draft.mulligans), &[]),
        ];
        if state.can_play_online() && !self.editing {
            let clocks = state.lobby.clocks();
            said.extend(draft.clock.seconds(&clocks).map(|secs| match secs {
                0 => inputs::clock_words(lang, 0),
                _ => Phrase::SaidClock.fill(lang, &[&inputs::clock_words(lang, secs)]),
            }));
            let watched = draft.watchable(state.lobby.field(Field::RoomPassword));
            said.push(
                if watched {
                    Phrase::WatchOpen
                } else {
                    Phrase::WatchShut
                }
                .text(lang)
                .to_owned(),
            );
        }
        let terms = terms_of(&draft.rules, state.lobby.builder().lists(), None);
        said.push(bans_said(lang, &terms));
        said.join(" \u{b7} ")
    }

    /// The fourth question: one line that unfolds to its rows.
    fn details(&self, commands: &mut Commands) -> Entity {
        let (kit, state, draft) = (self.kit, self.state, self.draft);
        let lang = kit.lang();
        let open = state.play.details || inputs::invalid(state).is_some();
        // Unfolded, the rows say it.
        let said = (!open).then(|| self.details_said());
        let fold = details_line(commands, kit, said.as_deref());
        let mut answers = vec![fold];
        if let Some(wished) = draft.wished.life {
            let said = Phrase::LifeForced.fill(
                lang,
                &[
                    draft.kind.row().name.text(lang),
                    &draft.life.to_string(),
                    &wished.to_string(),
                ],
            );
            answers.push(form::said(commands, kit, Tone::Plain, &said));
        }
        if open {
            answers.push(inputs::life(commands, kit, self.metrics, state, draft));
            answers.push(inputs::mulligans(commands, kit, state, draft));
            let online = state.can_play_online() && !self.editing;
            if online {
                answers.push(inputs::clock(commands, kit, self.metrics, state, draft));
            }
            let caption = self.marked(commands, kit, Phrase::CreateLoops, Filled::Loops);
            answers.push(loops(commands, kit, draft, &caption));
            if online {
                let caption = self.marked(commands, kit, Phrase::WatchCaption, Filled::Spectators);
                let password = state.lobby.field(Field::RoomPassword);
                let watch = if password.is_empty() {
                    spectator_toggle(commands, kit, draft.watchable(password))
                } else {
                    controls::label(
                        commands,
                        kit,
                        Phrase::TableWatchOff.text(kit.lang()),
                        kit.m.small,
                        tokens::MUTED,
                    )
                };
                answers.push(form::row_with(commands, kit, &caption, &[watch]));
            }
            answers.push(table_rules(commands, kit, state, draft));
        }
        column(commands, kit.m.px(10.), &answers)
    }

    /// The four questions, in order. A phone asks for the seats after what
    /// is played, for its table has no room for them.
    fn questions(&self, commands: &mut Commands) -> Vec<Entity> {
        let (kit, state, draft) = (self.kit, self.state, self.draft);
        let mut asked = vec![questions::kinds(commands, kit, state, draft, self.editing)];
        if on_a_phone(kit) {
            asked.push(self.seat_count(commands));
        }
        asked.push(questions::decks(commands, kit, state, draft));
        asked.extend(questions::modes(commands, kit, state, draft));
        asked.push(self.details(commands));
        asked
    }

    /// The table in one sentence.
    fn sentence(&self, commands: &mut Commands, justify: Justify) -> Entity {
        let kit = self.kit;
        // A number stays with its word where the sentence breaks.
        let life = self.draft.life_words(kit.lang());
        let lands = Phrase::ModeFiveLandsSaid.text(kit.lang());
        let said = [life.as_str(), lands]
            .into_iter()
            .fold(self.draft.sentence(kit.lang()), |said, words| {
                said.replace(words, &words.replace(' ', "\u{a0}"))
            });
        commands
            .spawn((
                Text::new(said),
                crate::hud::tf(kit.fonts, kit.m.text),
                TextColor(tokens::INK),
                TextLayout::new(justify, bevy::text::LineBreak::WordBoundary),
                // Two lines are no higher than the button beside them.
                bevy::text::LineHeight::RelativeToFont(1.08),
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    }

    /// The quiet way out and the one button that opens the table.
    fn actions(&self, commands: &mut Commands) -> [Entity; 2] {
        let (kit, state) = (self.kit, self.state);
        let lang = kit.lang();
        let cancel = controls::button(
            commands,
            kit,
            Phrase::SheetCancel.text(lang),
            if self.columns {
                Weight::Ghost
            } else {
                Weight::Secondary
            },
            Live::Yes,
            None,
            Press::Play(PlayPress::CloseSheet),
        );
        let open = controls::button_with_icon(
            commands,
            kit,
            if self.editing {
                crate::hud::glyph::CHECK
            } else {
                crate::hud::glyph::PLUS
            },
            if self.editing {
                Phrase::SheetApply
            } else {
                Phrase::SheetOpenTable
            }
            .text(lang),
            Weight::Primary,
            if let Some(reason) = inputs::invalid(state) {
                Live::No(reason.text(lang))
            } else if state.lobby.busy() {
                Live::No(Phrase::VeilTalking.text(lang))
            } else {
                Live::Yes
            },
            Some("Enter"),
            Press::Play(PlayPress::Open),
        );
        orders::stop(commands, cancel, &orders::CREATE, "cancel");
        orders::stop(commands, open, &orders::CREATE, "open");
        [cancel, open]
    }
}

/// Shuts the segments of a control that cannot be chosen: dimmed, without a
/// press, and with the reason for whoever rests the pointer on one.
fn shut_segments(commands: &mut Commands, kit: Kit, control: Entity, shut: &[bool], why: &str) {
    let tips: Vec<Option<Entity>> = shut
        .iter()
        .map(|shut| shut.then(|| controls::tooltip(commands, kit, why)))
        .collect();
    commands.queue(move |world: &mut World| {
        let segments: Vec<Entity> = world
            .get::<Children>(control)
            .map_or_default(|children| children.iter().collect());
        for (segment, tip) in segments.into_iter().zip(tips) {
            let Some(tip) = tip else { continue };
            world
                .entity_mut(segment)
                .remove::<Press>()
                .insert(controls::Tooltip(tip));
            let faces: Vec<Entity> = world
                .entity(segment)
                .get::<Children>()
                .map_or_default(|children| children.iter().collect());
            for face in faces {
                world.entity_mut(face).remove::<(
                    crate::ambience::Feel,
                    crate::ambience::FeelBorder,
                    crate::ambience::ClickPulse,
                )>();
                let words: Vec<Entity> = world
                    .entity(face)
                    .get::<Children>()
                    .map_or_default(|children| children.iter().collect());
                for word in words {
                    if let Some(mut ink) = world.get_mut::<TextColor>(word) {
                        // Blended in linear light, where a tenth reads as a third.
                        ink.0 = tokens::DISABLED.with_alpha(0.10);
                    }
                }
            }
        }
    });
}

/// "Details", what they come to while they are folded (`said`), and which way
/// the fold stands. All of it is one press.
fn details_line(commands: &mut Commands, kit: Kit, said: Option<&str>) -> Entity {
    let title = commands
        .spawn((
            Text::new(Phrase::AskDetails.text(kit.lang())),
            crate::hud::tf_bold(kit.fonts, kit.m.text * 1.15),
            bevy::text::LineHeight::RelativeToFont(1.1),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let fold = commands
        .spawn((
            Text::new(
                if said.is_none() {
                    crate::hud::glyph::CHEVRON_UP
                } else {
                    crate::hud::glyph::CHEVRON_DOWN
                }
                .to_string(),
            ),
            crate::hud::icon_tf(kit.fonts, kit.m.small),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    let said = quiet_words(commands, kit, said.unwrap_or_default(), tokens::MUTED);
    let press = Press::Play(PlayPress::Details);
    let hit = quiet_line(commands, kit, &[title, said, fold], press);
    orders::stop(commands, hit, &orders::CREATE, "details");
    hit
}

/// The words of a [`quiet_line`], which take what room its ends leave.
fn quiet_words(commands: &mut Commands, kit: Kit, said: &str, ink: Color) -> Entity {
    let said = controls::label(commands, kit, said, kit.m.small, ink);
    form::fit_label(commands, said, Justify::Left);
    commands.entity(said).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.;
        n.flex_basis = px(0);
    });
    said
}

/// A line that is pressed as a whole and has no face until the pointer rests
/// on it.
fn quiet_line(commands: &mut Commands, kit: Kit, parts: &[Entity], press: Press) -> Entity {
    let row = commands
        .spawn((
            Role::Segment,
            Node {
                width: percent(100),
                min_height: px_fixed(kit.m.control),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(14.),
                padding: UiRect::axes(kit.m.px(10.), kit.m.px(4.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::ambience::Feel::rising_to(Color::NONE, tokens::HOVER),
        ))
        .add_children(parts)
        .id();
    let hit = controls::hit(commands, kit, row, press);
    commands
        .entity(hit)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.align_items = AlignItems::Stretch;
            // Its words stand where its neighbours' do, and the lit ground
            // reaches past them.
            node.margin = UiRect::horizontal(kit.m.px(-10.));
        });
    hit
}

/// Whether the table may be watched: the eye, the words and the switch are
/// one press.
fn spectator_toggle(commands: &mut Commands, kit: Kit, on: bool) -> Entity {
    let hit = controls::toggle(commands, kit, on, Press::Play(PlayPress::Spectators));
    let (glyph, said, ink) = if on {
        (crate::hud::glyph::EYE, Phrase::TableWatchOn, tokens::ACCENT)
    } else {
        (
            crate::hud::glyph::EYE_SLASH,
            Phrase::TableWatchOff,
            tokens::MUTED,
        )
    };
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(ink),
            Node {
                width: kit.m.px(24.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let said = controls::label(commands, kit, said.text(kit.lang()), kit.m.small, ink);
    commands
        .entity(hit)
        .add_children(&[icon, said])
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.column_gap = kit.m.px(10.);
            node.align_self = AlignSelf::FlexStart;
        });
    orders::stop(commands, hit, &orders::CREATE, "spectators");
    hit
}

fn loops(commands: &mut Commands, kit: Kit, draft: &TableDraft, caption: &[Entity]) -> Entity {
    let policy = draft.loops();
    let policies = [
        LoopPolicy::Off,
        LoopPolicy::RunOnceThenBreak,
        LoopPolicy::CompRulesDraw,
    ];
    let at = policies
        .iter()
        .position(|p| *p == policy)
        .unwrap_or_default();
    let choices = controls::segmented(
        commands,
        kit,
        &[
            Phrase::TableLoopsOff.text(kit.lang()),
            Phrase::TableLoopsBreak.text(kit.lang()),
            Phrase::TableLoopsDraw.text(kit.lang()),
        ],
        at,
        |i| Press::Play(PlayPress::LoopPolicy(policies[i])),
    );
    if let Some(why) = draft.loops_forced(kit.lang()) {
        let shut = policies.map(|one| one != policy);
        shut_segments(commands, kit, choices, &shut, &why);
    }
    orders::items_of(commands, choices, &orders::CREATE, "loops");
    let help = [
        Phrase::TableLoopsOffHint,
        Phrase::TableLoopsBreakHint,
        Phrase::TableLoopsDrawHint,
    ][at];
    let hint = form::status(commands, kit, Tone::Plain, help.text(kit.lang()));
    form::row_with(commands, kit, caption, &[choices, hint])
}

/// What the table holds a deck to, and the way to change it: one line.
fn table_rules(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    draft: &TableDraft,
) -> Entity {
    let caption = form::caption(commands, kit, Phrase::RulesBans.text(kit.lang()));
    let value = state.lobby.draft_rules_value(draft);
    let value = quiet_words(commands, kit, &value, tokens::INK);
    let on = commands
        .spawn((
            Text::new("\u{203a}"),
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    let press = Press::Room(crate::lobby::room::RoomPress::OpenLists);
    let open = quiet_line(commands, kit, &[value, on], press);
    orders::stop(commands, open, &orders::CREATE, "rules");
    form::row_with(commands, kit, &[caption], &[open])
}

/// The page for a new table, and the same over an open room (`editing`): the
/// room's rules, applied.
#[allow(clippy::too_many_arguments)] // the shell's own, and the draft
pub(super) fn create_sheet(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
    draft: &TableDraft,
    editing: bool,
    scrolled: &Scrolled,
) {
    let (kit, metrics) = form::table_targets(kit, metrics);
    let lang = kit.lang();
    let phone = on_a_phone(kit);
    let columns = split(kit) || phone;
    let page = Page {
        kit,
        metrics,
        state,
        draft,
        editing,
        columns,
    };
    let mut header = surfaces::SheetHeader::new(
        if editing {
            Phrase::SheetEditRules
        } else {
            Phrase::CreateTable
        }
        .text(lang),
    )
    .icon_colored(
        if editing {
            crate::hud::glyph::GEAR
        } else {
            crate::hud::glyph::CHAIR
        },
        tokens::GOLD,
    );
    // Quiet, side by side at the head's end: what fills the whole page.
    let mut fills = Vec::new();
    if !editing {
        fills.extend(last::button(commands, kit, state, draft));
    }
    let assistant = if create_assist::shown(state, editing) {
        fills.push(create_assist::button(commands, kit));
        create_assist::open(state).then(|| create_assist::block(commands, state, metrics, kit))
    } else {
        None
    };
    if !fills.is_empty() {
        let row = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(4.),
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&fills)
            .id();
        header = header.trailing(row);
    }
    let header = header.close(Press::Play(PlayPress::CloseSheet));
    let marker = (
        Scrollable(List::TableRules),
        ScrollPosition(Vec2::new(0.0, scrolled.get(List::TableRules))),
    );
    let surface = if phone {
        hand_held(commands, &page, header, assistant, marker)
    } else if columns {
        two_columns(commands, &page, header, assistant, marker)
    } else {
        one_column(commands, &page, header, assistant, marker)
    };
    let width = if columns {
        WIDE
    } else if kit.m.touch() {
        1056.
    } else {
        880.
    };
    let narrow = stacked(kit);
    commands
        .entity(surface)
        .entry::<Node>()
        .and_modify(move |mut n| {
            if !narrow {
                n.width = kit.m.px(width);
            }
        });
    let scrim = surfaces::sheet(commands, surface);
    commands
        .entity(scrim)
        .insert(Press::Play(PlayPress::CloseSheet));
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}

/// The table on the left, the questions on the right with a scrollbar of
/// their own, the sentence at the foot. The page stands as tall whatever is
/// chosen, so nothing in it moves but what unfolds.
fn two_columns(
    commands: &mut Commands,
    page: &Page<'_>,
    header: surfaces::SheetHeader<'_, Press>,
    assistant: Option<Entity>,
    marker: impl Bundle,
) -> Entity {
    let kit = page.kit;
    // The table stands in the middle of what its fields leave, and they end
    // where the questions do.
    let table = seats::large(commands, kit, page.state, page.draft, &seats::LARGE);
    let table = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(table)
        .id();
    let mut left = vec![table];
    left.extend(page.identity(commands));
    let left = column(commands, kit.m.px(12.), &left);
    commands
        .entity(left)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.width = kit.m.px(TABLE);
            n.padding.bottom = kit.m.px(4.);
        });
    let mut asked: Vec<Entity> = Vec::new();
    let types = usize::from(assistant.is_some());
    let parts: Vec<Entity> = assistant
        .into_iter()
        .chain(page.questions(commands))
        .collect();
    for (at, part) in parts.into_iter().enumerate() {
        // Controls press closer on the next question than words do, so what
        // is left over goes there first.
        if at == types + 1 && !page.draft.asks().is_empty() {
            asked.push(air(commands, 1000., px(0), kit.m.px(10.)));
        }
        if at > 0 {
            asked.push(air(commands, 1., kit.m.px(8.), Val::Auto));
        }
        asked.push(part);
    }
    let asked = column(commands, px(0), &asked);
    commands
        .entity(asked)
        .entry::<Node>()
        .and_modify(move |mut n| {
            // Room for a lit edge, for a chip in the first line and for the
            // bar beside it.
            n.padding = UiRect {
                left: kit.m.px(2.),
                right: px_fixed(kit.m.pad),
                top: kit.m.px(4.),
                bottom: kit.m.px(4.),
            };
            // A taller window gives its room to the air between the questions,
            // and the last one ends where the table's column does.
            n.min_height = percent(100);
            // It scrolls by what it holds, not by the narrowest a line of it
            // could be (`surfaces::sheet_box_filled`).
            n.overflow = Overflow::clip_y();
        });
    let asked = scrolling(commands, kit, asked, marker);
    // What the left column holds, which has no bar.
    let least = kit.m.px(LEAST);
    let body = side_by_side(commands, [left, asked], kit.m.px(34.), least);
    commands
        .entity(body)
        .entry::<Node>()
        .and_modify(move |mut n| {
            // The first question and the last need less air to the sheet's
            // lines than words on a bare sheet would.
            n.margin = UiRect::vertical(kit.m.px(-11.));
        });
    let [cancel, open] = page.actions(commands);
    let sentence = page.sentence(commands, Justify::Right);
    commands
        .entity(sentence)
        .entry::<Node>()
        .and_modify(move |mut n| {
            // Its second line does not lift the foot.
            n.margin = UiRect::vertical(kit.m.px(-2.));
        });
    let foot = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(20.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[cancel, sentence, open])
        .id();
    solid_sheet(commands, kit, header, body, &[foot])
}

/// Air between two questions, `least` high: it grows by its `share` of the
/// height the column has left over, up to `most`.
fn air(commands: &mut Commands, share: f32, least: Val, most: Val) -> Entity {
    commands
        .spawn((
            Node {
                flex_grow: share,
                flex_shrink: 0.,
                flex_basis: least,
                max_height: most,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The questions with a scrollbar of their own.
fn scrolling(commands: &mut Commands, kit: Kit, asked: Entity, marker: impl Bundle) -> Entity {
    let scroller = commands
        .spawn((
            Role::Scroll,
            surfaces::SheetScroller,
            Pickable::default(),
            Node {
                flex_direction: FlexDirection::Column,
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            marker,
        ))
        .add_child(asked)
        .id();
    let band = crate::lobby::scrollbars::band_overlaid(commands, scroller, false, kit.m.pad);
    commands
        .entity(band)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.width = Val::Auto;
            n.flex_grow = 1.;
            n.flex_basis = px(0);
            n.min_width = px(0);
            n.margin.right = px_fixed(-kit.m.pad);
        });
    band
}

/// The table's column and the questions'. They are as tall as the sheet
/// leaves them, whatever they hold: the questions scroll, not the page.
fn side_by_side(commands: &mut Commands, columns: [Entity; 2], gap: Val, least: Val) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.,
                flex_basis: px(0),
                min_height: least,
                column_gap: gap,
                overflow: Overflow {
                    x: bevy::ui::OverflowAxis::Visible,
                    y: bevy::ui::OverflowAxis::Hidden,
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&columns)
        .id()
}

/// The sheet round it. It lies over the panel it was opened from, whose words
/// must not be read in the air between the questions.
fn solid_sheet(
    commands: &mut Commands,
    kit: Kit,
    header: surfaces::SheetHeader<'_, Press>,
    body: Entity,
    foot: &[Entity],
) -> Entity {
    let surface = surfaces::sheet_box_filled(
        commands,
        form::table_sheet(kit),
        SheetWidth::Large,
        header,
        &[body],
        foot,
        (),
        TALL,
    );
    commands
        .entity(surface)
        .insert(baylee_client_kit::glass::ground_of(
            kit.look(),
            baylee_client_kit::glass::Density::Solid,
        ))
        .insert(BackgroundColor(tokens::OPAQUE));
    surface
}

/// The table's column on a phone held sideways: about a third of it.
const HELD: f32 = 330.;

/// Marks the line that names the table; `true` while the two fields under it
/// are folded away.
#[derive(Component)]
pub(in crate::lobby) struct NamesFolded(bool);

/// A field that is not drawn holds no caret, and brings no keyboard up over
/// the page it opens with.
pub(in crate::lobby) fn park_the_folded_name(
    mut state: ResMut<LobbyState>,
    lines: Query<&NamesFolded>,
) {
    let held = matches!(state.lobby.focus(), Field::RoomName | Field::RoomPassword);
    if held && lines.iter().any(|line| line.0) && state.lobby.typing_here() {
        state.lobby.park_caret();
    }
}

/// The same parts on a phone held sideways: the table, its name, what it
/// comes to and the button that opens it always in sight at the left, the
/// questions scrolling at the right.
fn hand_held(
    commands: &mut Commands,
    page: &Page<'_>,
    header: surfaces::SheetHeader<'_, Press>,
    assistant: Option<Entity>,
    marker: impl Bundle,
) -> Entity {
    let kit = page.kit;
    let name = page.name_line(commands);
    let table = seats::large(commands, kit, page.state, page.draft, &seats::PHONE);
    let sentence = page.sentence(commands, Justify::Center);
    commands.entity(sentence).insert((
        crate::hud::tf(kit.fonts, kit.m.small),
        Node {
            width: percent(100),
            flex_grow: 1.,
            ..default()
        },
    ));
    let [cancel, open] = page.actions(commands);
    commands.entity(cancel).despawn();
    commands.entity(open).entry::<Node>().and_modify(|mut n| {
        n.width = percent(100);
    });
    let left = column(commands, kit.m.px(6.), &[name, table, sentence, open]);
    commands
        .entity(left)
        .entry::<Node>()
        .and_modify(move |mut n| n.width = kit.m.px(HELD));
    let mut asked: Vec<Entity> = Vec::new();
    if page.state.play.naming {
        let names = page.names(commands);
        for name in &names {
            commands.entity(*name).entry::<Node>().and_modify(|mut n| {
                n.flex_grow = 1.;
                n.flex_basis = px(0);
            });
        }
        let row = commands
            .spawn((
                Node {
                    width: percent(100),
                    column_gap: px_fixed(kit.m.gap),
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&names)
            .id();
        asked.push(row);
    }
    asked.extend(assistant);
    asked.extend(page.questions(commands));
    let asked = column(commands, kit.m.px(14.), &asked);
    commands
        .entity(asked)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.padding = UiRect {
                left: kit.m.px(2.),
                right: px_fixed(kit.m.pad + kit.m.gap),
                top: kit.m.px(2.),
                bottom: kit.m.px(8.),
            };
            n.overflow = Overflow::clip_y();
        });
    let asked = scrolling(commands, kit, asked, marker);
    let body = side_by_side(commands, [left, asked], kit.m.px(18.), Val::Auto);
    solid_sheet(commands, kit, header, body, &[])
}

/// The left column's least height: the table and three fields.
const LEAST: f32 = 474.;

/// The same parts under each other, for a window without the room for two
/// columns.
fn one_column(
    commands: &mut Commands,
    page: &Page<'_>,
    header: surfaces::SheetHeader<'_, Press>,
    assistant: Option<Entity>,
    marker: impl Bundle,
) -> Entity {
    let kit = page.kit;
    let sentence = page.sentence(commands, Justify::Left);
    commands.entity(sentence).insert(Node {
        width: percent(100),
        ..default()
    });
    let mut parts: Vec<Entity> = assistant.into_iter().collect();
    parts.push(sentence);
    parts.extend(page.questions(commands));
    let identity = page.identity(commands);
    parts.insert(parts.len() - 1, column(commands, kit.m.px(12.), &identity));
    let parts = column(commands, kit.m.px(20.), &parts);
    let actions = page.actions(commands);
    surfaces::sheet_box_headed(
        commands,
        form::table_sheet(kit),
        SheetWidth::Medium,
        header,
        &[parts],
        &actions,
        marker,
    )
}
