//! Header counters stay mounted while the lobby feed updates their values.

use super::{HeaderLook, Kit, LobbyStats, Reach, icon_tf, label, px_fixed, tf_bold, tokens};
use crate::hud::glyph;
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

/// A live value in the gateway control, refreshed without rebuilding navigation.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub enum GatewayMetric {
    /// Full inline player count.
    Online,
    /// Player count inside the existing hit area at small widths.
    Compact,
    /// Waiting tables.
    Waiting,
    /// Games in progress.
    Running,
}

impl GatewayMetric {
    /// What this value says. An older gateway or a pending feed cannot
    /// establish that nobody is online.
    #[must_use]
    pub fn words(self, stats: Option<LobbyStats>, lang: Lang) -> String {
        let value = stats.map(|stats| match self {
            Self::Online | Self::Compact => stats.players_online,
            Self::Waiting => stats.tables_waiting,
            Self::Running => stats.games_running,
        });
        if self == Self::Compact && value.is_some_and(|v| v > 9_999) {
            return "9999+".into();
        }
        let value = value.map_or_else(|| "—".to_owned(), |v| lang.grouped(u64::from(v)));
        if self == Self::Online {
            Phrase::GatewayOnlineCount.fill(lang, &[&value])
        } else {
            value
        }
    }

    fn spawn(self, commands: &mut Commands, kit: Kit, look: &HeaderLook, ink: Color) -> Entity {
        commands
            .spawn((
                self,
                Text::new(self.words(look.counts, kit.lang())),
                tf_bold(kit.fonts, kit.m.small),
                TextColor(ink),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    }
}

fn icon(commands: &mut Commands, kit: Kit, mark: char, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.88),
            TextColor(ink),
            Pickable::IGNORE,
            Node {
                flex_shrink: 0.,
                ..default()
            },
        ))
        .id()
}

/// At narrow widths the player's count takes the old reach dot's footprint.
pub(super) fn compact(commands: &mut Commands, kit: Kit, look: &HeaderLook) -> Entity {
    let group = icon(commands, kit, glyph::FRIENDS, tokens::ACCENT);
    let online = GatewayMetric::Compact.spawn(commands, kit, look, tokens::INK);
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                width: px_fixed(kit.m.hit),
                height: px_fixed(kit.m.hit),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[group, online])
        .id()
}

/// The live values move together onto a second line when the name needs
/// more space. Both lines fit the header. Clip long addresses on a parent
/// node: clipping the text node itself doesn't contain its painted glyphs.
pub(super) fn wide(commands: &mut Commands, kit: Kit, look: &HeaderLook) -> Entity {
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(9.),
                min_width: px_fixed(0.),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = label(commands, kit, look.gateway, kit.m.small, tokens::INK);
    let address = line(commands, kit);
    commands
        .entity(name)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_shrink = 0.;
        });
    commands.entity(address).add_child(name);
    let metrics = line(commands, kit);
    commands.entity(row).add_children(&[address, metrics]);
    if look.reach == Reach::Down {
        let reconnecting = label(
            commands,
            kit,
            Phrase::ShellReconnecting.text(kit.lang()),
            kit.m.small,
            tokens::DANGER,
        );
        commands.entity(metrics).add_child(reconnecting);
        return row;
    }
    for (metric, mark, ink) in [
        (GatewayMetric::Online, glyph::FRIENDS, tokens::ACCENT),
        (GatewayMetric::Waiting, glyph::CHAIR, tokens::MUTED),
        (GatewayMetric::Running, glyph::PLAY, tokens::GOLD),
    ] {
        let image = icon(commands, kit, mark, ink);
        let value = metric.spawn(
            commands,
            kit,
            look,
            if metric == GatewayMetric::Online {
                ink
            } else {
                tokens::INK
            },
        );
        if metric != GatewayMetric::Online {
            commands
                .entity(image)
                .entry::<Node>()
                .and_modify(move |mut n| n.margin.left = kit.m.px(4.));
        }
        commands.entity(metrics).add_children(&[image, value]);
    }
    row
}

/// Keep the beginning visible even when the complete server address or
/// unusually large totals exceed the space available for a whole line.
fn line(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.),
                min_width: px_fixed(0.),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}
