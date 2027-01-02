//! Files in the conversation, and the sheet a picture goes out from.
use super::{
    ChatUi, Failure, FileId, Files, LIGHT, Lang, LineKey, Media, P, Policy, Press, Social,
    SocialHost, Transfer, api,
    edit::{Change, count},
    kept::Name,
    line, stage, video, voice,
};
use crate::{
    ambience::Feel,
    card_loading::spinner,
    hud::{UiFonts, glyph, icon_tf, logpanel::TEXT_OWN_HEIGHT, tf, tf_bold},
    settings::ChatLayout,
    shellkit::tokens,
    social::{
        hint_bundle, sheet,
        zoom::{self, fpx, z, zpx},
    },
    ui_button::UiButton,
};
use baylee_client_core::{sizewords::size, social::media::days_kept};
use bevy::{
    prelude::*,
    ui::{CalculatedClip, UiGlobalTransform},
};

#[derive(Component)]
pub(super) struct Place {
    key: LineKey,
    /// What its file is called here, worked out once.
    file: Option<(FileId, Option<Name>)>,
    drawn: Option<(u64, bool, bool, bool, bool, Lang)>,
}

/// How far a transfer has come, patched without drawing the sheet again.
#[derive(Component)]
pub(super) enum Progress {
    Words,
    Bar,
}

/// How much of a line's video has come.
#[derive(Component)]
pub(super) struct Coming(LineKey);

/// How a control stands out from what it lies on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tone {
    Plain,
    /// The step that is usually taken.
    Lead,
    /// Cannot be taken back.
    Danger,
    /// On a picture.
    Over,
    /// Words alone, until the pointer is on them.
    Quiet,
    /// Cannot be pressed yet.
    Off,
}

pub(in crate::social) fn place(c: &mut Commands, parent: Entity, key: &LineKey) {
    let slot = c
        .spawn((
            Place {
                key: key.clone(),
                file: None,
                drawn: None,
            },
            Node {
                max_width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: zpx(5.),
                align_items: AlignItems::FlexStart,
                ..default()
            },
        ))
        .id();
    c.entity(parent).add_child(slot);
}

/// A file's own words, without the one that stands for it in a client which
/// cannot show files.
pub(in crate::social) fn caption(text: &str) -> &str {
    text.strip_prefix('[')
        .and_then(|rest| rest.split_once(']'))
        .map_or(text, |(_, own)| own.trim())
}

pub(super) fn reason(f: Failure) -> P {
    match f {
        Failure::Gone => P::MediaGone,
        Failure::Broken => P::MediaBroken,
        Failure::Busy => P::MediaBusy,
        Failure::Refused => P::MediaRefused,
        Failure::Uncertain => P::MediaUncertain,
        Failure::Evidence => P::MediaEvidenceFailed,
    }
}

/// Why a file is not there: its days at Baylee Central are over, or it went
/// before. Nobody is told which other device may still have it.
fn gone(lang: Lang, sent: u64, now: u64) -> String {
    let days = days_kept();
    if now.saturating_sub(sent) >= u64::from(days) * 86_400_000 {
        P::MediaExpired.fill(lang, &[&days.to_string()])
    } else {
        P::MediaTaken.text(lang).to_owned()
    }
}

/// A square control with a sign, named by its tooltip.
pub(super) fn tool(
    c: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    tip: &str,
    press: Press,
    tone: Tone,
) -> Entity {
    let (rest, hot, ink) = match tone {
        Tone::Plain | Tone::Quiet => (Color::NONE, tokens::HOVER, tokens::INK),
        Tone::Off => (Color::NONE, Color::NONE, tokens::MUTED),
        Tone::Lead => (
            tokens::ACCENT.with_alpha(0.25),
            tokens::ACCENT.with_alpha(0.42),
            tokens::ACCENT,
        ),
        Tone::Danger => (Color::NONE, tokens::DANGER.with_alpha(0.22), tokens::DANGER),
        Tone::Over => (
            Color::srgba(0., 0., 0., 0.55),
            Color::srgba(0., 0., 0., 0.82),
            tokens::INK,
        ),
    };
    let side = fpx(34.);
    c.spawn((
        UiButton,
        press,
        Node {
            width: side,
            height: side,
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: if tone == Tone::Over {
                BorderRadius::MAX
            } else {
                BorderRadius::all(zpx(tokens::RADIUS_CONTROL))
            },
            ..default()
        },
        BackgroundColor(rest),
        Feel::tinting_to(rest, hot),
        hint_bundle(tip),
        children![(
            Text::new(mark.to_string()),
            icon_tf(fonts, z(14.)),
            TextColor(ink),
            Pickable::IGNORE,
        )],
    ))
    .id()
}

/// A control with its word, and a sign where that helps to find it.
pub(super) fn action(
    c: &mut Commands,
    fonts: &UiFonts,
    mark: Option<char>,
    label: &str,
    press: Press,
    tone: Tone,
) -> Entity {
    let (rest, hot, edge, ink) = match tone {
        Tone::Plain => (tokens::CONTROL, tokens::HOVER, tokens::BORDER, tokens::INK),
        Tone::Quiet => (Color::NONE, tokens::HOVER, Color::NONE, tokens::INK),
        Tone::Off => (
            Color::NONE,
            Color::NONE,
            tokens::BORDER.with_alpha(0.5),
            tokens::MUTED,
        ),
        Tone::Lead => (
            tokens::ACCENT.with_alpha(0.25),
            tokens::ACCENT.with_alpha(0.42),
            tokens::ACCENT,
            tokens::INK,
        ),
        Tone::Danger => (
            tokens::DANGER.with_alpha(0.2),
            tokens::DANGER.with_alpha(0.38),
            tokens::DANGER,
            tokens::INK,
        ),
        Tone::Over => (
            Color::srgba(0., 0., 0., 0.62),
            Color::srgba(0., 0., 0., 0.85),
            tokens::INK.with_alpha(0.3),
            tokens::INK,
        ),
    };
    let id = c
        .spawn((
            UiButton,
            press,
            Node {
                min_height: fpx(34.),
                max_width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: zpx(8.),
                padding: UiRect::axes(zpx(14.), zpx(5.)),
                border: UiRect::all(zpx(1.)),
                border_radius: if tone == Tone::Over {
                    BorderRadius::MAX
                } else {
                    BorderRadius::all(zpx(tokens::RADIUS_CONTROL))
                },
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(rest),
            BorderColor::all(edge),
            Feel::tinting_to(rest, hot),
        ))
        .id();
    if let Some(mark) = mark {
        let sign = c
            .spawn((
                Text::new(mark.to_string()),
                icon_tf(fonts, z(12.)),
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(id).add_child(sign);
    }
    let font = if tone == Tone::Lead {
        tf_bold(fonts, z(13.))
    } else {
        tf(fonts, z(13.))
    };
    let word = c
        .spawn((
            Text::new(label),
            font,
            TextColor(ink),
            Node {
                flex_shrink: 1.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(id).add_child(word);
    id
}

/// Children in a row or a column, with the kit's gap.
pub(super) fn group(c: &mut Commands, kids: &[Entity], node: Node) -> Entity {
    c.spawn((node, Pickable::IGNORE)).add_children(kids).id()
}

/// What is asked about, small, before the field that is written in.
fn beside(c: &mut Commands, small: Option<Entity>, field: Entity) -> Entity {
    let Some(small) = small else { return field };
    c.entity(field).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Auto;
        n.min_width = px(0);
        n.flex_grow = 1.;
        n.flex_basis = px(0);
    });
    group(
        c,
        &[small, field],
        Node {
            width: percent(100),
            column_gap: zpx(12.),
            ..default()
        },
    )
}

/// A sign and a few words in place of a file. They are one text, as a message
/// is: a row of two would not know how wide the words may be before they wrap.
pub(super) fn instead(
    c: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    words: &str,
    ink: Color,
) -> Entity {
    c.spawn((
        Text::new(mark.to_string()),
        icon_tf(fonts, z(13.)),
        TextColor(ink),
        Node {
            flex_shrink: 1.,
            overflow: TEXT_OWN_HEIGHT,
            ..default()
        },
        Pickable::IGNORE,
        children![(
            TextSpan::new(format!("  {words}")),
            tf(fonts, z(13.)),
            TextColor(ink),
        )],
    ))
    .id()
}

/// A picture's own proportions, in the room a line gives it.
pub(super) fn fitted(w: u32, h: u32) -> Vec2 {
    let most = if zoom::a_sheet() {
        Vec2::new(210., 150.)
    } else if zoom::layout() == ChatLayout::Roomy {
        Vec2::new(280., 230.)
    } else {
        Vec2::new(190., 130.)
    };
    let size = Vec2::new(count(w.max(1)), count(h.max(1)));
    size * (most / size).min_element().min(1.)
}

/// A few words in the lower left corner of a picture, `up` over its foot.
pub(super) fn badge(c: &mut Commands, fonts: &UiFonts, words: String, up: f32) -> Entity {
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: zpx(6.),
            bottom: zpx(up),
            padding: UiRect::axes(zpx(7.), zpx(2.)),
            border_radius: BorderRadius::all(zpx(9.)),
            ..default()
        },
        BackgroundColor(Color::srgba(0., 0., 0., 0.6)),
        Pickable::IGNORE,
        children![(
            Text::new(words),
            tf(fonts, z(11.)),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        )],
    ))
    .id()
}

/// The round sign that says a press plays it. The press belongs to what it
/// lies on.
pub(super) fn sign(c: &mut Commands, fonts: &UiFonts, size: f32) -> Entity {
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: zpx(size),
            height: zpx(size),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            // The triangle's weight lies left of its middle.
            padding: UiRect::left(zpx(size * 0.07)),
            border: UiRect::all(zpx(1.5)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgba(0., 0., 0., 0.62)),
        BorderColor::all(tokens::INK.with_alpha(0.75)),
        Pickable::IGNORE,
        children![(
            Text::new(glyph::PLAY),
            icon_tf(fonts, z(size * 0.37)),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        )],
    ))
    .id()
}

/// What lies over a video's picture: how long it is, and the way to see it.
/// The press belongs to the whole picture.
fn film(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    picture: Entity,
    (file, key): (&Media, &LineKey),
    (here, coming): (bool, bool),
) {
    let long = voice::duration(file.description.ms);
    let words = if here {
        long
    } else {
        let (width, height) = (file.description.width, file.description.height);
        // An upright picture has no room for both beside each other.
        let gap = if fitted(width, height).x < 120. {
            "\n"
        } else {
            "  ·  "
        };
        format!("{long}{gap}{}", size(lang, file.len.into()))
    };
    let badge = badge(c, fonts, words, 6.);
    c.entity(picture).add_child(badge);
    let over = if coming {
        let turning = spinner(c, z(26.));
        let share = c
            .spawn((
                Coming(key.clone()),
                Text::default(),
                tf_bold(fonts, z(11.)),
                TextColor(tokens::INK),
                Pickable::IGNORE,
            ))
            .id();
        group(
            c,
            &[turning, share],
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: zpx(4.),
                ..default()
            },
        )
    } else {
        sign(c, fonts, 46.)
    };
    c.entity(picture).add_child(over);
    if !coming {
        let press = if here {
            Press::Full(key.clone())
        } else {
            Press::Show(key.clone(), false)
        };
        let tip = hint_bundle(P::VoicePlay.text(lang));
        c.entity(picture).insert((UiButton, press, tip));
    }
}

/// A frame of at least a finger's size with the picture in its middle.
pub(super) fn tile(c: &mut Commands, image: Handle<Image>, size: Vec2) -> Entity {
    let picture = c
        .spawn((
            // The impression has four by three texels for a picture of any shape.
            ImageNode::new(image).with_mode(NodeImageMode::Stretch),
            Node {
                width: zpx(size.x),
                height: zpx(size.y),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(zpx(10.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.spawn((
        Node {
            width: zpx(size.x.max(44.)),
            height: zpx(size.y.max(44.)),
            max_width: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(zpx(10.)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(Color::srgba(0., 0., 0., 0.28)),
        Outline::new(zpx(1.), px(0), tokens::INK.with_alpha(0.14)),
    ))
    .add_child(picture)
    .id()
}

/// Nothing of `sender` after this picture waits to be shown.
fn last_waiting(m: &Social, files: &Files, key: &LineKey, sender: &str) -> bool {
    let Some(held) = m.conversation(&key.conv) else {
        return false;
    };
    held.lines
        .iter()
        .rev()
        .find(|l| {
            line(m, &l.key).is_some_and(|(file, from)| {
                from == sender
                    && file.description.what != api::Kind::Voice
                    && (files.gone.is_empty() || !files.gone.contains(&file.file_id()))
                    && !files.failed.contains_key(&l.key)
                    && !files.once.contains(&l.key)
            })
        })
        .is_some_and(|l| l.key == *key)
}

#[allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::too_many_lines
)] // One Bevy pass over visible chat rows.
pub(super) fn refresh(
    mut c: Commands,
    mut host: ResMut<SocialHost>,
    ui: Res<ChatUi>,
    fonts: Res<UiFonts>,
    zoom: Res<zoom::Zoom>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    images: Option<ResMut<Assets<Image>>>,
    mut slots: Query<(
        Entity,
        &mut Place,
        &ComputedNode,
        &UiGlobalTransform,
        Option<&CalculatedClip>,
        &InheritedVisibility,
    )>,
) {
    if !ui.shown() {
        return;
    }
    let host = host.bypass_change_detection();
    let (Some(m), Some(mut images)) = (host.machine.as_ref(), images) else {
        return;
    };
    let files = &mut host.files;
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let _scope = zoom::Scope::new(*zoom);
    for (id, mut slot, node, pos, clip, visible) in &mut slots {
        let key = &slot.key.clone();
        let Some((file, sender)) = line(m, key) else {
            if slot.drawn.is_some() {
                c.entity(id).despawn_related::<Children>();
                slot.drawn = None;
            }
            continue;
        };
        let own = sender == m.me().tag;
        if own {
            files.landed(key, file.id);
        }
        let prefs = &m.prefs().pictures;
        let sound = file.description.what == api::Kind::Voice;
        let video = file.description.what == api::Kind::Video;
        let friend = m.contacts().is_friend(sender);
        // A recording comes when it is played, and a picture once the player
        // asked for it. What was let go of for others waits for a press too.
        let asked = files.once.contains(key);
        let (id_here, name) = match slot.file {
            Some((id, Some(name))) => (id, Some(name)),
            Some((id, None)) => (id, files.kept.name(&id)),
            None => {
                let id = file.file_id();
                (id, files.kept.name(&id))
            }
        };
        slot.file = Some((id_here, name));
        // What is on this device needs no service.
        let kept = files.kept.here(name).is_some();
        let ready = ui.media_ready
            || kept
            || files.history.contains_key(key)
            || files.failed.contains_key(key)
            || m.me().gateway.is_empty();
        let show = ready && (sound || own || prefs.policy != Policy::Never);
        let allowed =
            show && (asked || (!files.parked.contains(key) && prefs.opens(sender, own, friend)));
        // Offered once, under the last picture that waits, not under each.
        let always = show
            && !allowed
            && friend
            && prefs.policy == Policy::Ask
            && !prefs.allowed.contains(sender)
            && last_waiting(m, files, key, sender);
        let stamp = (files.lines, allowed, show, always, kept, lang);
        let rect = Rect::from_center_size(pos.translation, node.size());
        let looked_at = allowed
            && visible.get()
            && ui.sheet.is_none()
            && clip
                .and_then(crate::shellkit::clip_bounds)
                .is_none_or(|bounds| !bounds.intersect(rect).is_empty());
        if looked_at && !video && file.description.frames > 1 {
            files.sees(key);
        }
        // A large video waits for a press only while it has to be fetched.
        let comes = asked || !(sound || video && file.len > LIGHT && !kept);
        if looked_at
            && comes
            && let Some(bridge) = &host.central
        {
            files.read(&bridge.handle, key, (file, name), ui.media_ready);
        }
        if slot.drawn == Some(stamp) {
            continue;
        }
        slot.drawn = Some(stamp);
        c.entity(id).despawn_related::<Children>();
        let (mark, name) = if sound {
            (glyph::MICROPHONE, P::VoiceMessage)
        } else if video {
            (glyph::VIDEO, P::VideoMessage)
        } else {
            (glyph::IMAGE, P::MediaPicture)
        };
        if !show {
            let words = instead(&mut c, &fonts, mark, name.text(lang), tokens::MUTED);
            c.entity(id).add_child(words);
            continue;
        }
        let error = if files.gone.contains(&id_here) {
            Some(Failure::Gone)
        } else {
            files.failed.get(key).copied()
        };
        if let Some(error) = error {
            let at = m.conversation(&key.conv).and_then(|c| c.line(&key.id));
            let said = if error == Failure::Gone {
                gone(lang, at.map_or(0, |line| line.at), crate::social::now_ms())
            } else {
                reason(error).text(lang).to_owned()
            };
            let words = instead(&mut c, &fonts, mark, &said, tokens::MUTED);
            c.entity(id).add_child(words);
            if error == Failure::Busy {
                let again = tool(
                    &mut c,
                    &fonts,
                    glyph::REFRESH,
                    P::SendAgain.text(lang),
                    Press::Again(key.clone()),
                    Tone::Plain,
                );
                c.entity(id).add_child(again);
            }
            continue;
        }
        if sound {
            voice::row(&mut c, &fonts, lang, files, key, &file.description, own, id);
            continue;
        }
        let d = &file.description;
        let view = files.history.get(key).filter(|_| allowed);
        let image = view.map_or_else(
            || images.add(super::impression(&d.preview)),
            |v| v.tile.clone(),
        );
        let picture = tile(&mut c, image, fitted(d.width, d.height));
        c.entity(id).add_child(picture);
        if video {
            let coming = view.is_none() && allowed && comes;
            let here = view.is_some();
            film(&mut c, &fonts, lang, picture, (file, key), (here, coming));
        } else if view.is_some() {
            c.entity(picture).insert((
                UiButton,
                Press::Full(key.clone()),
                hint_bundle(P::MediaOpen.text(lang)),
            ));
        } else if allowed {
            let turning = spinner(&mut c, z(22.));
            c.entity(picture).add_child(turning);
            c.entity(turning)
                .entry::<Node>()
                .and_modify(|mut n| n.position_type = PositionType::Absolute);
        } else {
            let show = action(
                &mut c,
                &fonts,
                Some(glyph::EYE),
                P::MediaShow.text(lang),
                Press::Show(key.clone(), false),
                Tone::Over,
            );
            c.entity(show)
                .entry::<Node>()
                .and_modify(|mut n| n.position_type = PositionType::Absolute);
            c.entity(picture).add_child(show);
        }
        if always {
            let always = c
                .spawn((
                    UiButton,
                    Press::Show(key.clone(), true),
                    Node {
                        max_width: percent(100),
                        min_height: zoom::least(),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![(
                        Text::new(P::MediaAlways.text(lang)),
                        tf(&fonts, z(12.)),
                        TextColor(tokens::ACCENT),
                        Underline,
                        Pickable::IGNORE,
                    )],
                ))
                .id();
            c.entity(id).add_child(always);
        }
    }
}

/// The transfer's progress, where it is drawn.
pub(super) fn progress(
    host: Res<SocialHost>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut marks: Query<(&Progress, Option<&mut Text>, &mut Node)>,
    mut coming: Query<(&Coming, &mut Text), Without<Progress>>,
) {
    for (line, mut text) in &mut coming {
        let flight = host.files.reads.get(&line.0);
        let (come, all) = flight.map_or((0, 0), super::Flight::progress);
        let share = u64::from(come) * 100 / u64::from(all.max(1));
        let words = if all == 0 {
            String::new()
        } else {
            format!("{share} %")
        };
        if text.0 != words {
            text.0 = words;
        }
    }
    if marks.is_empty() {
        return;
    }
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let done = host.files.page.transfer.hundredths();
    let words = sent(lang, done);
    for (mark, text, mut node) in &mut marks {
        match mark {
            Progress::Words => {
                if let Some(mut text) = text
                    && text.0 != words
                {
                    text.0.clone_from(&words);
                }
            }
            Progress::Bar => {
                let width = percent(f32::from(done.unwrap_or_default()));
                if node.width != width {
                    node.width = width;
                }
            }
        }
    }
}

fn sent(lang: Lang, done: Option<u8>) -> String {
    let waiting = P::MediaWaiting.text(lang);
    done.map_or_else(|| waiting.to_owned(), |n| format!("{waiting}  {n} %"))
}

/// A turning sign, the progress in words and as a line.
pub(super) fn busy(c: &mut Commands, fonts: &UiFonts, lang: Lang, files: &Files) -> Entity {
    let done = files.page.transfer.hundredths();
    let turning = spinner(c, z(16.));
    let words = sheet::words(c, fonts, sent(lang, done), tokens::INK, 13.);
    c.entity(words).insert((Progress::Words, Node::default()));
    let track = c
        .spawn((
            Node {
                flex_grow: 1.,
                min_width: zpx(40.),
                height: zpx(4.),
                border_radius: BorderRadius::MAX,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::INK.with_alpha(0.14)),
            children![(
                Progress::Bar,
                Node {
                    width: percent(f32::from(done.unwrap_or_default())),
                    height: percent(100),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(tokens::ACCENT),
            )],
        ))
        .id();
    group(
        c,
        &[turning, words, track],
        Node {
            flex_grow: 1.,
            min_width: px(0),
            min_height: zoom::least(),
            align_items: AlignItems::Center,
            column_gap: zpx(10.),
            ..default()
        },
    )
}

impl Files {
    pub(in crate::social) fn title(&self, lang: Lang) -> String {
        let p = &self.page;
        if p.report {
            P::ReportMessage
        } else if p.crop {
            P::MediaCrop
        } else if p.sound {
            P::VoiceMessage
        } else if p.film {
            P::VideoMessage
        } else {
            P::MediaPicture
        }
        .text(lang)
        .into()
    }

    pub(in crate::social) fn mark(&self) -> char {
        let p = &self.page;
        if p.report {
            glyph::FLAG
        } else if p.delete {
            glyph::TRASH
        } else if p.crop {
            glyph::CROP
        } else if p.film {
            glyph::VIDEO
        } else {
            glyph::IMAGE
        }
    }

    /// The sheet is a question about a file of the conversation.
    pub(in crate::social) fn asks(&self) -> bool {
        self.page.line.is_some()
    }

    /// Something is on its way that the player can only wait for or cancel.
    pub(super) fn waits(&self) -> bool {
        let p = &self.page;
        self.task.is_some()
            || p.picking
            || p.clip.as_ref().is_some_and(video::part::Clip::waits)
            || matches!(p.transfer, Transfer::Sealing(_) | Transfer::Sending(..))
    }

    /// What went wrong or what was done, in the sheet's own words.
    pub(super) fn said(&self) -> Option<P> {
        let p = &self.page;
        match p.transfer {
            Transfer::Failed(Failure::Evidence) if p.sound => Some(P::VoiceEvidenceFailed),
            Transfer::Failed(Failure::Evidence) if p.film => Some(P::VideoEvidenceFailed),
            Transfer::Failed(error) => Some(reason(error)),
            _ if p.refused => Some(P::VoiceRefused),
            _ => p.notice,
        }
    }

    /// Whether another try can help.
    pub(super) fn again(&self) -> Option<P> {
        let p = &self.page;
        match p.transfer {
            _ if p.target.is_none()
                || self.waits()
                || (p.source.is_none() && p.samples.is_none() && p.clip.is_none()) =>
            {
                None
            }
            Transfer::Prepared => Some(P::LinkSendNow),
            Transfer::Failed(Failure::Evidence | Failure::Refused) => None,
            Transfer::Failed(_) => Some(P::SendAgain),
            _ => None,
        }
    }

    pub(in crate::social) fn draw(
        &self,
        c: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        m: &Social,
        kids: &mut Vec<Entity>,
    ) {
        let page = &self.page;
        if page.line.is_some() {
            self.ask(c, fonts, lang, m, kids);
            return;
        }
        let word = |p: P| p.text(lang);
        let phone = zoom::a_sheet();
        let mut side = Vec::new();
        if let Some(phrase) = self.said() {
            side.push(sheet::words(
                c,
                fonts,
                word(phrase).into(),
                tokens::INK,
                13.,
            ));
        }
        if !page.crop && self.typing().is_some() {
            side.push(self.field(c, fonts, word(P::LinkCaption)));
        }
        let tools = self.tools(c, fonts, lang);
        let answers = self.answers(c, fonts, lang);
        let flow = |justify, grow| Node {
            flex_grow: grow,
            min_width: px(0),
            align_items: AlignItems::Center,
            justify_content: justify,
            flex_wrap: FlexWrap::Wrap,
            column_gap: zpx(8.),
            row_gap: zpx(6.),
            ..default()
        };
        let tools = group(
            c,
            &tools,
            Node {
                // Two signs stay side by side. The shapes may need two lines.
                flex_shrink: if page.crop { 1. } else { 0. },
                flex_wrap: if page.crop {
                    FlexWrap::Wrap
                } else {
                    FlexWrap::NoWrap
                },
                ..flow(JustifyContent::FlexStart, 0.)
            },
        );
        let answers = group(c, &answers, flow(JustifyContent::FlexEnd, 1.));
        if phone && page.image.is_some() {
            // The picture has the height, and what is done with it a column.
            let stage = self.staged(c, fonts, lang, (vh(66.), vh(44.)));
            c.entity(stage).entry::<Node>().and_modify(|mut n| {
                n.width = Val::Auto;
                n.flex_grow = 1.;
                n.flex_basis = px(0);
            });
            side.push(tools);
            side.push(answers);
            let column = group(
                c,
                &side,
                Node {
                    width: percent(34),
                    flex_shrink: 0.,
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: zpx(8.),
                    ..default()
                },
            );
            kids.push(group(
                c,
                &[stage, column],
                Node {
                    width: percent(100),
                    column_gap: zpx(12.),
                    ..default()
                },
            ));
            return;
        }
        if page.image.is_some() {
            kids.push(self.staged(c, fonts, lang, (zpx(380.), zpx(336.))));
        }
        kids.append(&mut side);
        kids.push(group(
            c,
            &[tools, answers],
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: zpx(12.),
                row_gap: zpx(8.),
                ..default()
            },
        ));
    }

    /// The stage, so high for a picture and for a video, which has its strip
    /// under it.
    fn staged(
        &self,
        c: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        (picture, film): (Val, Val),
    ) -> Entity {
        if self.page.clip.is_some() {
            video::part::build(c, fonts, lang, &self.page, film)
        } else {
            stage::build(c, &self.page, picture)
        }
    }

    /// The picture can still be turned and cropped.
    fn editing(&self) -> bool {
        self.page.image.is_some() && !self.page.film && !self.waits()
    }

    fn tools(&self, c: &mut Commands, fonts: &UiFonts, lang: Lang) -> Vec<Entity> {
        let page = &self.page;
        let word = |p: P| p.text(lang);
        let editing = self.editing();
        let mut tools = Vec::new();
        if editing && page.crop {
            for (label, ratio) in [
                (word(P::MediaFree), None),
                ("1:1", Some((1, 1))),
                ("4:3", Some((4, 3))),
                ("16:9", Some((16, 9))),
            ] {
                let lit = match (ratio, page.edit.ratio) {
                    (Some((a, b)), Some(now)) => now == (a, b) || now == (b, a),
                    (None, None) => true,
                    _ => false,
                };
                let tone = if lit { Tone::Lead } else { Tone::Plain };
                tools.push(action(
                    c,
                    fonts,
                    None,
                    label,
                    Press::Edit(Change::Ratio(ratio)),
                    tone,
                ));
            }
        } else if editing {
            tools.push(tool(
                c,
                fonts,
                glyph::CROP,
                word(P::MediaCrop),
                Press::Crop(true),
                Tone::Plain,
            ));
        }
        if editing {
            tools.push(tool(
                c,
                fonts,
                glyph::TURN,
                word(P::MediaTurn),
                Press::Edit(Change::Turn),
                Tone::Plain,
            ));
            if page.edit != super::edit::Edit::all(page.size()) {
                tools.push(action(
                    c,
                    fonts,
                    None,
                    word(P::MediaReset),
                    Press::Edit(Change::Reset),
                    Tone::Quiet,
                ));
            }
        }
        tools
    }

    fn answers(&self, c: &mut Commands, fonts: &UiFonts, lang: Lang) -> Vec<Entity> {
        let word = |p: P| p.text(lang);
        let mut answers = Vec::new();
        if self.page.crop && self.editing() {
            answers.push(action(
                c,
                fonts,
                Some(glyph::CHECK),
                word(P::MediaKeep),
                Press::Crop(false),
                Tone::Lead,
            ));
        } else {
            if self.waits() {
                answers.push(busy(c, fonts, lang, self));
            }
            answers.push(action(
                c,
                fonts,
                None,
                word(P::CancelButton),
                Press::Cancel,
                Tone::Plain,
            ));
            if let Some(label) = self.again() {
                answers.push(action(
                    c,
                    fonts,
                    Some(glyph::SEND),
                    word(label),
                    Press::Send,
                    Tone::Lead,
                ));
            }
        }
        answers
    }

    /// A report, or taking a file back: the file small, and one answer.
    fn ask(
        &self,
        c: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        m: &Social,
        kids: &mut Vec<Entity>,
    ) {
        let page = &self.page;
        let word = |p: P| p.text(lang);
        let Some(key) = &page.line else { return };
        let held = self.history.get(key);
        let small =
            held.filter(|v| v.samples.is_none())
                .zip(line(m, key))
                .map(|(view, (file, _))| {
                    let d = &file.description;
                    tile(c, view.tile.clone(), fitted(d.width, d.height) * 0.5)
                });
        if let Some(phrase) = self.said() {
            kids.push(sheet::words(
                c,
                fonts,
                word(phrase).into(),
                tokens::INK,
                13.,
            ));
        }
        let done = page.notice == Some(P::ToastReported);
        let mut answers = Vec::new();
        if self.waits() {
            answers.push(busy(c, fonts, lang, self));
        } else if page.report && !done {
            let field = self.field(c, fonts, word(P::MediaNote));
            kids.push(beside(c, small, field));
            // Only what was opened here can be handed over.
            if held.is_some() {
                kids.push(self.consent(c, fonts, lang));
            }
        } else if let Some(small) = small {
            kids.push(small);
        }
        answers.push(action(
            c,
            fonts,
            None,
            word(P::CancelButton),
            Press::Cancel,
            Tone::Plain,
        ));
        let may = !self.waits()
            && !matches!(
                page.transfer,
                Transfer::Failed(Failure::Evidence | Failure::Refused)
            );
        let mine = line(m, key).is_some_and(|(_, sender)| sender == m.me().tag);
        if may && page.report && !done {
            let tone = if page.input.text().trim().is_empty() {
                Tone::Off
            } else {
                Tone::Lead
            };
            answers.push(action(
                c,
                fonts,
                Some(glyph::FLAG),
                word(P::ReportMessage),
                Press::Submit,
                tone,
            ));
        } else if may && page.delete && mine {
            answers.push(action(
                c,
                fonts,
                Some(glyph::TRASH),
                word(P::MediaDelete),
                Press::Delete,
                Tone::Danger,
            ));
        }
        kids.push(group(
            c,
            &answers,
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                flex_wrap: FlexWrap::Wrap,
                column_gap: zpx(8.),
                row_gap: zpx(6.),
                ..default()
            },
        ));
    }

    /// Whether the opened file goes with the report. It starts at no.
    fn consent(&self, c: &mut Commands, fonts: &UiFonts, lang: Lang) -> Entity {
        let page = &self.page;
        let (with, without) = if page.sound {
            (P::VoiceWith, P::VoiceWithout)
        } else if page.film {
            (P::VideoWith, P::VideoWithout)
        } else {
            (P::MediaWith, P::MediaWithout)
        };
        let (mark, label) = if page.share {
            (glyph::CHECK, with)
        } else {
            (glyph::CLOSE, without)
        };
        let id = action(
            c,
            fonts,
            Some(mark),
            label.text(lang),
            Press::Consent,
            Tone::Quiet,
        );
        c.entity(id)
            .entry::<Node>()
            .and_modify(|mut n| n.align_self = AlignSelf::FlexStart);
        id
    }

    /// The caption or the note, with the caret where the next letter goes.
    fn field(&self, c: &mut Commands, fonts: &UiFonts, empty: &str) -> Entity {
        let buffer = &self.page.input;
        let (before, after) = buffer.text().split_at(buffer.cursor());
        let field = c
            .spawn((
                Text::new(before),
                tf(fonts, z(14.)),
                TextColor(tokens::INK),
                Node {
                    width: percent(100),
                    min_height: fpx(36.),
                    padding: UiRect::axes(zpx(12.), zpx(8.)),
                    border: UiRect::all(zpx(1.)),
                    border_radius: BorderRadius::all(zpx(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0., 0., 0., 0.3)),
                BorderColor::all(tokens::ACCENT.with_alpha(0.5)),
                crate::shellkit::pointer::Writable,
                Pickable::default(),
            ))
            .id();
        for (text, ink) in [
            ("│", tokens::ACCENT),
            (after, tokens::INK),
            (if buffer.is_empty() { empty } else { "" }, tokens::MUTED),
        ] {
            let span = c
                .spawn((TextSpan::new(text), tf(fonts, z(14.)), TextColor(ink)))
                .id();
            c.entity(field).add_child(span);
        }
        field
    }
}

#[test]
fn a_caption_loses_only_the_word_that_stands_for_the_file() {
    assert_eq!(caption("[Bild] Der See [heute]"), "Der See [heute]");
    assert_eq!(caption("[Picture]"), "");
    assert_eq!(caption("no mark"), "no mark");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::rows::{Grouping, LOBBY_INKS, Room, RowStyle, spawn_row};
    use bevy::{ecs::system::RunSystemOnce, text::TextLayoutInfo};
    use std::sync::Arc;

    #[test]
    fn a_file_that_is_gone_says_why() {
        const DAY: u64 = 86_400_000;
        let sent = 1_000;
        let old = gone(Lang::En, sent, sent + 30 * DAY);
        assert!(old.contains("30 days"), "{old}");
        let young = gone(Lang::En, sent, sent + 30 * DAY - 1);
        assert!(young.contains("taken back"), "{young}");
        // A clock that runs behind the sender's.
        assert_eq!(gone(Lang::En, sent, 0), young);
    }

    /// A friend's message with a picture, in a list as wide as `width`, where
    /// `said` stands in place of the picture: its ground and the words.
    fn said_in_a_line(
        c: &mut Commands,
        fonts: &UiFonts,
        (m, key): (&Social, &LineKey),
        (width, room): (i32, Room),
        said: &str,
    ) -> Entity {
        let list = Node {
            position_type: PositionType::Absolute,
            width: px(width),
            flex_direction: FlexDirection::Column,
            ..default()
        };
        let line = m.conversation(&key.conv).and_then(|c| c.line(&key.id));
        let style = RowStyle {
            room,
            prefix: false,
            timestamps: true,
        };
        let (row, _) = spawn_row(
            c,
            fonts,
            Lang::En,
            m,
            &key.conv,
            line.unwrap(),
            &LOBBY_INKS,
            style,
            None,
            Grouping::default(),
        );
        group(c, &[row], list);
        instead(c, fonts, glyph::IMAGE, said, tokens::MUTED)
    }

    /// Text that is given no room of its own is cut off, or stands one word to
    /// a line.
    #[test]
    fn a_reason_of_several_lines_has_its_room() {
        let (m, key) = super::super::kept::tests::a_message();
        let m = Arc::new(m);
        for lang in Lang::SUPPORTED {
            let (mut app, fonts) = crate::face::testing::layout_app();
            crate::face::testing::speak(&mut app, lang);
            let said = gone(lang, 0, u64::MAX);
            for room in [Room::Full, Room::Snug, Room::Tight] {
                for width in [280, 400, 560, 700] {
                    let (m, key, fonts, said) =
                        (m.clone(), key.clone(), fonts.clone(), said.clone());
                    let words = app.world_mut().run_system_once(move |mut c: Commands| {
                        said_in_a_line(&mut c, &fonts, (&m, &key), (width, room), &said)
                    });
                    let words = words.unwrap();
                    let world = app.world_mut();
                    let mut places =
                        world.query_filtered::<Entity, (With<Place>, Without<Children>)>();
                    let place = places.single(world).unwrap();
                    world.entity_mut(place).add_child(words);
                    for _ in 0..4 {
                        app.update();
                    }
                    let world = app.world();
                    let ground = world.get::<ChildOf>(place).unwrap().parent();
                    let ground = world.get::<ComputedNode>(ground).unwrap().size();
                    let text = world.get::<TextLayoutInfo>(words).unwrap().size;
                    let at = format!("{lang:?} {room:?} {width}: {text} on {ground}");
                    assert!(text.cmple(ground).all(), "{at}");
                    // Words that wrap have most of the line.
                    let wraps = text.y > 30.;
                    assert!(!wraps || text.x > 0.4 * count(width.unsigned_abs()), "{at}");
                    app.world_mut().despawn(place);
                }
            }
        }
    }
}
