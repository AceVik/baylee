//! Distinct permanent medals, their exact targets and clearly labelled previews.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::{
    challenges::api::Tier,
    echoes::awards_api::{Badge, BadgeKind},
};

const KINDS: [BadgeKind; 3] = [
    BadgeKind::Victories,
    BadgeKind::Ascents,
    BadgeKind::Unbroken,
];
const TIERS: [Tier; 5] = [
    Tier::Bronze,
    Tier::Silver,
    Tier::Gold,
    Tier::Platinum,
    Tier::Obsidian,
];

pub(super) fn draw(commands: &mut Commands, root: Entity, kit: Kit, ui: &Ui) {
    let lang = kit.lang();
    let section = compact_panel(commands, root, kit);
    widgets::paragraph(
        commands,
        section,
        kit,
        Phrase::EchoesCollectionLead.text(lang),
        tokens::MUTED,
    );
    if ui.collection.pending {
        label(
            commands,
            section,
            kit,
            Phrase::ChallengeLoading.text(lang),
            tokens::ACCENT,
        );
    }
    if ui.collection.failed {
        label(
            commands,
            section,
            kit,
            Phrase::EchoesCollectionUnavailable.text(lang),
            tokens::DANGER,
        );
    }
    let track_cols = if kit.m.frame == crate::shellkit::Frame::Phone {
        1
    } else {
        3
    };
    let gallery = row(commands, section, kit);
    commands
        .entity(gallery)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.display = Display::Grid;
            n.grid_template_columns = vec![RepeatedGridTrack::flex(track_cols, 1.0)];
            n.align_items = AlignItems::Stretch;
        });
    for kind in KINDS {
        let progress = ui.collection.progress.map(|p| {
            p.badges()
                .into_iter()
                .find(|b| b.kind == kind)
                .expect("three permanent tracks")
        });
        track(commands, gallery, kit, ui, kind, progress);
    }
    preview(commands, root, kit, ui);
}

fn track(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    ui: &Ui,
    kind: BadgeKind,
    badge: Option<Badge>,
) {
    let lang = kit.lang();
    let active = ui.collection.selected == kind;
    let cell = cell(commands, root, kit, 240.0, active);
    medal(commands, cell, kit, kind, badge.and_then(|b| b.tier), 96.0);
    control(
        commands,
        cell,
        kit,
        ui,
        name(kind).text(lang),
        Action::Badge(kind),
        true,
    );
    let has_tier = badge.and_then(|b| b.tier).is_some();
    centred(
        commands,
        cell,
        kit,
        badge.map_or("—", |b| tier(b.tier).text(lang)),
        if has_tier {
            tokens::GOLD
        } else {
            tokens::MUTED
        },
    );
    let count = badge.map_or_else(
        || "—".into(),
        |b| {
            b.next.map_or_else(
                || Phrase::ChallengeBadgeMax.fill(lang, &[&b.count.to_string()]),
                |next| {
                    Phrase::ChallengeBadgeCompact
                        .fill(lang, &[&b.count.to_string(), &next.to_string()])
                },
            )
        },
    );
    centred(commands, cell, kit, &count, tokens::MUTED);
    if let Some(badge) = badge {
        meter(commands, cell, kit, badge);
    }
}

fn preview(commands: &mut Commands, root: Entity, kit: Kit, ui: &Ui) {
    let lang = kit.lang();
    let kind = ui.collection.selected;
    let surface = compact_panel(commands, root, kit);
    let title = row(commands, surface, kit);
    let title_label = controls::label(
        commands,
        kit,
        name(kind).text(lang),
        kit.m.text,
        tokens::GOLD,
    );
    commands
        .entity(title_label)
        .insert(crate::hud::tf_bold(kit.fonts, kit.m.text));
    commands.entity(title).add_child(title_label);
    label(
        commands,
        title,
        kit,
        Phrase::ChallengeTierPreview.text(lang),
        tokens::MUTED,
    );
    let goal = match kind {
        BadgeKind::Victories => Phrase::EchoesEarnVictories,
        BadgeKind::Ascents => Phrase::EchoesEarnAscents,
        BadgeKind::Unbroken => Phrase::EchoesEarnUnbroken,
    };
    widgets::paragraph(commands, surface, kit, goal.text(lang), tokens::INK);
    let tier_cols = if kit.m.frame == crate::shellkit::Frame::Phone {
        2
    } else {
        5
    };
    let gallery = row(commands, surface, kit);
    commands
        .entity(gallery)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.display = Display::Grid;
            n.grid_template_columns = vec![RepeatedGridTrack::flex(tier_cols, 1.0)];
            n.align_items = AlignItems::Stretch;
        });
    let count = ui.collection.progress.map(|p| match kind {
        BadgeKind::Victories => p.victories,
        BadgeKind::Ascents => p.clears,
        BadgeKind::Unbroken => p.flawless,
    });
    for (tier_value, target) in TIERS.into_iter().zip(kind.thresholds()) {
        let earned = count.is_some_and(|count| count >= target);
        let cell = cell(commands, gallery, kit, 148.0, earned);
        medal(commands, cell, kit, kind, Some(tier_value), 88.0);
        centred(
            commands,
            cell,
            kit,
            tier(Some(tier_value)).text(lang),
            if earned { tokens::INK } else { tokens::MUTED },
        );
        let caption = if earned {
            Phrase::ChallengeTierEarned
        } else {
            Phrase::ChallengeTierGoal
        };
        centred(
            commands,
            cell,
            kit,
            &caption.fill(lang, &[&target.to_string()]),
            if earned {
                tokens::ACCENT
            } else {
                tokens::MUTED
            },
        );
    }
}

fn cell(commands: &mut Commands, root: Entity, kit: Kit, basis: f32, highlighted: bool) -> Entity {
    let cell = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: kit.m.px(basis),
                min_width: px(0),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(6.0),
                padding: UiRect::all(kit.m.px(12.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(10.0)),
                ..default()
            },
            BackgroundColor(if highlighted {
                tokens::SELECTED
            } else {
                tokens::CONTROL.with_alpha(0.55)
            }),
            BorderColor::all(if highlighted {
                tokens::GOLD.with_alpha(0.55)
            } else {
                tokens::BORDER
            }),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(cell);
    cell
}

fn medal(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    kind: BadgeKind,
    tier: Option<Tier>,
    size: f32,
) {
    let medal = commands
        .spawn((
            crate::insignia::Insignia {
                kind: crate::insignia::Motif::Echoes(kind),
                tier,
            },
            Node {
                width: kit.m.px(size),
                height: kit.m.px(size),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(medal);
}

fn centred(commands: &mut Commands, root: Entity, kit: Kit, text: &str, color: Color) {
    let text = commands
        .spawn((
            Text::new(text),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(color),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(text);
}

fn meter(commands: &mut Commands, root: Entity, kit: Kit, badge: Badge) {
    // Convert only a bounded ratio; full u64 totals remain exact in the text.
    let share = badge.next.map_or(1.0, |next| {
        badge.count.min(next) as f64 / next.max(1) as f64
    });
    let track = commands
        .spawn((
            Node {
                width: percent(88),
                height: kit.m.px(6.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(4.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::OPAQUE.with_alpha(0.75)),
            BorderColor::all(tokens::BORDER.with_alpha(0.45)),
            Pickable::IGNORE,
        ))
        .id();
    let fill = commands
        .spawn((
            Node {
                width: percent((share * 100.0) as f32),
                height: percent(100),
                border_radius: BorderRadius::all(kit.m.px(4.0)),
                ..default()
            },
            BackgroundColor(if badge.next.is_none() {
                tokens::GOLD
            } else {
                tokens::ACCENT
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(fill);
    commands.entity(root).add_child(track);
}

fn name(kind: BadgeKind) -> Phrase {
    match kind {
        BadgeKind::Victories => Phrase::EchoesBadgeVictories,
        BadgeKind::Ascents => Phrase::EchoesBadgeAscents,
        BadgeKind::Unbroken => Phrase::EchoesBadgeUnbroken,
    }
}

fn tier(tier: Option<Tier>) -> Phrase {
    match tier {
        None => Phrase::ChallengeNotEarned,
        Some(Tier::Bronze) => Phrase::ChallengeBronze,
        Some(Tier::Silver) => Phrase::ChallengeSilver,
        Some(Tier::Gold) => Phrase::ChallengeGold,
        Some(Tier::Platinum) => Phrase::ChallengePlatinum,
        Some(Tier::Obsidian) => Phrase::ChallengeObsidian,
    }
}
