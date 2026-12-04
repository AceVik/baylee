//! What the lobby, the chat and the report form tell the table
//! (`crate::outside`): who holds the keyboard, and what the chat has to say
//! on the tray. Written in [`TellTheTable`], after the chat's keys have
//! opened or shut its composer for this frame.

use bevy::prelude::*;

use crate::outside::{ChatNews, OuterKeys, TellTheTable};

/// The pages of the account that hold the keys while they are up.
#[cfg(not(target_arch = "wasm32"))]
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct AccountPages<'w> {
    profile: Option<Res<'w, super::ranked_profile::Page>>,
    appearance: Option<Res<'w, super::deck_appearance::Page>>,
    advent: Option<Res<'w, super::advent::Book>>,
    invites: Option<Res<'w, super::invites::Invites>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl AccountPages<'_> {
    fn profile(&self) -> bool {
        self.profile
            .as_deref()
            .is_some_and(super::ranked_profile::Page::holds_keys)
    }

    fn others(&self) -> bool {
        self.appearance
            .as_deref()
            .is_some_and(super::deck_appearance::Page::holds_keys)
            || self
                .advent
                .as_deref()
                .is_some_and(super::advent::Book::holds_keys)
            || self
                .invites
                .as_deref()
                .is_some_and(super::invites::Invites::holds_keys)
    }
}

/// Writes [`OuterKeys`] and [`ChatNews`] from the interface's own state.
pub(crate) fn tell_the_table(
    chat: Option<Res<crate::social::ChatUi>>,
    social: Option<Res<crate::social::SocialHost>>,
    desk: Option<Res<crate::report::ReportDesk>>,
    lobby: Option<Res<super::LobbyState>>,
    #[cfg(not(target_arch = "wasm32"))] pages: AccountPages,
    mut keys: ResMut<OuterKeys>,
    mut news: ResMut<ChatNews>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    let (profile, account) = (pages.profile(), pages.others());
    #[cfg(target_arch = "wasm32")]
    let (profile, account) = (false, false);
    keys.set_if_neq(OuterKeys {
        chat: chat
            .as_deref()
            .is_some_and(crate::social::ChatUi::holds_keyboard),
        report: desk
            .as_deref()
            .is_some_and(crate::report::ReportDesk::holds_keyboard),
        profile,
        account,
        settings_over_table: super::table_settings::covers_the_table(lobby.as_deref()),
    });
    let machine = social
        .as_deref()
        .and_then(crate::social::SocialHost::machine);
    let (unread, urgent) = machine.map_or((0, false), |machine| {
        machine.unread_where(&baylee_client_core::social::TabFilter::standard(
            baylee_client_core::social::ChatTab::All,
        ))
    });
    news.set_if_neq(ChatNews {
        door: machine.is_some(),
        lit: chat.is_some_and(|ui| ui.open && !ui.minimised),
        unread,
        urgent,
    });
}

/// Installs the mirror in [`TellTheTable`].
pub(crate) fn install(app: &mut App) {
    crate::outside::install(app);
    app.add_systems(Update, tell_the_table.in_set(TellTheTable));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::ChatUi;

    /// What the mirror tells the table after one frame of `setup`'s state.
    fn told(setup: impl FnOnce(&mut App)) -> (OuterKeys, ChatNews) {
        let mut app = App::new();
        crate::outside::install(&mut app);
        app.add_systems(Update, tell_the_table.in_set(TellTheTable));
        setup(&mut app);
        app.update();
        (
            *app.world().resource::<OuterKeys>(),
            *app.world().resource::<ChatNews>(),
        )
    }

    /// The chat holds the keys only while one of its boxes has the caret, and
    /// on the frame it let go of it: an open window or drawer without one
    /// leaves the table its keys.
    #[test]
    fn the_chat_holds_the_keys_only_with_its_caret() {
        let holds = |ui: ChatUi| {
            told(|app| {
                app.insert_resource(ui);
            })
            .0
            .chat
        };
        assert!(!holds(ChatUi::default()));
        assert!(!holds(ChatUi {
            open: true,
            drawer: true,
            ..Default::default()
        }));
        assert!(holds(ChatUi {
            typing: true,
            ..Default::default()
        }));
        assert!(holds(ChatUi {
            swallow: true,
            ..Default::default()
        }));
    }

    /// The settings stand over the table from `stand_over_table` until they
    /// are put away.
    #[test]
    fn the_settings_over_the_table_are_told_until_put_away() {
        for over in [true, false] {
            let (keys, _) = told(|app| {
                let mut lobby = super::super::LobbyState::new();
                super::super::table_settings::stand_over_table(&mut lobby);
                if !over {
                    super::super::table_settings::close(&mut lobby);
                }
                app.insert_resource(lobby);
            });
            assert_eq!(keys.settings_over_table, over);
            assert!(!keys.chat && !keys.report);
        }
    }

    /// Without a social session the tray is told of no chat door, whatever
    /// the window's own state says.
    #[test]
    fn no_social_session_tells_no_chat_door() {
        let (_, news) = told(|app| {
            app.insert_resource(ChatUi {
                open: true,
                ..Default::default()
            });
        });
        assert!(!news.door);
        assert_eq!(news.unread, 0);
    }
}
