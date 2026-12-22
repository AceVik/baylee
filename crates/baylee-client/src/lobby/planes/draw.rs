//! A public sample battlefield beside the plane. No hidden deck preview.
use super::super::{List, Scrollable, Scrolled, parts, press::Press as LobbyPress};
use super::{Practice, Press};
use crate::{
    challenge_art::Scene,
    hud::glyph,
    shellkit::{
        Frame,
        controls::{self, Kit, Live, Weight},
        glass, px_fixed, tokens,
    },
};
use baylee_cards::planechase::{Action, Creature, Face, Pending, Plane, Table};
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;

pub(in crate::lobby) fn entry(c: &mut Commands, parent: Entity, kit: Kit) {
    button(
        c,
        parent,
        kit,
        Phrase::PlanePractice.text(kit.lang()),
        Weight::Secondary,
        Press::Open,
    );
}

fn button(c: &mut Commands, parent: Entity, kit: Kit, text: &str, weight: Weight, press: Press) {
    let b = controls::button(
        c,
        kit,
        text,
        weight,
        Live::Yes,
        None,
        LobbyPress::Planes(press),
    );
    c.entity(parent).add_child(b);
}

fn row(c: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let r = parts::row(c, kit, true);
    c.entity(r)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    c.entity(parent).add_child(r);
    r
}

fn label(c: &mut Commands, parent: Entity, kit: Kit, text: &str, size: f32, color: Color) {
    let l = parts::line(c, kit, text, size, color);
    c.entity(parent).add_child(l);
}

fn panel(c: &mut Commands, parent: Entity, kit: Kit, width: Val, edge: Color) -> Entity {
    let group = c
        .spawn((
            Node {
                width,
                min_width: px(0),
                flex_grow: 1.,
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(kit.m.pad)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            BorderColor::all(edge),
            BackgroundColor(tokens::CONTROL),
        ))
        .id();
    c.entity(parent).add_child(group);
    group
}

pub(in crate::lobby) fn draw(
    c: &mut Commands,
    parent: Entity,
    practice: &Practice,
    kit: Kit,
    scroll: &Scrolled,
    parent_scrolls: bool,
) {
    let t = &practice.table;
    let lang = kit.lang();
    let wide = matches!(kit.m.frame, Frame::Wide | Frame::Vast);
    let desk = c
        .spawn((
            Node {
                width: percent(100),
                min_height: px(0),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(kit.m.body)),
                row_gap: px_fixed(kit.m.gap),
                overflow: if parent_scrolls {
                    Overflow::visible()
                } else {
                    Overflow::scroll_y()
                },
                ..default()
            },
            glass::pane(glass::Density::Reading),
        ))
        .id();
    if !parent_scrolls {
        c.entity(desk).insert((
            Scrollable(List::Planes),
            ScrollPosition(Vec2::new(0., scroll.get(List::Planes))),
        ));
    }
    c.entity(parent).add_child(desk);
    heading(c, desk, kit, t);
    let board = c
        .spawn(Node {
            flex_direction: if wide {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            flex_shrink: 0.,
            row_gap: px_fixed(kit.m.gap),
            column_gap: px_fixed(kit.m.gap),
            ..default()
        })
        .id();
    c.entity(desk).add_child(board);
    let info = panel(
        c,
        board,
        kit,
        if wide { percent(38) } else { percent(100) },
        tokens::GOLD,
    );
    plane(c, info, kit, t.plane());
    let field = c
        .spawn(Node {
            flex_grow: 1.,
            min_width: px(0),
            flex_direction: FlexDirection::Column,
            row_gap: px_fixed(kit.m.gap),
            ..default()
        })
        .id();
    c.entity(board).add_child(field);
    for seat in 0..Creature::ROWS.len() {
        seat_row(c, field, kit, t, seat);
    }
    controls_area(c, field, kit, t);
    label(
        c,
        desk,
        kit,
        Phrase::PlaneIntro.text(lang),
        kit.m.small,
        tokens::MUTED,
    );
}

fn heading(c: &mut Commands, desk: Entity, kit: Kit, t: &Table) {
    let lang = kit.lang();
    let top = row(c, desk, kit);
    button(
        c,
        top,
        kit,
        Phrase::DraftBack.text(lang),
        Weight::Ghost,
        Press::Back,
    );
    label(
        c,
        top,
        kit,
        Phrase::PlanePractice.text(lang),
        kit.m.head,
        tokens::INK,
    );
    let spacer = parts::grow(c);
    c.entity(top).add_child(spacer);
    let turn = Phrase::ChallengeFactTurn.fill(lang, &[&t.turn().to_string()]);
    label(c, top, kit, &turn, kit.m.text, tokens::GOLD);
    button(
        c,
        top,
        kit,
        Phrase::ImportReset.text(lang),
        Weight::Ghost,
        Press::Reset,
    );
}

fn plane(c: &mut Commands, parent: Entity, kit: Kit, p: Plane) {
    let (scene, world, rules) = match p {
        Plane::Krosa => (Scene::Day, "Dominaria", Phrase::PlaneKrosa),
        Plane::Hippodrome => (Scene::Ranked, "Segovia", Phrase::PlaneHippo),
        Plane::Panopticon => (Scene::Night, "Mirrodin", Phrase::PlanePan),
    };
    let height = if matches!(kit.m.frame, Frame::Compact | Frame::Phone) {
        92.
    } else {
        170.
    };
    let art = c
        .spawn((
            scene,
            Node {
                width: percent(100),
                height: kit.m.px(height),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = parts::marked_line(c, kit, glyph::COMPASS, p.name(), kit.m.h1, tokens::GOLD);
    let origin = parts::caption(c, kit, world);
    c.entity(parent).add_children(&[art, origin, name]);
    label(
        c,
        parent,
        kit,
        rules.text(kit.lang()),
        kit.m.text,
        tokens::INK,
    );
    label(
        c,
        parent,
        kit,
        Phrase::PlaneDice.text(kit.lang()),
        kit.m.small,
        tokens::MUTED,
    );
}

fn seat_row(c: &mut Commands, parent: Entity, kit: Kit, t: &Table, seat: usize) {
    let lang = kit.lang();
    let active = t.active() == seat;
    let block = panel(
        c,
        parent,
        kit,
        percent(100),
        if active { tokens::GOLD } else { tokens::BORDER },
    );
    let head = row(c, block, kit);
    let name = Phrase::SeatNumbered.fill(lang, &[&(seat + 1).to_string()]);
    label(c, head, kit, &name, kit.m.text, tokens::INK);
    if active {
        let tag = parts::badge(c, kit, Phrase::PlateTurn.text(lang), tokens::GOLD);
        c.entity(head).add_child(tag);
        let mana = format!("{} {}", Phrase::ManaPool.text(lang), t.mana());
        label(c, head, kit, &mana, kit.m.text, tokens::ACCENT);
    }
    let hand = Phrase::PlateHand.fill(lang, &[&t.hands()[seat].to_string()]);
    label(c, head, kit, &hand, kit.m.small, tokens::MUTED);
    let creatures = row(c, block, kit);
    for (index, target) in Creature::ROWS[seat].into_iter().enumerate() {
        let id = format!("{}{}", ["A", "B"][seat], index + 1);
        let Some((p, toughness)) = t.stats(target) else {
            label(
                c,
                creatures,
                kit,
                &format!("{id} · {}", Phrase::PlaneGone.text(lang)),
                kit.m.small,
                tokens::MUTED,
            );
            continue;
        };
        let text = format!("{id}   {p}/{toughness}");
        let choice = Action::Choose(target);
        if t.allows(choice) {
            button(
                c,
                creatures,
                kit,
                &text,
                Weight::Secondary,
                Press::Act(choice),
            );
        } else {
            let chosen = t.pending() == Some(Pending::Destroy(target));
            let ink = if chosen { tokens::GOLD } else { tokens::INK };
            let tile = c
                .spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: percent(44),
                        min_width: kit.m.px(140.),
                        padding: UiRect::all(px_fixed(kit.m.gap)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: px_fixed(kit.m.gap),
                        ..default()
                    },
                    BorderColor::all(if chosen { tokens::GOLD } else { tokens::BORDER }),
                    BackgroundColor(tokens::OPAQUE),
                    Pickable::IGNORE,
                ))
                .id();
            let base = target.size();
            let base_label = if (p, toughness) == (base, base) {
                id
            } else {
                format!("{id}  {base}/{base}")
            };
            let mark = parts::marked_line(
                c,
                kit,
                glyph::CREATURE,
                &base_label,
                kit.m.small,
                tokens::MUTED,
            );
            c.entity(tile).add_child(mark);
            if (p, toughness) != (base, base) {
                let arrow = c
                    .spawn((
                        Text::new(glyph::ARROW_RIGHT.to_string()),
                        crate::hud::icon_tf(kit.fonts, kit.m.small),
                        TextColor(tokens::MUTED),
                        Pickable::IGNORE,
                    ))
                    .id();
                c.entity(tile).add_child(arrow);
            }
            label(c, tile, kit, &format!("{p}/{toughness}"), kit.m.head, ink);
            c.entity(creatures).add_child(tile);
        }
    }
}

fn result_badge(c: &mut Commands, kit: Kit, face: Face) -> Entity {
    let lang = kit.lang();
    match face {
        Face::Walk => parts::badge_with(
            c,
            kit,
            glyph::COMPASS,
            Phrase::PlaneWalk.text(lang),
            tokens::GOLD,
        ),
        Face::Chaos => parts::badge_with(
            c,
            kit,
            glyph::ENERGY,
            Phrase::PlaneChaos.text(lang),
            tokens::ACCENT,
        ),
        Face::Blank => parts::badge(c, kit, Phrase::PlaneBlank.text(lang), tokens::MUTED),
    }
}

fn controls_area(c: &mut Commands, parent: Entity, kit: Kit, t: &Table) {
    let lang = kit.lang();
    let bar = row(c, parent, kit);
    if let Some(face) = t.last() {
        let tag = result_badge(c, kit, face);
        c.entity(bar).add_child(tag);
    }
    if let Some(pending) = t.pending() {
        let prompt = match pending {
            Pending::Walk => Phrase::PlaneWalk,
            Pending::Mana => Phrase::PlaneGrant,
            Pending::Target => Phrase::PlaneChoose,
            Pending::Draw => Phrase::PlaneDraw,
            Pending::Destroy(target) if t.stats(target).is_some_and(|(p, _)| p > 0) => {
                Phrase::PlaneSafe
            }
            Pending::Destroy(_) => Phrase::PlaneDestroy,
        };
        if pending != Pending::Walk || t.last().is_none() {
            label(c, bar, kit, prompt.text(lang), kit.m.text, tokens::GOLD);
        }
        if t.allows(Action::Resolve) {
            button(
                c,
                bar,
                kit,
                Phrase::DraftConfirm.text(lang),
                Weight::Primary,
                Press::Act(Action::Resolve),
            );
        }
        if t.allows(Action::Decline) && !matches!(prompt, Phrase::PlaneSafe) {
            button(
                c,
                bar,
                kit,
                Phrase::PlaceDecline.text(lang),
                Weight::Secondary,
                Press::Act(Action::Decline),
            );
        }
        return;
    }
    if t.allows(Action::Roll) {
        let cost = format!("{} · {}", Phrase::PlaneRoll.text(lang), t.cost());
        button(
            c,
            bar,
            kit,
            &cost,
            Weight::Primary,
            Press::Act(Action::Roll),
        );
    } else {
        label(
            c,
            bar,
            kit,
            Phrase::PlaneLow.text(lang),
            kit.m.small,
            tokens::MUTED,
        );
    }
    button(
        c,
        bar,
        kit,
        Phrase::PlaneNext.text(lang),
        Weight::Secondary,
        Press::Act(Action::NextTurn),
    );
    let demo = row(c, parent, kit);
    label(
        c,
        demo,
        kit,
        Phrase::PlaneTest.text(lang),
        kit.m.small,
        tokens::MUTED,
    );
    for (phrase, action) in [
        (Phrase::PlaneChaos, Action::TryChaos),
        (Phrase::PlaneWalk, Action::TryWalk),
    ] {
        button(
            c,
            demo,
            kit,
            phrase.text(lang),
            Weight::Ghost,
            Press::Act(action),
        );
    }
}
