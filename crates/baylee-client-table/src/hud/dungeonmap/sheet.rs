//! The map a player opens to look at: whoever is in a dungeon, a chip each,
//! over the shown one's map.
//!
//! It stands where a reveal and the decision sheet do (`revealed`), on the
//! log's rung, and steps aside for a question of this seat's own; a phone's
//! and a finger's take the window's height. Its own gate redraws it, so the overlay's rebuilds leave
//! it standing (`OverlayTree`).

use super::super::ledge::drawer::{self, place};
use super::super::ledge::{Controls, HeldInput, InputNow};
use super::super::{EDGE, HudRoot, MenuAction, MenuButton, UiFonts, UiSheets, Z_LOG, palette};
use super::{Page, SHEET_W, chip, chips};
use crate::Duel;
use crate::hud::scale;
use crate::shellkit::InputClass;
use baylee_client_core::dungeonmap::{Shown, travellers};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::tableview::TableFrame;
use baylee_core::ids::PlayerId;
use bevy::prelude::*;

/// The sheet.
#[derive(Component)]
pub struct DungeonSheet;

/// A player in a dungeon, over the map: a press shows theirs.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct DungeonChip {
    /// Who.
    pub player: PlayerId,
}

/// The side padding of the sheet's paper.
const PAD: f32 = 16.0;

/// What the sheet was last drawn from.
#[derive(Clone, PartialEq, Debug)]
pub struct Reading {
    page: Page,
    /// Every chip: who, and what it says.
    chips: Vec<(PlayerId, String)>,
    title: &'static str,
    completed: Option<String>,
    cap: Option<String>,
    lang: Lang,
    lift: f32,
    /// The head's sizes: a mouse's, or a finger's.
    controls: Controls,
}

/// How the sheet is held: the window's layout pixels, how far it is lifted
/// off its foot, and the sizes a finger needs, where one answers.
#[derive(Clone, Copy, Debug)]
struct Hold {
    window: Vec2,
    lift: f32,
    touch: Option<Controls>,
}

/// What the sheet says now, or `None` while none stands.
fn reading(
    duel: &Duel,
    lang: Lang,
    Hold {
        window,
        lift,
        touch,
    }: Hold,
    cap: Option<String>,
) -> Option<Reading> {
    let view = duel.view.as_ref()?;
    let shown = duel.dungeons.open?;
    if duel.ending().is_some() || drawer::sheet_asked(duel) {
        return None;
    }
    let everybody = travellers(view);
    let at = everybody.iter().find(|at| at.player == shown)?;
    let phone = TableFrame::of(window.x, window.y) == TableFrame::Phone;
    let controls = touch.or(phone.then_some(Controls::PHONE));
    let chips = everybody
        .iter()
        .map(|at| {
            let name = super::super::seatbar::called(
                lang,
                duel.reader(),
                duel.display_statics(),
                at.player,
                super::super::seatbar::role_of(duel, at.player),
            );
            let rooms = at.dungeon.rooms().len();
            (at.player, format!("{name} {}/{rooms}", at.room + 1))
        })
        .collect();
    let done = view.seat(shown).map_or(0, |seat| seat.dungeons_completed);
    Some(Reading {
        page: Page {
            shown: Shown::walked(at),
            player: shown,
            question: None,
            decision: None,
            inner: width(window, phone) - 2.0 * PAD - 2.0,
            finger: controls.map(Controls::finger),
            text: controls.map_or(1.0, |controls| controls.size(1.0)),
        },
        chips,
        title: at.dungeon.name(),
        completed: (done > 0).then(|| Phrase::DungeonCompleted.fill(lang, &[&done.to_string()])),
        cap: cap.filter(|_| controls.is_none()),
        lang,
        lift,
        controls: controls.unwrap_or_default(),
    })
}

fn width(window: Vec2, phone: bool) -> f32 {
    if phone {
        window.x
    } else {
        SHEET_W.min(window.x - 4.0 * EDGE)
    }
}

/// Puts the open map away where the player whose it is has left the dungeon,
/// and for a question of this seat's own: on a phone it covers the table, and
/// the clock runs. A question the standing orders answer is gone before this
/// is asked, and the same question sent again is not a new one. It writes only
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

/// Draws the map a player looks at, and takes it away when none is open.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub fn sync(
    mut commands: Commands,
    mut duel: ResMut<Duel>,
    roots: Query<Entity, With<HudRoot>>,
    standing: Query<Entity, With<DungeonSheet>>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    input: InputNow,
    strips: crate::hud::stack::StripQuery,
    fonts: Res<UiFonts>,
    sheets: Option<Res<UiSheets>>,
    settings: Res<crate::settings::ClientSettings>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut drawn: Local<(Option<Reading>, place::Memory, HeldInput)>,
) {
    put_away(&mut duel);
    let (last, held, held_input) = &mut *drawn;
    let input = held_input.of(&input);
    let next = if duel.dungeons.open.is_some() {
        let window =
            scale::window_space(&windows, ui.as_deref()).unwrap_or(Vec2::new(1280.0, 720.0));
        let strip = crate::hud::ledge::players::laid_out(&strips);
        let foot = drawer::drawer_foot(duel.replay.is_some());
        let clear = held.place(window, strip, foot, place::Asking::Map);
        let cap = prefs.as_deref().and_then(|prefs| {
            prefs
                .keymap()
                .chords(baylee_client_core::prefs::Action::Cancel)
                .first()
                .map(baylee_client_core::prefs::Chord::display)
        });
        let touch = input == InputClass::Touch;
        let hold = Hold {
            window,
            lift: clear.lift,
            touch: touch.then(|| Controls::touch(ui.as_deref().map_or(1.0, |ui| ui.0))),
        };
        reading(&duel, Lang::of(&settings.lang), hold, cap)
    } else {
        held.forget();
        None
    };
    if *last == next && standing.is_empty() == next.is_none() {
        return;
    }
    for sheet in &standing {
        commands.entity(sheet).try_despawn();
    }
    *last = next;
    let (Some(reading), Ok(root)) = (last.as_ref(), roots.single()) else {
        return;
    };
    let sheet = reading.spawn(&mut commands, &fonts, sheets.as_deref());
    crate::hud::add_child_if_alive(&mut commands, root, sheet);
}

impl Reading {
    fn spawn(&self, commands: &mut Commands, fonts: &UiFonts, sheets: Option<&UiSheets>) -> Entity {
        let phone = self.page.finger.is_some();
        let mut band = drawer::root_node();
        if phone {
            band.bottom = px(0);
        } else if let Val::Px(foot) = band.bottom {
            band.bottom = px(foot + self.lift);
        }
        let rung = if phone { crate::hud::Z_SHEET } else { Z_LOG };
        let band = commands
            .spawn((DungeonSheet, band, ZIndex(rung), Pickable::IGNORE))
            .id();
        let sheet = commands
            .spawn((
                Node {
                    width: px(self.page.inner + 2.0 * PAD + 2.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
                    padding: UiRect::axes(px(PAD), px(10)),
                    border: UiRect::all(px(1)),
                    border_radius: super::super::sheet_radius(),
                    ..default()
                },
                BackgroundColor(palette::DOCK_GROUND),
                BorderColor::all(palette::DOCK_EDGE),
                palette::elevation_upward(),
            ))
            .id();
        let head = drawer::sheet::spawn_choice_head(
            commands,
            fonts,
            &drawer::sheet::Head {
                title: self.title.to_string(),
                detail: self.completed.iter().cloned().collect(),
                source: None,
                folded: false,
            },
            None,
            (MenuAction::CloseDungeon, self.cap.as_deref()),
            None,
            (self.controls, None),
        );
        let row = chips(commands);
        for (player, said) in &self.chips {
            let chip = chip(
                commands,
                fonts,
                said,
                *player == self.page.player,
                &self.page,
            );
            commands.entity(chip).insert((
                DungeonChip { player: *player },
                MenuButton {
                    action: MenuAction::ShowDungeon(*player),
                },
            ));
            commands.entity(row).add_child(chip);
        }
        let page = self.page.spawn(commands, fonts, sheets, self.lang);
        commands.entity(sheet).add_children(&[head, row, page]);
        commands.entity(band).add_child(sheet);
        band
    }
}
