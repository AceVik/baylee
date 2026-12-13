//! Focus-only links share the combat mesh pool and the reduced-motion clock.
//! No target is inferred from card text or retained across view changes.
use super::{Duel, Line, LineEnd, LineKind};
use crate::hud::stack::StackEntryAnchor;
use baylee_client_core::board::{StackKind, StackTarget};
use baylee_view::PlayerView;
use bevy::prelude::*;

pub(super) type StackRows<'w, 's> = Query<
    'w,
    's,
    (
        &'static StackEntryAnchor,
        &'static ComputedNode,
        &'static bevy::ui::UiGlobalTransform,
        &'static InheritedVisibility,
        Option<&'static bevy::ui::CalculatedClip>,
    ),
>;

/// UI transforms are physical, the camera lens takes logical window pixels.
/// A row scrolled off screen cannot anchor a line at an unrelated card.
pub(super) fn row_point(
    rows: &StackRows,
    id: baylee_core::ids::ObjectId,
    window: &Window,
) -> Option<Vec2> {
    let (_, node, transform, _, clip) = rows
        .iter()
        .find(|(card, _, _, visible, _)| card.0 == id && visible.get())?;
    let point = transform.translation;
    if node.size().min_element() <= 0.
        || clip
            .and_then(crate::shellkit::clip_bounds)
            .is_some_and(|c| !c.contains(point))
    {
        return None;
    }
    // The card panel is above the 3D arrows. Anchor at its near edge
    // instead of burying the tip underneath the row's artwork.
    Some(
        (point - Vec2::X * (node.size().x * 0.5 + 12.0 * window.scale_factor()))
            / window.scale_factor(),
    )
}

const LIMIT: usize = 16;

fn target_end(target: &StackTarget) -> Option<LineEnd> {
    target
        .object()
        .map(LineEnd::Object)
        .or_else(|| target.player().map(LineEnd::Seat))
}

pub(super) fn append(duel: &Duel, view: &PlayerView, lines: &mut Vec<Line>) {
    if duel.game_menu || duel.hovered_log.is_some() || duel.ending().is_some() {
        return;
    }
    let Some(focus) = duel
        .hovered
        .or(duel.stack_selected)
        .or_else(|| view.stack.last().map(|item| item.id))
    else {
        return;
    };
    let start = lines.len();
    let drawn = |id| {
        duel.board
            .as_ref()
            .map_or(id, |board| board.drawn_object(id))
    };
    // Both ends can be inspected. Never expand a group by changing the
    // board model or interfere with the committed combat declarations.
    for object in &view.battlefield {
        if let Some(host) = object.attached_to
            && (object.id == focus || host == focus)
            && lines.len() - start < LIMIT
        {
            lines.push(Line {
                from: object.id,
                to: LineEnd::Object(host),
                kind: LineKind::Attachment,
                standing: true,
            });
        }
    }
    let Some(board) = duel.board.as_ref() else {
        return;
    };
    let stack_focus = board.stack.iter().any(|entry| entry.id == focus);
    for item in &board.stack {
        if lines.len() - start >= LIMIT {
            break;
        }
        if stack_focus && item.id != focus {
            continue;
        }
        let source = match item.kind {
            StackKind::Ability { source, .. }
                if view.battlefield.iter().any(|o| o.id == source) =>
            {
                Some(drawn(source))
            }
            _ => None,
        };
        if item.id != focus
            && source != Some(focus)
            && !item
                .targets
                .iter()
                .filter_map(StackTarget::object)
                .any(|id| drawn(id) == focus)
        {
            continue;
        }
        // The middle vertex is always this *instance* of the ability.
        // Two triggers from one permanent can point at different targets.
        let from = item.id;
        if let Some(source) = source
            && source != from
        {
            lines.push(Line {
                from: source,
                to: LineEnd::Object(from),
                kind: LineKind::Source,
                standing: true,
            });
        }
        for end in item.targets.iter().filter_map(target_end) {
            if lines.len() - start >= LIMIT {
                break;
            }
            let to = match end {
                LineEnd::Object(id) => LineEnd::Object(drawn(id)),
                seat @ LineEnd::Seat(_) => seat,
            };
            let line = Line {
                from,
                to,
                kind: LineKind::Target,
                standing: true,
            };
            if to != LineEnd::Object(from) && !lines[start..].contains(&line) {
                lines.push(line);
            }
        }
        if stack_focus {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::test_support::{ViewBuilder, target, token};

    #[test]
    fn stack_links_run_through_the_ability_and_survive_a_missing_source() {
        let source = token(1, 0, "Source", 1, 1);
        let bear = token(2, 1, "Bear", 2, 2);
        let mut trigger = token(3, 0, "Trigger", 0, 0);
        let (origin, effect, aim) = (source.id, trigger.id, bear.id);
        trigger.stack_item = Some(baylee_view::StackItem::Ability {
            source: origin,
            ability: None,
            text: None,
            rules: None,
            token: None,
        });
        trigger.targets = vec![target(aim)];
        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, vec![source])
            .with_battlefield(1, vec![bear])
            .with_stack(vec![trigger])
            .build();
        let mut duel = Duel {
            view: Some(view.clone()),
            statics: Some(baylee_client_core::test_support::statics(2)),
            ..default()
        };
        crate::rebuild_board(&mut duel);
        for focus in [None, Some(origin), Some(aim), Some(effect)] {
            duel.hovered = focus;
            let mut lines = Vec::new();
            append(&duel, &view, &mut lines);
            assert_eq!(lines.len(), 2);
            assert_eq!(lines[0].kind, LineKind::Source);
            assert_eq!(lines[0].points_from(), LineEnd::Object(origin));
            assert_eq!(lines[0].points_at(), LineEnd::Object(effect));
            assert_eq!(lines[1].points_from(), LineEnd::Object(effect));
            assert_eq!(lines[1].points_at(), LineEnd::Object(aim));
        }
        view.battlefield.retain(|card| card.id != origin);
        let mut lines = Vec::new();
        append(&duel, &view, &mut lines);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].kind, LineKind::Target);
    }

    #[test]
    fn only_a_current_target_can_link_to_the_new_occupant() {
        let bear = token(1, 0, "Bear", 2, 2);
        let mut entry = StackTarget {
            what: target(bear.id),
            is_current: false,
            name: None,
            art: None,
            share: None,
        };
        assert_eq!(target_end(&entry), None);
        entry.is_current = true;
        assert_eq!(target_end(&entry), Some(LineEnd::Object(bear.id)));
    }

    #[test]
    fn an_attachment_is_inspectable_at_either_end_and_quiet_when_unfocused() {
        let bear = token(1, 0, "Bear", 2, 2);
        let mut aura = token(2, 1, "Aura", 0, 0);
        aura.attached_to = Some(bear.id);
        let (source, host) = (aura.id, bear.id);
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![bear])
            .with_battlefield(1, vec![aura])
            .build();
        let mut duel = Duel::default();
        for focus in [Some(host), Some(source), None] {
            duel.hovered = focus;
            let mut out = Vec::new();
            append(&duel, &view, &mut out);
            if focus.is_none() {
                assert!(out.is_empty());
            } else {
                assert_eq!(out.len(), 1);
                assert_eq!(out[0].points_from(), LineEnd::Object(source));
                assert_eq!(out[0].points_at(), LineEnd::Object(host));
            }
        }
    }
}
