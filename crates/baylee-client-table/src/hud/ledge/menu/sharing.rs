//! The host publishes the pairs that may share a hand separately from
//! the revealed teams that count for the rules.
use super::{Duel, Lang};
use baylee_client_core::{handshare as hands, i18n::seat_name};
use baylee_view::SeatSetting;

impl Duel {
    pub(super) fn sharing_rows(&self, lang: Lang) -> Vec<(String, Option<SeatSetting>)> {
        let mut rows = Vec::new();
        let Some(view) = self.view.as_ref() else {
            return rows;
        };
        if self.watching
            || self.replay.is_some()
            || self.my_seat_eliminated()
            || self.deciding_for().is_some()
            || view.table.and_then(|table| table.division).is_none()
        {
            return rows;
        }
        for mate in hands::teammate_statuses(view, &[]) {
            let p = mate.player;
            let name = seat_name(lang, self.told_statics(), p);
            if mate.requested_by_them {
                rows.push((hands::label_requested_by(lang, &name), None));
                rows.push((
                    hands::label_decline_request(lang, &name),
                    hands::decline_request(view, p),
                ));
            }
            if mate.sharing_to_them {
                rows.push((
                    hands::label_stop_sharing(lang, &name),
                    hands::stop_sharing(view, p),
                ));
            } else {
                rows.push((
                    hands::label_share_continuous(lang, &name),
                    hands::share_continuously(view, &[], p),
                ));
                rows.push((
                    hands::label_share_once(lang, &name),
                    hands::share_once(view, &[], p),
                ));
            }
            if let Some(cards) = mate.visible_from_them {
                for card in cards {
                    rows.push((format!("{name} · {}", card.name), None));
                }
            } else {
                rows.push((
                    hands::label_request_hand(lang, &name),
                    hands::request_hand(view, &[], p),
                ));
            }
        }
        rows
    }

    pub(crate) fn share_from_menu(&mut self, setting: SeatSetting) {
        // A departure or another share may have changed the set since
        // pointer-down. Check the exact outgoing setting again.
        if self.game_menu
            && self
                .sharing_rows(Lang::En)
                .iter()
                .any(|(_, s)| *s == Some(setting))
        {
            self.submit_seat_setting(setting);
        }
    }
}
