//! The bar a question leaves while it is put aside (`docs/client/zones.md`
//! §"While a question waits").
//!
//! It stands at one fixed place over everything of the table's and says what
//! the game waits for: the question, the card that asks it, how much of the
//! answer is chosen and what is left of the clock. A press anywhere on it
//! opens the dialog again exactly as it was. Nothing moves it and nothing
//! else may cover it, because it is the only sign on the table that the game
//! stands still.

#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;
use crate::hud::ledge::Controls;
use baylee_client_core::decisionclock::ClockText;

/// The bar: a press opens the question again.
#[derive(Component)]
pub struct WaitingBar;

/// What is left of the clock, written in place each second.
#[derive(Component)]
pub struct WaitingClock;

/// How wide it stands on a desk: as what it says needs, between these.
const WIDE: (f32, f32) = (560.0, 1180.0);
/// How high everywhere.
const HIGH: f32 = 44.0;
/// What stands round its words: its rim, its sides and its mark.
const ROUND: f32 = 2.0 * (12.0 + 1.5) + 20.0;
/// Between two things on it.
const GAP: f32 = 10.0;
/// The clock where it is longest.
const LONGEST: &str = "00:00:00";
/// How wide on a phone, beside the doors: as its question needs, between
/// these.
const NARROW: (f32, f32) = (200.0, phone::units(400.0));
/// Between the shelf and the bar.
const AIR: f32 = 6.0;

/// When the rim turns urgent, in seconds left.
const HURRY: f32 = 30.0;
/// The rim's breath: the length of one, and between which strengths.
const CALM: (f32, f32, f32) = (2.4, 0.30, 0.55);
const HASTE: (f32, f32, f32) = (1.2, 0.55, 0.90);
/// How long the rim answers a press that was refused.
const KNOCK: f32 = 0.25;

/// What the bar says, and where it stands. Drawn again when any of it is
/// another; the clock is written in place.
#[derive(Clone, PartialEq, Debug)]
pub struct Said {
    mark: char,
    question: String,
    by: Option<String>,
    chosen: Option<String>,
    back: &'static str,
    /// On a phone: how high its bar reaches.
    phone: Option<f32>,
    /// How far the shelf stands up into the table under a finger.
    rise: f32,
    letters: f32,
    /// The game menu is open and stands over it.
    under_the_menu: bool,
}

/// The mark of the pile the question is about.
pub(super) const fn zone_mark(zone: Option<BrowseZone>) -> char {
    match zone {
        Some(BrowseZone::Library(_) | BrowseZone::KnownTop(_)) => glyph::LIBRARY,
        Some(BrowseZone::Graveyard(_)) => glyph::SKULL,
        Some(BrowseZone::Exile(_)) => glyph::EXILE,
        Some(BrowseZone::Command(_)) => glyph::CROWN,
        Some(BrowseZone::Hand | BrowseZone::ShownHand(_)) => glyph::HAND,
        Some(BrowseZone::Looking) => glyph::EYE,
        _ => glyph::ZONES,
    }
}

impl Said {
    pub(super) fn of(
        duel: &crate::Duel,
        lang: Lang,
        texts: &crate::cardtext::CardTexts,
        controls: Controls,
    ) -> Option<Self> {
        if !duel.browser.is_put_aside() || duel.ending().is_some() {
            return None;
        }
        let asked = duel.interaction.as_ref()?;
        let view = duel.view.as_ref()?;
        let by = asked
            .note()
            .and_then(|note| note.source)
            .or_else(|| view.targeting.as_ref().map(|context| context.source.id))
            .and_then(|id| view.object(id))
            .map(|card| Phrase::GuardBy.fill(lang, &[&crate::face::name_of(card, view, texts)]));
        // How much of the answer stands: of a sum where one is asked for, of
        // the cards otherwise. An order is whole from the start.
        let chosen = asked.sum_tally().map(|sum| sum.said(lang)).or_else(|| {
            let (_, most) = asked.bounds().filter(|_| !asked.is_ordering())?;
            (most > 0).then(|| format!("{} / {most}", asked.pick_count()))
        });
        Some(Self {
            mark: zone_mark(duel.browser.locked()),
            question: duel.headline(lang, texts).unwrap_or_default(),
            by,
            chosen,
            back: Phrase::GuardBack.text(lang),
            phone: controls.phone.then(|| crate::hud::hand_drawer::floor(duel)),
            rise: if controls.gestures && !controls.phone {
                controls.rise()
            } else {
                0.0
            },
            letters: controls.size(13.0),
            under_the_menu: duel.game_menu,
        })
    }
}

/// Puts the bar up while a question is aside, and takes it away with it.
#[allow(clippy::too_many_arguments)] // the bar, what it says, and what it is written with
pub fn sync_the_bar(
    mut commands: Commands,
    duel: Res<crate::Duel>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    texts: Res<crate::cardtext::CardTexts>,
    (input, ui): (
        Option<Res<crate::shellkit::InputClass>>,
        Option<Res<UiScale>>,
    ),
    root: Query<Entity, With<HudRoot>>,
    standing: Query<Entity, With<WaitingBar>>,
    mut clock: Query<&mut Text, With<WaitingClock>>,
    mut said: Local<Option<Said>>,
) {
    let next = Said::of(
        &duel,
        Lang::of(&settings.lang),
        &texts,
        Controls::of(&duel, input.as_deref(), ui.as_deref()),
    );
    if *said != next || (next.is_some() && standing.is_empty()) {
        for bar in &standing {
            commands.entity(bar).try_despawn();
        }
        if let (Some(next), Ok(root)) = (&next, root.single()) {
            let bar = spawn_bar(&mut commands, &fonts, next, duel.clock.shown());
            crate::hud::add_child_if_alive(&mut commands, root, bar);
        }
        *said = next;
        return;
    }
    let now = duel.clock.shown().map(ClockText::of);
    for mut text in &mut clock {
        let now = now.as_ref().map_or("", ClockText::as_str);
        if text.0 != now {
            now.clone_into(&mut text.0);
        }
    }
}

impl Said {
    /// How wide it is on a desk: with the question whole as far as there is
    /// room, and no other width while the question waits.
    fn wide(&self) -> f32 {
        let width = |words: &str, bold| crate::hud::text_width(words, self.letters, bold);
        let beside = [self.chosen.as_deref(), Some(LONGEST), Some(self.back)];
        let beside: f32 = beside
            .into_iter()
            .flatten()
            .map(|it| width(it, true) + GAP)
            .sum();
        let by = self.by.as_deref().map_or(0.0, |by| width(by, false) + GAP);
        (ROUND + GAP + width(&self.question, true) + by + beside).clamp(WIDE.0, WIDE.1)
    }

    /// Where the bar stands, and how wide.
    fn node(&self) -> Node {
        let place = match self.phone {
            Some(floor) => Node {
                right: px(crate::hud::PHONE_DOORS + phone::EDGE),
                bottom: px(floor + phone::EDGE),
                min_width: px(NARROW.0),
                max_width: px(NARROW.1),
                ..default()
            },
            None => Node {
                left: px(0),
                right: px(0),
                bottom: px(HAND_ZONE_H + self.rise + AIR),
                margin: UiRect::horizontal(Val::Auto),
                width: px(self.wide()),
                max_width: percent(96),
                ..default()
            },
        };
        Node {
            position_type: PositionType::Absolute,
            height: px(HIGH),
            align_items: AlignItems::Center,
            column_gap: px(GAP),
            padding: UiRect::horizontal(px(12)),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(TRAY_RADIUS)),
            overflow: Overflow::clip(),
            ..place
        }
    }

    /// One line of its words, which never breaks.
    fn line(&self, fonts: &UiFonts, words: &str, ink: Color, bold: bool) -> impl Bundle + use<> {
        (
            Text::new(words.to_owned()),
            if bold {
                tf_bold(fonts, self.letters)
            } else {
                tf(fonts, self.letters)
            },
            TextColor(ink),
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            Pickable::IGNORE,
        )
    }
}

fn spawn_bar(commands: &mut Commands, fonts: &UiFonts, said: &Said, clock: Option<u32>) -> Entity {
    let line = |words: &str, ink, bold| said.line(fonts, words, ink, bold);
    let bar = commands
        .spawn((
            WaitingBar,
            UiButton,
            said.node(),
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::CANDLE.with_alpha(CALM.2)),
            palette::elevation_sheet(),
            ZIndex(if said.under_the_menu {
                crate::hud::Z_MENU - 1
            } else {
                crate::hud::Z_WAITING
            }),
            Feel::new(palette::DIALOG),
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(said.mark.to_string()),
            icon_tf(fonts, said.letters),
            TextColor(palette::CANDLE),
            Pickable::IGNORE,
        ))
        .id();
    // The question gives way where the room is short, and nothing beside it.
    let words = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                column_gap: px(8),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // Whole on a phone, where the bar grows with it and then takes a second
    // line; at a desk there is room, and what it asks is read in the dialog.
    let question = if said.phone.is_some() {
        commands
            .spawn((
                Text::new(said.question.clone()),
                tf_bold(fonts, said.letters),
                TextColor(palette::DIALOG_INK),
                TextLayout::linebreak(bevy::text::LineBreak::WordBoundary),
                Pickable::IGNORE,
            ))
            .id()
    } else {
        elided(
            commands,
            tf_bold(fonts, said.letters),
            &said.question,
            palette::DIALOG_INK,
        )
    };
    commands.entity(words).add_child(question);
    // A phone has room for the question alone.
    if let Some(by) = said.by.as_ref().filter(|_| said.phone.is_none()) {
        let by = elided(commands, tf(fonts, said.letters), by, palette::DIALOG_SOFT);
        commands.entity(words).add_child(by);
    }
    commands.entity(bar).add_children(&[mark, words]);
    if let Some(chosen) = &said.chosen {
        let chosen = commands
            .spawn(line(chosen, palette::DIALOG_INK, false))
            .id();
        commands.entity(bar).add_child(chosen);
    }
    if clock.is_some() {
        let left = clock.map(ClockText::of);
        let clock = commands
            .spawn((
                line(
                    left.as_ref().map_or("", ClockText::as_str),
                    palette::DIALOG_INK,
                    true,
                ),
                WaitingClock,
            ))
            .id();
        commands.entity(bar).add_child(clock);
    }
    let back = if said.phone.is_some() {
        commands
            .spawn((
                Text::new(glyph::CHEVRON_UP.to_string()),
                icon_tf(fonts, said.letters),
                TextColor(palette::CANDLE),
                Pickable::IGNORE,
            ))
            .id()
    } else {
        commands.spawn(line(said.back, palette::CANDLE, true)).id()
    };
    commands.entity(bar).add_child(back);
    bar
}

/// How strong the rim is, `at` seconds into the wait with `left` on the
/// clock. Without a clock, or with movement turned down, it stands still.
fn rim(at: f32, left: Option<f32>, still: bool) -> f32 {
    let hurried = left.is_some_and(|left| left <= HURRY);
    let (length, low, high) = if hurried { HASTE } else { CALM };
    if still || left.is_none() {
        return high;
    }
    let wave = 0.5 - 0.5 * (at / length * std::f32::consts::TAU).cos();
    low + (high - low) * wave
}

/// Breathes the bar's rim, and lights it for a moment where something was
/// refused because the question waits.
pub fn breathe_the_bar(
    time: Res<Time>,
    duel: Res<crate::Duel>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut bars: Query<&mut BorderColor, With<WaitingBar>>,
    mut clock: Query<&mut TextColor, With<WaitingClock>>,
    (mut at, mut knocks, mut lit): (Local<f32>, Local<u32>, Local<f32>),
) {
    if bars.is_empty() {
        *at = 0.0;
        *knocks = duel.aside.knocks;
        *lit = 0.0;
        return;
    }
    let still = prefs.is_some_and(|prefs| prefs.all().reduce_motion);
    let left = duel.clock.left();
    *at += time.delta_secs();
    if *knocks == duel.aside.knocks {
        *lit = (*lit - time.delta_secs()).max(0.0);
    } else {
        *knocks = duel.aside.knocks;
        *lit = KNOCK;
    }
    let strength = if *lit > 0.0 {
        1.0
    } else {
        rim(*at, left, still)
    };
    let edge = BorderColor::all(palette::CANDLE.with_alpha(strength));
    for mut bar in &mut bars {
        bar.set_if_neq(edge);
    }
    let ink = TextColor(if left.is_some_and(|left| left <= HURRY) {
        palette::CANDLE
    } else {
        palette::DIALOG_INK
    });
    for mut clock in &mut clock {
        clock.set_if_neq(ink);
    }
}
