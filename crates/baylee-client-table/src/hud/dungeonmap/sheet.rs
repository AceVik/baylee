//! The sheet a map lies on: over the whole window, for whoever looks at a
//! dungeon and for a question answered on its map.
//!
//! A light veil lies over the table and the sheet over that, on the zone
//! dialog's rung. It is drawn afresh only where what it says has changed
//! ([`Reading`]); a figure's walk, a pointed room's words and the ring of the
//! keys change what stands. Another dungeon's map comes up through the blank
//! paper ([`Turn`]), so that leafing through three shows three.

use super::art::MapArt;
use super::asked;
use super::draw::{Pen, boxed, full, picture};
use super::motion::{Closes, Moves, Opens, Part};
use super::{DungeonChip, MapCursor, MapMarker, MapRoom, MapWords};
use crate::Duel;
use crate::hud::ledge::Controls;
use crate::hud::{
    ChoiceButton, HudRoot, MenuAction, MenuButton, PromptButton, UiFonts, Z_SHEET, scale,
    sheet_asked,
};
use crate::shellkit::InputClass;
use baylee_client_core::dungeonmap::{
    Paper, Question, Shown, Traveller, colour, progress, signs, travellers,
};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::interaction::DecisionId;
use baylee_client_core::prefs::Action;
use baylee_client_core::tableview::TableFrame;
use baylee_core::dungeon::Dungeon;
use baylee_core::ids::PlayerId;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

/// The veil and the sheet.
#[derive(Component)]
pub struct DungeonSheet;

/// What lies on the sheet and is drawn afresh with the reading.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    /// What is painted: ways, rooms, mist and figures.
    Ink,
    /// What is written over it.
    Words,
}

/// Blank paper over the painted map, clear but while the map changes.
#[derive(Component)]
pub struct Blank;

/// The light veil: the game stays to be seen. It is blended in linear light,
/// where this much halves what the eye sees.
pub(super) const VEIL: Color = Color::srgba(0.016, 0.031, 0.055, 0.72);
/// How long a map takes to go under the paper, and the next to come up.
const TURN: f32 = 0.12;

/// A seat in a dungeon as its figure and its tag show it.
#[derive(Clone, PartialEq, Debug)]
pub struct Seat {
    pub(super) player: PlayerId,
    pub(super) name: String,
    pub(super) sign: String,
    pub(super) colour: Color,
    pub(super) dungeon: Dungeon,
    pub(super) room: u8,
    pub(super) progress: (usize, usize),
}

/// What a map says; equal readings draw alike.
#[derive(Clone, PartialEq, Debug)]
pub struct Reading {
    /// The dungeon, the route through it and what is asked.
    pub(super) shown: Shown,
    /// Whose map.
    pub(super) player: PlayerId,
    /// What is answered on it, and the answer so far.
    pub(super) question: Option<(Question, Option<usize>)>,
    /// The question's identity, which its buttons answer.
    pub(super) decision: Option<DecisionId>,
    pub(super) seats: Vec<Seat>,
    pub(super) paper: Paper,
    pub(super) controls: Controls,
    /// Whether a finger answers: no key caps, and targets for a finger.
    pub(super) finger: bool,
    /// What the button that answers says, once an answer is taken.
    pub(super) enter: Option<String>,
    pub(super) enter_cap: Option<String>,
    pub(super) close_cap: Option<String>,
    pub(super) lang: Lang,
    /// Whether this player's figure is on its way to its room.
    pub(super) arriving: bool,
}

impl Reading {
    pub(super) fn seat(&self, player: PlayerId) -> Option<&Seat> {
        self.seats.iter().find(|seat| seat.player == player)
    }

    /// Which answer `room` is, where it is asked.
    pub(super) fn answer_of(&self, room: u8) -> Option<usize> {
        self.shown
            .offered
            .iter()
            .position(|offered| *offered == room)
    }

    /// The least height of what is pressed.
    pub(super) fn finger_tall(&self) -> f32 {
        if self.finger {
            self.controls.finger()
        } else {
            0.0
        }
    }
}

/// How the sheet is held: the window's layout pixels, the sizes a finger
/// needs where one answers, and the keys.
#[derive(Clone, Copy)]
pub(super) struct Hold<'a> {
    pub window: Vec2,
    pub touch: Option<Controls>,
    pub prefs: Option<&'a crate::prefs::Prefs>,
    pub pad: Option<crate::pad::Signs>,
}

fn seats(duel: &Duel, lang: Lang, everybody: &[Traveller]) -> Vec<Seat> {
    let names: Vec<_> = everybody
        .iter()
        .map(|at| {
            let role = crate::hud::seatbar::role_of(duel, at.player);
            let name = crate::hud::seatbar::called(
                lang,
                duel.reader(),
                duel.told_statics(),
                at.player,
                role,
            );
            (at.player, name)
        })
        .collect();
    let table = duel.view.as_ref().map_or(0, |view| view.seats.len());
    let reader = duel.reader().unwrap_or(PlayerId::new(0));
    let statics = duel.display_statics();
    everybody
        .iter()
        .zip(signs(&names))
        .zip(names)
        .map(|((at, sign), (_, name))| {
            // A teamless opponent has no colour of their own at the table.
            let teamed = statics
                .and_then(|s| s.seats.iter().find(|seat| seat.player == at.player))
                .is_some_and(|seat| seat.team.is_some());
            let colour = if at.player == reader || teamed {
                crate::hud::seat_colour(reader, statics, at.player)
            } else {
                let [r, g, b] = colour(reader, at.player, table);
                Color::srgb(r, g, b)
            };
            Seat {
                player: at.player,
                name,
                sign,
                colour,
                dungeon: at.dungeon,
                room: at.room,
                progress: progress(at.dungeon, at.room),
            }
        })
        .collect()
}

/// What the sheet says now, or `None` while none stands.
pub(super) fn reading(duel: &Duel, lang: Lang, hold: Hold<'_>) -> Option<Reading> {
    if duel.ending().is_some() {
        return None;
    }
    let everybody = duel.view.as_ref().map_or_default(travellers);
    let of = |player: PlayerId| everybody.iter().find(|at| at.player == player);
    let walked = |at: &Traveller| Shown::walked(at, &everybody, &duel.dungeons.walks);
    let (player, shown, question) = if sheet_asked(duel) {
        if duel.decision_fold.is_folded(duel.decision_seq()) {
            return None;
        }
        let (player, question, chosen) = asked(duel)?;
        let shown = Shown::asked(&question, chosen, of(player).map(walked));
        (player, shown, Some((question, chosen)))
    } else {
        let at = of(duel.dungeons.open?)?;
        (at.player, walked(at), None)
    };
    let phone = TableFrame::of(hold.window.x, hold.window.y) == TableFrame::Phone;
    let controls = hold.touch.or(phone.then_some(Controls::PHONE));
    let cap = |action| {
        if let Some(pad) = hold.pad {
            return crate::pad::sign(pad, action);
        }
        let keys = hold.prefs.filter(|_| controls.is_none())?.keymap();
        keys.chords(action)
            .first()
            .map(baylee_client_core::prefs::Chord::display)
    };
    let enter = question.as_ref().and_then(|(question, chosen)| {
        let place = question.place((*chosen)?)?;
        Some(Phrase::DungeonEnter.fill(lang, &[place]))
    });
    Some(Reading {
        paper: Paper::of(
            shown.dungeon,
            hold.window,
            controls.map(Controls::finger),
            matches!(question, Some((Question::Enter(_), _))),
        ),
        shown,
        player,
        decision: duel
            .interaction
            .as_ref()
            .filter(|_| question.is_some())
            .and_then(baylee_client_core::Interaction::decision_id),
        seats: seats(duel, lang, &everybody),
        controls: controls.unwrap_or_default(),
        finger: controls.is_some(),
        enter,
        enter_cap: cap(Action::Confirm),
        close_cap: cap(if question.is_some() {
            Action::FoldDecision
        } else {
            Action::Cancel
        }),
        arriving: question.is_none() && duel.dungeons.walks.of(player).is_some(),
        question,
        lang,
    })
}

/// Puts the open map away where the player whose it is has left the dungeon,
/// and for a question of this seat's own: the sheet covers the table, and the
/// clock runs. A question the standing orders answer is gone before this is
/// asked, and the same question sent again is not a new one. It writes only
/// where something goes: this runs every frame.
fn put_away(duel: &mut ResMut<Duel>) {
    let asked = duel.dungeons.asked;
    if asked {
        duel.dungeons.asked = false;
    }
    let Some(player) = duel.dungeons.open else {
        return;
    };
    let left = duel
        .view
        .as_ref()
        .is_some_and(|view| travellers(view).iter().all(|at| at.player != player));
    if left || (asked && duel.is_my_turn_to_act()) {
        duel.dungeons.open = None;
        duel.dungeons.read = None;
    }
}

/// How far the blank paper lies over the map: 0 is clear, 1 is blank.
#[derive(Default)]
pub struct Turn(f32);

impl Turn {
    /// One frame towards `blank` or away from it; answers whether the map
    /// under the paper may be changed now.
    fn step(&mut self, blank: bool, dt: f32) -> bool {
        let by = if blank { dt } else { -dt } / TURN;
        self.0 = (self.0 + by).clamp(0.0, 1.0);
        !blank || self.0 >= 1.0
    }
}

/// What the sheet is held by from frame to frame.
#[derive(Default)]
pub struct Standing {
    drawn: Option<Reading>,
    turn: Turn,
}

/// The window, the hand and the settings a map is drawn for.
#[derive(SystemParam)]
pub struct Held<'w, 's> {
    windows: Query<'w, 's, &'static Window>,
    ui: Option<Res<'w, UiScale>>,
    input: Option<Res<'w, InputClass>>,
    fonts: Res<'w, UiFonts>,
    art: Option<Res<'w, MapArt>>,
    settings: Res<'w, crate::settings::ClientSettings>,
    prefs: Option<Res<'w, crate::prefs::Prefs>>,
    hand: crate::pad::InHand<'w>,
    time: Res<'w, Time>,
}

/// Draws the map a player looks at or is asked on, and takes it away when
/// none stands.
#[allow(clippy::too_many_arguments)] // a Bevy system: the sheet and what it is drawn for
pub fn sync(
    mut commands: Commands,
    mut duel: ResMut<Duel>,
    held: Held,
    roots: Query<Entity, With<HudRoot>>,
    standing: Query<Entity, With<DungeonSheet>>,
    layers: Query<(Entity, &Layer)>,
    mut blanks: Query<&mut ImageNode, With<Blank>>,
    mut state: Local<Standing>,
) {
    put_away(&mut duel);
    let Standing { drawn, turn } = &mut *state;
    let input = held.input.as_deref().copied().unwrap_or_default();
    let ui = held.ui.as_deref();
    let next = held.art.as_ref().and_then(|_| {
        if duel.dungeons.open.is_none() && !sheet_asked(&duel) {
            return None;
        }
        let touch = input == InputClass::Touch;
        let hold = Hold {
            window: scale::window_space(&held.windows, ui).unwrap_or(Vec2::new(1280.0, 720.0)),
            touch: touch.then(|| Controls::touch(ui.map_or(1.0, |ui| ui.0))),
            prefs: held.prefs.as_deref(),
            pad: held.hand.signs(),
        };
        reading(&duel, Lang::of(&held.settings.lang), hold)
    });
    let still = held.prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    let leafed = !still
        && !standing.is_empty()
        && drawn
            .as_ref()
            .zip(next.as_ref())
            .is_some_and(|(last, next)| last.shown.dungeon != next.shown.dungeon);
    let ready = turn.step(leafed, held.time.delta_secs());
    for mut blank in &mut blanks {
        if blank.color.alpha().to_bits() != turn.0.to_bits() {
            blank.color.set_alpha(turn.0);
        }
    }
    if !ready || (*drawn == next && standing.is_empty() == next.is_none()) {
        return;
    }
    let last = std::mem::replace(drawn, next);
    let (Some(reading), Some(art), Ok(root)) =
        (drawn.as_ref(), held.art.as_deref(), roots.single())
    else {
        *turn = Turn::default();
        for sheet in &standing {
            if still {
                commands.entity(sheet).try_despawn();
            } else {
                close(&mut commands, sheet);
            }
        }
        return;
    };
    let mut pen = Pen {
        commands: &mut commands,
        fonts: &held.fonts,
        art,
        reading,
    };
    // The veil and the paper stay while the same sheet is written on afresh.
    let same = last.is_some_and(|last| {
        last.paper.sheet == reading.paper.sheet
            && last.question.is_some() == reading.question.is_some()
    });
    if same && !standing.is_empty() {
        for (at, layer) in &layers {
            pen.commands.entity(at).despawn_related::<Children>();
            match layer {
                Layer::Ink => pen.ink(at),
                Layer::Words => pen.words(at),
            }
        }
        return;
    }
    for sheet in &standing {
        pen.commands.entity(sheet).try_despawn();
    }
    // A new sheet comes down blank and its drawing comes up out of it.
    if !still && standing.is_empty() {
        turn.0 = 1.0;
    }
    let sheet = pen.sheet(turn.0);
    crate::hud::add_child_if_alive(&mut commands, root, sheet);
}

/// Sends `sheet` off the table. It is no map any more from now on: nothing on
/// it is pressed, read or walked.
fn close(commands: &mut Commands, sheet: Entity) {
    commands
        .entity(sheet)
        .remove::<DungeonSheet>()
        .insert(Closes::default())
        .remove_recursive::<Children, (ChoiceButton, MenuButton, PromptButton, DungeonChip)>()
        .remove_recursive::<Children, (MapRoom, MapMarker, MapWords, MapCursor)>()
        .remove_recursive::<Children, (Layer, Blank, Opens, Moves)>()
        .insert_recursive::<Children>(Pickable::IGNORE);
}

impl Pen<'_, '_, '_> {
    /// The veil, the paper and everything on it, `blank` of it still under
    /// the paper.
    pub(super) fn sheet(&mut self, blank: f32) -> Entity {
        let reading = self.reading;
        let paper = &reading.paper;
        let size = paper.sheet.max - paper.sheet.min;
        let root = self
            .commands
            .spawn((
                DungeonSheet,
                Node {
                    overflow: Overflow::clip(),
                    ..full()
                },
                ZIndex(Z_SHEET),
                Pickable::IGNORE,
            ))
            .id();
        let veil = self
            .commands
            .spawn((
                full(),
                BackgroundColor(VEIL),
                Opens::new(Part::Veil),
                Part::Veil,
                ChildOf(root),
            ))
            .id();
        if reading.question.is_some() {
            // The question stands until it is answered; what lies under the
            // veil is still pointed at to be read.
            self.commands.entity(veil).insert(Pickable::IGNORE);
        } else {
            self.commands.entity(veil).insert(MenuButton {
                action: MenuAction::CloseDungeon,
            });
        }
        let whole = Rect::from_corners(Vec2::ZERO, Vec2::new(1480.0, 734.0));
        let sheet = self
            .commands
            .spawn((
                boxed(paper.sheet.min, size),
                picture(&self.art.sheet, whole, Color::WHITE),
                Opens::new(Part::Sheet),
                Part::Sheet,
                ChildOf(root),
            ))
            .id();
        let ink = self.layer(sheet, Layer::Ink);
        // The middle of the same paper over what is painted: its edge is
        // nowhere to be seen, because the two are one picture.
        let inner = Vec2::splat(0.06);
        self.commands.spawn((
            Blank,
            Part::Blank,
            boxed(inner * size, (Vec2::ONE - 2.0 * inner) * size),
            picture(
                &self.art.sheet,
                Rect::from_corners(inner * whole.max, (Vec2::ONE - inner) * whole.max),
                Color::WHITE.with_alpha(blank),
            ),
            Pickable::IGNORE,
            ChildOf(sheet),
        ));
        let words = self.layer(sheet, Layer::Words);
        self.commands
            .entity(words)
            .insert((Opens::new(Part::Words), Part::Words));
        self.commands.entity(ink).insert(Part::Ink);
        self.ink(ink);
        self.words(words);
        root
    }

    fn layer(&mut self, sheet: Entity, layer: Layer) -> Entity {
        self.commands
            .spawn((layer, full(), Pickable::IGNORE, ChildOf(sheet)))
            .id()
    }
}
