//! Delivery feedback belongs to the report. An answer arriving after Esc
//! also has a short, non-interactive notification outside the sheet.
use super::{
    DeskPress, Kit, Live, REPORT, ReportDesk, Stop, Weight, controls, px_fixed, tokens, words,
};
use crate::hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold};
use crate::settings::ClientSettings;
use baylee_client_core::{
    bugreport::Status,
    i18n::{Lang, Phrase},
};
use bevy::prelude::*;

pub(super) fn wrap(commands: &mut Commands, text: Entity) {
    commands
        .entity(text)
        .insert(TextLayout::linebreak(
            bevy::text::LineBreak::WordOrCharacter,
        ))
        .entry::<Node>()
        .and_modify(|mut n| {
            n.min_width = px(0.);
            n.max_width = percent(100);
        });
}

fn row(kit: Kit) -> Node {
    Node {
        width: percent(100),
        column_gap: kit.m.px(9.),
        align_items: AlignItems::Center,
        flex_shrink: 0.,
        ..default()
    }
}

pub(super) fn section(commands: &mut Commands, kit: Kit, glyph: char, title: Phrase) -> Entity {
    let mark = words(
        commands,
        icon_tf(kit.fonts, kit.m.small),
        glyph.to_string(),
        tokens::ACCENT,
    );
    let label = words(
        commands,
        tf_bold(kit.fonts, kit.m.small),
        title.text(kit.lang()),
        tokens::INK,
    );
    let line = commands
        .spawn((
            Node {
                height: px_fixed(1.),
                flex_grow: 1.,
                ..default()
            },
            BackgroundColor(tokens::BORDER.with_alpha(0.5)),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((row(kit), Pickable::IGNORE))
        .add_children(&[mark, label, line])
        .id()
}

pub(super) fn preparing(commands: &mut Commands, kit: Kit) -> Entity {
    let dots = crate::card_loading::spinner(commands, kit.m.small);
    let label = words(
        commands,
        tf(kit.fonts, kit.m.small),
        Phrase::ReportPreparing.text(kit.lang()),
        tokens::ACCENT,
    );
    commands
        .spawn((row(kit), Pickable::IGNORE))
        .add_children(&[dots, label])
        .id()
}

/// Bound the excerpt independently of the payload. This page must still
/// leave the destination, confirmation and attachment warnings in reach.
pub(super) fn summary(commands: &mut Commands, kit: Kit, desk: &ReportDesk) -> Entity {
    let mut chars = desk.form.text.text().trim().chars();
    let mut excerpt: String = chars
        .by_ref()
        .take(240)
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .collect();
    if chars.next().is_some() {
        excerpt.push('…');
    }
    let heading = section(commands, kit, glyph::TAG, desk.form.kind.phrase());
    let preview = words(commands, tf(kit.fonts, kit.m.text), excerpt, tokens::INK);
    wrap(commands, preview);
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(6.),
                flex_shrink: 0.,
                padding: UiRect::all(kit.m.px(12.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.65)),
            Pickable::IGNORE,
        ))
        .add_children(&[heading, preview])
        .id()
}

pub(super) fn included(commands: &mut Commands, kit: Kit, said: &str, colour: Color) -> Entity {
    let (mark, tint) = if colour == tokens::INK {
        (glyph::CHECK, tokens::ACCENT)
    } else {
        (glyph::INFO, colour)
    };
    let icon = words(
        commands,
        icon_tf(kit.fonts, kit.m.small),
        mark.to_string(),
        tint,
    );
    let line = words(commands, tf(kit.fonts, kit.m.text), said, colour);
    wrap(commands, line);
    commands.entity(line).entry::<Node>().and_modify(|mut n| {
        // Text measures down to its longest word in a flex row. Allocate
        // the space after the icon before laying out the checklist.
        n.flex_basis = px(0.);
        n.flex_grow = 1.;
        n.flex_shrink = 1.;
    });
    commands
        .spawn((row(kit), Pickable::IGNORE))
        .add_children(&[icon, line])
        .id()
}

fn notice(commands: &mut Commands, kit: Kit, status: &Status) -> Entity {
    let (colour, icon, title) = match status {
        Status::Sent(_) => (palette::HEAL, glyph::CHECK, Phrase::ReportDelivered),
        Status::Sending => (tokens::ACCENT, glyph::SEND, Phrase::ReportSending),
        _ => (tokens::DANGER, glyph::INFO, Phrase::ReportDeliveryFailed),
    };
    let mark = if *status == Status::Sending {
        crate::card_loading::spinner(commands, kit.m.text)
    } else {
        words(
            commands,
            icon_tf(kit.fonts, kit.m.text),
            icon.to_string(),
            colour,
        )
    };
    let disc = commands
        .spawn((
            Node {
                width: kit.m.px(34.),
                height: kit.m.px(34.),
                flex_shrink: 0.,
                border_radius: BorderRadius::MAX,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            BackgroundColor(colour.with_alpha(0.14)),
        ))
        .add_child(mark)
        .id();
    let title = words(
        commands,
        tf_bold(kit.fonts, kit.m.text),
        title.text(kit.lang()),
        colour,
    );
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                min_width: px(0.),
                row_gap: kit.m.px(3.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(title)
        .id();
    if *status != Status::Sending
        && let Some(message) = status.text(kit.lang())
    {
        let detail = words(commands, tf(kit.fonts, kit.m.small), message, tokens::INK);
        wrap(commands, detail);
        commands.entity(column).add_child(detail);
    }
    if matches!(status, Status::Failed(_) | Status::Blocked(_)) {
        let draft = words(
            commands,
            tf(kit.fonts, kit.m.small),
            Phrase::ReportSavedDraft.text(kit.lang()),
            tokens::MUTED,
        );
        commands.entity(column).add_child(draft);
    }
    let card = commands
        .spawn((
            super::ReportAnchor::Delivery,
            Node {
                padding: UiRect::axes(kit.m.px(12.), kit.m.px(9.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..row(kit)
            },
            Pickable::IGNORE,
            BackgroundColor(colour.with_alpha(0.08)),
            BorderColor::all(colour.with_alpha(0.36)),
        ))
        .add_children(&[disc, column])
        .id();
    if matches!(status, Status::Sent(_)) {
        let label = Phrase::ReportCopyId.text(kit.lang());
        let copy = controls::button_compact(
            commands,
            kit,
            Some(glyph::COPY),
            if kit.m.touch() { "" } else { label },
            Weight::Secondary,
            Live::Yes,
            (DeskPress::CopyId, Stop::new(REPORT.name, "copy-id")),
        );
        controls::attach_tooltip(commands, copy, kit, label);
        commands.entity(card).add_child(copy);
    }
    card
}

pub(super) fn banners(commands: &mut Commands, desk: &ReportDesk, kit: Kit) -> Vec<Entity> {
    let mut lines = Vec::new();
    if desk.form.status != Status::Editing {
        lines.push(notice(commands, kit, &desk.form.status));
    }
    let mut detail = |phrase: Phrase, ink| {
        lines.push(words(
            commands,
            tf(kit.fonts, kit.m.small),
            phrase.text(kit.lang()),
            ink,
        ));
    };
    if matches!(desk.form.status, Status::Sending | Status::Sent(_)) {
        if desk.form.trimmed.screenshot || desk.form.trimmed.log_lines.is_some() {
            detail(Phrase::ReportTrimmed, tokens::GOLD);
        }
        if desk.form.trimmed.record {
            detail(Phrase::ReportRecordLeftOut, tokens::GOLD);
        }
    }
    match desk.copied {
        Some(true) => detail(Phrase::ExportCopied, palette::HEAL),
        Some(false) => detail(Phrase::ReportCopyFailed, tokens::DANGER),
        None => {}
    }
    lines
}

/// Never show diagnostic text, IDs, player input or gateway replies over a game.
#[derive(Component)]
pub(in crate::report) struct BackgroundNotice;

#[derive(Default)]
pub(in crate::report) struct NoticeTimer {
    seen: bool,
    elapsed: f32,
}

#[allow(clippy::too_many_arguments)]
pub(in crate::report) fn background_notice(
    mut commands: Commands,
    desk: Res<ReportDesk>,
    settings: Res<ClientSettings>,
    fonts: Option<Res<UiFonts>>,
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut timer: Local<NoticeTimer>,
    mut notices: Query<(Entity, &mut UiTransform), With<BackgroundNotice>>,
) {
    let active = desk.background_answer && !desk.open && !desk.asking;
    if !active || timer.elapsed >= 5. {
        for (entity, _) in &notices {
            commands.entity(entity).try_despawn();
        }
        if !active && timer.seen {
            *timer = NoticeTimer::default();
        }
        return;
    }
    if !timer.seen
        && let Some(fonts) = fonts
    {
        timer.seen = true;
        let (icon, title, tint) = if matches!(desk.form.status, Status::Sent(_)) {
            (glyph::CHECK, Phrase::ReportDelivered, palette::HEAL)
        } else {
            (glyph::INFO, Phrase::ReportDeliveryFailed, tokens::DANGER)
        };
        let mark = words(&mut commands, icon_tf(&fonts, 16.), icon.to_string(), tint);
        let message = words(
            &mut commands,
            tf_bold(&fonts, 17.),
            title.text(Lang::of(&settings.lang)),
            tokens::INK,
        );
        let pill = commands
            .spawn((
                Node {
                    column_gap: px(10.),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1.)),
                    padding: UiRect::axes(px(18.), px(11.)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(tokens::OPAQUE),
                BorderColor::all(tint.with_alpha(0.7)),
                crate::shellkit::surfaces::elevation_control(),
                Pickable::IGNORE,
            ))
            .add_children(&[mark, message])
            .id();
        commands
            .spawn((
                BackgroundNotice,
                GlobalZIndex(999),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(9),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .add_child(pill);
    }
    timer.elapsed += time.as_deref().map_or(0., Time::delta_secs);
    if !prefs.is_some_and(|p| p.all().reduce_motion) {
        let t = (timer.elapsed.min(5. - timer.elapsed) / 0.23).clamp(0., 1.);
        for (_, mut pose) in &mut notices {
            pose.set_if_neq(UiTransform::from_translation(Val2::px(
                0.,
                -12. * (1. - t).powi(3),
            )));
        }
    }
}
