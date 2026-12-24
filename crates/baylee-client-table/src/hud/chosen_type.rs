//! Persistent labels for what a permanent named on entering: a creature type
//! (Cavern of Souls), or a card name (Pithing Needle); for the doors of a
//! Room still locked (CR 709.5); for Class levels and level counters, and
//! for a permanent that has lost all its abilities (report 21) or that an
//! effect keeps from untapping (report 01a23845).
use super::ledge::players::PlayersStrip;
use super::ledge::{Controls, HeldInput, InputNow};
use super::type_notice::{self, NoticeWords, TypeNotice, type_words};
use super::{UiFonts, glyph, icon_tf, palette, tf};
use crate::{Duel, settings::ClientSettings, table};
use baylee_client_core::{
    Lang,
    annotations::{self, Bounds},
    i18n::Phrase,
    type_names,
    typechange::TypeChanges,
};
use baylee_core::{generated::subtypes, ids::ObjectId};
use bevy::prelude::*;

/// Age counter (`baylee_cards_dsl::counters::AGE`) projected onto `baylee_view`.
const AGE_COUNTER: baylee_view::CounterKind = baylee_view::CounterKind::Custom(10);

/// The persistent label on a permanent: what it named on entering, its locked doors, its Class level or its lost abilities, with the text it last measured.
#[derive(Component)]
pub struct ChosenTypeLabel {
    object: ObjectId,
    measured: [(String, Option<char>, Vec2); 2],
}

/// The charge icon inside a [`ChosenTypeLabel`].
#[derive(Component)]
pub struct ChargeIcon;

fn counter_icon(object: &baylee_view::PublicObject) -> Option<char> {
    for counter in &object.counters {
        if counter.count == 0 {
            continue;
        }
        match counter.kind {
            baylee_view::CounterKind::Charge => return Some(glyph::CHARGE),
            AGE_COUNTER => return Some(glyph::HOURGLASS),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
fn words(object: &baylee_view::PublicObject, lang: Lang, detail: bool) -> Option<String> {
    words_with(object, lang, detail, detail, true)
}

/// What the rules made of a permanent beside its characteristics: suspected, and
/// the marks it carries. `asked` of this permanent, goaded says what it does.
fn designations(
    object: &baylee_view::PublicObject,
    lang: Lang,
    asked: bool,
) -> impl Iterator<Item = String> {
    object
        .suspected
        .then_some(Phrase::HudSuspected)
        .into_iter()
        .chain(object.marks.iter().map(move |mark| match mark {
            baylee_view::PermanentMark::Goaded if asked => Phrase::HudGoadedRule,
            _ => mark_name(mark),
        }))
        .map(move |name| name.text(lang).to_string())
}

/// A mark the rules put on a permanent, in a word.
const fn mark_name(mark: baylee_view::PermanentMark) -> Phrase {
    use baylee_view::PermanentMark;
    match mark {
        PermanentMark::Monstrous => Phrase::HudMonstrous,
        PermanentMark::Renowned => Phrase::HudRenowned,
        PermanentMark::Saddled => Phrase::HudSaddled,
        PermanentMark::Solved => Phrase::HudSolved,
        PermanentMark::Harnessed => Phrase::HudHarnessed,
        PermanentMark::Goaded => Phrase::HudGoaded,
    }
}

/// The label's words. `asked` is this permanent under the pointer, or every
/// one while the reading key is held: what a word means is said then.
/// `own_types` says whether it says the permanent's
/// changed card types itself ("Now: Artifact — Treasure"): not where a
/// notice at the table's middle already says the whole change
/// (`typechange::TypeChanges::explained`, report 01a280a4).
fn words_with(
    object: &baylee_view::PublicObject,
    lang: Lang,
    detail: bool,
    asked: bool,
    own_types: bool,
) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    // Lost every ability (report 21: Oko's Elk): its printed text, which
    // the preview still shows, no longer applies.
    if object.status.has_no_abilities() {
        parts.push(Phrase::NoAbilities.text(lang).to_string());
    }
    parts.extend(designations(object, lang, asked));
    // Card types its print no longer says (report 01a27b3afa14): a creature
    // card Vraska, the Silencer brought back as a Treasure artifact stood in
    // the artifacts' row with a creature's print and nothing to say why.
    // Against the face its rules come from, which is the print a copy is
    // drawn as (CR 707.2), and its own card's where it is no copy.
    if own_types
        && let Some(rules) = object
            .rules
            .or(object.card.map(baylee_view::RulesFace::from))
        && let Some(face) =
            baylee_cards::by_index(rules.card).and_then(|d| d.faces.get(usize::from(rules.face)))
        && let Some(line) = baylee_client_core::card_face::changed_type_line(object, face.types)
    {
        parts.push(Phrase::HudNowTypes.fill(lang, &[&type_names::type_line(&line, lang)]));
    }
    // Why a tapped permanent will still be tapped next turn: Ojutai's
    // trigger, an exert, a Paralyze (report 01a23845). The stun counter's
    // reason is named with the counters below.
    if object.does_not_untap {
        parts.push(Phrase::HudDoesNotUntap.text(lang).to_string());
    }
    parts.extend(choice_words(object, lang));
    if object.types.contains(baylee_core::types::TypeSet::DUNGEON)
        && let Some((dungeon, room_idx)) =
            baylee_core::dungeon::Dungeon::from_public_name(&object.name)
    {
        let room = u8::try_from(room_idx).unwrap_or(u8::MAX);
        let (at, of) = baylee_client_core::dungeonmap::progress(dungeon, room);
        let badge = format!("{at}/{of} {}", dungeon.rooms()[room_idx]);
        parts.push(if detail {
            format!("{badge} — {}", dungeon.room_effects()[room_idx])
        } else {
            badge
        });
    }
    if object.types.contains(baylee_core::types::TypeSet::BATTLE) {
        parts.push(
            Phrase::BattleDefense.fill(
                lang,
                &[&object
                    .counter_count(baylee_view::CounterKind::Defense)
                    .to_string()],
            ),
        );
    }
    if let Some(level) = object.class_level {
        parts.push(Phrase::ClassLevel.fill(lang, &[&level.to_string()]));
    }
    // Level counters can coexist with a Class designation. Preserve the
    // compact leveler label and explicitly name the counters in detail mode.
    let level_counters = object.counter_count(baylee_view::CounterKind::Level);
    if level_counters > 0 {
        parts.push(if detail {
            let noun = Phrase::LogCountersLevel.fill_count(lang, usize::from(level_counters), &[]);
            format!("{level_counters} {noun}")
        } else {
            Phrase::LevelShort.fill(lang, &[&level_counters.to_string()])
        });
    }
    for counter in &object.counters {
        if counter.count == 0 {
            continue;
        }
        let noun = match counter.kind {
            baylee_view::CounterKind::Charge => Phrase::LogCountersCharge,
            AGE_COUNTER => Phrase::LogCountersAge,
            // A stun counter is why a tapped permanent stays tapped
            // (CR 122.1d), and the table said so nowhere: the counter chip
            // carries ±1/±1 alone (report 01a23845). Named in full at both
            // sizes, since the label's one icon is charge's or age's.
            baylee_view::CounterKind::Stun => {
                let noun =
                    Phrase::LogCountersStun.fill_count(lang, usize::from(counter.count), &[]);
                parts.push(format!("{} {noun}", counter.count));
                continue;
            }
            // Shown elsewhere: the chip (P/T), the plate (loyalty, a
            // saga's lore), a battle's defence and a leveler's level above.
            baylee_view::CounterKind::Plus { .. }
            | baylee_view::CounterKind::Minus { .. }
            | baylee_view::CounterKind::Loyalty
            | baylee_view::CounterKind::Lore
            | baylee_view::CounterKind::Defense
            | baylee_view::CounterKind::Level => continue,
            // Every other counter by its name at both sizes, for want of an
            // icon: quest counters (Quest for the Holy Relic) and credit
            // counters (Icatian Moneychanger) were drawn nowhere at all
            // (report 01a24aa5).
            other => {
                parts.push(format!(
                    "{} {}",
                    counter.count,
                    baylee_client_core::interaction::view_counter_label_counted(
                        other,
                        lang,
                        usize::from(counter.count),
                    )
                ));
                continue;
            }
        };
        parts.push(if detail {
            let noun = noun.fill_count(lang, usize::from(counter.count), &[]);
            format!("{} {noun}", counter.count)
        } else {
            format!("{} ", counter.count)
        });
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn choice_words(object: &baylee_view::PublicObject, lang: Lang) -> Option<String> {
    let mut out = Vec::new();
    if let Some(doors) = object.unlocked_doors
        && let Some(card) = object.card
        && let Some(def) = baylee_cards::by_index(card.index)
    {
        // The locked halves by name, in the pool's English as a named card
        // is; nothing once every door is open.
        let locked: Vec<&str> = def
            .faces
            .iter()
            .zip(doors)
            .filter(|(_, open)| !open)
            .map(|(face, _)| face.name)
            .collect();
        if !locked.is_empty() {
            out.push(Phrase::LockedDoors.fill(lang, &[&locked.join(", ")]));
        }
    }
    if let Some(named) = object.chosen_name
        && let Some(face) =
            baylee_cards::by_index(named.card).and_then(|d| d.faces.get(usize::from(named.face)))
    {
        // The pool's English: the name is the rules identity, and the card
        // it names may be one this seat has never been shown a printing of.
        out.push(Phrase::ChosenName.fill(lang, &[face.name]));
    }
    if let Some(color) = object.chosen_color {
        use baylee_core::mana::ManaColor;
        let word = match color {
            ManaColor::White => Phrase::ColorWhite,
            ManaColor::Blue => Phrase::ColorBlue,
            ManaColor::Black => Phrase::ColorBlack,
            ManaColor::Red => Phrase::ColorRed,
            ManaColor::Green => Phrase::ColorGreen,
            ManaColor::Colorless => Phrase::ColorColourless,
        }
        .text(lang);
        out.push(word.to_string());
    }
    if let Some(card_type) = object.chosen_card_type {
        out.push(
            baylee_client_core::interaction::card_type_phrase(card_type)
                .text(lang)
                .to_string(),
        );
    }
    let subtypes: Vec<String> = [object.chosen_subtype, object.second_chosen_subtype]
        .into_iter()
        .flatten()
        .filter_map(subtypes::name)
        .map(|english| type_names::name(english, lang).to_string())
        .collect();
    if !subtypes.is_empty() {
        out.push(subtypes.join(", "));
    }
    if let Some(number) = object.chosen_number {
        out.push(Phrase::ChosenNumber.fill(lang, &[&number.to_string()]));
    }
    (!out.is_empty()).then(|| out.join(" · "))
}

type BlockingPanel = Or<(
    With<super::overlay::PreviewBounds>,
    With<super::ledge::drawer::DrawerZoom>,
    With<super::StackPanel>,
    With<super::AbilitySheetRoot>,
    With<super::TrayZones>,
    With<super::MenuPanel>,
    With<super::LogPanel>,
    With<super::revealed::RevealSheet>,
    With<super::dungeonmap::sheet::DungeonSheet>,
    With<PlayersStrip>,
)>;

type Geometry<'w, 's> = (
    Query<'w, 's, &'static Window>,
    Option<Res<'w, UiScale>>,
    Query<'w, 's, (&'static table::CardVisual, &'static Transform)>,
    Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            Option<&'static InheritedVisibility>,
            Has<super::overlay::PreviewBounds>,
            Has<PlayersStrip>,
        ),
        BlockingPanel,
    >,
);

/// The table's notices of shared type changes (`type_notice`) and their words.
type Notices<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static mut TypeNotice,
            &'static mut Node,
            &'static mut Visibility,
            &'static Children,
            &'static ComputedNode,
        ),
        Without<ChosenTypeLabel>,
    >,
    Query<'w, 's, &'static mut Text, (With<NoticeWords>, Without<ChosenTypeLabel>)>,
);

/// Follow the actual card pose without taking its pointer events. Only cards
/// carrying a choice, a level, charge/age counters or no abilities get a label.
#[allow(clippy::too_many_lines)]
#[allow(clippy::too_many_arguments)] // a Bevy system: the labels, the notices and their geometry
pub fn sync(
    mut commands: Commands,
    duel: Res<Duel>,
    (settings, fonts, mode): (
        Res<ClientSettings>,
        Res<UiFonts>,
        Option<Res<crate::face::FaceMode>>,
    ),
    shown: Res<table::ShownRig>,
    (windows, ui, cards, previews): Geometry<'_, '_>,
    mut labels: Query<(
        Entity,
        &mut ChosenTypeLabel,
        &mut Text,
        &mut Node,
        &mut Visibility,
        &Children,
        &ComputedNode,
    )>,
    mut icons: Query<&mut TextSpan, With<ChargeIcon>>,
    (mut notices, mut notice_text): Notices<'_, '_>,
    (input, mut held): (InputNow, Local<HeldInput>),
) {
    let lang = Lang::of(&settings.lang);
    let detail = mode.as_ref().is_some_and(|m| m.held);
    let lens = shown.rig().and_then(|rig| {
        windows
            .single()
            .ok()
            .map(|window| table::Lens::new(rig, crate::hud::scale::space(window, ui.as_deref())))
    });
    let mut changes = duel.view.as_ref().map_or_default(TypeChanges::of);
    let said = type_notice::wanted(duel.view.as_ref(), &changes, lang);
    for (entity, notice, _, _, _, _) in &notices {
        if notice.index >= said.len() {
            commands.entity(entity).try_despawn();
        }
    }
    // The dial's square: what the notices stand beside, the table's middle.
    let dial = lens.and_then(|lens| {
        let centre = lens.project(Vec2::ZERO)?;
        let across = crate::dial::dial_px(&lens, crate::dial::settled_scale(&duel))?;
        Some(Bounds {
            min: centre - Vec2::splat(across * 0.5),
            max: centre + Vec2::splat(across * 0.5),
        })
    });
    let boxes: Vec<_> = lens
        .into_iter()
        .flat_map(|lens| {
            cards.iter().filter_map(move |(card, pose)| {
                card_rect(&lens, pose).map(|rect| (card.object, rect))
            })
        })
        .collect();
    // Each panel, and whether it is the hover preview: a notice stands
    // where the preview passes over it rather than leave its place. The
    // players' strip hides no label of a card under it: on a phone that is
    // the command zone, and the label beside the strip is all there is of it.
    let panels: Vec<(Bounds, bool, bool)> = previews
        .iter()
        .filter(|(node, _, vis, ..)| {
            node.size().x > 0.0 && node.size().y > 0.0 && vis.is_none_or(|v| v.get())
        })
        .map(|(node, pose, _, preview, strip)| {
            let scale = node.inverse_scale_factor;
            (
                bounds(Rect::from_center_size(
                    pose.translation * scale,
                    node.size() * scale,
                )),
                preview,
                strip,
            )
        })
        .collect();
    let blocking: Vec<Bounds> = panels
        .iter()
        .filter(|(.., strip)| !strip)
        .map(|(b, ..)| *b)
        .collect();
    let mut occupied: Vec<_> = boxes.iter().map(|(_, r)| bounds(*r)).collect();
    occupied.extend(
        panels
            .iter()
            .filter(|(_, preview, _)| !preview)
            .map(|(b, ..)| *b),
    );
    let window = windows
        .single()
        .ok()
        .map(|w| crate::hud::scale::space(w, ui.as_deref()));
    // The notices first, so that the labels stand clear of them. A notice
    // with no place anywhere says nothing, so the permanents it would have
    // spoken for say their own lines again (`TypeChanges::unsay`).
    let mut unsaid = Vec::new();
    for (index, words) in said.into_iter().enumerate() {
        let mut size = None;
        for (_, mut notice, _, _, children, node) in &mut notices {
            if notice.index != index {
                continue;
            }
            let shown = children
                .iter()
                .find_map(|child| notice_text.get(child).ok())
                .is_some_and(|text| text.0 == words);
            if shown && node.size().x > 0.0 {
                let actual = node.size() * node.inverse_scale_factor;
                if notice.measured.0 != words || notice.measured.1 != actual {
                    notice.measured = (words.clone(), actual);
                }
                size = Some(actual);
            } else if notice.measured.0 == words && notice.measured.1.x > 0.0 {
                size = Some(notice.measured.1);
            }
            break;
        }
        let size = size.unwrap_or_else(|| type_notice::estimated_size(&words));
        let at = dial
            .zip(window)
            .and_then(|(dial, window)| annotations::anchor(dial, size, window, &occupied));
        if let Some(at) = at {
            occupied.push(Bounds {
                min: at,
                max: at + size,
            });
        } else {
            unsaid.push(index);
        }
        let visible = if at.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some((_, _, mut node, mut visibility, children, _)) = notices
            .iter_mut()
            .find(|(_, notice, _, _, _, _)| notice.index == index)
        {
            for child in children {
                if let Ok(mut text) = notice_text.get_mut(*child)
                    && text.0 != words
                {
                    text.0.clone_from(&words);
                }
            }
            if *visibility != visible {
                *visibility = visible;
            }
            if let Some(at) = at
                && (node.left != px(at.x) || node.top != px(at.y))
            {
                place(&mut node, at);
            }
        } else {
            type_notice::spawn(&mut commands, &fonts, index, words, at);
        }
    }
    for index in unsaid {
        changes.unsay(index);
    }
    let wanted = wanted_labels(&duel, &changes, lang, detail);
    for (entity, mark, _, _, _, _, _) in &mut labels {
        if !wanted.iter().any(|(id, _, _)| *id == mark.object) {
            commands.entity(entity).try_despawn();
        }
    }
    // The labels stand clear of the hover preview as well.
    occupied.extend(
        panels
            .iter()
            .filter(|(_, preview, _)| *preview)
            .map(|(b, ..)| *b),
    );
    let slot = usize::from(detail);
    let walkers = duel
        .view
        .as_ref()
        .map_or_default(baylee_client_core::dungeonmap::travellers);
    let touch = held.of(&input) == crate::shellkit::InputClass::Touch;
    let finger = touch.then(|| Controls::touch(ui.as_deref().map_or(1.0, |ui| ui.0)).finger());
    for (id, label, icon_glyph) in wanted {
        let walker = walkers.iter().find(|walker| walker.object == id);
        let padding = badge_padding(finger.filter(|_| walker.is_some()));
        let mut size = None;
        for (_, mut mark, text, _, _, children, node) in &mut labels {
            if mark.object != id {
                continue;
            }
            let current_icon = children
                .iter()
                .find_map(|child| icons.get(child).ok())
                .and_then(|span| span.0.chars().next());
            if text.0 == label && current_icon == icon_glyph && node.size().x > 0.0 {
                let actual = node.size() * node.inverse_scale_factor;
                if mark.measured[slot].0 != label
                    || mark.measured[slot].1 != icon_glyph
                    || mark.measured[slot].2 != actual
                {
                    mark.measured[slot] = (label.clone(), icon_glyph, actual);
                }
                size = Some(actual);
            } else if mark.measured[slot].0 == label
                && mark.measured[slot].1 == icon_glyph
                && mark.measured[slot].2.x > 0.0
            {
                size = Some(mark.measured[slot].2);
            }
            break;
        }
        let size = size.unwrap_or_else(|| estimated_size(&label, icon_glyph.is_some()));
        let at = boxes
            .iter()
            .find(|(object, _)| *object == id)
            .and_then(|(_, rect)| {
                let card_bounds = bounds(*rect);
                (!blocking.iter().any(|panel| panel.overlaps(card_bounds)))
                    .then_some(window)
                    .flatten()
                    .and_then(|window| annotations::anchor(card_bounds, size, window, &occupied))
            });
        if let Some(at) = at {
            occupied.push(Bounds {
                min: at,
                max: at + size,
            });
        }
        let visible = if at.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some((_, _, mut text, mut node, mut visibility, children, _)) = labels
            .iter_mut()
            .find(|(_, mark, _, _, _, _, _)| mark.object == id)
        {
            if text.0 != label {
                text.0 = label;
            }
            for child in children {
                if let Ok(mut icon) = icons.get_mut(*child) {
                    let wanted = icon_glyph.map_or_else(String::new, |c| c.to_string());
                    if icon.0 != wanted {
                        icon.0 = wanted;
                    }
                }
            }
            if *visibility != visible {
                *visibility = visible;
            }
            if node.padding != padding {
                node.padding = padding;
            }
            // Compared here, not only inside `place`: handing it `&mut node`
            // dereferences the `Mut` and marks the node changed, and a
            // changed `Node` lays the whole interface out again, every frame.
            if let Some(at) = at
                && (node.left != px(at.x) || node.top != px(at.y))
            {
                place(&mut node, at);
            }
        } else {
            let label = spawn_label(&mut commands, &fonts, (id, label, icon_glyph), padding, at);
            // A dungeon's badge opens its map, as the card under it does.
            if let Some(walker) = walker {
                commands.entity(label).insert((
                    super::MenuButton {
                        action: super::MenuAction::ShowDungeon(walker.player),
                    },
                    super::dungeonmap::RoomBadge(walker.player),
                    Outline::new(px(2), px(0), Color::NONE),
                    Pickable::default(),
                ));
            }
        }
    }
}

fn estimated_size(label: &str, has_icon: bool) -> Vec2 {
    Vec2::new(
        label.chars().count() as f32 * 7.2 * super::UI_SCALE
            + if has_icon {
                14.0 * super::UI_SCALE
            } else {
                0.0
            }
            + 10.0,
        21.0 * super::UI_SCALE,
    )
}

fn wanted_labels(
    duel: &Duel,
    changes: &TypeChanges,
    lang: Lang,
    detail: bool,
) -> Vec<(ObjectId, String, Option<char>)> {
    let Some(view) = duel.view.as_ref() else {
        return Vec::new();
    };
    view.battlefield
        .iter()
        .chain(
            view.command
                .iter()
                .flatten()
                .filter(|o| o.types.contains(baylee_core::types::TypeSet::DUNGEON)),
        )
        .filter_map(|object| {
            let icon = (!detail).then(|| counter_icon(object)).flatten();
            // A change the table's notice says whole is said here only where
            // the player asks about this card: hovered, or every card while
            // the reading key is held (report 01a280a4).
            let asked = detail || duel.hovered == Some(object.id);
            let own_types = asked || !changes.explained(object.id);
            let mut parts: Vec<_> = words_with(object, lang, detail, asked, own_types)
                .into_iter()
                .collect();
            if !own_types && let Some(types) = changes.mark(object.id) {
                parts.insert(
                    0,
                    Phrase::HudTypeMark.fill(lang, &[&type_words(types, lang)]),
                );
            }
            if let Some(protector) = object.battle_protector {
                let called = super::seatbar::called(
                    lang,
                    duel.reader(),
                    duel.told_statics(),
                    protector,
                    super::seatbar::role_of(duel, protector),
                );
                parts.push(Phrase::BattleProtectedBy.fill(lang, &[&called]));
            }
            if let Some(player) = object.attached_player() {
                parts.insert(
                    0,
                    super::seatbar::called(
                        lang,
                        duel.reader(),
                        duel.told_statics(),
                        player,
                        super::seatbar::role_of(duel, player),
                    ),
                );
            }
            if let Some(opponent) = object.chosen_opponent {
                parts.insert(
                    0,
                    super::seatbar::called(
                        lang,
                        duel.reader(),
                        duel.told_statics(),
                        opponent,
                        super::seatbar::role_of(duel, opponent),
                    ),
                );
            }
            if !object.linked_exile.is_empty() {
                let exiled: Vec<String> = object
                    .linked_exile
                    .iter()
                    .filter_map(|&id| view.object(id))
                    .filter(|o| !o.status.is_face_down() && !o.name.is_empty())
                    .map(|o| o.name.to_string())
                    .collect();
                if !exiled.is_empty() {
                    parts.push(exiled.join(", "));
                }
            }
            if let Some(partner) = object.paired_with().and_then(|id| view.object(id))
                && !partner.name.is_empty()
            {
                parts.push(partner.name.to_string());
            }
            (!parts.is_empty()).then(|| (object.id, parts.join(" · "), icon))
        })
        .collect()
}

/// The air round a label's words. A dungeon's badge is pressed, so under a
/// finger it is as tall as one (`finger`).
fn badge_padding(finger: Option<f32>) -> UiRect {
    /// The words' own line.
    const LINE: f32 = 17.0 * super::UI_SCALE;
    finger.map_or(UiRect::axes(px(5), px(2)), |finger| {
        UiRect::axes(px(10), px(((finger - LINE) * 0.5).max(2.0)))
    })
}

fn spawn_label(
    commands: &mut Commands,
    fonts: &UiFonts,
    (id, label, icon_glyph): (ObjectId, String, Option<char>),
    padding: UiRect,
    at: Option<Vec2>,
) -> Entity {
    let visible = if at.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let mut node = Node {
        position_type: PositionType::Absolute,
        padding,
        border_radius: BorderRadius::all(px(4)),
        ..default()
    };
    if let Some(at) = at {
        place(&mut node, at);
    }
    commands
        .spawn((
            ChosenTypeLabel {
                object: id,
                measured: [
                    (String::new(), None, Vec2::ZERO),
                    (String::new(), None, Vec2::ZERO),
                ],
            },
            super::DetachedHud,
            node,
            Text::new(label),
            TextLayout::no_wrap(),
            children![(
                ChargeIcon,
                TextSpan::new(icon_glyph.map_or_else(String::new, |c| c.to_string())),
                icon_tf(fonts, 12.0),
                TextColor(palette::CANDLE),
                Pickable::IGNORE,
            )],
            tf(fonts, 13.0),
            TextColor(palette::CANDLE),
            BackgroundColor(palette::DIALOG),
            palette::elevation_pill(),
            Pickable::IGNORE,
            GlobalZIndex(-1),
            visible,
        ))
        .id()
}

fn card_rect(lens: &table::Lens, pose: &Transform) -> Option<Rect> {
    let w = baylee_client_core::layout::CARD_WIDTH * 0.5;
    let h = baylee_client_core::layout::CARD_HEIGHT * 0.5;
    let mut rect = Rect {
        min: Vec2::splat(f32::INFINITY),
        max: Vec2::splat(f32::NEG_INFINITY),
    };
    for (x, y) in [(-w, -h), (w, -h), (-w, h), (w, h)] {
        let p = lens.project_world(pose.transform_point(Vec3::new(x, y, 0.0)))?;
        rect.min = rect.min.min(p);
        rect.max = rect.max.max(p);
    }
    Some(rect)
}

fn bounds(rect: Rect) -> Bounds {
    Bounds {
        min: rect.min,
        max: rect.max,
    }
}

fn place(node: &mut Node, at: Vec2) {
    let (left, top) = (px(at.x), px(at.y));
    if node.left != left {
        node.left = left;
    }
    if node.top != top {
        node.top = top;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changes_of(duel: &Duel) -> TypeChanges {
        duel.view.as_ref().map_or_default(TypeChanges::of)
    }

    /// What [`sync`] reads, and itself.
    fn labelled(app: &mut App, duel: Duel, rig: table::CameraRig) {
        app.insert_resource(duel)
            .insert_resource(table::ShownRig::standing(rig))
            .init_resource::<ClientSettings>()
            .insert_resource(UiFonts {
                text: default(),
                medium: default(),
                bold: default(),
                italic: default(),
                medium_italic: default(),
                serif: default(),
                serif_italic: default(),
                icons: default(),
                signs: default(),
                mana: default(),
            })
            .add_systems(Update, sync);
    }

    /// On a phone the players' strip stands over the command zone. The room's
    /// name of a dungeon under it stands beside the strip all the same, as
    /// tall as a finger, and opens the map; under a menu it stays away.
    #[test]
    fn a_dungeon_under_the_players_strip_is_reached_by_its_badge() {
        use baylee_client_core::layout::TableLayout;
        use baylee_client_core::test_support::{ViewBuilder, token};
        use baylee_core::{ids::PlayerId, types::TypeSet};
        let seats = [PlayerId::new(0), PlayerId::new(1)];
        let size = Vec2::new(844.0, 390.0);
        let canvas = table::Canvas::hud(size);
        let layout = TableLayout::new(&seats, canvas.aspect(), None);
        let rig = table::CameraRig::home(&layout, canvas);
        let mut dungeon = token(90, 0, "Tomb of Annihilation — Oubliette", 0, 0);
        dungeon.types = TypeSet::DUNGEON;
        let mut view = ViewBuilder::new(2).build();
        view.command[0] = vec![dungeon];
        let duel = Duel {
            layout: Some(layout),
            view: Some(view),
            ..Duel::default()
        };
        let mut app = App::new();
        app.world_mut().spawn(Window {
            resolution: (844, 390).into(),
            ..default()
        });
        labelled(&mut app, duel, rig);
        app.insert_resource(crate::shellkit::InputClass::Touch);
        let at = Transform::default();
        let lens = table::Lens::new(rig, size);
        let print = bounds(card_rect(&lens, &at).expect("the card is in view"));
        app.world_mut().spawn((
            table::CardVisual {
                object: ObjectId::new(90, 0),
                count: 1,
            },
            at,
        ));
        let over = (
            ComputedNode {
                size: Vec2::new(150.0, 60.0),
                ..default()
            },
            UiGlobalTransform::from_translation((print.min + print.max) * 0.5),
        );
        let strip = app.world_mut().spawn((PlayersStrip, over)).id();
        app.update();
        app.update();
        let badge = |app: &mut App| {
            let mut badges = app.world_mut().query::<(
                &super::super::dungeonmap::RoomBadge,
                &super::super::MenuButton,
                &Node,
                &Visibility,
            )>();
            let (_, button, node, seen) = badges.single(app.world()).expect("one badge");
            assert_eq!(
                button.action,
                super::super::MenuAction::ShowDungeon(PlayerId::new(0))
            );
            (node.clone(), *seen)
        };
        let (node, seen) = badge(&mut app);
        assert_eq!(seen, Visibility::Inherited, "it has its place");
        let (Val::Px(top), Val::Px(bottom)) = (node.padding.top, node.padding.bottom) else {
            panic!("a finger's air: {node:?}");
        };
        assert!(top + bottom + 17.0 * super::super::UI_SCALE >= 44.0);
        // A menu in the strip's place takes the label with the card.
        app.world_mut().entity_mut(strip).despawn();
        app.world_mut().spawn((super::super::MenuPanel, over));
        app.update();
        assert_eq!(badge(&mut app).1, Visibility::Hidden);
    }

    #[test]
    fn battle_label_distinguishes_defense_and_protector_from_controller() {
        use baylee_client_core::test_support::{ViewBuilder, token};
        let mut object = token(1, 0, "Battle", 0, 0);
        object.types = baylee_core::types::TypeSet::BATTLE;
        object.power = None;
        object.toughness = None;
        object.battle_protector = Some(baylee_core::ids::PlayerId::new(1));
        object.counters = vec![baylee_view::CounterEntry {
            kind: baylee_view::CounterKind::Defense,
            count: 4,
        }];
        let mut duel = Duel::default();
        duel.receive_view(ViewBuilder::new(2).with_battlefield(0, [object]).build());
        let english = wanted_labels(&duel, &changes_of(&duel), Lang::En, false);
        assert!(english[0].1.contains("Defense 4"));
        assert!(english[0].1.contains("Protected by"));
        assert!(english[0].1.contains('1'));
        let german = wanted_labels(&duel, &changes_of(&duel), Lang::De, false);
        assert!(german[0].1.contains("Verteidigung 4"));
        assert!(german[0].1.contains("Beschützt von"));
    }

    /// Each mark says its own word in each language: the row is read by the
    /// number the mark has on the wire, the column by the word.
    #[test]
    fn the_label_names_every_mark() {
        use baylee_view::{PermanentMark, PermanentMarks};
        let named = [
            (
                Lang::En,
                [
                    "Monstrous",
                    "Renowned",
                    "Saddled",
                    "Solved",
                    "Harnessed",
                    "Goaded",
                ],
            ),
            (
                Lang::De,
                [
                    "Monströs",
                    "Berühmt",
                    "Aufgesattelt",
                    "Gelöst",
                    "Gebändigt",
                    "Angestachelt",
                ],
            ),
            (
                Lang::Fr,
                [
                    "Monstrueuse",
                    "Renommée",
                    "Sellée",
                    "Résolue",
                    "Maîtrisée",
                    "Incitée",
                ],
            ),
            (
                Lang::Es,
                [
                    "Monstruosa",
                    "Renombrada",
                    "Ensillada",
                    "Resuelto",
                    "Dominado",
                    "Incitada",
                ],
            ),
            (
                Lang::It,
                [
                    "Mostruosa",
                    "Rinomata",
                    "Sellata",
                    "Risolto",
                    "Imbrigliato",
                    "Spronata",
                ],
            ),
            (
                Lang::PtBr,
                [
                    "Monstruosa",
                    "Renomada",
                    "Selada",
                    "Resolvido",
                    "Dominado",
                    "Atiçada",
                ],
            ),
            (
                Lang::Ru,
                [
                    "Чудовищное",
                    "Прославленное",
                    "Оседлано",
                    "Раскрыто",
                    "Обуздано",
                    "Разъярено",
                ],
            ),
            (
                Lang::Ja,
                ["怪物的", "高名", "鞍乗", "解決済み", "制御済み", "使嗾"],
            ),
            (
                Lang::Ko,
                [
                    "괴수화됨",
                    "명성을 얻음",
                    "안장됨",
                    "해결됨",
                    "제어됨",
                    "선동됨",
                ],
            ),
            (
                Lang::ZhHans,
                ["已蜕化", "具威名", "已上鞍", "已解决", "已启用", "被煽惑"],
            ),
            (
                Lang::ZhHant,
                ["已蛻化", "具威名", "已鞍乘", "已解決", "已啟用", "被煽惑"],
            ),
        ];
        assert_eq!(named.map(|(lang, _)| lang), Lang::ALL);
        let mut object = baylee_client_core::test_support::token(1, 0, "Bear", 2, 2);
        assert_eq!(words(&object, Lang::En, false), None);
        for (lang, names) in named {
            for (at, name) in names.into_iter().enumerate() {
                let bit: PermanentMarks = serde_json::from_str(&(1 << at).to_string()).unwrap();
                object.marks = bit;
                let said = words(&object, lang, false);
                assert_eq!(said.as_deref(), Some(name), "{lang:?}, bit {at}");
            }
        }
        object.marks = PermanentMark::ALL.into_iter().collect();
        let said = words(&object, Lang::En, false).expect("six words");
        let mut at = 0;
        for name in named[0].1 {
            at += said[at..].find(name).expect(name);
        }
    }

    #[test]
    fn the_chosen_opponent_label_uses_the_actual_seat_name() {
        use baylee_client_core::test_support::ViewBuilder;
        let mut object = crate::registry_printed(1, 0, "Black Vise");
        object.chosen_opponent = Some(baylee_core::ids::PlayerId::new(1));
        let view = ViewBuilder::new(2)
            .with_battlefield(0, vec![object])
            .build();
        let mut duel = Duel::default();
        duel.receive_view(view);
        let labels = wanted_labels(&duel, &changes_of(&duel), Lang::En, false);
        assert_eq!(labels.len(), 1);
        assert!(
            labels[0].1.contains('1'),
            "fallback still identifies the chosen seat"
        );
        // The named table, as sent with a real game, replaces the numbered fallback.
        let mut statics = baylee_client_core::test_support::statics(1);
        let mut opponent = statics.seats[0].clone();
        opponent.player = baylee_core::ids::PlayerId::new(1);
        opponent.display_name = "Mira".into();
        statics.seats.push(opponent);
        duel.statics = Some(statics);
        assert_eq!(
            wanted_labels(&duel, &changes_of(&duel), Lang::En, false)[0].1,
            "Mira"
        );
    }

    /// Report 01a27b3afa14: Vraska, the Silencer returned an opponent's
    /// Voice of Resurgence as a Treasure artifact. The table laid it in the
    /// artifacts' row, rightly, under a creature's print; the label says
    /// what it is now. A creature still a creature says nothing, and a
    /// face-down one nothing of its card.
    #[test]
    fn a_permanent_whose_card_types_changed_says_what_it_is_now() {
        use baylee_core::types::{SubtypeSet, TypeSet};
        let mut voice = crate::registry_printed(106, 2, "Voice of Resurgence");
        voice.types = TypeSet::CREATURE;
        assert_eq!(words(&voice, Lang::En, false), None);
        voice.types = TypeSet::ARTIFACT;
        voice.subtypes = SubtypeSet::EMPTY;
        voice
            .subtypes
            .insert(baylee_core::generated::subtypes::artifact::TREASURE);
        assert_eq!(
            words(&voice, Lang::En, false).as_deref(),
            Some("Now: Artifact — Treasure")
        );
        let german = words(&voice, Lang::De, false).unwrap_or_default();
        assert!(german.starts_with("Jetzt: Artefakt"), "{german}");
        voice.status = baylee_view::ObjectStatus::FACE_DOWN;
        assert_eq!(words(&voice, Lang::En, false), None);
        // A Clone copying an artifact creature is drawn as that creature,
        // whose print says what it is: nothing to add.
        let mut clone = crate::registry_printed(107, 0, "Clone");
        let simulacrum = baylee_cards::decks::by_name("Solemn Simulacrum").expect("in the pool");
        clone.rules = Some(baylee_view::RulesFace {
            card: simulacrum,
            face: 0,
        });
        clone.types = TypeSet::ARTIFACT.union(TypeSet::CREATURE);
        assert_eq!(words(&clone, Lang::En, false), None);
    }

    /// Report 01a280a4: under a Mycosynth Lattice every permanent said "Now:
    /// Artifact …" beside its print. The table's notice says it once; a
    /// permanent's own label is gone, back where it is hovered or the reading
    /// key is held, and kept for a change that is that card's alone.
    #[test]
    fn a_change_the_table_shares_is_said_once_and_a_card_s_own_stays() {
        use baylee_client_core::test_support::ViewBuilder;
        use baylee_core::types::TypeSet;
        // As the engine projects it: the print's supertypes and subtypes, and
        // the Lattice's artifact over its card types.
        let artifact = |mut o: baylee_view::PublicObject| {
            let index = o.card.expect("a printed card").index;
            let face = &baylee_cards::by_index(index).expect("in the pool").faces[0];
            o.supertypes = face.supertypes;
            o.subtypes = baylee_core::types::SubtypeSet::EMPTY;
            for subtype in face.subtypes {
                o.subtypes.insert(*subtype);
            }
            o.types = o.types.union(TypeSet::ARTIFACT);
            o
        };
        let mut god = artifact(crate::registry_printed(4, 0, "Heliod, God of the Sun"));
        god.types = god.types.difference(TypeSet::CREATURE);
        let view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                vec![
                    crate::registry_printed(1, 0, "Mycosynth Lattice"),
                    artifact(crate::registry_printed(2, 0, "Forest")),
                    artifact(crate::registry_printed(3, 0, "Llanowar Elves")),
                    god,
                ],
            )
            .build();
        let mut duel = Duel::default();
        duel.receive_view(view);
        let id = |slot| baylee_core::ids::ObjectId::new(slot, 0);
        let said = |duel: &Duel, detail| {
            wanted_labels(duel, &changes_of(duel), Lang::De, detail)
                .into_iter()
                .map(|(id, words, _)| (id, words))
                .collect::<Vec<_>>()
        };
        // The god lost its creature type: its own line, as before.
        let labels = said(&duel, false);
        assert_eq!(labels.len(), 1, "{labels:?}");
        assert_eq!(labels[0].0, id(4));
        assert!(labels[0].1.starts_with("Jetzt: "), "{labels:?}");
        // The notice says the rest once, naming the Lattice.
        let notices = type_notice::wanted(duel.view.as_ref(), &changes_of(&duel), Lang::De);
        assert_eq!(
            notices,
            vec!["Jetzt auch Artefakt: alle Permanents · Mycosynth Lattice".to_string()]
        );
        // Hovered, the Forest says its whole line; held, every card does.
        duel.hovered = Some(id(2));
        let labels = said(&duel, false);
        assert!(
            labels
                .iter()
                .any(|(at, words)| *at == id(2) && words == "Jetzt: Artefakt, Standardland — Wald"),
            "{labels:?}"
        );
        duel.hovered = None;
        assert_eq!(said(&duel, true).len(), 3);
    }

    /// The notice stands beside the dial, and a table at rest writes it once:
    /// placed every frame, written only where it moves or its words change.
    #[test]
    #[allow(clippy::too_many_lines)] // the table, its frames at rest, the notice gone
    fn the_notice_stands_beside_the_dial_and_is_written_once_at_rest() {
        use crate::table::{CameraRig, Canvas};
        use baylee_client_core::layout::TableLayout;
        use baylee_client_core::test_support::ViewBuilder;
        use baylee_core::{ids::PlayerId, types::TypeSet};
        #[derive(Resource, Default)]
        struct Writes(usize);
        type Written = (
            Or<(Changed<Node>, Changed<Text>, Changed<Visibility>)>,
            Or<(With<TypeNotice>, With<NoticeWords>)>,
        );
        fn count(nodes: Query<(), Written>, mut writes: ResMut<Writes>) {
            writes.0 += nodes.iter().count();
        }
        let mut app = App::new();
        let window = Window::default();
        let size = Vec2::new(window.width(), window.height());
        app.world_mut().spawn(window);
        let canvas = Canvas::hud(size);
        let seats = [PlayerId::new(0), PlayerId::new(1)];
        let layout = TableLayout::new(&seats, canvas.aspect(), None);
        let rig = CameraRig::home(&layout, canvas);
        let mut forest = crate::registry_printed(2, 0, "Forest");
        forest.types = forest.types.union(TypeSet::ARTIFACT);
        let view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                vec![crate::registry_printed(1, 0, "Mycosynth Lattice"), forest],
            )
            .build();
        let duel = Duel {
            layout: Some(layout),
            view: Some(view),
            ..Duel::default()
        };
        labelled(&mut app, duel, rig);
        app.init_resource::<Writes>()
            .add_systems(Update, count.after(sync));
        app.update();
        app.update();
        let (node, visibility) = app
            .world_mut()
            .query_filtered::<(&Node, &Visibility), With<TypeNotice>>()
            .single(app.world())
            .expect("one notice for the Lattice");
        assert_eq!(*visibility, Visibility::Inherited, "it has its place");
        let Val::Px(left) = node.left else {
            panic!("placed: {node:?}");
        };
        let lens = table::Lens::new(rig, size);
        let dial = lens.project(Vec2::ZERO).expect("the dial is in view");
        assert!(
            left > dial.x,
            "beside the dial, to its right: {left} vs {dial}"
        );
        let words = app
            .world_mut()
            .query_filtered::<&Text, With<NoticeWords>>()
            .single(app.world())
            .expect("its words")
            .0
            .clone();
        assert_eq!(
            words,
            "Now also Artifact: every permanent · Mycosynth Lattice"
        );
        let settled = app.world().resource::<Writes>().0;
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<Writes>().0,
            settled,
            "rewritten at rest"
        );
        // The Lattice gone, the notice goes with it.
        app.world_mut().resource_mut::<Duel>().view = Some(
            ViewBuilder::new(2)
                .with_battlefield(0, vec![crate::registry_printed(2, 0, "Forest")])
                .build(),
        );
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<(), With<TypeNotice>>()
                .iter(app.world())
                .count(),
            0
        );
    }

    /// Quest counters (Quest for the Holy Relic) and credit counters
    /// (Icatian Moneychanger) were drawn nowhere (report 01a24aa5): every
    /// counter without a place of its own is named in the label.
    #[test]
    fn quest_and_credit_counters_are_named_in_the_label() {
        let mut quest = crate::registry_printed(1, 0, "Quest for the Holy Relic");
        quest.counters.push(baylee_view::CounterEntry {
            kind: baylee_view::CounterKind::Custom(1),
            count: 1,
        });
        assert_eq!(
            words(&quest, Lang::En, false).as_deref(),
            Some("1 quest counter")
        );
        let mut changer = crate::registry_printed(2, 0, "Icatian Moneychanger");
        changer.counters.push(baylee_view::CounterEntry {
            kind: baylee_view::CounterKind::Custom(35),
            count: 4,
        });
        let words_de = words(&changer, Lang::De, true).unwrap_or_default();
        assert!(words_de.starts_with("4 credit"), "{words_de}");
    }

    #[test]
    fn charge_and_age_counters_are_visible_and_localized_with_alt_detail() {
        let mut object = crate::registry_printed(1, 0, "Inspirit, Flagship Vessel");
        object.counters.push(baylee_view::CounterEntry {
            kind: baylee_view::CounterKind::Charge,
            count: 4,
        });
        assert_eq!(words(&object, Lang::De, false).as_deref(), Some("4 "));
        assert_eq!(words(&object, Lang::En, false).as_deref(), Some("4 "));
        assert_eq!(counter_icon(&object), Some(glyph::CHARGE));
        assert_eq!(
            words(&object, Lang::De, true).as_deref(),
            Some("4 Ladungsmarken")
        );
        assert_eq!(
            words(&object, Lang::En, true).as_deref(),
            Some("4 charge counters")
        );
        object.counters[0].count = 1;
        assert_eq!(words(&object, Lang::De, false).as_deref(), Some("1 "));
        assert_eq!(
            words(&object, Lang::De, true).as_deref(),
            Some("1 Ladungsmarke")
        );

        let mut remora = crate::registry_printed(2, 0, "Mystic Remora");
        remora.counters.push(baylee_view::CounterEntry {
            kind: AGE_COUNTER,
            count: 2,
        });
        assert_eq!(words(&remora, Lang::De, false).as_deref(), Some("2 "));
        assert_eq!(counter_icon(&remora), Some(glyph::HOURGLASS));
        assert_eq!(
            words(&remora, Lang::De, true).as_deref(),
            Some("2 Altersmarken")
        );
        assert_eq!(
            words(&remora, Lang::En, true).as_deref(),
            Some("2 age counters")
        );
        remora.counters[0].count = 1;
        assert_eq!(
            words(&remora, Lang::De, true).as_deref(),
            Some("1 Altersmarke")
        );
        object.counters.clear();
        assert_eq!(words(&object, Lang::De, false), None);
    }

    /// Report 01a23845: a stun counter keeps a permanent tapped (CR 122.1d),
    /// so the table names it, in full at both sizes and without taking the
    /// charge counter's icon from it.
    #[test]
    fn stun_counters_are_named_on_the_table() {
        let mut ring = crate::registry_printed(1, 0, "Sol Ring");
        ring.counters.push(baylee_view::CounterEntry {
            kind: baylee_view::CounterKind::Stun,
            count: 1,
        });
        assert_eq!(
            words(&ring, Lang::De, false).as_deref(),
            Some("1 Betäubungsmarke")
        );
        assert_eq!(
            words(&ring, Lang::En, true).as_deref(),
            Some("1 stun counter")
        );
        assert_eq!(counter_icon(&ring), None, "no icon of its own");
        ring.counters[0].count = 2;
        assert_eq!(
            words(&ring, Lang::En, false).as_deref(),
            Some("2 stun counters")
        );
        ring.counters.push(baylee_view::CounterEntry {
            kind: baylee_view::CounterKind::Charge,
            count: 3,
        });
        assert_eq!(
            words(&ring, Lang::De, false).as_deref(),
            Some("2 Betäubungsmarken · 3 ")
        );
        assert_eq!(counter_icon(&ring), Some(glyph::CHARGE));
        ring.counters[0].count = 0;
        assert_eq!(words(&ring, Lang::De, false).as_deref(), Some("3 "));
    }

    /// Report 01a23845: Ojutai, Soul of Winter tapped a permanent that
    /// "doesn't untap during its controller's next untap step", and the
    /// table said so nowhere. The view's flag is named at both sizes, before
    /// the counters, and the label goes with the flag.
    #[test]
    fn a_permanent_kept_from_untapping_says_so() {
        let mut bear = crate::registry_printed(1, 0, "Grizzly Bears");
        assert_eq!(words(&bear, Lang::En, false), None);
        bear.does_not_untap = true;
        assert_eq!(
            words(&bear, Lang::De, false).as_deref(),
            Some("Enttappt nicht")
        );
        assert_eq!(
            words(&bear, Lang::En, true).as_deref(),
            Some("Doesn't untap")
        );
        bear.counters.push(baylee_view::CounterEntry {
            kind: baylee_view::CounterKind::Stun,
            count: 1,
        });
        assert_eq!(
            words(&bear, Lang::En, false).as_deref(),
            Some("Doesn't untap · 1 stun counter")
        );
        bear.does_not_untap = false;
        assert_eq!(
            words(&bear, Lang::En, false).as_deref(),
            Some("1 stun counter")
        );
    }

    /// Reports 21 and 30: a permanent that lost all its abilities is labelled
    /// "No abilities", first; a leveler says its level, short ("LV 5") and,
    /// with detail, in full ("5 level counters"). An object with neither
    /// has no label.
    #[test]
    fn a_permanent_without_abilities_or_with_a_level_says_so() {
        use baylee_view::{CounterEntry, CounterKind, ObjectStatus};
        let mut object = crate::registry_printed(1, 0, "Reflections of Littjara");
        assert_eq!(words(&object, Lang::En, false), None, "neither: no label");
        assert_eq!(words(&object, Lang::De, true), None);

        object.status = ObjectStatus::NO_ABILITIES;
        assert_eq!(
            words(&object, Lang::En, false).as_deref(),
            Some("No abilities")
        );
        assert_eq!(
            words(&object, Lang::De, false).as_deref(),
            Some("Keine Fähigkeiten")
        );

        object.status = ObjectStatus::NONE;
        object.counters.push(CounterEntry {
            kind: CounterKind::Level,
            count: 5,
        });
        assert_eq!(words(&object, Lang::En, false).as_deref(), Some("LV 5"));
        assert_eq!(
            words(&object, Lang::En, true).as_deref(),
            Some("5 level counters")
        );
        assert_eq!(words(&object, Lang::De, false).as_deref(), Some("St. 5"));
        assert_eq!(
            words(&object, Lang::De, true).as_deref(),
            Some("5 Stufenmarken")
        );
        object.counters[0].count = 0;
        assert_eq!(
            words(&object, Lang::En, false),
            None,
            "level 0 says nothing"
        );

        // Both at once: "No abilities" comes first.
        object.counters[0].count = 5;
        object.status = ObjectStatus::NO_ABILITIES;
        assert_eq!(
            words(&object, Lang::En, false).as_deref(),
            Some("No abilities \u{b7} LV 5")
        );
    }

    #[test]
    fn class_levels_and_level_counters_have_distinct_labels() {
        use baylee_view::{CounterEntry, CounterKind};

        let mut class = crate::registry_printed(1, 0, "Druid Class");
        class.class_level = Some(1);
        assert_eq!(
            words(&class, Lang::En, false).as_deref(),
            Some("Class level 1")
        );
        assert_eq!(
            words(&class, Lang::De, false).as_deref(),
            Some("Klassenstufe 1")
        );

        class.class_level = Some(3);
        class.counters.push(CounterEntry {
            kind: CounterKind::Level,
            count: 1,
        });
        assert_eq!(
            words(&class, Lang::En, true).as_deref(),
            Some("Class level 3 · 1 level counter")
        );
    }

    #[test]
    fn chosen_type_label_is_localized_and_does_not_invent_a_choice() {
        let mut object = crate::registry_printed(1, 0, "Reflections of Littjara");
        assert_eq!(words(&object, Lang::De, false), None);
        object.chosen_subtype = Some(subtypes::creature::ALLY);
        assert_eq!(
            words(&object, Lang::De, false).as_deref(),
            Some("Verbündeter")
        );
        assert_eq!(words(&object, Lang::En, false).as_deref(), Some("Ally"));

        object.chosen_subtype = None;
        object.chosen_color = Some(baylee_core::mana::ManaColor::Blue);
        assert_eq!(words(&object, Lang::De, false).as_deref(), Some("Blau"));
        assert_eq!(words(&object, Lang::En, false).as_deref(), Some("Blue"));
    }

    #[test]
    fn a_needle_s_label_names_the_card_it_was_given() {
        let mut object = crate::registry_printed(1, 0, "Pithing Needle");
        assert_eq!(
            words(&object, Lang::En, false),
            None,
            "no name before one is chosen"
        );
        object.chosen_name = Some(baylee_view::NamedFace {
            card: baylee_cards::decks::by_name("Malakir Rebirth").expect("in the pool"),
            face: 1,
        });
        assert_eq!(
            words(&object, Lang::En, false).as_deref(),
            Some("Named: Malakir Mire"),
            "the face that was named, the back one here"
        );
        assert_eq!(
            words(&object, Lang::De, false).as_deref(),
            Some("Genannt: Malakir Mire")
        );
    }
    #[test]
    fn a_rooms_label_names_the_doors_still_locked() {
        let mut object = crate::registry_printed(1, 0, "Walk-In Closet");
        assert_eq!(
            words(&object, Lang::En, false),
            None,
            "not a Room permanent yet"
        );
        object.unlocked_doors = Some([true, false]);
        assert_eq!(
            words(&object, Lang::En, false).as_deref(),
            Some("Locked: Forgotten Cellar")
        );
        assert_eq!(
            words(&object, Lang::De, false).as_deref(),
            Some("Versperrt: Forgotten Cellar")
        );
        object.unlocked_doors = Some([false, false]);
        assert_eq!(
            words(&object, Lang::En, false).as_deref(),
            Some("Locked: Walk-In Closet, Forgotten Cellar"),
            "entered uncast, both doors shut"
        );
        object.unlocked_doors = Some([true, true]);
        assert_eq!(words(&object, Lang::En, false), None, "every door open");
    }

    #[test]
    fn persistent_label_updates_its_language_and_leaves_with_its_permanent() {
        let mut app = App::new();
        let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
        let mut object = crate::registry_printed(1, 0, "Reflections of Littjara");
        object.chosen_subtype = Some(subtypes::creature::ALLY);
        view.battlefield.push(object);
        let fonts = UiFonts {
            text: default(),
            medium: default(),
            bold: default(),
            italic: default(),
            medium_italic: default(),
            serif: default(),
            serif_italic: default(),
            icons: default(),
            signs: default(),
            mana: default(),
        };
        app.insert_resource(Duel {
            view: Some(view),
            ..default()
        })
        .insert_resource(ClientSettings::default())
        .insert_resource(fonts)
        .init_resource::<table::ShownRig>()
        .add_systems(Update, sync);
        app.update();
        let (entity, text) = app
            .world_mut()
            .query_filtered::<(Entity, &Text), With<ChosenTypeLabel>>()
            .single(app.world())
            .map(|(entity, text)| (entity, text.0.clone()))
            .unwrap();
        assert_eq!(text, "Ally");
        app.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
        app.update();
        assert_eq!(app.world().get::<Text>(entity).unwrap().0, "Verbündeter");
        app.world_mut()
            .resource_mut::<Duel>()
            .view
            .as_mut()
            .unwrap()
            .battlefield
            .clear();
        app.update();
        assert!(app.world().get_entity(entity).is_err());
    }

    #[test]
    fn a_dungeon_in_the_command_zone_carries_its_active_room_badge() {
        use baylee_client_core::test_support::{ViewBuilder, token};
        let mut dungeon = token(7, 0, "Tomb of Annihilation — Oubliette", 0, 0);
        dungeon.types = baylee_core::types::TypeSet::DUNGEON;
        dungeon.power = None;
        dungeon.toughness = None;
        let mut duel = Duel::default();
        duel.receive_view(ViewBuilder::new(2).with_command(0, vec![dungeon]).build());
        let short = wanted_labels(&duel, &changes_of(&duel), Lang::En, false);
        assert_eq!(short.len(), 1);
        assert_eq!(short[0].1, "2/4 Oubliette");
        let detailed = wanted_labels(&duel, &changes_of(&duel), Lang::En, true);
        assert_eq!(
            detailed[0].1,
            "2/4 Oubliette — Discard a card and sacrifice a creature, an artifact, and a land."
        );
    }

    #[test]
    fn chosen_card_type_second_subtype_number_and_linked_exile_are_labelled() {
        use baylee_client_core::test_support::ViewBuilder;
        let mut object = crate::registry_printed(1, 0, "Serra's Emissary");
        object.chosen_card_type = Some(baylee_core::types::TypeSet::CREATURE);
        assert_eq!(words(&object, Lang::En, false).as_deref(), Some("Creature"));
        assert_eq!(words(&object, Lang::De, false).as_deref(), Some("Kreatur"));

        object.chosen_card_type = None;
        object.chosen_subtype = Some(subtypes::land::ISLAND);
        object.second_chosen_subtype = Some(subtypes::land::MOUNTAIN);
        assert_eq!(
            words(&object, Lang::En, false).as_deref(),
            Some("Island, Mountain")
        );
        assert_eq!(
            words(&object, Lang::De, false).as_deref(),
            Some("Insel, Gebirge")
        );

        object.chosen_subtype = None;
        object.second_chosen_subtype = None;
        object.chosen_number = Some(5);
        assert_eq!(
            words(&object, Lang::En, false).as_deref(),
            Some("Chosen: 5")
        );
        assert_eq!(
            words(&object, Lang::De, false).as_deref(),
            Some("Gewählt: 5")
        );

        let mut lens = crate::registry_printed(2, 0, "Extraplanar Lens");
        let island = crate::registry_printed(3, 0, "Island");
        lens.linked_exile = vec![island.id];
        let mut duel = Duel::default();
        duel.receive_view(
            ViewBuilder::new(2)
                .with_battlefield(0, vec![lens])
                .with_exile(0, vec![island])
                .build(),
        );
        let labels = wanted_labels(&duel, &changes_of(&duel), Lang::En, false);
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].1, "Island");
    }
}
