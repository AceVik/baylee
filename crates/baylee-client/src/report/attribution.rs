//! A manual bug may ask the official gateway for account credit. Only the
//! server chooses the account and decides whether its start date has passed.
use super::{LobbyState, ReportDesk, Route, Via};
use baylee_client_core::bugreport::Kind;
use uuid::Uuid;

/// The account worker and gateway login each have a generation that remains
/// stable during bearer renewals. Neither value is sent or persisted.
pub(super) type Session = (u64, u64);

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn session(lobby: Option<&LobbyState>) -> Option<Session> {
    let lobby = lobby?;
    if lobby.offline.is_some()
        || !lobby.lobby.has_registered_gateway_account()
        || !lobby.has_central_account()
        || !super::gateway_list::is_official(&lobby.gateway)
    {
        return None;
    }
    let account = lobby.central_handle()?;
    (account.is_active() && account.public_id.is_some())
        .then(|| (account.library_epoch(), lobby.lobby.session_serial()))
}

#[cfg(target_arch = "wasm32")]
pub(super) fn session(_: Option<&LobbyState>) -> Option<Session> {
    None
}

#[derive(Default)]
pub(super) struct Attribution {
    /// One ID per draft in the same login, retained through ambiguous replies.
    draft: Option<(Session, Uuid)>,
    /// Only a rendered review can enable submission, including by keyboard.
    shown: Option<Uuid>,
}

impl ReportDesk {
    pub(super) fn refresh_attribution(&mut self, current: Option<Session>) {
        if self.attribution.draft.map(|(epoch, _)| epoch) != current {
            self.form.confirming = false;
            self.attribution = Attribution {
                draft: current.map(|epoch| (epoch, Uuid::now_v7())),
                shown: None,
            };
        }
    }

    pub(super) fn bug_request(&self) -> Option<Uuid> {
        self.attribution
            .draft
            .filter(|_| self.form.kind == Kind::Bug)
            .map(|(_, id)| id)
    }

    pub(super) fn via<'a>(&self, route: &Route, device: &'a str) -> Via<'a> {
        match route {
            Route::Direct(_) => Via::Direct { device },
            Route::Gateway(_) => self
                .bug_request()
                .map_or(Via::Gateway, |request_id| Via::AccountBug { request_id }),
            Route::Nowhere => Via::Gateway,
        }
    }

    pub(super) fn review_drawn(&mut self) {
        self.attribution.shown = self.bug_request();
    }

    pub(super) fn start_review(&mut self) {
        self.attribution.shown = None;
    }

    pub(super) fn accepts_review(&mut self, current: Option<Session>) -> bool {
        let reviewed = self.attribution.shown.take();
        if self.attribution.draft.map(|(epoch, _)| epoch) != current
            || reviewed != self.bug_request()
        {
            self.form.confirming = false;
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_valid_receipt_retires_the_drafts_retry_id() {
        use super::super::{Answers, answers, gateway_answers};
        use bevy::{ecs::system::RunSystemOnce, prelude::World};
        let current = Some((1, 2));
        let mut world = World::new();
        world.init_resource::<Answers>();
        let mut desk = ReportDesk::default();
        desk.refresh_attribution(current);
        let original = desk.bug_request().unwrap();
        world.insert_resource(desk);
        for (status, body) in [(0, ""), (201, "{}"), (503, "")] {
            gateway_answers(&world, status, body);
            world.run_system_once(answers).unwrap();
            let mut desk = world.resource_mut::<ReportDesk>();
            desk.refresh_attribution(current);
            assert_eq!(desk.bug_request(), Some(original));
        }
        gateway_answers(&world, 201, r#"{"report_id":"abc"}"#);
        world.run_system_once(answers).unwrap();
        let mut desk = world.resource_mut::<ReportDesk>();
        assert_eq!(desk.bug_request(), None);
        desk.refresh_attribution(current);
        assert_ne!(desk.bug_request(), Some(original));
    }

    #[test]
    fn stale_confirmation_never_credits_another_session_and_retry_keeps_the_id() {
        let mut desk = ReportDesk::default();
        let route = Route::Gateway(super::super::gateway_list::PINNED.into());
        assert_eq!(desk.via(&route, ""), Via::Gateway);
        let current = Some((1, 1));
        desk.refresh_attribution(current);
        let request_id = desk.bug_request().unwrap();
        assert_eq!(request_id.get_version_num(), 7);
        assert_eq!(desk.via(&route, ""), Via::AccountBug { request_id });
        assert!(matches!(
            desk.via(&Route::Direct("https://example.invalid".into()), "device"),
            Via::Direct { .. }
        ));
        desk.start_review();
        assert!(!desk.accepts_review(current), "review was never rendered");
        desk.review_drawn();
        assert!(desk.accepts_review(current));
        assert!(!desk.accepts_review(current), "a stale second click");
        desk.refresh_attribution(current);
        assert_eq!(desk.bug_request(), Some(request_id));
        desk.review_drawn();
        assert!(!desk.accepts_review(Some((2, 1))));
        desk.review_drawn();
        assert!(!desk.accepts_review(Some((1, 2))));
        desk.refresh_attribution(Some((2, 1)));
        assert_ne!(desk.bug_request(), Some(request_id));
        desk.review_drawn();
        assert!(!desk.accepts_review(None));
        desk.refresh_attribution(None);
        assert_eq!(desk.via(&route, ""), Via::Gateway);
    }

    #[test]
    fn the_bug_notice_and_id_do_not_apply_to_other_topics_or_gateway_only_users() {
        let mut state = super::super::tests::signed_in();
        state.gateway = super::super::gateway_list::PINNED.into();
        assert_eq!(session(Some(&state)), None);
        assert_eq!(session(None), None);
        let mut desk = ReportDesk::default();
        desk.refresh_attribution(Some((1, 1)));
        let route = Route::Gateway(state.gateway);
        for kind in [Kind::Improvement, Kind::Feedback, Kind::Other, Kind::Crash] {
            desk.form.kind = kind;
            assert_eq!(desk.bug_request(), None);
            assert_eq!(desk.via(&route, ""), Via::Gateway);
        }
    }
}
