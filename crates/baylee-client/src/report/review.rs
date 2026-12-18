//! An explicit, optional second opinion. No report ever waits on a model.
use super::{ClientSettings, Holders, ReportDesk, bugreport};
use crate::log_assistant::Review;
use bevy::prelude::*;
use bugreport::{Category, Kind};

#[derive(Default, Hash)]
pub(super) struct Preflight {
    pub(super) via: Option<String>,
    pub(super) revision: u64,
    pub(super) failed: bool,
    requested: Option<(u64, String)>,
    pub(super) with_log: bool,
    pending: Option<(u64, u64, String, bool)>,
}

impl Preflight {
    pub(super) fn request(&mut self, revision: u64, opening: u64, text: &str) {
        self.requested = (self.revision == revision && self.via.is_some() && !self.pending())
            .then(|| (opening, text.to_owned()));
    }

    pub(super) fn pending(&self) -> bool {
        self.pending.is_some()
    }
}

pub(super) fn sync(
    mut desk: ResMut<ReportDesk>,
    review: Option<ResMut<Review>>,
    settings: Res<ClientSettings>,
    holders: Holders,
) {
    let Some(mut review) = review else { return };
    let enabled = desk.open
        && !desk.form.confirming
        && desk.form.kind == Kind::Bug
        && desk.form.can_send(true)
        && desk.form.chars() <= 2000;
    let with_log = settings.reports.allows(Category::Log) && desk.gathered.has(Category::Log);
    if let Some((id, opening, text, included)) = &desk.review.pending {
        let id = *id;
        if !enabled
            || *included != with_log
            || *opening != desk.opening
            || text != desk.form.text.text()
        {
            review.cancel(id);
            desk.review.pending = None;
        } else if let Some(answer) = review.result(id) {
            let accepted = answer.is_ok_and(|(explanation, warning)| {
                bugreport::seal(&explanation, &holders.keyring(&settings).secrets()).is_ok()
                    && desk.form.attach_checked(explanation, warning, with_log)
            });
            desk.review.failed = !accepted;
            desk.review.pending = None;
            review.cancel(id);
        } else {
            return;
        }
    }
    let offered = (enabled
        && review.available()
        && desk
            .form
            .finding(&desk.gathered, &settings.reports)
            .is_none())
    .then(|| review.via());
    if desk.review.via.as_deref() != offered || desk.review.with_log != with_log {
        desk.review.with_log = with_log;
        desk.review.via = offered.map(str::to_owned);
        desk.review.revision = desk.review.revision.wrapping_add(1);
        desk.review.requested = None;
    }
    if !enabled && desk.review.failed {
        desk.review.failed = false;
    }
    if desk.review.requested.is_none() {
        return;
    }
    if let Some((opening, text)) = desk.review.requested.take()
        && opening == desk.opening
        && text == desk.form.text.text()
        && offered.is_some()
    {
        let log = desk.gathered.log.as_ref().filter(|_| with_log);
        if bugreport::seal(&(&text, log), &holders.keyring(&settings).secrets()).is_err() {
            desk.review.failed = true;
            return;
        }
        let id = review.start(text.clone(), log);
        desk.review.pending = Some((id, opening, text, with_log));
        desk.review.failed = false;
    }
}
