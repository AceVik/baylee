//! What an administrator may set at this gateway from the game client: limits
//! and switches, each one of a closed list ([`Limit`], [`Switch`]).
//!
//! Each has a variable of the operator's. Where that is set it decides, and the
//! page shows the value locked; else what an administrator set, which is kept in
//! the store (`baylee_db::manage::settings`); else the program's own. All of
//! them are read where they are needed, so a change holds from the next guest,
//! table or report on.
//!
//! What is not in these lists is not set from here: who comes in, tokens and
//! keys, the terms, what an administrator may see and order
//! (`BAYLEE_ADMIN_WATCH`, `BAYLEE_ADMIN_ORDERS`), how long messages are held.

use std::collections::BTreeMap;
use std::time::Duration;

use baylee_db::manage::settings as store;
use parking_lot::RwLock;
use sea_orm::{DatabaseConnection, DbErr};

use crate::moderation::By;

/// A number something may reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Limit {
    /// Guests at once.
    Guests,
    /// Bug reports an account may send an hour.
    ReportsAnHour,
    /// Waiting rooms an account may host at once.
    TablesAPlayer,
    /// AI players at the tables an account hosts.
    AiSeatsAPlayer,
    /// Rooms and games there are at once.
    Tables,
    /// Seconds a player who lost the connection is waited for.
    ReconnectSecs,
    /// Seconds a waiting room keeps the chair of somebody whose client went.
    RoomGraceSecs,
    /// Calls that find no direct way and are passed on here at once.
    RelayedCalls,
}

/// What a limit may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Range {
    /// The least an administrator may set.
    pub(crate) least: u32,
    /// The most.
    pub(crate) most: u32,
    /// What it is where nobody set it.
    pub(crate) usual: u32,
}

impl Limit {
    pub(crate) const ALL: [Self; 8] = [
        Self::Tables,
        Self::TablesAPlayer,
        Self::AiSeatsAPlayer,
        Self::Guests,
        Self::ReportsAnHour,
        Self::ReconnectSecs,
        Self::RoomGraceSecs,
        Self::RelayedCalls,
    ];

    /// What an order and the page call it.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Guests => "guests",
            Self::ReportsAnHour => "reports_an_hour",
            Self::TablesAPlayer => "tables_a_player",
            Self::AiSeatsAPlayer => "ai_seats_a_player",
            Self::Tables => "tables",
            Self::ReconnectSecs => "reconnect_secs",
            Self::RoomGraceSecs => "room_grace_secs",
            Self::RelayedCalls => "relayed_calls",
        }
    }

    /// Its row in the store.
    pub(crate) fn row(self) -> String {
        format!("limit.{}", self.key())
    }

    /// The limit called `key`.
    pub(crate) fn of(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|limit| limit.key() == key)
    }

    /// What an administrator may set it to. The least of each still lets people
    /// play: nothing is shut by a limit.
    pub(crate) const fn range(self) -> Range {
        let (least, most, usual) = match self {
            Self::Guests => (1, 100_000, crate::DEFAULT_GUEST_CAP),
            Self::ReportsAnHour => (1, 2000, crate::report::REPORTS_PER_WINDOW),
            Self::TablesAPlayer => (1, 50, crate::routes::WAITING_ROOMS),
            Self::AiSeatsAPlayer => (1, 400, 64),
            Self::Tables => (1, 10_000, 10_000),
            Self::ReconnectSecs => (10, 3600, crate::clock::DEFAULT_RECONNECT_SECS),
            Self::RoomGraceSecs => (10, 600, crate::departure::ROOM_GRACE_SECS),
            Self::RelayedCalls => (1, crate::central::MOST_CALLS, crate::central::USUAL_CALLS),
        };
        Range { least, most, usual }
    }
}

/// Something that is on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Switch {
    /// Friends and chat.
    Chat,
    /// The gateway fills and refreshes its card table by itself.
    CardTable,
    /// The gateway reads the Highlander council's ban list by itself.
    BanLists,
    /// The gateway passes calls on that find no direct way.
    CallRelay,
}

impl Switch {
    pub(crate) const ALL: [Self; 4] =
        [Self::Chat, Self::CardTable, Self::BanLists, Self::CallRelay];

    /// What an order and the page call it.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::CardTable => "card_table",
            Self::BanLists => "ban_lists",
            Self::CallRelay => "call_relay",
        }
    }

    /// Its row in the store.
    pub(crate) fn row(self) -> String {
        format!("switch.{}", self.key())
    }

    /// The switch called `key`.
    pub(crate) fn of(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|switch| switch.key() == key)
    }

    /// The operator's variable for it.
    pub(crate) const fn variable(self) -> &'static str {
        match self {
            Self::Chat => "BAYLEE_SOCIAL",
            Self::CardTable => "BAYLEE_CATALOG_UPDATES",
            Self::BanLists => "BAYLEE_BANLIST_UPDATES",
            Self::CallRelay => "BAYLEE_CALL_RELAY",
        }
    }
}

/// How something set stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stands<T> {
    /// What it is.
    pub(crate) is: T,
    /// The operator's variable decides, and an order for it is refused.
    pub(crate) locked: bool,
}

/// Why something was not set.
#[derive(Debug)]
pub(crate) enum NotSet {
    /// The operator's variable decides.
    Locked,
    /// No number of its range.
    Range,
    /// The store did not take it.
    Store(DbErr),
}

/// What the operator's environment says.
#[derive(Clone, Debug, Default)]
pub(crate) struct Given {
    /// Guests at once; `0` is no bound, which only the operator may say.
    pub(crate) guests: Option<u64>,
    /// Reports an hour.
    pub(crate) reports: Option<u32>,
    /// Seconds a player is waited for.
    pub(crate) reconnect: Option<u32>,
    /// Seconds a room keeps a chair.
    pub(crate) grace: Option<u32>,
    /// Chat.
    pub(crate) chat: Option<bool>,
    /// The card table is kept.
    pub(crate) card_table: Option<bool>,
    /// The ban lists are read.
    pub(crate) ban_lists: Option<bool>,
    /// Calls are passed on.
    pub(crate) call_relay: Option<bool>,
}

impl Given {
    /// Reads the operator's variables; one that is unset or empty decides
    /// nothing.
    ///
    /// # Errors
    ///
    /// The sentence the gateway refuses to start with.
    pub(crate) fn from_env(var: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let raw = |name: &str| {
            var(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        // One reader for each, as they were before an administrator could set
        // any of them: a typo stops the start.
        let number = |name: &str, read: &dyn Fn(&str) -> Result<u32, String>| {
            raw(name)
                .map(|value| read(&value).map_err(|why| format!("{name}: {why}")))
                .transpose()
        };
        let on_or_off = |switch: Switch| match raw(switch.variable()).as_deref() {
            None => Ok(None),
            Some("on") => Ok(Some(true)),
            Some("off") => Ok(Some(false)),
            Some(other) => Err(format!(
                "{}: {other:?} is neither unset, \"on\" nor \"off\"",
                switch.variable()
            )),
        };
        Ok(Self {
            guests: raw("BAYLEE_GUEST_CAP")
                .map(|cap| crate::guest_cap(Some(&cap)))
                .transpose()
                .map_err(|why| format!("BAYLEE_GUEST_CAP: {why}"))?
                .map(|cap| cap.unwrap_or(0)),
            reports: raw("BAYLEE_REPORTS_PER_HOUR")
                .map(|reports| crate::report::reports_per_hour(Some(&reports)))
                .transpose()
                .map_err(|why| format!("reports configuration rejected: {why}"))?
                .map(|reports| u32::try_from(reports).unwrap_or(u32::MAX)),
            reconnect: number("BAYLEE_RECONNECT_SECS", &|secs| {
                crate::clock::reconnect_from_env(Some(secs))
            })?,
            grace: number("BAYLEE_ROOM_GRACE_SECS", &|secs| {
                let usual = Limit::RoomGraceSecs.range().usual.into();
                crate::wsticket::lifetime_from_env(Some(secs), usual)
                    .map(|grace| u32::try_from(grace.as_secs()).unwrap_or(u32::MAX))
            })?,
            chat: on_or_off(Switch::Chat)?,
            card_table: raw(Switch::CardTable.variable())
                .map(|word| !word.eq_ignore_ascii_case("off")),
            ban_lists: raw(Switch::BanLists.variable()).map(|word| word != "off"),
            call_relay: on_or_off(Switch::CallRelay)?,
        })
    }
}

/// What administrators set, as far as this program understands it. Since when
/// and who set it is in the store alone.
#[derive(Debug, Default)]
struct Chosen {
    limits: BTreeMap<Limit, u32>,
    switches: BTreeMap<Switch, bool>,
}

/// All of them, as they stand.
pub(crate) struct Settings {
    given: Given,
    chosen: RwLock<Chosen>,
    /// Held across a change's write and its taking effect, so that two who
    /// choose at once leave the store and the gateway agreeing.
    changing: tokio::sync::Mutex<()>,
}

const fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

impl Settings {
    /// What the operator set; [`Settings::restore`] reads the rest.
    pub(crate) fn new(given: Given) -> Self {
        Self {
            given,
            chosen: RwLock::default(),
            changing: tokio::sync::Mutex::default(),
        }
    }

    /// Reads what administrators set, before the gateway lets anybody in. A row
    /// this program does not know, or whose value is none of its own any more,
    /// is left where it is and not heeded.
    ///
    /// # Errors
    ///
    /// When the store does not answer.
    pub(crate) async fn restore(&self, db: &DatabaseConnection) -> Result<(), DbErr> {
        let mut chosen = Chosen::default();
        for row in store::all(db).await? {
            match row.key.split_once('.') {
                Some(("limit", key)) => {
                    let Some(limit) = Limit::of(key) else {
                        continue;
                    };
                    let range = limit.range();
                    match row.value.parse::<u32>() {
                        Ok(to) if (range.least..=range.most).contains(&to) => {
                            chosen.limits.insert(limit, to);
                        }
                        _ => tracing::warn!(limit = key, "a limit that was set is none any more"),
                    }
                }
                Some(("switch", key)) => {
                    if let (Some(switch), "on" | "off") = (Switch::of(key), row.value.as_str()) {
                        chosen.switches.insert(switch, row.value == "on");
                    }
                }
                _ => {}
            }
        }
        *self.chosen.write() = chosen;
        Ok(())
    }

    /// The operator's number for `limit`; `0` where they want no bound.
    fn given(&self, limit: Limit) -> Option<u64> {
        let given = &self.given;
        match limit {
            Limit::Guests => given.guests,
            Limit::ReportsAnHour => given.reports.map(Into::into),
            Limit::ReconnectSecs => given.reconnect.map(Into::into),
            Limit::RoomGraceSecs => given.grace.map(Into::into),
            Limit::TablesAPlayer | Limit::AiSeatsAPlayer | Limit::Tables | Limit::RelayedCalls => {
                None
            }
        }
    }

    /// How `limit` stands; no number is no bound.
    pub(crate) fn limit(&self, limit: Limit) -> Stands<Option<u64>> {
        if let Some(is) = self.given(limit) {
            return Stands {
                is: (is > 0).then_some(is),
                locked: true,
            };
        }
        let set = self.chosen.read().limits.get(&limit).copied();
        Stands {
            is: Some(set.unwrap_or(limit.range().usual).into()),
            locked: false,
        }
    }

    /// The most `limit` allows.
    pub(crate) fn most(&self, limit: Limit) -> usize {
        self.limit(limit)
            .is
            .and_then(|most| usize::try_from(most).ok())
            .unwrap_or(usize::MAX)
    }

    /// The seconds `limit` is.
    fn secs(&self, limit: Limit) -> u32 {
        self.limit(limit)
            .is
            .and_then(|secs| u32::try_from(secs).ok())
            .unwrap_or(limit.range().usual)
    }

    /// How long a lost seat is waited for at a table that names no window of
    /// its own (`clock.rs`), in seconds.
    pub(crate) fn reconnect_secs(&self) -> u32 {
        self.secs(Limit::ReconnectSecs)
    }

    /// How long a waiting room keeps the chair of a player whose client went
    /// away (`departure.rs`).
    pub(crate) fn room_grace(&self) -> Duration {
        Duration::from_secs(self.secs(Limit::RoomGraceSecs).into())
    }

    /// How `switch` stands.
    pub(crate) fn switch(&self, switch: Switch) -> Stands<bool> {
        let given = match switch {
            Switch::Chat => self.given.chat,
            Switch::CardTable => self.given.card_table,
            Switch::BanLists => self.given.ban_lists,
            Switch::CallRelay => self.given.call_relay,
        };
        if let Some(is) = given {
            return Stands { is, locked: true };
        }
        let set = self.chosen.read().switches.get(&switch).copied();
        Stands {
            is: set.unwrap_or(true),
            locked: false,
        }
    }

    /// Whether `switch` is on.
    pub(crate) fn on(&self, switch: Switch) -> bool {
        self.switch(switch).is
    }

    /// Sets `limit` to `to` for `by`, from now on and after a restart.
    pub(crate) async fn set_limit(
        &self,
        db: &DatabaseConnection,
        limit: Limit,
        to: u32,
        by: &By,
    ) -> Result<(), NotSet> {
        if self.limit(limit).locked {
            return Err(NotSet::Locked);
        }
        let range = limit.range();
        if !(range.least..=range.most).contains(&to) {
            return Err(NotSet::Range);
        }
        let _turn = self.changing.lock().await;
        store::set(db, &limit.row(), &to.to_string(), Some(&by.admin))
            .await
            .map_err(NotSet::Store)?;
        self.chosen.write().limits.insert(limit, to);
        Ok(())
    }

    /// Turns `switch` for `by`, from now on and after a restart.
    pub(crate) async fn set_switch(
        &self,
        db: &DatabaseConnection,
        switch: Switch,
        to: bool,
        by: &By,
    ) -> Result<(), NotSet> {
        if self.switch(switch).locked {
            return Err(NotSet::Locked);
        }
        let _turn = self.changing.lock().await;
        store::set(db, &switch.row(), on_off(to), Some(&by.admin))
            .await
            .map_err(NotSet::Store)?;
        self.chosen.write().switches.insert(switch, to);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_names_one_thing() {
        for limit in Limit::ALL {
            assert_eq!(Limit::of(limit.key()), Some(limit));
            let range = limit.range();
            assert!(range.least >= 1, "{limit:?}: none is no bound and no end");
            assert!(
                (range.least..=range.most).contains(&range.usual),
                "{limit:?}"
            );
        }
        for switch in Switch::ALL {
            assert_eq!(Switch::of(switch.key()), Some(switch));
        }
        // What is never set from here.
        for barred in [
            "watch",
            "watch_everything",
            "orders",
            "keep_days",
            "auth_mode",
            "",
        ] {
            assert_eq!(Limit::of(barred), None);
            assert_eq!(Switch::of(barred), None);
        }
    }

    #[test]
    fn a_variable_that_is_unset_or_empty_decides_nothing() {
        let read = |name: &'static str, value: &'static str| {
            Given::from_env(move |of| (of == name).then(|| value.to_owned()))
        };
        for name in [
            "BAYLEE_GUEST_CAP",
            "BAYLEE_SOCIAL",
            "BAYLEE_ROOM_GRACE_SECS",
        ] {
            for nothing in ["", "  "] {
                let given = Settings::new(read(name, nothing).expect(name));
                assert!(Limit::ALL.iter().all(|limit| !given.limit(*limit).locked));
                assert!(
                    Switch::ALL
                        .iter()
                        .all(|switch| !given.switch(*switch).locked)
                );
            }
        }
        let given = |name, value| Settings::new(read(name, value).expect(name));
        assert_eq!(given("BAYLEE_GUEST_CAP", " 25 ").most(Limit::Guests), 25);
        assert_eq!(given("BAYLEE_GUEST_CAP", "0").limit(Limit::Guests).is, None);
        assert_eq!(
            given("BAYLEE_REPORTS_PER_HOUR", "9000").most(Limit::ReportsAnHour),
            9000
        );
        assert_eq!(
            given("BAYLEE_ROOM_GRACE_SECS", "2").room_grace().as_secs(),
            2
        );
        assert!(!given("BAYLEE_CATALOG_UPDATES", "OFF").on(Switch::CardTable));
        assert!(
            given("BAYLEE_BANLIST_UPDATES", "on")
                .switch(Switch::BanLists)
                .locked
        );
        for (name, typo) in [
            ("BAYLEE_GUEST_CAP", "many"),
            ("BAYLEE_REPORTS_PER_HOUR", "0"),
            ("BAYLEE_RECONNECT_SECS", "5"),
            ("BAYLEE_ROOM_GRACE_SECS", "601"),
            ("BAYLEE_SOCIAL", "maybe"),
            ("BAYLEE_CALL_RELAY", "no"),
        ] {
            let why = read(name, typo).expect_err(name);
            assert!(why.contains(name), "{why}");
        }
    }

    #[test]
    fn the_operator_s_word_wins() {
        let plain = Settings::new(Given::default());
        assert_eq!(plain.most(Limit::Guests), 1000);
        assert_eq!(plain.reconnect_secs(), 180);
        assert!(plain.on(Switch::Chat));
        let given = Settings::new(Given {
            guests: Some(0),
            reconnect: Some(45),
            chat: Some(false),
            ..Given::default()
        });
        assert_eq!(given.most(Limit::Guests), usize::MAX, "no bound");
        assert_eq!(given.limit(Limit::Guests).is, None);
        assert_eq!(given.reconnect_secs(), 45);
        assert!(given.limit(Limit::ReconnectSecs).locked);
        assert!(!given.limit(Limit::RoomGraceSecs).locked);
        assert!(!given.on(Switch::Chat) && given.switch(Switch::Chat).locked);
        assert!(!given.switch(Switch::CardTable).locked);
    }
}
