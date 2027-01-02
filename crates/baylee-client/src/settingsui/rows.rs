//! The settings screen's rows and controls on the kit (`DESIGN-v5` §12):
//! label, help with its cost in words, the control, and a storage tag where it
//! is kept elsewhere than its section.
//!
//! Every control carries its `Press` and its stop in the screen's
//! `TabOrder` (`settingsui::keys::SETTINGS`); a row the account keeps is
//! read-only before sign-in ("Sign in to change").

use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::settings_map::{self, Row, Scope};
use bevy::prelude::*;

use crate::lobby::Press;
use crate::music::Coming;
use crate::shellkit::Frame;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::{Current, Stop};
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::role::Role;
use crate::shellkit::surfaces::{self, Storage};
use crate::shellkit::tokens;

use super::keys::SETTINGS;

/// How wide a slider stands beside its row's words.
const SLIDER: f32 = 440.0;

/// What the screen's builders share: the kit, the language, whether the
/// account's rows can be written, and the column the rows go into.
pub(crate) struct Out<'a, 'w, 's> {
    /// Where nodes are spawned.
    pub(crate) commands: &'a mut Commands<'w, 's>,
    /// The kit.
    pub(crate) kit: Kit<'a>,
    /// The language.
    pub(crate) lang: Lang,
    /// Where the head of the panel says its rows are kept: a row says it only
    /// where it differs.
    pub(crate) said: Scope,
    /// Signed in: the account's rows can be written.
    pub(crate) signed_in: bool,
    /// Whether this section has asked for a sign-in already.
    pub(crate) asked: bool,
    /// The column the next row goes into.
    pub(crate) column: Entity,
    /// The list of an open select, for the screen to hang over itself.
    pub(crate) menu: Option<Menu>,
}

/// The list of an open select.
pub(crate) struct Menu {
    /// The select.
    pub(crate) under: Entity,
    /// Its choices, each with its press.
    pub(crate) items: Vec<(String, Press)>,
    /// The one that is chosen now.
    pub(crate) lit: Option<Press>,
}

/// Font Awesome's `lock`, which the privacy section wears too.
const LOCK: char = '\u{f023}';

/// A stop of the settings screen.
#[must_use]
pub(crate) const fn stop(id: &'static str) -> Stop {
    Stop::new(SETTINGS.name, id)
}

/// Item `i` of the settings screen's composite `id`.
#[must_use]
pub(crate) fn item(id: &'static str, i: usize) -> Stop {
    Stop::item(SETTINGS.name, id, u8::try_from(i).unwrap_or(u8::MAX))
}

/// Whether `row`'s controls answer here. What the account keeps waits for a
/// sign-in, but the sorted triggers are learned offline too, and what is
/// learned must be something a player can empty. Motion reduction is
/// accessibility and cannot require network admission, and the dice are
/// thrown at an offline table too.
#[must_use]
pub(crate) fn row_answers(row: Row, signed_in: bool) -> bool {
    settings_map::of(row).scope != Scope::Account
        || signed_in
        || row == Row::TriggerOrder
        || kept_here_too(row)
}

/// The account's rows that are kept on this device until somebody signs in.
const fn kept_here_too(row: Row) -> bool {
    matches!(
        row,
        Row::HoldStill | Row::MotionSpeed | Row::Dice | Row::Coin | Row::DiceThrows
    )
}

impl Out<'_, '_, '_> {
    /// A row from the map: its label and help, its tag where it is kept
    /// elsewhere than the panel's head says, and `control` — or, for the
    /// account's row before sign-in, "Sign in to change": on a phone in
    /// words on the section's first alone, with a lock on the others.
    pub(crate) fn row(&mut self, row: Row, control: Entity) -> Entity {
        let def = settings_map::of(row);
        let control = if self.answers(row) {
            control
        } else {
            self.commands.entity(control).try_despawn();
            let asked = std::mem::replace(&mut self.asked, true);
            if asked && self.kit.m.on_a_phones_glass() {
                super::section_icon(self.commands, self.kit, LOCK, self.kit.m.small, false)
            } else {
                controls::label(
                    self.commands,
                    self.kit,
                    Phrase::SettingsSignInToChange.text(self.lang),
                    self.kit.m.small,
                    tokens::MUTED,
                )
            }
        };
        let help = match (row, crate::music::coming()) {
            // The browser fetches each recording when it is first needed.
            (Row::Music, Coming::Fetched) => Phrase::MusicLoading,
            (Row::Music, Coming::GivenUp) => Phrase::MusicGivenUp,
            // Without a session it is the only row for all of the account.
            (Row::OnWebsite, _) if !crate::account::SESSIONS => Phrase::HelpOnWebsiteBrowser,
            _ => def.help,
        };
        // These remain adjustable before admission to a gateway.
        // Until then preferences are kept by the existing local prefs store.
        let scope = if kept_here_too(row) && !self.signed_in {
            Scope::Device
        } else {
            def.scope
        };
        let storage = match scope {
            Scope::Account => Storage::Account,
            Scope::Device | Scope::Machine => Storage::Device,
        };
        let line = surfaces::row(
            self.commands,
            self.kit,
            def.label.text(self.lang),
            // The lines under it say themselves what they do.
            (row != Row::TriggerOrder).then(|| {
                if help == Phrase::HelpTextSize && self.kit.m.touch() {
                    help.without_its_key(self.lang)
                } else {
                    help.text(self.lang)
                }
            }),
            control,
            (scope != self.said).then(|| (storage, scope.tag().text(self.lang))),
        );
        self.commands.entity(line).insert(RowMark(row));
        self.commands.entity(self.column).add_child(line);
        line
    }

    /// Whether a row's controls answer here.
    fn answers(&self, row: Row) -> bool {
        row_answers(row, self.signed_in)
    }

    /// A row whose control is a column of things (a list of keys, the
    /// rails): its label, help and tag over them, the column under.
    pub(crate) fn block(&mut self, row: Row, body: &[Entity]) -> Entity {
        let holder = self
            .commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    width: Val::Percent(100.0),
                    row_gap: px_fixed(self.kit.m.gap),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let readable = self.answers(row);
        let empty = self
            .commands
            .spawn((Node::default(), Pickable::IGNORE))
            .id();
        let column = self.column;
        self.column = holder;
        let head = self.row(row, empty);
        self.column = column;
        let _ = head;
        if readable {
            self.commands.entity(holder).add_children(body);
        } else {
            for entity in body {
                self.commands.entity(*entity).try_despawn();
            }
        }
        self.commands.entity(self.column).add_child(holder);
        holder
    }

    /// A segmented control: `labels`, `selected` filled, item `i` pressing
    /// `press(i)`.
    pub(crate) fn seg(
        &mut self,
        id: &'static str,
        labels: &[&str],
        selected: Option<usize>,
        press: impl Fn(usize) -> Press,
    ) -> Entity {
        let at = selected.unwrap_or(usize::MAX);
        controls::segmented(self.commands, self.kit, labels, at, |i| {
            (press(i), item(id, i), Current(i == at))
        })
    }

    /// Many named choices: wrap at the available width, one keyboard composite.
    pub(crate) fn choices(
        &mut self,
        id: &'static str,
        labels: &[&str],
        selected: Option<usize>,
        press: impl Fn(usize) -> Press,
    ) -> Entity {
        let holder = self
            .commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px_fixed(self.kit.m.gap),
                    row_gap: px_fixed(self.kit.m.gap),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (i, label) in labels.iter().enumerate() {
            let current = selected == Some(i);
            let button = controls::button(
                self.commands,
                self.kit,
                label,
                if current {
                    Weight::Primary
                } else {
                    Weight::Secondary
                },
                Live::Yes,
                None,
                (press(i), item(id, i), Current(current)),
            );
            self.commands.entity(holder).add_child(button);
        }
        holder
    }

    /// A toggle.
    pub(crate) fn toggle(&mut self, id: &'static str, on: bool, press: Press) -> Entity {
        controls::toggle(self.commands, self.kit, on, (press, stop(id)))
    }

    /// A button.
    pub(crate) fn button(
        &mut self,
        id: &'static str,
        text: &str,
        weight: Weight,
        press: Press,
    ) -> Entity {
        controls::button(
            self.commands,
            self.kit,
            text,
            weight,
            Live::Yes,
            None,
            (press, stop(id)),
        )
    }

    /// Item `i` of a composite of buttons (a list of keys, of profiles).
    pub(crate) fn button_item(
        &mut self,
        id: &'static str,
        i: usize,
        text: &str,
        weight: Weight,
        press: Press,
    ) -> Entity {
        controls::button(
            self.commands,
            self.kit,
            text,
            weight,
            Live::Yes,
            None,
            (press, item(id, i)),
        )
    }

    /// A slider, read back by `settingsui::keys::apply_sliders`. It stands
    /// beside its row's words, every one as wide as the next; only a small
    /// window gives it a line of its own.
    pub(crate) fn slider(&mut self, id: &'static str, value: u8, which: Volume) -> Entity {
        let slider = controls::slider(self.commands, self.kit, value, (which, stop(id)));
        self.beside(slider);
        slider
    }

    /// Gives a wide control the room every slider has beside its words.
    pub(crate) fn beside(&mut self, control: Entity) {
        if !matches!(self.kit.m.frame, Frame::Phone | Frame::Compact) {
            let width = self.kit.m.px(SLIDER);
            self.commands
                .entity(control)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.width = width;
                    node.flex_grow = 0.;
                });
        }
    }

    /// A line of words, muted or not.
    pub(crate) fn words(&mut self, text: &str, muted: bool) -> Entity {
        surfaces::prose(self.commands, self.kit, text, muted)
    }

    /// A rule across the panel with a caption on it (Graphics' account
    /// rows, M4-3).
    pub(crate) fn caption_rule(&mut self, text: &str) -> Entity {
        let line = self
            .commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: self.kit.m.px(12.0),
                    margin: UiRect::vertical(self.kit.m.px(6.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let rule = |commands: &mut Commands| {
            commands
                .spawn((
                    Node {
                        height: px_fixed(1.0),
                        flex_grow: 1.0,
                        min_width: px_fixed(12.0),
                        ..default()
                    },
                    BackgroundColor(tokens::BORDER),
                    Pickable::IGNORE,
                ))
                .id()
        };
        let left = rule(self.commands);
        let words = self
            .commands
            .spawn((
                Text::new(text),
                crate::hud::tf(self.kit.fonts, self.kit.m.small),
                TextColor(tokens::INK),
                TextLayout::justify(Justify::Center),
                Node {
                    flex_shrink: 1.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let right = rule(self.commands);
        self.commands
            .entity(line)
            .add_children(&[left, words, right]);
        self.commands.entity(self.column).add_child(line);
        line
    }

    /// A wrapping run of controls under a block.
    pub(crate) fn wrap(&mut self, items: &[Entity]) -> Entity {
        let run = self
            .commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: self.kit.m.px(8.0),
                    row_gap: self.kit.m.px(6.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        self.commands.entity(run).add_children(items);
        run
    }

    /// One line of a list inside a block: words that grow, controls at the
    /// end.
    pub(crate) fn line(&mut self, words: &str, help: Option<&str>, controls: &[Entity]) -> Entity {
        let line = self
            .commands
            .spawn((
                Role::Row,
                Node {
                    width: Val::Percent(100.0),
                    min_height: px_fixed(self.kit.m.hit),
                    align_items: AlignItems::Center,
                    column_gap: self.kit.m.px(8.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let column = self
            .commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    flex_basis: self.kit.m.px(160.0),
                    min_width: px_fixed(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (words, muted) in [(Some(words), false), (help, true)] {
            let Some(words) = words else { continue };
            let words = self.words(words, muted);
            // As wide as the column, and a word longer than that (an address)
            // is broken where the line ends.
            self.commands.entity(words).insert((
                TextLayout::linebreak(bevy::text::LineBreak::WordOrCharacter),
                Node {
                    width: Val::Percent(100.0),
                    ..default()
                },
            ));
            self.commands.entity(column).add_child(words);
        }
        self.commands.entity(line).add_child(column);
        self.commands.entity(line).add_children(controls);
        line
    }
}

/// Which row a node is, for the search's jump and the dev-control dump.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct RowMark(pub(crate) Row);

/// Which volume a slider sets.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Volume {
    /// Every sound (`GlobalVolume` through the mix).
    Master,
    /// The music's own level.
    Music,
    /// One of the four groups of sounds.
    Channel(baylee_client_core::audiomix::Channel),
    /// The ring tone of a call.
    Ring,
}
