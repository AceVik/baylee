//! Spectators at the table (`docs/protocol/watching.md` §"Spectators
//! (protocol 26)"): a line at the top saying how many watch, and to a
//! spectator that it is watching; and the spectator's way out. An
//! administrator who follows the game unseen reads there that the view is
//! theirs, beside the switch to a spectator's (`docs/client-lobby/admin.md`
//! §"Administration").

use super::{
    DetachedHud, MenuAction, MenuButton, UiFonts, btn_radius, glyph, icon_tf, palette, tf, tf_bold,
};
use crate::ambience::Feel;
use crate::ui_button::UiButton;
use crate::{Duel, DuelCommand};
use baylee_client_core::Lang;
use baylee_client_core::administrator::{Administrator, Withheld};
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;

/// The outer row holding the top-of-table pill, and what stands beside it.
#[derive(Component)]
pub struct SpectatorBanner {
    beside: Beside,
}

/// The line at the top of the table.
#[derive(Component)]
pub struct SpectatorLine;

/// What only an administrator reads beside the line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Beside {
    /// Nothing, at any other table.
    Nothing,
    /// The switch to what a spectator sees, `thrown` or not.
    Switch { thrown: bool, lang: Lang },
    /// Why there is no switch: the game shows its administrators no more.
    Withheld(Withheld, Lang),
}

impl Beside {
    fn of(administrator: Option<&Administrator>, lang: Lang) -> Self {
        match administrator {
            Some(it) if it.has_cards() => Self::Switch {
                thrown: it.as_spectator(),
                lang,
            },
            Some(it) => it
                .unavailable()
                .map_or(Self::Nothing, |why| Self::Withheld(why, lang)),
            None => Self::Nothing,
        }
    }
}

/// What the line says, or `None` when there is nothing to say.
pub fn spectator_words(lang: Lang, watching: bool, count: u32) -> Option<String> {
    counted(lang, watching.then_some(Phrase::YouAreWatching), count)
}

/// What this client is at the table, if it is not a player, and how many watch.
fn counted(lang: Lang, watches: Option<Phrase>, count: u32) -> Option<String> {
    let counted = (count > 0).then(|| Phrase::SpectatorCount.fill(lang, &[&count.to_string()]));
    match (watches, counted) {
        (Some(watches), Some(counted)) => Some(format!("{} \u{b7} {counted}", watches.text(lang))),
        (Some(watches), None) => Some(watches.text(lang).to_string()),
        (None, counted) => counted,
    }
}

/// Keeps the line in step with the duel: spawned when there is something
/// to say, rewritten when it changes, gone when there is not.
pub fn sync_spectator_line(
    mut commands: Commands,
    duel: Res<Duel>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    banner: Query<(Entity, &SpectatorBanner)>,
    mut line: Query<&mut Text, With<SpectatorLine>>,
    (phase, frame): (
        Option<Res<State<crate::DuelPhase>>>,
        Option<Res<crate::arrangement::ArrangementFrame>>,
    ),
) {
    let lang = Lang::of(&settings.lang);
    // A closed table says nothing: the duel keeps its last state until the
    // next one opens, and a line drawn from it stood over the lobby.
    let closed = phase.is_some_and(|p| *p.get() == crate::DuelPhase::Closed);
    // A replay names itself, where and when it was played and whose table
    // it draws (§7.2); it has no spectators to count.
    let words = match &duel.replay {
        _ if closed => None,
        // The phone's transport already identifies the replay perspective.
        // Leave the only row between the two side columns to the plane.
        Some(_)
            if frame
                .is_some_and(|f| f.class() == baylee_client_core::tableview::TableFrame::Phone)
                && duel
                    .view
                    .as_ref()
                    .and_then(baylee_client_core::planeworld::plane)
                    .is_some() =>
        {
            None
        }
        Some(status) => Some(crate::replay::top_line(status, lang)),
        None if duel.administrator.is_some() => {
            counted(lang, Some(Phrase::AdminView), duel.spectators)
        }
        None if let Some(friend) = &duel.watching_friend => {
            let mut line =
                baylee_client_core::social::ChatPhrase::WatchingFriend.fill(lang, &[&friend.name]);
            if friend.ranked {
                line = format!("{} · {line}", Phrase::HomeRanked.text(lang));
            }
            Some(match counted(lang, None, duel.spectators) {
                Some(count) => format!("{line} · {count}"),
                None => line,
            })
        }
        None => spectator_words(
            lang,
            duel.watching || (duel.stayed_after_loss && duel.ending().is_none()),
            duel.spectators,
        ),
    };
    let beside = Beside::of(duel.administrator.as_ref(), lang);
    let stands = banner.iter().any(|(_, banner)| banner.beside == beside);
    match (words, line.single_mut()) {
        (Some(words), Ok(mut text)) if stands => {
            if text.0 != words {
                text.0 = words;
            }
        }
        (Some(words), _) => {
            for (entity, _) in &banner {
                commands.entity(entity).try_despawn();
            }
            spawn_banner(&mut commands, &fonts, words, beside);
        }
        (None, _) => {
            for (entity, _) in &banner {
                commands.entity(entity).try_despawn();
            }
        }
    }
}

fn spawn_banner(commands: &mut Commands, fonts: &UiFonts, words: String, beside: Beside) {
    // An administrator's row is wide enough on a phone to reach the corners,
    // which have controls of their own. The left one is the wider: the switch's
    // row keeps clear of both, and stands in the middle for as long as the right
    // side has as much to give. The sentence takes a line of its own.
    let [left, right] = super::hud_corners(Vec2::ZERO).map(|corner| corner.width() + 4.0);
    let (display, aside) = match beside {
        Beside::Nothing => (Display::Flex, 0.0),
        Beside::Switch { .. } => (Display::Grid, 0.0),
        Beside::Withheld(..) => (Display::Flex, left),
    };
    let side = |least| {
        let least = MinTrackSizingFunction::Px(least);
        GridTrack::minmax(least, MaxTrackSizingFunction::Fraction(1.0))
    };
    let root = commands
        .spawn((
            SpectatorBanner { beside },
            DetachedHud,
            Node {
                position_type: PositionType::Absolute,
                top: px(6),
                width: percent(100),
                padding: UiRect::horizontal(px(aside)),
                display,
                grid_template_columns: vec![
                    side(left),
                    GridTrack::auto(),
                    GridTrack::auto(),
                    side(right),
                ],
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(6),
                row_gap: px(4),
                ..default()
            },
            GlobalZIndex(5),
            Pickable::IGNORE,
        ))
        .id();
    let (pill, line) = spawn_pill(commands, fonts, words, 12.5);
    commands.entity(line).insert(SpectatorLine);
    match beside {
        Beside::Nothing => {
            commands.entity(root).add_child(pill);
        }
        Beside::Switch { thrown, lang } => {
            let switch = spawn_switch(commands, fonts, lang, thrown);
            // The left side's own cell.
            let aside = commands.spawn((Node::default(), Pickable::IGNORE)).id();
            commands.entity(root).add_children(&[aside, pill, switch]);
        }
        Beside::Withheld(why, lang) => {
            let why = match why {
                Withheld::SwitchedOff => Phrase::AdminSwitchedOff,
                Withheld::OtherVersion => Phrase::AdminOtherVersion,
            };
            let why = why.text(lang).to_string();
            let (why, _) = spawn_pill(commands, fonts, why, 11.5);
            commands.entity(root).add_children(&[pill, why]);
        }
    }
}

/// A pill that says `words`, and the text in it.
fn spawn_pill(
    commands: &mut Commands,
    fonts: &UiFonts,
    words: String,
    size: f32,
) -> (Entity, Entity) {
    let line = commands
        .spawn((
            Text::new(words),
            TextLayout::justify(Justify::Center),
            tf(fonts, size),
            TextColor(palette::DIALOG_INK),
            Pickable::IGNORE,
        ))
        .id();
    let pill = commands
        .spawn((
            Node {
                padding: UiRect::axes(px(10), px(3)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(999)),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LIT.with_alpha(0.88)),
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .add_child(line)
        .id();
    (pill, line)
}

/// The administrator's switch, lit and ticked while the table stands as a
/// spectator sees it.
fn spawn_switch(commands: &mut Commands, fonts: &UiFonts, lang: Lang, thrown: bool) -> Entity {
    let (ground, edge, ink) = if thrown {
        (palette::CANDLE, palette::CANDLE, palette::DIALOG)
    } else {
        (
            palette::DIALOG_LIT,
            palette::DIALOG_LINE,
            palette::DIALOG_INK,
        )
    };
    commands
        .spawn((
            MenuButton {
                action: MenuAction::AsASpectator,
            },
            UiButton,
            Node {
                min_height: px(24),
                column_gap: px(5),
                padding: UiRect::axes(px(9), px(3)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(edge),
            Feel::new(ground),
            children![
                (
                    Text::new(if thrown { glyph::CHECK } else { glyph::EYE }.to_string()),
                    icon_tf(fonts, 10.0),
                    TextColor(ink),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(Phrase::AdminAsSpectator.text(lang)),
                    TextLayout::no_wrap(),
                    tf_bold(fonts, 11.5),
                    TextColor(ink),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id()
}

/// A spectator's *Stop watching* closes the table; nothing is sent, since a
/// spectator has nothing to say to the game. A player's *Leave the table*
/// closes it the same way (report 33); the lobby tells the gateway on the way
/// back ([`Duel::departing`]).
pub fn leave_watching(mut duel: ResMut<Duel>, mut closes: MessageWriter<DuelCommand>) {
    if duel.leave_asked {
        duel.leave_asked = false;
        closes.write(DuelCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::administrator::tests::{followed, told, watched};
    use baylee_client_core::administrator::Told;

    /// The line over `duel`, laid out in a window `size` big.
    fn banner_of(duel: Duel, lang: Lang, size: Vec2) -> App {
        let (mut app, fonts) = crate::face::testing::layout_app();
        crate::face::testing::speak(&mut app, lang);
        let settings = crate::settings::ClientSettings {
            lang: lang.code().to_string(),
            ..Default::default()
        };
        app.insert_resource(duel)
            .insert_resource(fonts)
            .insert_resource(settings)
            .add_systems(Update, sync_spectator_line);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a window's size
        let resolution = bevy::window::WindowResolution::new(size.x as u32, size.y as u32)
            .with_scale_factor_override(1.0);
        app.world_mut().spawn(Window {
            resolution,
            ..default()
        });
        app.update();
        // Without a camera there is no viewport to take a percentage of.
        let mut roots = app
            .world_mut()
            .query_filtered::<&mut Node, With<SpectatorBanner>>();
        for mut node in roots.iter_mut(app.world_mut()) {
            node.width = px(size.x);
        }
        for _ in 0..2 {
            app.update();
        }
        app
    }

    fn standing(app: &mut App) -> Vec<Rect> {
        let mut roots = app
            .world_mut()
            .query_filtered::<&Children, With<SpectatorBanner>>();
        let world = app.world();
        roots
            .iter(world)
            .flat_map(|children| children.to_vec())
            .map(|child| {
                let node = world.get::<ComputedNode>(child).expect("a node");
                let at = world.get::<UiGlobalTransform>(child).expect("a place");
                Rect::from_center_size(at.translation, node.size())
            })
            // The cell beside them is empty.
            .filter(|part| part.height() > 0.0)
            .collect()
    }

    fn said(app: &mut App) -> Vec<String> {
        let mut texts = app.world_mut().query::<&Text>();
        texts.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    fn switches(app: &mut App) -> usize {
        let mut buttons = app.world_mut().query::<&MenuButton>();
        buttons
            .iter(app.world())
            .filter(|button| button.action == MenuAction::AsASpectator)
            .count()
    }

    /// In every language, on a phone lying down and on a desk, the mark and its
    /// switch, or the line that says why there is none, stand clear of the two
    /// corners and of each other.
    #[test]
    fn the_administrators_mark_stands_clear_of_the_corners_in_every_language() {
        for lang in Lang::ALL {
            for size in [Vec2::new(844.0, 390.0), Vec2::new(1280.0, 720.0)] {
                for kept in [
                    None,
                    Some(Withheld::SwitchedOff),
                    Some(Withheld::OtherVersion),
                ] {
                    let sees = kept.is_none();
                    let mut duel = watched(4);
                    duel.spectators = 128;
                    let heard = kept.map_or_else(|| told(4, 7, 7), Told::Unavailable);
                    duel.hear_hidden(heard, 0.0);
                    let mut app = banner_of(duel, lang, size);
                    assert_eq!(switches(&mut app), usize::from(sees));
                    let parts = standing(&mut app);
                    assert_eq!(parts.len(), 2, "{lang:?} {size:?} {kept:?}");
                    for (at, part) in parts.iter().enumerate() {
                        let said = format!("{lang:?} {size:?} {kept:?}: {parts:?}");
                        assert!(part.width() > 40.0 && part.height() >= 20.0, "{said}");
                        // The switch stands in the strip every panel keeps
                        // clear of; the sentence has a line under it.
                        let lowest = if sees { crate::hud::TOP_CLEAR } else { 68.0 };
                        assert!(part.max.y <= lowest, "{said}");
                        for corner in crate::hud::hud_corners(size) {
                            assert!(corner.intersect(*part).is_empty(), "{said}");
                        }
                        for other in &parts[..at] {
                            assert!(other.intersect(*part).is_empty(), "{said}");
                        }
                    }
                }
            }
        }
    }

    /// The switch says which way it is thrown, and only an administrator who is
    /// shown something has one: a spectator reads what a spectator always did.
    #[test]
    fn only_an_administrator_has_the_switch() {
        let size = Vec2::new(1280.0, 720.0);
        let mut app = banner_of(followed(2, 3), Lang::En, size);
        assert_eq!(switches(&mut app), 1);
        assert!(said(&mut app).contains(&glyph::EYE.to_string()));
        app.world_mut().resource_mut::<Duel>().see_as_a_spectator();
        app.update();
        assert_eq!(switches(&mut app), 1, "the way back stays");
        assert!(said(&mut app).contains(&glyph::CHECK.to_string()));

        let mut app = banner_of(watched(2), Lang::En, size);
        assert_eq!(switches(&mut app), 0);
        assert_eq!(said(&mut app), ["You are watching"]);

        // Where the operator has not switched it on they read that, once.
        let mut duel = watched(2);
        duel.hear_hidden(Told::Unavailable(Withheld::SwitchedOff), 0.0);
        let mut app = banner_of(duel, Lang::En, size);
        assert_eq!(switches(&mut app), 0);
        let mut said = said(&mut app);
        // In no order: a query answers in its own.
        said.sort();
        let mut expected =
            [Phrase::AdminView, Phrase::AdminSwitchedOff].map(|it| it.text(Lang::En).to_string());
        expected.sort();
        assert_eq!(said, expected);
    }

    #[test]
    fn the_line_says_who_watches_in_both_languages() {
        assert_eq!(spectator_words(Lang::En, false, 0), None);
        assert_eq!(
            spectator_words(Lang::De, false, 3).as_deref(),
            Some("3 Zuschauer")
        );
        assert_eq!(
            spectator_words(Lang::En, true, 2).as_deref(),
            Some("You are watching \u{b7} 2 watching")
        );
        assert_eq!(
            spectator_words(Lang::De, true, 0).as_deref(),
            Some("Du schaust zu")
        );
    }
}
