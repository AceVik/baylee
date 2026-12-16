//! A passive, time-limited invitation. The realm owns consent and launch.
use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{controls, glyph, tokens};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Command as Intent, ReadyCheck, Snapshot};
use bevy::prelude::*;
use std::time::Duration;
use uuid::Uuid;

use crate::{
    input::{Action, button},
    projection::{npc, words},
    shell::Canvas,
};

#[derive(Component)]
pub(crate) struct Countdown {
    lang: Lang,
    shown: u8,
}

fn timer(lang: Lang, seconds: u8) -> String {
    Phrase::AdventurePartyTimer.fill(lang, &[&seconds.to_string()])
}

/// A new view carries remaining time rounded up. Never let a redraw, a
/// second join or an unrelated refresh restart a running countdown.
pub(crate) fn countdown(
    time: Res<Time>,
    client: Option<Res<WorldClient>>,
    mut last: Local<Option<(Uuid, Duration)>>,
    mut labels: Query<(&mut Text, &mut Countdown)>,
) {
    let Some(check) = client.as_deref().and_then(|c| c.view.as_ref()?.proposal) else {
        *last = None;
        return;
    };
    let now = time.elapsed();
    let estimate = now + Duration::from_secs(u64::from(check.seconds));
    let end = match *last {
        Some((id, previous)) if id == check.id => estimate.min(previous),
        _ => estimate,
    };
    *last = Some((check.id, end));
    let remaining = end.saturating_sub(now);
    let seconds = u8::try_from(remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0))
        .unwrap_or(check.seconds);
    for (mut label, mut count) in &mut labels {
        if count.shown != seconds {
            count.shown = seconds;
            label.0 = timer(count.lang, seconds);
        }
    }
}

impl Canvas<'_, '_, '_> {
    pub(in crate::hud) fn ready(
        &mut self,
        view: &Snapshot,
        check: ReadyCheck,
        stack: Option<Entity>,
    ) {
        let m = self.kit.m;
        let pane = if let Some(stack) = stack {
            self.glass(
                stack,
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(m.px(12.)),
                    row_gap: m.px(6.),
                    ..default()
                },
            )
        } else {
            self.pending_pane()
        };
        let row = self.row(pane, 8.);
        self.icon(row, glyph::SHIELD, m.text, tokens::GOLD);
        let title = self.column(row, 0.);
        let lang = self.lang();
        let name = view
            .party
            .iter()
            .find(|m| m.id == check.initiator)
            .map_or_else(
                || self.tr(Phrase::AdventurePartyMember),
                |m| m.name.as_str(),
            );
        let enemy = npc(view, check.enemy)
            .map_or_else(|| self.tr(Phrase::WorldMapEnemy), |n| words(&n.name, lang));
        self.bold(
            title,
            &Phrase::AdventurePartyCall.fill(lang, &[name, enemy]),
            tokens::INK,
        );
        self.icon(row, glyph::CLOCK, m.small, tokens::GOLD);
        let shown = check.seconds;
        let label = controls::label(
            self.cmd,
            self.kit,
            &timer(lang, shown),
            m.text,
            tokens::GOLD,
        );
        self.cmd
            .entity(label)
            .insert((Countdown { lang, shown }, ChildOf(row)));
        if view.committed() {
            self.badge(pane, self.tr(Phrase::AdventurePartyReady), tokens::GAIN);
            return;
        }
        self.enemy_rewards(pane, view, check.enemy, tokens::GOLD);
        self.note(pane, self.tr(Phrase::AdventurePartySeal), tokens::INK);
        let row = self.social_row(pane);
        let answer = |accept| {
            Action::Send(Intent::Ready {
                check: check.id,
                accept,
            })
        };
        self.compact(
            row,
            glyph::CHECK,
            self.tr(Phrase::AdventurePartyJoin),
            button("party-join", answer(true)),
        );
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(Phrase::AdventurePartyPass),
            button("party-pass", answer(false)),
        );
    }
}
