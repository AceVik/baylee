//! A zone summary, and the two physical printings when a change has two
//! distinct card images. Count and note changes retain one full thumbnail.
use super::{
    Change, Delta, HoverCard, Kit, Lang, LobbyState, PrintChoice, hover_of, parts, tokens,
};
use crate::lobby::thumbnails;
use bevy::prelude::*;

/// Separate counts and finish/printing changes: they have different units,
/// so the widths of the two bars compare added and removed copies only.
pub(super) fn heading(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    title: &str,
    delta: Delta,
    lang: Lang,
) {
    let head = parts::row(c, kit, true);
    let label = parts::caption(c, kit, title);
    c.entity(head).add_child(label);
    for (count, sign, color) in [
        (delta.removed, "−", tokens::DANGER),
        (delta.added, "+", tokens::GAIN),
    ] {
        if count > 0 {
            let chip = parts::badge(c, kit, &format!("{sign}{count}"), color);
            c.entity(head).add_child(chip);
        }
    }
    if delta.printing > 0 || delta.finish > 0 || delta.language > 0 || delta.note > 0 {
        let changes = super::delta_line(
            &Delta {
                added: 0,
                removed: 0,
                ..delta
            },
            lang,
        );
        let chip = parts::badge(c, kit, &changes, tokens::ACCENT);
        c.entity(head).add_child(chip);
    }
    c.entity(parent).add_child(head);
    if delta.added == 0 && delta.removed == 0 {
        return;
    }
    let bar = c
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(4.0),
                column_gap: kit.m.px(3.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (copies, color) in [(delta.removed, tokens::DANGER), (delta.added, tokens::GAIN)] {
        if copies == 0 {
            continue;
        }
        let piece = c
            .spawn((
                Node {
                    flex_grow: f32::from(u16::try_from(copies).unwrap_or(u16::MAX)),
                    flex_basis: px(0),
                    border_radius: BorderRadius::all(kit.m.px(2.0)),
                    ..default()
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(bar).add_child(piece);
    }
    c.entity(parent).add_child(bar);
}

fn earlier(change: &Change) -> Option<PrintChoice> {
    match change {
        Change::Printing { from, .. } => Some(from.clone()),
        Change::Finish { from, print, .. } => Some(PrintChoice {
            finish: Some(*from),
            ..print.clone()
        }),
        _ => None,
    }
}

pub(super) fn before(
    c: &mut Commands,
    row: Entity,
    kit: Kit,
    state: &LobbyState,
    change: &Change,
    target: &HoverCard,
) {
    let Some(source) = earlier(change) else {
        return;
    };
    let old = hover_of(state, change.name(), &source);
    if old.url.is_none() || (old.url == target.url && old.finish == target.finish) {
        return;
    }
    let thumb = thumbnails::spawn(c, &old);
    c.entity(thumb).insert((Pickable::default(), old));
    let arrow = c
        .spawn((
            Text::new(crate::hud::glyph::ARROW_RIGHT.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.82),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(row).add_children(&[thumb, arrow]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::preset::Finish;
    #[test]
    fn a_foil_change_previews_both_finishes_even_before_opening_the_editor() {
        let state = LobbyState::default();
        let print = PrintChoice {
            finish: Some(Finish::Foil),
            ..default()
        };
        let change = Change::Finish {
            name: "Grizzly Bears".to_owned(),
            count: 1,
            from: Finish::Normal,
            to: Finish::Foil,
            print,
        };
        let old = hover_of(&state, change.name(), &earlier(&change).unwrap());
        let new = hover_of(&state, change.name(), change.print());
        assert!(old.url.is_some());
        assert_ne!(old.finish, new.finish);
    }
}
