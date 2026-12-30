//! What is written under a throw: whose it is, and what it came to once the
//! dice lie still.
//!
//! A pill like the other notes over the felt: over the table and the seats'
//! plates, under everything a player answers with, and nothing the pointer
//! could press.

use baylee_client_core::textface::ELLIPSIS;
use bevy::prelude::*;

use crate::{
    DuelPhase,
    hud::{UiFonts, palette, soft_shadow, tf, tf_bold},
};

/// The height kept free for a caption, and the width for its row.
pub(super) const HIGH: f32 = 30.0;
const ROW: f32 = 420.0;
/// How large the thrower and the result are written.
const WHO: f32 = 14.0;
const WHAT: f32 = 18.0;

/// What a caption says at one moment.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct Words {
    /// Whose throw it is.
    pub who: String,
    /// What it came to.
    pub what: String,
    /// What else there is to say about it, more quietly.
    pub note: String,
    /// The throw decided something: the pill is drawn in gold.
    pub gilt: bool,
    /// It stands beside others it is compared with.
    pub even: bool,
}

impl Words {
    /// The width it needs, near enough to keep it off the cards.
    pub(super) fn wide(&self) -> f32 {
        let letters = |text: &str, size: f32| crate::hud::text_width(text, size, true);
        letters(&self.who, WHO)
            + letters(&self.what, WHAT)
            + letters(&self.note, self.note_size())
            + 48.0
    }

    /// The width it needs with `what` in it.
    pub(super) fn wide_with(&self, what: &str) -> f32 {
        let what = what.to_owned();
        Self {
            what,
            ..self.clone()
        }
        .wide()
    }

    /// Beside others all that is said about a player is of one size.
    const fn note_size(&self) -> f32 {
        if self.even { WHO } else { 13.0 }
    }
}

/// `name`, shortened to `room` where it stands beside others.
pub(super) fn shortened(name: String, room: f32) -> String {
    let wide = |name: &str| crate::hud::text_width(name, WHO, true);
    if wide(&name) <= room {
        return name;
    }
    let mut cut = name;
    while cut.pop().is_some() {
        let end = cut.trim_end().len();
        cut.truncate(end);
        let shown = format!("{cut}{ELLIPSIS}");
        if wide(&shown) <= room {
            return shown;
        }
    }
    cut
}

/// The caption of the flight with this number.
#[derive(Component)]
pub(super) struct Caption {
    flight: u64,
    words: Words,
}

/// The captions on the table. The seats' plates are read beside them.
pub(super) type Captions<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Caption, &'static mut Node),
    Without<crate::hud::seatbar::attached::Panel>,
>;

/// What stands under a throw this frame.
pub(super) struct Under {
    pub flight: u64,
    /// The middle of its upper edge, in the HUD's own units.
    pub at: Vec2,
    pub words: Words,
}

/// Brings the captions in line with the throws on the table: at most twice in
/// a throw is one built anew, else it follows its dice.
pub(super) fn write(
    commands: &mut Commands,
    fonts: &UiFonts,
    held: &mut Captions,
    under: &[Under],
) {
    let same =
        |it: &Under, caption: &Caption| it.flight == caption.flight && it.words == caption.words;
    for it in under {
        if !held.iter().any(|(_, caption, _)| same(it, caption)) {
            spawn(commands, fonts, it);
        }
    }
    for (entity, caption, mut node) in held {
        let Some(it) = under.iter().find(|it| same(it, caption)) else {
            commands.entity(entity).despawn();
            continue;
        };
        let (left, top) = corner(it.at);
        if node.left != left || node.top != top {
            (node.left, node.top) = (left, top);
        }
    }
}

/// Whole pixels: letters that crawl along with a camera are unreadable.
fn corner(at: Vec2) -> (Val, Val) {
    (px((at.x - ROW * 0.5).round()), px(at.y.round()))
}

fn spawn(commands: &mut Commands, fonts: &UiFonts, it: &Under) {
    let (ink, rim) = if it.words.gilt {
        (palette::ACTIVE, palette::ACTIVE.with_alpha(0.9))
    } else {
        (palette::INK, palette::ACTIVE.with_alpha(0.35))
    };
    let (left, top) = corner(it.at);
    commands
        .spawn((
            Caption {
                flight: it.flight,
                words: it.words.clone(),
            },
            Node {
                position_type: PositionType::Absolute,
                left,
                top,
                width: px(ROW),
                justify_content: JustifyContent::Center,
                ..default()
            },
            // Over the felt and the plates, under everything summoned over
            // the table: a question, a sheet, the hand.
            GlobalZIndex(-1),
            Pickable::IGNORE,
            DespawnOnExit(DuelPhase::Playing),
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    height: px(HIGH),
                    column_gap: px(8),
                    padding: UiRect::horizontal(px(13)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(HIGH * 0.5)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette::PANEL),
                BorderColor::all(rim),
                soft_shadow(),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                let mut say = |text: &str, font: TextFont, ink: Color| {
                    if !text.is_empty() {
                        pill.spawn((
                            Text::new(text),
                            font,
                            TextColor(ink),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ));
                    }
                };
                let quiet = if it.words.gilt { ink } else { palette::MUTED };
                say(&it.words.who, tf_bold(fonts, WHO), quiet);
                say(&it.words.what, tf_bold(fonts, WHAT), ink);
                say(
                    &it.words.note,
                    tf(fonts, it.words.note_size()),
                    palette::MUTED,
                );
            });
        });
}
