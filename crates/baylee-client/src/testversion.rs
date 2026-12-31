//! The mark of a test version (owner, 19.12.2026): the Android client plays
//! the whole game, but its touch controls are behind the desktop's, and a
//! player should know that before something does not work.
//!
//! A small "Test" chip stands on the sign-in screen and in the lobby's
//! header, always. A tap on it says in one paragraph what it means, and a
//! tap anywhere closes that again. The same words stand over the first
//! screen once for every installed version, until the player has answered
//! them ([`SEEN_FILE`]). The website and the release notes use the same text
//! (`docs/mobile/package.md` §"A test version, and saying so").
//!
//! Only where [`marked`] says so is any of it shown: on a desktop [`badge`]
//! draws nothing and the plugin is never added.

use crate::DuelPhase;
use crate::hud::UiFonts;
use crate::settings::{ClientSettings, store};
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::Activated;
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{InputClass, ShellMetrics, tokens};
use baylee_client_core::i18n::{ChatPhrase, Lang, Phrase};
use bevy::picking::events::PointerClick;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Whether this client is a test version here: wherever it is worked by touch
/// first, in an app and in a phone's browser alike.
#[must_use]
pub(crate) fn marked() -> bool {
    crate::shellkit::size::touch_first()
}

/// What the mark says. A browser is on any phone, so it names none.
// PLATFORM(browser): as said above.
const NOTICE: Phrase = if cfg!(target_os = "android") {
    Phrase::TestVersionNotice
} else {
    Phrase::WebTestVersion
};

/// The version whose first-start notice was answered, on this device.
const SEEN_FILE: &str = "test-version.json";

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Seen {
    version: String,
}

/// Whether `version`'s first-start notice is still to be shown, given what
/// [`SEEN_FILE`] holds. An update shows it once more.
fn unseen(file: Option<&str>, version: &str) -> bool {
    file.and_then(|text| serde_json::from_str::<Seen>(text).ok())
        .is_none_or(|seen| seen.version != version)
}

/// The chip. The row it stands in is rebuilt with its screen, so nothing
/// keeps its entity.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TestBadge;

/// What a press on the notice's own parts does.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Does {
    /// The first start's button: never again for this version.
    Confirm,
    /// Anywhere beside the explanation, or on it.
    Close,
}

/// The whole-screen root of whichever of the two stands.
#[derive(Component)]
struct Overlay;

/// The chip's explanation, which hangs from the chip.
#[derive(Component)]
struct Explanation;

/// What stands over the screen.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
enum Open {
    Nothing,
    /// The first start of this version.
    Warning,
    /// A tap on the chip.
    Explained,
}

/// The chip for a header's row of tools; none where this is no test version.
pub(crate) fn badge(commands: &mut Commands, kit: Kit, lang: Lang) -> Option<Entity> {
    marked().then(|| chip(commands, kit, lang))
}

fn chip(commands: &mut Commands, mut kit: Kit, lang: Lang) -> Entity {
    // The sign-in screen's row measures its icons large for a finger; a word
    // keeps the size of the language's beside it.
    kit.m.small = kit.m.small.min(14.0);
    let word = Phrase::TestVersionBadge.text(lang);
    let mut spoken = accesskit::Node::new(accesskit::Role::Button);
    spoken.set_label(Phrase::TestVersionTitle.text(lang));
    controls::category_chip(
        commands,
        kit,
        word,
        false,
        tokens::PRIMARY_EDGE,
        (TestBadge, bevy::a11y::AccessibilityNode(spoken)),
    )
}

/// The notice and the explanation.
pub(crate) struct TestVersionPlugin;

impl Plugin for TestVersionPlugin {
    fn build(&self, app: &mut App) {
        crate::ui_button::know::<Does>(app.world_mut());
        crate::ui_button::know::<TestBadge>(app.world_mut());
        let file = store::read_named(SEEN_FILE);
        app.insert_resource(if unseen(file.as_deref(), baylee_build::VERSION) {
            Open::Warning
        } else {
            Open::Nothing
        })
        .add_message::<PointerClick>()
        .add_message::<Activated>()
        .add_systems(Update, (press, show).chain())
        .add_systems(
            PostUpdate,
            hang.after(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::PostLayout),
        );
    }
}

fn press(
    mut clicks: MessageReader<PointerClick>,
    mut keyed: MessageReader<Activated>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    badges: Query<(), With<TestBadge>>,
    parts: Query<&Does>,
    mut open: ResMut<Open>,
) {
    // Android's back button, too (`standalone::back_is_escape`).
    if *open == Open::Explained && keys.is_some_and(|keys| keys.just_pressed(KeyCode::Escape)) {
        *open = Open::Nothing;
    }
    let pressed = clicks
        .read()
        .filter(|click| click.button == PointerButton::Primary)
        .map(|click| click.entity)
        .chain(keyed.read().filter(|hit| hit.by_key).map(|hit| hit.entity));
    for entity in pressed {
        let next = match parts.get(entity) {
            Ok(Does::Confirm) => {
                let seen = Seen {
                    version: baylee_build::VERSION.to_owned(),
                };
                if let Ok(text) = serde_json::to_string(&seen) {
                    store::write_named(SEEN_FILE, &text);
                }
                Open::Nothing
            }
            Ok(Does::Close) if *open == Open::Explained => Open::Nothing,
            Err(_) if badges.contains(entity) && *open == Open::Nothing => Open::Explained,
            // The first start is answered by its button alone.
            _ => continue,
        };
        open.set_if_neq(next);
    }
}

/// What the overlay was last drawn from.
type Drawn = (Open, Lang, ShellMetrics);

#[allow(clippy::too_many_arguments)] // one overlay, drawn from everything it depends on
fn show(
    mut commands: Commands,
    mut open: ResMut<Open>,
    phase: Option<Res<State<DuelPhase>>>,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<ClientSettings>>,
    input: Option<Res<InputClass>>,
    ui: Option<Res<UiScale>>,
    windows: Query<&Window>,
    standing: Query<Entity, With<Overlay>>,
    mut drawn: Local<Option<Drawn>>,
) {
    let in_lobby = phase.is_none_or(|p| *p.get() == DuelPhase::Closed);
    if !in_lobby && *open == Open::Explained {
        *open = Open::Nothing;
    }
    let Some(fonts) = fonts else { return };
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let m = crate::update::overlay_metrics(
        windows.iter().next(),
        ui.as_deref(),
        settings.as_deref(),
        input.as_deref(),
    );
    let want = (in_lobby && *open != Open::Nothing).then_some((*open, lang, m));
    if *drawn == want {
        return;
    }
    *drawn = want;
    for old in &standing {
        commands.entity(old).despawn();
    }
    let kit = Kit {
        fonts: &fonts,
        m,
        language: lang,
    };
    match want {
        Some((Open::Warning, ..)) => warning(&mut commands, kit, lang),
        Some((Open::Explained, ..)) => explanation(&mut commands, kit, lang),
        _ => {}
    }
}

fn warning(commands: &mut Commands, kit: Kit, lang: Lang) {
    let words = surfaces::prose(commands, kit, NOTICE.text(lang), false);
    let confirm = controls::button(
        commands,
        kit,
        ChatPhrase::GotIt.text(lang),
        Weight::Primary,
        Live::Yes,
        None,
        Does::Confirm,
    );
    let sheet = surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Small,
        SheetHeader::new(Phrase::TestVersionTitle.text(lang)).icon(crate::hud::glyph::INFO),
        &[words],
        &[confirm],
        (),
    );
    surfaces::scrim(commands, kit, tokens::z::SHEET, Overlay, sheet);
}

fn explanation(commands: &mut Commands, kit: Kit, lang: Lang) {
    let around = commands
        .spawn((
            Overlay,
            Does::Close,
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                top: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            GlobalZIndex(tokens::z::POPOVER),
        ))
        .id();
    let popover = surfaces::popover(
        commands,
        kit,
        &[Phrase::TestVersionTitle.text(lang), NOTICE.text(lang)],
    );
    commands
        .entity(popover)
        .insert((Explanation, Does::Close))
        // It stands in the layer of its own root.
        .remove::<GlobalZIndex>()
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.position_type = PositionType::Absolute;
            node.width = kit_width(kit.m);
            node.max_width = Val::Percent(96.0);
        });
    commands.entity(around).add_child(popover);
}

fn kit_width(m: ShellMetrics) -> Val {
    m.px(420.0)
}

/// Keeps the explanation under its chip and inside the screen.
fn hang(
    badges: Query<(&ComputedNode, &UiGlobalTransform), With<TestBadge>>,
    roots: Query<&ComputedNode, With<Overlay>>,
    mut hung: Query<(&ComputedNode, &mut Node), With<Explanation>>,
) {
    for (size, mut node) in &mut hung {
        let (Some((chip, at)), Some(screen)) = (badges.iter().next(), roots.iter().next()) else {
            continue;
        };
        let scale = size.inverse_scale_factor();
        let place = under(
            Rect::from_center_size(at.translation * scale, chip.size() * scale),
            size.size() * scale,
            screen.size() * scale,
        );
        let (left, top) = (px_fixed(place.x), px_fixed(place.y));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
}

/// The corner of a box of `size` that hangs from `chip`: under it, or over
/// it where there is no room, and wholly on `screen`.
fn under(chip: Rect, size: Vec2, screen: Vec2) -> Vec2 {
    const GAP: f32 = 8.0;
    let below = chip.max.y + GAP;
    let y = if below + size.y + GAP <= screen.y {
        below
    } else {
        chip.min.y - GAP - size.y
    };
    let most = (screen - size - GAP).max(Vec2::splat(GAP));
    Vec2::new(chip.center().x - size.x / 2.0, y)
        .clamp(Vec2::splat(GAP), most)
        .round()
}

#[cfg(test)]
mod tests;
