//! Animate changes of page, never a rebuild from typing or updating a count.
use super::{
    ReportDesk,
    form::{DeskRoot, ReportAnchor},
};
use crate::{hud::motion, prefs::Prefs, settings::ClientSettings};
use bevy::prelude::*;

#[derive(Default)]
pub(super) struct Entrance {
    page: Option<(bool, bool)>,
    open: bool,
    sheet: f32,
    attachments: f32,
    outcome: Option<std::mem::Discriminant<baylee_client_core::bugreport::Status>>,
    notice: f32,
}

impl Entrance {
    fn advance(&mut self, page: (bool, bool), open: bool, dt: f32, still: bool) {
        if self.page != Some(page) {
            self.page = Some(page);
            self.sheet = 0.;
            self.attachments = 1.;
        } else if open != self.open {
            self.attachments = 0.;
        }
        self.open = open;
        self.sheet = motion::step(self.sheet, 0.21, dt, still);
        self.attachments = motion::step(self.attachments, 0.16, dt, still);
    }
}

pub(super) fn animate(
    mut phase: Local<Entrance>,
    desk: Res<ReportDesk>,
    settings: Res<ClientSettings>,
    prefs: Option<Res<Prefs>>,
    time: Option<Res<Time>>,
    mut shades: Query<&mut BackgroundColor, With<DeskRoot>>,
    mut sections: Query<(&ReportAnchor, &mut UiTransform)>,
) {
    if shades.is_empty() {
        if phase.page.is_some() {
            *phase = Entrance::default();
        }
        return;
    }
    let dt = time.map_or(1., |t| t.delta_secs());
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    phase.advance(
        (desk.open, desk.form.confirming),
        !settings.report_attachments_closed,
        dt,
        still,
    );
    let outcome = std::mem::discriminant(&desk.form.status);
    if phase.outcome != Some(outcome) {
        phase.outcome = Some(outcome);
        phase.notice = 0.;
    }
    phase.notice = motion::step(phase.notice, 0.24, dt, still);
    let alpha = 1. - (1. - phase.sheet).powi(3);
    for mut shade in &mut shades {
        shade.set_if_neq(BackgroundColor(Color::BLACK.with_alpha(0.82 * alpha)));
    }
    for (role, mut transform) in &mut sections {
        let mut pose = UiTransform::default();
        match role {
            ReportAnchor::Form => {
                pose.scale = Vec2::splat(1. + 0.35 * (motion::opening(phase.sheet) - 1.));
                pose.translation.y = px(10. * (1. - alpha));
            }
            ReportAnchor::Attachments => {
                pose.translation.y = px(-6. * (1. - phase.attachments).powi(2));
            }
            ReportAnchor::Delivery => {
                let remaining = (1. - phase.notice).powi(3);
                pose.translation.y = px(-9. * remaining);
                pose.scale = Vec2::splat(1. - 0.025 * remaining);
            }
            _ => continue,
        }
        transform.set_if_neq(pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retained_footer_stays_still_while_typing_and_opening_attachments() {
        let mut phase = Entrance::default();
        phase.advance((true, false), false, 0.3, false);
        phase.advance((true, false), true, 0.03, false);
        assert!(phase.sheet >= 1. && phase.attachments < 1.);
        phase.advance((true, true), true, 0.03, false);
        assert!(phase.sheet < 1.);
        phase.advance((true, false), true, 0., true);
        assert!(phase.sheet >= 1.);
    }
}
