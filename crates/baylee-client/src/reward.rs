//! One reward presentation for game results, account awards and the collection.
//! The caller owns navigation. The dialog only receives an authenticated item
//! and the matching in-memory picture from the current account.
use crate::{
    hud::motion,
    lobby::advent::Book,
    shellkit::{
        Frame,
        controls::{self, Kit, Live, Weight},
        px_fixed,
        surfaces::{self, SheetHeader, SheetWidth},
        tokens,
    },
};
use baylee_account::advent::{Finish, Id, Kind, collection::Item};
use baylee_client_core::Phrase;
use bevy::prelude::*;

pub(crate) mod crest;
mod details;
#[cfg(test)]
mod tests;

/// Open an account award by ID in the lobby, even outside the calendar
/// season. Inventory membership is checked before any artwork is requested.
#[derive(Message)]
pub(crate) struct ShowReward(pub Id);

/// Shared by the duel's result, the inventory and the appearance picker.
pub(crate) fn install(app: &mut App) {
    crest::install(app);
    app.add_systems(PostUpdate, reveal.before(bevy::ui::UiSystems::Prepare));
}

/// Keep the action bar out of the scrollable band, especially on phones.
#[derive(Clone, Copy)]
pub(crate) struct Dialog {
    pub root: Entity,
    pub sheet: Entity,
    pub body: Entity,
    pub foot: Entity,
}

pub(crate) fn dialog(
    c: &mut Commands,
    kit: Kit,
    header: SheetHeader<'_, impl Bundle>,
    z: i32,
    scroller: impl Bundle,
) -> Dialog {
    dialog_with_height(c, kit, header, z, scroller, None)
}

pub(crate) fn dialog_with_height(
    c: &mut Commands,
    kit: Kit,
    header: SheetHeader<'_, impl Bundle>,
    z: i32,
    scroller: impl Bundle,
    height: Option<f32>,
) -> Dialog {
    let body = c
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            flex_shrink: 0.,
            row_gap: kit.m.px(8.),
            ..default()
        })
        .id();
    let foot = c
        .spawn(Node {
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            column_gap: kit.m.px(if kit.m.frame == Frame::Phone { 4. } else { 10. }),
            row_gap: kit.m.px(4.),
            ..default()
        })
        .id();
    let sheet = if let Some(height) = height {
        surfaces::sheet_box_filled(
            c,
            kit,
            SheetWidth::Large,
            header,
            &[body],
            &[foot],
            scroller,
            height,
        )
    } else {
        surfaces::sheet_box_headed_listed(
            c,
            kit,
            SheetWidth::Large,
            header,
            &[body],
            &[foot],
            scroller,
        )
    };
    c.entity(sheet)
        .insert(BorderColor::all(tokens::GOLD.with_alpha(0.52)));
    let root = surfaces::scrim(c, kit, z, (), sheet);
    Dialog {
        root,
        sheet,
        body,
        foot,
    }
}

pub(crate) fn action(
    c: &mut Commands,
    foot: Entity,
    kit: Kit,
    icon: char,
    phrase: Phrase,
    weight: Weight,
    on_press: impl Bundle,
) {
    let label = phrase.text(kit.lang());
    let button = if matches!(kit.m.frame, Frame::Phone | Frame::Compact)
        && !matches!(weight, Weight::Gold)
    {
        let face = c
            .spawn((
                crate::shellkit::Role::Button,
                Node {
                    width: px_fixed(kit.m.hit),
                    height: px_fixed(kit.m.hit),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(kit.m.px(8.)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                BorderColor::all(tokens::BORDER),
            ))
            .id();
        c.spawn((
            Text::new(icon.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
            ChildOf(face),
        ));
        controls::attach_live_feel(c, kit.look(), face, tokens::CONTROL, weight);
        let button = controls::hit(c, kit, face, on_press);
        let mut access = accesskit::Node::new(accesskit::Role::Button);
        access.set_label(label);
        c.entity(button)
            .insert(bevy::a11y::AccessibilityNode(access));
        controls::attach_tooltip(c, button, kit, label);
        button
    } else {
        controls::button_with_icon(c, kit, icon, label, weight, Live::Yes, None, on_press)
    };
    c.entity(foot).add_child(button);
}

/// A split composition in landscape. A narrow desktop window can instead
/// stack the two panels because the sheet always scrolls independently.
pub(crate) fn show(c: &mut Commands, parent: Entity, kit: Kit, item: &Item, book: Option<&Book>) {
    let narrow = kit.m.frame == Frame::Compact;
    let split = c
        .spawn((
            Node {
                width: percent(100),
                flex_direction: if narrow {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: AlignItems::Center,
                flex_shrink: 0.,
                row_gap: kit.m.px(12.),
                column_gap: kit.m.px(if kit.m.frame == Frame::Phone {
                    12.
                } else {
                    22.
                }),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    preview(c, split, kit, item, book, false);
    details::draw(
        c,
        split,
        kit,
        item,
        book.filter(|b| b.inventory_loaded()).map(Book::inventory),
    );
}

pub(crate) fn tier(finish: Finish) -> (Phrase, Color) {
    match finish {
        Finish::Standard => (Phrase::RewardTierStandard, tokens::READY),
        Finish::Special => (Phrase::RewardTierSpecial, tokens::GOLD),
        Finish::Finale => (Phrase::RewardTierFinale, Color::srgb(0.74, 0.88, 1.0)),
    }
}

fn contained(aspect: f32, height: f32) -> Node {
    Node {
        width: percent(100),
        max_width: px_fixed(height * aspect),
        max_height: px_fixed(height),
        aspect_ratio: Some(aspect),
        flex_shrink: 0.,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

/// Holds the same place during loading, failure and display. Width is
/// constrained on both axes before the aspect ratio sets height.
pub(crate) fn preview(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    item: &Item,
    book: Option<&Book>,
    compact: bool,
) {
    let (_, accent) = tier(item.asset.tier);
    let height = if compact {
        142.
    } else {
        match kit.m.frame {
            Frame::Phone => 178.,
            Frame::Compact => 208.,
            Frame::Narrow => 238.,
            Frame::Wide | Frame::Vast => 292.,
        }
    };
    let width = if compact || kit.m.frame == Frame::Compact {
        percent(100)
    } else if item.kind == Kind::Sleeve {
        percent(35)
    } else {
        percent(51)
    };
    let aspect = f32::from(item.asset.width.max(1)) / f32::from(item.asset.height.max(1));
    let media_height = kit.m.scaled(height - 20.);
    // Let a panoramic playmat set the frame's height instead of filling
    // the unused space above and below it with broad bands of colour.
    let (frame_height, max_width) = if item.kind == Kind::Playmat {
        (
            Val::Auto,
            px_fixed(media_height * aspect + kit.m.scaled(16.) + 2.),
        )
    } else {
        (kit.m.px(height), Val::Auto)
    };
    let stage = c
        .spawn((
            Node {
                width,
                max_width,
                height: frame_height,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(kit.m.px(8.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(12.)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(accent.with_alpha(0.17), percent(0)),
                ColorStop::new(tokens::PANEL, percent(100)),
            ])),
            BorderColor::all(accent.with_alpha(0.45)),
            surfaces::elevation_control(),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    let media = c
        .spawn((
            contained(aspect, media_height),
            Pickable::IGNORE,
            ChildOf(stage),
        ))
        .id();
    if let Some(image) = book.and_then(|b| b.image(item.id)) {
        c.entity(media).insert((
            crate::event_cosmetics::CosmeticPreview::new(image.clone(), item.kind, item.asset.tier),
            Reveal(item.id),
        ));
    } else {
        let message = if book.and_then(|b| b.image_error(item.id)).is_some() {
            Phrase::AdventImageFailed
        } else {
            Phrase::AdventImageLoading
        };
        let label = controls::label(c, kit, message.text(kit.lang()), kit.m.small, tokens::MUTED);
        c.entity(media).add_child(label);
    }
}

#[derive(Component)]
struct Reveal(Id);

/// Retain the animation across an inventory refresh or resize. An item can
/// appear in the collection and the appearance confirmation at the same time.
fn reveal(
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut subjects: Query<(&Reveal, &mut UiTransform)>,
    mut phases: Local<Vec<(Id, f32)>>,
) {
    phases.retain(|(id, _)| subjects.iter().any(|(s, _)| s.0 == *id));
    let still = prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    let delta = time.as_ref().map_or(1., |t| t.delta_secs())
        * prefs.as_ref().map_or(1., |p| p.all().motion_speed.factor());
    for (_, value) in &mut phases {
        *value = motion::step(*value, 0.36, delta, still);
    }
    for (subject, mut transform) in &mut subjects {
        let t = if let Some((_, t)) = phases.iter().find(|(id, _)| *id == subject.0) {
            *t
        } else {
            let t = motion::step(0., 0.36, delta, still);
            phases.push((subject.0, t));
            t
        };
        transform.set_if_neq(UiTransform {
            scale: Vec2::splat(motion::opening(t)),
            translation: Val2::px(0., 12. * (1. - t).powi(2)),
            ..default()
        });
    }
}
