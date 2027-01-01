//! Inline pictures and the contents of the chat's own sheet.
use super::{
    ChatUi, Failure, Files, Lang, LineKey, P, Policy, Press, Social, SocialHost, Transfer,
    edit::Change, line,
};
use crate::{
    hud::UiFonts,
    shellkit::tokens,
    social::{
        hint_bundle, sheet,
        zoom::{self, zpx},
    },
    ui_button::UiButton,
};
use bevy::{
    prelude::*,
    ui::{CalculatedClip, UiGlobalTransform},
};

#[derive(Component)]
pub(super) struct Place {
    key: LineKey,
    drawn: Option<(u64, bool, bool, Lang)>,
}

pub(in crate::social) fn place(c: &mut Commands, parent: Entity, key: &LineKey) {
    let slot = c
        .spawn((
            Place {
                key: key.clone(),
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

fn reason(f: Failure) -> P {
    match f {
        Failure::Gone => P::MediaGone,
        Failure::Broken => P::MediaBroken,
        Failure::Busy => P::MediaBusy,
        Failure::Refused => P::MediaRefused,
        Failure::Uncertain => P::MediaUncertain,
        Failure::Evidence => P::MediaEvidenceFailed,
    }
}

pub(super) fn button(
    c: &mut Commands,
    fonts: &UiFonts,
    parent: Entity,
    label: &str,
    press: Press,
    lit: bool,
) {
    let id = sheet::button(c, fonts, label, press, lit);
    let least = zoom::least();
    c.entity(id).entry::<Node>().and_modify(move |mut n| {
        n.min_width = least;
        n.max_width = percent(100);
        n.flex_shrink = 1.;
    });
    c.entity(id).insert(hint_bundle(label));
    c.entity(parent).add_child(id);
}

fn number(n: u32) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(2048))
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
        let key = &slot.key;
        let Some((file, sender)) = line(m, key) else {
            if slot.drawn.is_some() {
                c.entity(id).despawn_related::<Children>();
                slot.drawn = None;
            }
            continue;
        };
        let own = sender == m.me().tag;
        let prefs = &m.prefs().pictures;
        let sound = file.description.what == super::api::Kind::Voice;
        let allowed = sound || prefs.opens(sender, own, files.once.contains(key));
        let ready = ui.media_ready
            || files.history.contains_key(key)
            || files.failed.contains_key(key)
            || m.me().gateway.is_empty();
        let show = ready && (sound || own || prefs.policy != Policy::Never);
        let stamp = (files.revision, allowed, show, lang);
        let rect = Rect::from_center_size(pos.translation, node.size());
        if ui.media_ready
            && allowed
            && visible.get()
            && ui.sheet.is_none()
            && clip
                .and_then(crate::shellkit::clip_bounds)
                .is_none_or(|bounds| !bounds.intersect(rect).is_empty())
            && let Some(bridge) = &host.central
        {
            files.read(&bridge.handle, key, file);
        }
        if slot.drawn == Some(stamp) {
            continue;
        }
        c.entity(id).despawn_related::<Children>();
        if show {
            let error = if files.gone.contains(&file.id) {
                Some(Failure::Gone)
            } else {
                files.failed.get(key).copied()
            };
            if let Some(error) = error {
                let text = sheet::words(
                    &mut c,
                    &fonts,
                    reason(error).text(lang).into(),
                    tokens::MUTED,
                    12.,
                );
                c.entity(id).add_child(text);
            } else if sound {
                super::voice::row(&mut c, &fonts, lang, files, key, &file.description, own, id);
            } else {
                let view = files.history.get(key).filter(|_| allowed);
                let d = &file.description;
                let image = view.map_or_else(
                    || {
                        let pixels =
                            image::RgbImage::from_raw(4, 3, d.preview.clone()).unwrap_or_default();
                        images.add(Image::from_dynamic(pixels.into(), true, default()))
                    },
                    |v| v.texture.clone(),
                );
                let ratio = number(d.width) / number(d.height);
                let width = (160. * ratio).clamp(44., 190.);
                let height = (width / ratio).clamp(44., 160.);
                let picture = c
                    .spawn((
                        ImageNode::new(image),
                        Node {
                            width: zpx(width),
                            height: zpx(height),
                            min_width: zoom::least(),
                            min_height: zoom::least(),
                            max_width: percent(100),
                            border_radius: BorderRadius::all(zpx(tokens::RADIUS_CONTROL)),
                            ..default()
                        },
                    ))
                    .id();
                c.entity(id).add_child(picture);
                if view.is_some() {
                    c.entity(picture).insert((
                        UiButton,
                        Press::Full(key.clone()),
                        hint_bundle(P::MediaOpen.text(lang)),
                    ));
                } else if !allowed {
                    button(
                        &mut c,
                        &fonts,
                        id,
                        P::MediaShow.text(lang),
                        Press::Show(key.clone(), false),
                        true,
                    );
                    if m.contacts().is_friend(sender) {
                        button(
                            &mut c,
                            &fonts,
                            id,
                            P::MediaAlways.text(lang),
                            Press::Show(key.clone(), true),
                            false,
                        );
                    }
                }
            }
        }
        slot.drawn = Some(stamp);
    }
}

impl Files {
    pub(in crate::social) fn title(&self, lang: Lang) -> String {
        if self.page.report {
            P::ReportMessage
        } else if self.page.samples.is_some() || self.page.recording.is_some() || self.page.refused
        {
            P::VoiceMessage
        } else {
            P::MediaPicture
        }
        .text(lang)
        .into()
    }

    fn preview(&self, c: &mut Commands, image: Handle<Image>) -> Entity {
        let e = self.page.edit;
        let (w, h) = (number(e.w), number(e.h));
        let limit = if zoom::a_sheet() {
            145.
        } else if self.page.line.is_some() {
            430.
        } else {
            270.
        };
        let scale = (limit / w.max(h)).min(450. / w.max(1.));
        let panel = c
            .spawn(Node {
                width: percent(100),
                height: zpx(if e.turns.is_multiple_of(2) {
                    h * scale
                } else {
                    w * scale
                }),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.,
                ..default()
            })
            .id();
        let rect = Rect::new(
            number(e.x),
            number(e.y),
            number(e.x + e.w),
            number(e.y + e.h),
        );
        let item = c
            .spawn((
                ImageNode::new(image).with_rect(rect),
                Node {
                    width: zpx(w * scale),
                    height: zpx(h * scale),
                    flex_shrink: 0.,
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(90. * f32::from(e.turns))),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(panel).add_child(item);
        panel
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
        let word = |p: P| p.text(lang);
        let full = page.line.is_some();
        super::voice::sheet(c, fonts, lang, self, kids);
        let active = matches!(page.transfer, Transfer::Prepared | Transfer::Failed(_));
        if let Some(image) = &page.image {
            kids.push(self.preview(c, image.clone()));
        }
        if let Some(phrase) = page.notice {
            kids.push(sheet::words(
                c,
                fonts,
                word(phrase).into(),
                tokens::INK,
                13.,
            ));
        }
        if let Transfer::Failed(error) = page.transfer {
            kids.push(sheet::words(
                c,
                fonts,
                word(if error == Failure::Evidence && page.samples.is_some() {
                    P::VoiceEvidenceFailed
                } else {
                    reason(error)
                })
                .into(),
                tokens::INK,
                13.,
            ));
        }
        if self.task.is_some()
            || page.picking
            || matches!(page.transfer, Transfer::Sealing | Transfer::Sending(..))
        {
            let waiting = word(P::MediaWaiting);
            let text = if let Transfer::Sending(done, total) = page.transfer {
                format!("{waiting}  {}%", done.saturating_mul(100) / total.max(1))
            } else {
                waiting.to_owned()
            };
            kids.push(sheet::words(c, fonts, text, tokens::INK, 14.));
        } else if page.image.is_some()
            && !page.delete
            && !page.report
            && (full || active && page.sealed.is_none())
        {
            let row = sheet::line(c);
            if !full {
                for (p, change) in [
                    (P::MediaTurn, Change::Turn),
                    (P::MediaCrop, Change::Free),
                    (P::MediaSquare, Change::Square),
                ] {
                    button(c, fonts, row, word(p), Press::Edit(change), false);
                }
            }
            if full || page.crop {
                for (label, change) in [
                    ("+", Change::ZoomIn),
                    ("−", Change::ZoomOut),
                    ("←", Change::Move(-1, 0)),
                    ("→", Change::Move(1, 0)),
                    ("↑", Change::Move(0, -1)),
                    ("↓", Change::Move(0, 1)),
                ] {
                    button(c, fonts, row, label, Press::Edit(change), false);
                }
                if !full {
                    button(c, fonts, row, "↔", Press::Edit(Change::Wider), false);
                    button(c, fonts, row, "↕", Press::Edit(Change::Taller), false);
                }
                button(
                    c,
                    fonts,
                    row,
                    word(P::MediaReset),
                    Press::Edit(Change::Reset),
                    false,
                );
            }
            kids.push(row);
        }
        self.controls(c, fonts, lang, m, kids, active);
    }

    fn controls(
        &self,
        c: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        m: &Social,
        kids: &mut Vec<Entity>,
        active: bool,
    ) {
        let word = |p: P| p.text(lang);
        let page = &self.page;
        if let Some(buffer) = self.typing() {
            let mut text = buffer.text().to_owned();
            text.insert(buffer.cursor(), '│');
            if buffer.is_empty() {
                text.push_str(word(if page.report {
                    P::MediaNote
                } else {
                    P::LinkCaption
                }));
            }
            let field = sheet::words(c, fonts, text, tokens::INK, 14.);
            c.entity(field).insert((
                Node {
                    min_height: zoom::least(),
                    padding: UiRect::all(zpx(8.)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
            ));
            kids.push(field);
        }
        let row = sheet::line(c);
        button(c, fonts, row, word(P::CancelButton), Press::Cancel, false);
        if self.task.is_none()
            && !matches!(
                page.transfer,
                Transfer::Failed(Failure::Evidence | Failure::Refused)
            )
        {
            if let Some(key) = &page.line
                && let Some((_, sender)) = line(m, key)
            {
                if page.report {
                    button(
                        c,
                        fonts,
                        row,
                        word(if page.samples.is_some() {
                            if page.share {
                                P::VoiceWith
                            } else {
                                P::VoiceWithout
                            }
                        } else if page.share {
                            P::MediaWith
                        } else {
                            P::MediaWithout
                        }),
                        Press::Consent,
                        page.share,
                    );
                    if !page.input.text().trim().is_empty() {
                        button(c, fonts, row, word(P::ReportMessage), Press::Submit, true);
                    }
                } else if page.delete {
                    button(c, fonts, row, word(P::MediaDelete), Press::Delete, true);
                } else {
                    if page.image.is_some() && crate::filepick::takes_drops() {
                        button(c, fonts, row, word(P::MediaSave), Press::Save, false);
                        button(c, fonts, row, word(P::CopyButton), Press::Copy, false);
                    }
                    if sender == m.me().tag {
                        button(c, fonts, row, word(P::MediaDelete), Press::Delete, false);
                    } else if page.notice != Some(P::ToastReported) {
                        button(c, fonts, row, word(P::ReportMessage), Press::Report, false);
                    }
                }
            } else if active && (page.source.is_some() || page.samples.is_some()) {
                let label = if page.transfer == Transfer::Prepared {
                    P::LinkSendNow
                } else {
                    P::SendAgain
                };
                button(c, fonts, row, word(label), Press::Send, true);
            }
        }
        kids.push(row);
    }
}
