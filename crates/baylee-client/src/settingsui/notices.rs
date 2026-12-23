//! The settings' Notifications: one row per kind, each off, silent or with
//! its sound, and whether they quote the message. The kinds and what each
//! may be set to are `baylee_client_core::notices`'.

use baylee_client_core::i18n::Phrase;
use baylee_client_core::notices::{Kind, Level};
use baylee_client_core::settings_map::{self, Row};

use super::View;
use super::rows::Out;
use super::sections::index;
use crate::lobby::{Press, SettingsPress};

/// A row's own name among the screen's stops.
const fn id(kind: Kind) -> &'static str {
    match kind {
        Kind::Personal => "notice-personal",
        Kind::Groups => "notice-groups",
        Kind::TableChat => "notice-table-chat",
        Kind::FriendRequests => "notice-friend-requests",
        Kind::FriendOnline => "notice-friend-online",
        Kind::Invitations => "notice-invitations",
        Kind::MyTable => "notice-my-table",
        Kind::Ranked => "notice-ranked",
        Kind::Updates => "notice-updates",
    }
}

/// What a level is called.
const fn word(level: Level) -> Phrase {
    match level {
        Level::Off => Phrase::SwitchOff,
        Level::Silent => Phrase::NoticeSilent,
        Level::Sound => Phrase::NoticeSound,
    }
}

pub(crate) fn notices(out: &mut Out, view: &View) {
    let lang = out.lang;
    let how = out.words(Phrase::NoticesHow.text(lang), true);
    out.commands.entity(out.column).add_child(how);
    let chat = &view.prefs.chat;
    for kind in Kind::ALL {
        let row = Row::Notice(kind);
        if !settings_map::offered(row, view.builds) {
            continue;
        }
        let levels = kind.levels();
        let names: Vec<&str> = levels.iter().map(|l| word(*l).text(lang)).collect();
        let now = index(levels, &chat.notices.of(kind));
        let control = out.seg(id(kind), &names, now, |i| {
            Press::Settings(SettingsPress::Notice(kind, levels[i]))
        });
        out.row(row, control);
    }
    let control = out.toggle(
        "notice-text",
        chat.toast_text,
        Press::Settings(SettingsPress::NoticeText),
    );
    out.row(Row::NoticeText, control);
}
