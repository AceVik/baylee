//! Where a call begins: a phone and a camera in the head of a private
//! conversation, in a contact's menu and on their card. Only a friend can be
//! called, and nobody where calls do not work. While a call goes on the two
//! stay where they are and say so.
use super::{
    P, Press,
    state::Calls,
    zoom::{fpx, z},
};
use crate::{
    ambience::Feel,
    hud::{UiFonts, glyph, icon_tf},
    lobby::HoverHint,
    shellkit::tokens,
    social::{ChatUi, SocialHost},
    ui_button::UiButton,
};
use baylee_client_core::{
    i18n::Lang,
    social::{ConvId, LineKey, Social},
};
use bevy::{prelude::*, ui::InteractionDisabled};

/// Whether a contact can be called.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Offer {
    Free,
    /// Not now: there is a call already.
    Busy,
}

impl Offer {
    /// The sign and the words of the button that calls, or why it does not.
    pub(crate) const fn button(self, film: bool) -> (char, P) {
        (
            if film { glyph::VIDEO } else { glyph::PHONE },
            match (self, film) {
                (Self::Busy, _) => P::CallDuring,
                (Self::Free, false) => P::CallStart,
                (Self::Free, true) => P::CallVideo,
            },
        )
    }
}

/// Whether the contact `tag` can be called, `None` where nothing offers it.
pub(crate) fn offered(calls: Option<&Calls>, machine: &Social, tag: &str) -> Option<Offer> {
    let calls = calls.filter(|calls| calls.ready)?;
    (!machine.me().guest && machine.contacts().is_friend(tag)).then_some(if calls.busy() {
        Offer::Busy
    } else {
        Offer::Free
    })
}

/// A button that calls whoever a conversation is with.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Ringer {
    /// In the head of the chat, for the conversation that is shown.
    Head { film: bool },
    /// Beside the line of a call that nobody took.
    Line {
        film: bool,
        mine: bool,
        conv: ConvId,
    },
}

/// What stands beside the line of a call that nobody took: the sign before
/// it, and after it the button that calls back.
pub(crate) fn line(
    c: &mut Commands,
    fonts: &UiFonts,
    key: &LineKey,
    (film, mine): (bool, bool),
    accent: Color,
    (sign, side): (f32, f32),
) -> (Entity, Entity) {
    let mark = Offer::Free.button(film).0.to_string();
    let ink = if mine { tokens::MUTED } else { tokens::DANGER };
    let sign = c
        .spawn((
            Text::new(mark.clone()),
            icon_tf(fonts, z(sign)),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let rest = accent.with_alpha(0.2);
    let back = c
        .spawn((
            UiButton,
            InteractionDisabled,
            Ringer::Line {
                film,
                mine,
                conv: key.conv.clone(),
            },
            Visibility::Hidden,
            Node {
                display: Display::None,
                width: fpx(side),
                height: fpx(side),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(rest),
            Feel::tinting_to(rest, accent.with_alpha(0.45)),
            children![(
                Text::new(mark),
                icon_tf(fonts, z(side * 0.38)),
                TextColor(accent),
                Pickable::IGNORE,
            )],
        ))
        .id();
    (sign, back)
}

impl Ringer {
    const fn film(&self) -> bool {
        match self {
            Self::Head { film } | Self::Line { film, .. } => *film,
        }
    }

    /// What its tooltip says.
    const fn words(&self, offer: Offer) -> P {
        match (self, offer) {
            (Self::Line { mine: false, .. }, Offer::Free) => P::CallBack,
            (Self::Line { mine: true, .. }, Offer::Free) => P::CallAgain,
            (ringer, offer) => offer.button(ringer.film()).1,
        }
    }
}

/// What a button was given last.
type Armed = (Option<&'static Press>, Option<&'static HoverHint>);

/// Arms the buttons where their conversation is with a friend who can be
/// called. Where not, they are not there.
pub(super) fn follow(
    mut c: Commands,
    calls: Res<Calls>,
    host: Option<Res<SocialHost>>,
    ui: Option<Res<ChatUi>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut ringers: Query<(Entity, &Ringer, &mut Node, &mut Visibility, Armed), With<UiButton>>,
) {
    let (Some(machine), Some(ui)) = (host.as_deref().and_then(SocialHost::machine), ui) else {
        return;
    };
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let shown = machine.view_conv(&ui.view);
    for (button, ringer, mut node, mut seen, (press, hint)) in &mut ringers {
        let conv = match ringer {
            Ringer::Head { .. } => shown.as_ref(),
            Ringer::Line { conv, .. } => Some(conv),
        };
        let with = conv.and_then(|conv| {
            let tag = conv.partner(&machine.me().tag)?;
            Some((tag, offered(Some(&calls), machine, tag)?))
        });
        // Hidden too, so that the keyboard does not stop at what is not there.
        let (display, visible) = if with.is_none() {
            (Display::None, Visibility::Hidden)
        } else {
            (Display::Flex, Visibility::Inherited)
        };
        if node.display != display {
            node.display = display;
            *seen = visible;
        }
        let Some((tag, offer)) = with else {
            if press.is_some() {
                c.entity(button)
                    .insert(InteractionDisabled)
                    .remove::<(Press, HoverHint, crate::hud::Hint)>();
            }
            continue;
        };
        let want = Press::Ring {
            tag: tag.to_owned(),
            film: ringer.film(),
        };
        let words = ringer.words(offer).text(lang);
        if press == Some(&want) && hint.is_some_and(|hint| hint.0 == words) {
            continue;
        }
        c.entity(button).insert((want, super::hint_bundle(words)));
        if offer == Offer::Busy {
            c.entity(button).insert(InteractionDisabled);
        } else {
            c.entity(button).remove::<InteractionDisabled>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::{
        OsEntropy,
        call::{Stage, tests::call},
    };
    use baylee_client_core::social::{ChatPrefs, ChatView, Me};
    use baylee_protocol::social::{Conv, Down, Friend, Person, Presence, Shown, Snapshot};

    /// Alice, who has a friend `0012` and talks to a stranger `0099` too.
    fn machine(guest: bool) -> Social {
        let me = Me {
            tag: "af03".into(),
            handle: "Alice#af03".into(),
            guest,
            gateway: "http://127.0.0.1:1".into(),
        };
        let (mut social, _) =
            Social::start(me, None, None, ChatPrefs::default(), 1_000, &mut OsEntropy);
        let friends = vec![Friend {
            person: Person {
                handle: "Bob#0012".into(),
                tag: "0012".into(),
                guest: false,
            },
            since: 0,
            presence: Presence {
                status: Shown::Online,
                place: None,
            },
        }];
        let snapshot = Down::Snapshot(Snapshot {
            friends,
            ..Snapshot::default()
        });
        let _ = social.on_frame(snapshot, 1_000, &mut OsEntropy);
        social
    }

    fn ready(stage: Option<Stage>) -> Calls {
        Calls {
            ready: true,
            call: stage.map(call),
            ..default()
        }
    }

    #[test]
    fn a_friend_is_offered_a_call_and_nobody_else() {
        let alice = machine(false);
        let free = ready(None);
        assert_eq!(offered(Some(&free), &alice, "0012"), Some(Offer::Free));
        assert_eq!(offered(Some(&free), &alice, "0099"), None, "a stranger");
        assert_eq!(
            offered(Some(&free), &machine(true), "0012"),
            None,
            "a guest"
        );
        // Where calls do not work nothing offers one.
        assert_eq!(offered(Some(&Calls::default()), &alice, "0012"), None);
        assert_eq!(offered(None, &alice, "0012"), None);
        let busy = ready(Some(Stage::Talking));
        assert_eq!(offered(Some(&busy), &alice, "0012"), Some(Offer::Busy));
        let over = ready(Some(Stage::Over(super::super::End::HungUp)));
        assert_eq!(offered(Some(&over), &alice, "0012"), Some(Offer::Free));
    }

    #[test]
    fn the_buttons_of_a_chat_follow_whom_it_is_with_and_whether_one_talks() {
        let with = |tag| ChatView::With(Conv::dm("af03", tag).unwrap());
        let mut app = App::new();
        app.insert_resource(SocialHost {
            machine: Some(machine(false)),
            ..default()
        })
        .insert_resource(ready(None))
        .insert_resource(ChatUi {
            view: with("0012"),
            ..default()
        })
        .add_systems(Update, follow);
        let head = app
            .world_mut()
            .spawn((UiButton, Node::default(), Ringer::Head { film: true }))
            .id();
        app.update();
        let ring = Press::Ring {
            tag: "0012".into(),
            film: true,
        };
        let world = app.world();
        assert_eq!(world.get::<Press>(head), Some(&ring));
        assert!(!world.entity(head).contains::<InteractionDisabled>());
        // During a call it stays, switched off, and says why.
        app.insert_resource(ready(Some(Stage::Talking)));
        app.update();
        let world = app.world();
        assert!(world.entity(head).contains::<InteractionDisabled>());
        assert_eq!(world.get::<Node>(head).unwrap().display, Display::Flex);
        let why = P::CallDuring.text(Lang::En);
        assert_eq!(world.get::<HoverHint>(head).unwrap().0, why);
        // In a conversation with somebody else it is gone, and armed no more.
        app.insert_resource(ready(None));
        app.world_mut().resource_mut::<ChatUi>().view = with("0099");
        app.update();
        let world = app.world();
        assert_eq!(world.get::<Node>(head).unwrap().display, Display::None);
        assert_eq!(world.get::<Visibility>(head), Some(&Visibility::Hidden));
        assert_eq!(world.get::<Press>(head), None);
    }
}
