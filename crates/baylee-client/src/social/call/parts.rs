//! What every face of a call is put together from: its round buttons, the
//! portrait, the name with what stands under it, and the sign of the line.
use super::{
    Act, Call, Lang, Line, P, Press, Sheet, Show, Stage, clock, hint_bundle, keys,
    sheet::Open,
    state::Blind,
    status, talked,
    zoom::{fpx, z, zpx},
};
use crate::{
    ambience::Feel,
    hud::{UiFonts, glyph, icon_tf, tf, tf_bold},
    shellkit::{avatar, look::Look, tokens},
    ui_button::UiButton,
};
use baylee_client_kit::elide::ElideText;
use bevy::{
    prelude::*,
    text::{FontFeatureTag, FontFeatures},
    ui::InteractionDisabled,
};

/// The time, or the word that stands for it.
#[derive(Component)]
pub(super) struct Clock;

/// A ring that a voice moves, and that swells while it rings.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ring {
    /// Round the portrait, for the other side's voice.
    Theirs,
    /// Round the microphone's button: one's own voice is heard.
    Own,
}

/// What a face is drawn with.
pub(super) struct Pen<'a> {
    pub fonts: &'a UiFonts,
    pub look: &'static Look,
    pub lang: Lang,
    /// A finger holds the client, so no tooltip names a key.
    pub touch: bool,
}

/// How a round button looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tone {
    /// On the card's ground, or on dark glass over a picture.
    Plain,
    /// Switched off. Light, so that it is seen at once.
    Off,
    /// It cannot be used, and its tooltip says why.
    Dead,
    /// The same, but it can be tried again.
    Faint,
    Take,
    End,
}

const TAKE: Color = Color::srgb(0.18, 0.53, 0.31);
const END: Color = Color::srgb(0.75, 0.21, 0.20);

/// One round button.
pub(super) struct Round {
    pub mark: char,
    pub tip: P,
    /// What its key does too, which the tooltip then names.
    pub act: Option<Act>,
    pub tone: Tone,
    pub side: f32,
}

impl Pen<'_> {
    fn tip(&self, words: P, act: Option<Act>) -> String {
        let words = words.text(self.lang);
        match act.filter(|_| !self.touch) {
            Some(act) => format!("{words}  ·  {}", keys::chord(act)),
            None => words.to_owned(),
        }
    }

    pub(super) fn icon(&self, c: &mut Commands, mark: char, size: f32, ink: Color) -> Entity {
        c.spawn((
            Text::new(mark.to_string()),
            icon_tf(self.fonts, z(size)),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
    }

    pub(super) fn round(&self, c: &mut Commands, press: impl Bundle, round: &Round) -> Entity {
        let ink = self.look.ink;
        let (rest, hot, ink) = match round.tone {
            Tone::Plain => (ink.with_alpha(0.12), ink.with_alpha(0.26), ink),
            Tone::Off => (ink, Color::WHITE, tokens::INK_ON_LIGHT),
            Tone::Dead => (
                ink.with_alpha(0.06),
                ink.with_alpha(0.06),
                self.look.disabled,
            ),
            Tone::Faint => (
                ink.with_alpha(0.06),
                ink.with_alpha(0.2),
                self.look.disabled,
            ),
            Tone::Take => (TAKE, TAKE.lighter(0.08), Color::WHITE),
            Tone::End => (END, END.lighter(0.08), Color::WHITE),
        };
        // Hanging up is the handset laid down.
        let (mark, turned) = if round.mark == glyph::PHONE_END {
            (glyph::PHONE, 135_f32.to_radians())
        } else {
            (round.mark, 0.)
        };
        let icon = self.icon(c, mark, round.side * 0.4, ink);
        if turned != 0. {
            c.entity(icon)
                .insert(UiTransform::from_rotation(Rot2::radians(turned)));
        }
        let button = c
            .spawn((
                UiButton,
                press,
                Node {
                    width: fpx(round.side),
                    height: fpx(round.side),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(zpx(1.5)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(rest),
                BorderColor::all(Color::NONE),
                Feel::tinting_to(rest, hot),
                hint_bundle(self.tip(round.tip, round.act)),
            ))
            .add_child(icon)
            .id();
        if round.tone == Tone::Dead {
            c.entity(button).insert(InteractionDisabled);
        }
        button
    }

    /// The contact's portrait with the ring their voice moves.
    pub(super) fn face(&self, c: &mut Commands, handle: &str, side: f32) -> Entity {
        let ring = c
            .spawn((
                Ring::Theirs,
                Node {
                    position_type: PositionType::Absolute,
                    left: zpx(-4.),
                    right: zpx(-4.),
                    top: zpx(-4.),
                    bottom: zpx(-4.),
                    border: UiRect::all(zpx(2.5)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BorderColor::all(Color::NONE),
                UiTransform::default(),
                Pickable::IGNORE,
            ))
            .id();
        let disc = avatar::disc(c, self.fonts, handle, z(side));
        c.spawn((
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[ring, disc])
        .id()
    }

    /// The name, and under it the time or what the call is waiting for.
    /// Neither grows out of the room that is left: what is too long ends in
    /// `…`, and the whole of it is the tooltip's.
    /// The contact's name, and under it what the call does or how long it has
    /// lasted, in this ink.
    pub(super) fn words(
        &self,
        c: &mut Commands,
        call: &Call,
        (name, under): (f32, f32),
        ink: Color,
    ) -> Entity {
        let waits = status(call, self.lang);
        let line = |c: &mut Commands, text: &str, font: TextFont, ink: Color, time: bool| {
            let words = c
                .spawn((
                    Text::new(text),
                    font,
                    TextColor(ink),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            if time {
                c.entity(words).insert(Clock);
            } else {
                c.entity(words).insert(ElideText::new(text));
            }
            c.spawn((
                Node {
                    width: percent(100),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(words)
            .id()
        };
        let first = line(
            c,
            call.name(),
            tf_bold(self.fonts, z(name)),
            self.look.ink,
            false,
        );
        let mut figures = tf(self.fonts, z(under));
        figures.font_features = FontFeatures::builder()
            .enable(FontFeatureTag::LINING_FIGURES)
            .enable(FontFeatureTag::TABULAR_FIGURES)
            .build();
        let second = line(
            c,
            &waits.map_or_else(|| clock(talked(call)), str::to_owned),
            figures,
            if call.stage == Stage::Mending {
                tokens::GOLD
            } else {
                ink
            },
            waits.is_none(),
        );
        let id = c
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    row_gap: zpx(1.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&[first, second])
            .id();
        if let Some(waits) = waits.filter(|words| words.chars().count() > 18) {
            c.entity(id).insert(hint_bundle(waits));
        }
        id
    }

    /// Three bars, lit by how good the line is. A press shows its figures.
    pub(super) fn bars(
        &self,
        c: &mut Commands,
        line: Option<Line>,
        side: f32,
        open: bool,
    ) -> Entity {
        let sign = self.sign(c, line, side / 26.);
        let hot = self.look.ink.with_alpha(0.16);
        let rest = if open { hot } else { Color::NONE };
        c.spawn((
            UiButton,
            Open(Sheet::Line),
            Node {
                width: fpx(side),
                height: fpx(side),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(rest),
            Feel::tinting_to(rest, hot),
            hint_bundle(line_words(line).text(self.lang)),
        ))
        .add_child(sign)
        .id()
    }

    /// The sign by itself.
    pub(super) fn sign(&self, c: &mut Commands, line: Option<Line>, scale: f32) -> Entity {
        let (lit, ink) = match line {
            Some(Line::Good) => (3, tokens::GAIN),
            Some(Line::Weak) => (2, tokens::GOLD),
            Some(Line::VeryWeak) => (1, tokens::DANGER),
            None => (0, self.look.ink),
        };
        let bars: Vec<Entity> = (0..3_u8)
            .map(|n| {
                c.spawn((
                    Node {
                        width: zpx(3. * scale),
                        height: zpx((5. + 4. * f32::from(n)) * scale),
                        border_radius: BorderRadius::all(zpx(1.5)),
                        ..default()
                    },
                    BackgroundColor(if n < lit {
                        ink
                    } else {
                        self.look.ink.with_alpha(0.25)
                    }),
                    Pickable::IGNORE,
                ))
                .id()
            })
            .collect();
        c.spawn((
            Node {
                align_items: AlignItems::End,
                column_gap: zpx(2. * scale),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&bars)
        .id()
    }

    /// The microphone, the camera, the devices and the red button, in this
    /// order everywhere.
    pub(super) fn controls(
        &self,
        c: &mut Commands,
        call: &Call,
        side: f32,
        open: bool,
    ) -> [Entity; 4] {
        let muted = call.own.muted;
        let (tip, tone) = match (call.deaf, muted) {
            (true, _) => (P::CallNoMicrophone, Tone::Dead),
            (false, true) => (P::CallUnmute, Tone::Off),
            (false, false) => (P::CallMute, Tone::Plain),
        };
        let mic = Round {
            mark: if call.deaf || muted {
                glyph::MICROPHONE_OFF
            } else {
                glyph::MICROPHONE
            },
            tip,
            act: (!call.deaf).then_some(Act::Microphone),
            tone,
            side,
        };
        let mic = self.round(c, Press::Mute(!muted), &mic);
        c.entity(mic).insert(Ring::Own);
        let on = call.own.camera;
        let camera = Round {
            mark: if on { glyph::VIDEO } else { glyph::VIDEO_OFF },
            tip: match (call.blind, on) {
                (_, true) => P::CallCameraOff,
                (Some(Blind::Camera), _) => P::CallNoCamera,
                (Some(Blind::Coder), _) => P::CallNoPicture,
                (None, false) => P::CallCameraOn,
            },
            act: Some(Act::Camera),
            // Looks as if it was no use, and may be tried again.
            tone: if call.blind.is_some() && !on {
                Tone::Faint
            } else {
                Tone::Plain
            },
            side,
        };
        let camera = self.round(c, Press::Camera(!on), &camera);
        let devices = Round {
            mark: glyph::GEAR,
            tip: P::CallDevices,
            act: None,
            tone: Tone::Plain,
            side,
        };
        let devices = self.round(c, Open(Sheet::Devices), &devices);
        if open {
            let lit = self.look.ink.with_alpha(0.26);
            c.entity(devices)
                .insert((BackgroundColor(lit), Feel::tinting_to(lit, lit)));
        }
        let end = Round {
            mark: glyph::PHONE_END,
            tip: P::CallHangUp,
            act: Some(Act::End),
            tone: Tone::End,
            side,
        };
        let end = self.round(c, Press::HangUp, &end);
        [mic, camera, devices, end]
    }

    /// A button that only changes how the call is shown.
    pub(super) fn show(
        &self,
        c: &mut Commands,
        to: super::Size,
        mark: char,
        tip: P,
        side: f32,
    ) -> Entity {
        let round = Round {
            mark,
            tip,
            act: None,
            tone: Tone::Plain,
            side,
        };
        self.round(c, Show(to), &round)
    }
}

/// What the sign says in words.
pub(super) const fn line_words(line: Option<Line>) -> P {
    match line {
        Some(Line::Good) => P::CallLineGood,
        Some(Line::Weak) => P::CallLineWeak,
        Some(Line::VeryWeak) => P::CallLineVeryWeak,
        None => P::CallJoining,
    }
}

pub(super) fn row(c: &mut Commands, kids: &[Entity], gap: f32) -> Entity {
    c.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: zpx(gap),
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .add_children(kids)
    .id()
}
