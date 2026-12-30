//! A fixed-width event rail for the mounted rows of the interactive panel.
//! Printing identity comes only from the projected sentence, never from a
//! card with a similar name in a later view.
use super::{
    ArtSize, CardLens, Duel, ImageKey, LogLine, LogLink, UiButton, UiFonts, Wording, focus, glyph,
    icon_tf, insights, items, palette, tf,
};
use crate::{
    hud::{
        Hint,
        replay_bar::{BarAsk, ReplayAsks},
    },
    replay::{ReplayAsk, SharedTimeline},
    textures::CardTextures,
};
use baylee_client_core::{
    gamelog::Topic,
    i18n::ReplayPhrase,
    replay::{Command, Perspective},
};
use bevy::{ecs::system::EntityCommands, picking::events::PointerClick, prelude::*};

const TILE: f32 = 44.0;

#[derive(Component)]
pub(crate) struct Thumbnail(ImageKey);

/// Bind only the mounted thumbnails. Art arriving later updates its handle
/// in place, keeping the measured row and the scroll anchor unchanged.
pub(crate) fn load(
    duel: Res<Duel>,
    textures: Option<ResMut<CardTextures>>,
    assets: Option<Res<AssetServer>>,
    mut images: Query<(&Thumbnail, &mut ImageNode)>,
) {
    let (Some(mut textures), Some(assets), Some(statics)) =
        (textures, assets, duel.display_statics())
    else {
        return;
    };
    if !duel.log_open && duel.ending().is_none() {
        return;
    }
    for (key, mut image) in &mut images {
        let handle = textures.get(key.0, statics, &assets);
        if image.image != handle {
            image.image = handle;
        }
    }
}

fn pictured(line: &LogLine) -> impl Iterator<Item = (LogLink, ImageKey)> + '_ {
    line.names
        .iter()
        .filter_map(LogLink::of)
        .filter(|&link| items::goods(link).is_none())
        .filter_map(|link| Some((link, link.art(ArtSize::Small)?)))
}

/// Match the current tape and perspective again when pressed. A perspective
/// change replaces the projected book even if the player count is identical.
#[derive(Clone)]
struct Jump {
    tape: SharedTimeline,
    perspective: Perspective,
}

impl Jump {
    fn ready(duel: &Duel) -> Option<Self> {
        let status = duel.replay.as_ref()?;
        if status.loading.is_some() || status.problem.is_some() {
            return None;
        }
        Some(Self {
            tape: status.timeline.clone()?,
            perspective: status.perspective,
        })
    }

    fn bind(&self, node: &mut EntityCommands, index: usize, hint: String) {
        if self.tape.0.step_for_line(index).is_none() {
            return;
        }
        let expected = self.clone();
        node.insert((UiButton, Hint(hint))).observe(
            move |mut click: On<PointerClick>, duel: Res<Duel>, mut asks: ResMut<ReplayAsks>| {
                click.propagate(false);
                let Some(current) = Self::ready(&duel) else {
                    return;
                };
                if current.tape != expected.tape
                    || current.perspective != expected.perspective
                    || duel.game_menu
                    || (!duel.log_open && duel.ending().is_none())
                    || duel.log.entries().get(index).is_none()
                {
                    return;
                }
                if let Some(step) = current.tape.0.step_for_line(index) {
                    for command in [Command::Pause, Command::Seek(step)] {
                        asks.0.push(BarAsk::Host(ReplayAsk::Transport(command)));
                    }
                }
            },
        );
    }
}

fn portrait(
    commands: &mut Commands,
    fonts: &UiFonts,
    line: &LogLine,
    duel: &Duel,
    small: bool,
) -> Option<Entity> {
    let seat = line.subject?;
    let mut seats = duel.display_statics()?.seats.iter();
    let roster = seats.find(|p| p.player == seat)?;
    let ai = duel.ai_mark(seat);
    // The browser has the public monogram but no native Central profile client.
    let handle = (ai.is_none() && !roster.guest).then_some(roster.display_name.as_str());
    #[cfg(not(target_arch = "wasm32"))]
    let handle = handle.filter(|name| crate::shellkit::avatar::valid_handle(name));
    let fallback = ai.map_or(glyph::PERSON, crate::aibadge::glyph);
    let size = if small { 19.0 } else { 29.0 };
    let avatar = crate::rank_art::table::portrait_socket(
        commands, fonts, seat, handle, size, false, fallback,
    );
    if small {
        commands
            .entity(avatar)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.position_type = PositionType::Absolute;
                node.right = px(0);
                node.bottom = px(0);
            });
    }
    Some(avatar)
}

fn badge(
    commands: &mut Commands,
    fonts: &UiFonts,
    parent: Entity,
    icon: char,
    tint: Color,
    right: bool,
) {
    let badge = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: if right { Val::Auto } else { px(0) },
                right: if right { px(0) } else { Val::Auto },
                top: px(0),
                width: px(16),
                height: px(16),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::LOG_GLASS_BOTTOM),
            Pickable::IGNORE,
            children![(
                Text::new(icon.to_string()),
                icon_tf(fonts, 10.0),
                TextColor(tint),
                Pickable::IGNORE
            )],
        ))
        .id();
    commands.entity(parent).add_child(badge);
}

fn notebook(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    event: &baylee_view::LogEvent,
) {
    if let baylee_view::LogEvent::Revealed { player, cards, .. } = event
        && cards
            .iter()
            .any(|o| matches!(o, baylee_view::LogObject::Known { card: Some(_), .. }))
    {
        let eye = commands
            .spawn((
                crate::hud::MenuButton {
                    action: crate::hud::MenuAction::Reveal(
                        baylee_client_core::reveals::Action::Book(*player, false),
                    ),
                },
                Node {
                    width: px(28),
                    height: px(28),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![(
                    Text::new(glyph::EYE.to_string()),
                    crate::hud::icon_tf(fonts, 13.),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE
                )],
            ))
            .id();
        commands.entity(parent).add_child(eye);
    }
}

pub(crate) fn draw(
    row: &mut EntityCommands,
    line: &LogLine,
    duel: &Duel,
    fonts: &UiFonts,
    wording: &Wording,
) {
    if line.header {
        row.insert(insights::turn(line.turn, wording.lang));
        return;
    }
    let Some(entry) = duel.log.entries().get(line.index) else {
        return;
    };
    focus::attach(row, line, &entry.event);
    let parent = row.id();
    let mut commands = row.commands();
    let commands = &mut commands;
    let jump = Jump::ready(duel);
    notebook(commands, parent, fonts, &entry.event);
    let tile = commands
        .spawn((
            Node {
                width: px(TILE),
                height: px(TILE),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BackgroundColor(palette::LOG_HEAD_BOTTOM),
            Pickable::default(),
        ))
        .id();
    // Keep the original clock and seat swatch together on the left.
    let dated = baylee_client_core::gamelog::wall_time_seconds(line.at).is_some();
    let after_swatch = 1 + usize::from(dated);
    commands
        .entity(parent)
        .insert_children(after_swatch, &[tile]);
    let mut shown = [None; 2];
    for (link, key) in pictured(line) {
        if shown.contains(&Some(key)) {
            continue;
        }
        let second = shown[0].is_some();
        let picture = commands
            .spawn((
                Thumbnail(key),
                ImageNode::default(),
                link,
                CardLens,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(25),
                    height: px(35),
                    top: px(if second { 6 } else { 3 }),
                    left: px(if second { 15 } else { 4 }),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                Pickable::default(),
            ))
            .id();
        commands.entity(tile).add_child(picture);
        if second {
            break;
        }
        shown[0] = Some(key);
    }
    let photo = portrait(commands, fonts, line, duel, shown[0].is_some());
    if let Some(avatar) = photo {
        commands.entity(tile).add_child(avatar);
    }
    if let Some(topic) = Topic::of(entry) {
        let (icon, ink) = insights::style(topic);
        badge(commands, fonts, tile, icon, ink, false);
    } else if photo.is_none() && shown[0].is_none() {
        badge(
            commands,
            fonts,
            tile,
            glyph::CLOCK,
            palette::LOG_SOFT,
            false,
        );
    }
    if let Some(jump) = &jump {
        jump.bind(
            &mut commands.entity(tile),
            line.index,
            ReplayPhrase::HistoryJump.text(wording.lang).to_owned(),
        );
        badge(commands, fonts, tile, glyph::PLAY, palette::CANDLE, true);
    }
    earlier(
        commands,
        parent,
        line.index,
        duel,
        fonts,
        wording,
        jump.as_ref(),
    );
}

fn earlier(
    commands: &mut Commands,
    row: Entity,
    index: usize,
    duel: &Duel,
    fonts: &UiFonts,
    wording: &Wording,
    jump: Option<&Jump>,
) {
    let Some((before, amount)) = duel.log.earlier_damage(index) else {
        return;
    };
    let lang = wording.lang;
    let mut hint = ReplayPhrase::HistoryEarlier.fill(lang, &[&amount.to_string()]);
    if let Some(previous) = duel.log.line(before, wording) {
        hint.push('\n');
        hint.push_str(&previous.plain(lang));
    }
    let mut link = commands.spawn((
        Node {
            width: px(TILE),
            min_height: px(TILE),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(palette::DANGER.with_alpha(0.10)),
        Hint(hint.clone()),
        children![
            (
                Text::new(glyph::HISTORY.to_string()),
                icon_tf(fonts, 12.0),
                TextColor(palette::DANGER),
                Pickable::IGNORE
            ),
            (
                Text::new(if amount > 999 {
                    "999+".to_owned()
                } else {
                    amount.to_string()
                }),
                tf(fonts, 12.0),
                TextColor(palette::INK),
                Pickable::IGNORE
            ),
        ],
    ));
    if let Some(jump) = jump {
        jump.bind(
            &mut link,
            before,
            format!("{} · {}", hint, ReplayPhrase::HistoryJump.text(lang)),
        );
    }
    let id = link.id();
    commands.entity(row).add_child(id);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_unknown_or_face_down_name_has_no_picture() {
        let mut line = super::super::tests::line("A card", &[(0, 6)], 1);
        assert_eq!(pictured(&line).count(), 0);
        let card = super::super::tests::bolt_identity();
        line.names[0].card = Some(card);
        assert_eq!(
            pictured(&line).next().map(|(_, key)| key),
            Some(ImageKey::of(card, ArtSize::Small))
        );
        line.names.clear();
        assert_eq!(pictured(&line).count(), 0);
    }
}
