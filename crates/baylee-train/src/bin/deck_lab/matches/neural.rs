//! Strict, greedy, view-only inference. The house only plays the opponent.

use super::Pilot;
use anyhow::{Context as _, Result};
use baylee_core::ids::PlayerId;
use baylee_gamehost::Session;
use baylee_train::features4::SourceKind4;
use baylee_train::netplay4::{
    CatalogBinding4, CatalogPolicy4, ModelIdentity, NetPlayer4, PolicyMode4,
};
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub(super) struct Details {
    identity: ModelIdentity,
    catalog: Option<CatalogBinding4>,
    rule_refs_left_out: u64,
}

impl Details {
    pub(super) fn same_export(&self, other: &Self) -> bool {
        self.identity == other.identity && self.catalog == other.catalog
    }
}

pub(super) fn details(net: &NetPlayer4) -> Details {
    Details {
        identity: net.model_identity().clone(),
        catalog: net.catalog_binding().cloned(),
        rule_refs_left_out: net.rule_refs_left_out(),
    }
}

pub(super) fn load(path: &Path, drift: bool) -> Result<Pilot> {
    let policy = if drift {
        CatalogPolicy4::Drift
    } else {
        CatalogPolicy4::Exact
    };
    let mut net = NetPlayer4::load_with(path, policy)?
        .with_policy_mode(PolicyMode4::Raw)
        .with_thinking_steps(2)?
        .with_temperature(0.0);
    net.set_strict_raw();
    Ok(Pilot::Net(Box::new(net)))
}

pub(super) fn step(
    net: &mut NetPlayer4,
    session: &mut Session,
    seat: u8,
    observations: &mut super::Observations<'_>,
) -> Result<()> {
    let me = PlayerId::new(seat);
    // As in eval4, observe before *every* answer, including the opponent's.
    let observation = if net.uses_announcement_context() {
        session.observe_view_with_announcement_context(me)
    } else if net.uses_payment_context() {
        session.observe_view_with_payment_context(me)
    } else if net.is_encoder7() {
        session.observe_view_with_context(me)
    } else {
        session.observe_view(me)
    };
    observations.note(&observation);
    net.observe(&observation)?;
    if session.needs_pump() {
        session.pump_at_most(1);
        return Ok(());
    }
    let (pending, view) = if net.uses_announcement_context() {
        session.view_for_with_announcement_context(me)
    } else if net.uses_payment_context() {
        session.view_for_with_payment_context(me)
    } else if net.is_encoder7() {
        session.view_for_with_context(me)
    } else {
        session.view_for(me)
    }
    .context("no pending decision for the net")?;
    let answer = net.act_strict_raw(&view, &pending, &[None, None])?;
    // The pending question can split permanent groups. Use the same
    // decision encoding and seat knowledge as the raw policy, before the
    // engine advances. This read-only snapshot never executes the graph.
    let decision_seq = session.decision_seq();
    let encoding = (answer.provenance.source == SourceKind4::Net && observations.probe.is_some())
        .then(|| net.policy_encoding(&view, &pending, &[None, None]));
    session
        .act_slice(me, answer.action, 0)
        .map_err(anyhow::Error::msg)?;
    if let Some((state, menu)) = encoding
        && let Some((plan, coverage)) = &mut observations.probe
    {
        let frame = super::plan_probe::project(plan, &view, &state);
        if let Some(writer) = &mut observations.trace {
            writer.record(decision_seq, &view, &pending, &state, &menu, &frame)?;
        }
        coverage.note_decision(frame);
    }
    Ok(())
}
