//! Only information in the local view, current offer and already cached
//! proposal. Reading a preview never runs a planner or creates an answer.
use super::{Guidance, Row, palette};
use crate::{Duel, cardtext::CardTexts, choices, mana_ai::Preview};
use baylee_client_core::{
    Lang, decision, i18n::Phrase, interaction::nonmana_price, manapip, perspective::ControlLine,
};
use baylee_core::{ids::ObjectId, types::TypeSet};
use baylee_engine::choice::{CastModeKind, LegalActions};
use baylee_view::{HandObject, PlayerView};

impl Guidance {
    pub(in crate::hud::overlay) fn for_hover(
        duel: &Duel,
        id: ObjectId,
        texts: &CardTexts,
        lang: Lang,
        height: f32,
    ) -> Option<Self> {
        if duel.watching
            || duel.replay.is_some()
            || duel.my_seat_eliminated()
            || duel.game_menu
            || duel.hovered_log.is_some()
            || duel.ending().is_some()
            || duel.armed.is_some()
            || duel.mana_run.is_some()
            || duel.cast_menu.is_some()
            || duel.ability_menu.is_some()
        {
            return None;
        }
        let view = duel.view.as_ref()?;
        let card = decision::hand(view).iter().find(|c| c.id == id)?;
        if matches!(ControlLine::of(view), Some(ControlLine::DecidedBy { .. })) {
            return Some(Self::reason(Phrase::CardDecidedForYou, lang));
        }
        if !duel.is_my_turn_to_act() {
            return Some(Self::reason(Phrase::GuideNoPriority, lang));
        }
        // During discard, selection, mulligans etc. the gesture is an
        // answer to the current choice. No playability warning applies.
        let legal = duel.interaction.as_ref()?.legal_actions()?;
        if view.owed.is_some() && view.awaiting == Some(view.seat) {
            return Some(Self::reason(Phrase::GuidePayFirst, lang));
        }
        if duel.drafting() {
            return None;
        }
        let mut guide = refusal(duel, legal, card)
            .map(|p| Self::reason(p, lang))
            .unwrap_or_default();
        let payment = duel
            .mana_preview
            .as_ref()
            .filter(|p| duel.hovered == Some(id) && p.current_for(duel));
        if let Some(preview) = payment {
            guide.payment(preview, view, texts, lang);
        } else if let Some(cost) = ordinary_price(view, legal, card) {
            let mut row = Row::new(Phrase::RowManaPayment.text(lang), palette::DOCK_INK, 1);
            row.before = manapip::cost(&cost);
            guide.rows.push(row);
        }
        if let Some(face) = crate::reach::printed_face(card.card)
            && !face.mandatory_additional_costs.is_empty()
        {
            let price = nonmana_price(lang, face.mandatory_additional_costs);
            guide.rows.push(Row::new(
                format!("{} · {price}", Phrase::GuideExtra.text(lang)),
                palette::ACTIVE,
                2,
            ));
        }
        // Bounded even for a spell with many mode combinations. At phone
        // height keep the needed price and adjustment hint ahead of extras.
        let budget = (height * 0.24).clamp(124.0, 164.0);
        let names = choices::FaceNames {
            view: Some(view),
            texts: Some(texts),
        };
        guide.others(card, legal, names, lang, budget);
        if let Some(preview) = payment
            && guide.height() + super::LINE <= budget
        {
            guide.rows.push(Row::new(
                follow(preview, view, texts, lang),
                palette::ACCENT,
                1,
            ));
        }
        (!guide.rows.is_empty()).then_some(guide)
    }

    fn reason(reason: Phrase, lang: Lang) -> Self {
        Self {
            rows: vec![Row::new(reason.text(lang), palette::DANGER, 2)],
        }
    }

    fn payment(&mut self, preview: &Preview, view: &PlayerView, texts: &CardTexts, lang: Lang) {
        let mut summary = Row::new(
            format!(
                "  {{T}} {}  →  {} {} ",
                preview.plan.taps(),
                preview.free,
                Phrase::ManaLeftSources.text(lang)
            ),
            palette::DOCK_INK,
            1,
        );
        summary.before = manapip::cost(&preview.plan.cost);
        summary.after = preview.options().map(manapip::of_mana).collect();
        self.rows.push(summary);
        let sources = grouped(preview.plan.steps.iter().filter_map(|step| {
            let object = view.object(step.source)?;
            let mut name = crate::face::name_in(object, view, texts, lang);
            // Mystic Gate, for instance, may ask the same colour twice.
            for color in step.color.into_iter().chain(step.second) {
                name.push_str(" {");
                name.push_str(&crate::mana_stream::letters(&[color]));
                name.push('}');
            }
            Some(name)
        }));
        if !sources.is_empty() {
            self.rows.push(Row::new(sources, palette::DOCK_INK, 1));
        }
        if !preview.plan.is_empty() {
            self.rows
                .push(Row::new(Phrase::GuideAdjust.text(lang), palette::ACCENT, 2));
        }
    }

    fn others(
        &mut self,
        card: &HandObject,
        legal: &LegalActions,
        names: choices::FaceNames<'_>,
        lang: Lang,
        budget: f32,
    ) {
        // Use the host's whole price, including increases and reductions.
        // This is a quote, never a promise that the pool can pay right now.
        let mut ways = legal
            .cast_ways
            .iter()
            .filter(|(id, way)| {
                *id == card.id
                    && !matches!(
                        way.kind,
                        CastModeKind::Normal | CastModeKind::PlayLandFace(_)
                    )
            })
            .peekable();
        while self.height() + 2.0 * super::LINE <= budget {
            let Some((_, way)) = ways.next() else {
                break;
            };
            let mut label = choices::cast_label(way.kind, lang, card.id, names);
            let detail = detail(card, way.kind, lang);
            if label.is_empty() {
                label = detail;
            } else if !detail.is_empty() {
                if matches!(way.kind, CastModeKind::Alternative(_)) {
                    if detail != Phrase::GuideOther.text(lang) {
                        label = detail;
                    }
                } else {
                    label.push_str(" · ");
                    label.push_str(&detail);
                }
            }
            if label.is_empty() {
                label = Phrase::GuideModes.text(lang).to_owned();
            } else if matches!(way.kind, CastModeKind::Alternative(_)) {
                label = format!("{} · {label}", Phrase::GuideModes.text(lang));
            }
            if self.height() + 4.0 * super::LINE > budget && ways.peek().is_some() {
                label.push_str(" …");
            }
            let mut row = Row::new(label, palette::ACTIVE, 2);
            row.before = manapip::cost(&way.cost);
            self.rows.push(row);
        }
    }
}

/// When the plan can't be used, a host quote is still useful for a missing
/// payment, an increased or reduced price, or a comparison to other modes.
/// Don't manufacture a normal option on a modal-only cast.
fn ordinary_price(
    view: &PlayerView,
    legal: &LegalActions,
    card: &HandObject,
) -> Option<baylee_core::mana::ManaCost> {
    let mut ways = legal
        .cast_ways
        .iter()
        .filter(|(id, _)| *id == card.id)
        .peekable();
    if ways.peek().is_some() {
        return ways
            .find(|(_, way)| way.kind == CastModeKind::Normal)
            .map(|(_, way)| way.cost);
    }
    if !legal.castable_once_paid(card.id) {
        return None;
    }
    let cost = crate::mana_run::spell_cost(view, legal, card.id)?;
    let printed = crate::manasources::hand_cost(card)?;
    (printed.symbols().next().is_some() && (legal.payable.contains(&card.id) || cost != printed))
        .then_some(cost)
}

fn detail(card: &HandObject, kind: CastModeKind, lang: Lang) -> String {
    // The chooser's alternative index always counts the front face.
    let Some(face) = baylee_cards::by_index(card.card.index).and_then(|d| d.faces.first()) else {
        return String::new();
    };
    let parts = match kind {
        CastModeKind::Alternative(i) => face.alternative_costs.get(i).map(|a| a.cost.parts),
        CastModeKind::OptionalCost => face.optional_cost.map(|cost| cost.parts),
        CastModeKind::Kicked => {
            return face
                .additional_costs
                .iter()
                .map(|cost| nonmana_price(lang, cost.parts))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
        }
        _ => None,
    };
    parts.map_or_else(String::new, |p| nonmana_price(lang, p))
}

fn refusal(duel: &Duel, legal: &LegalActions, card: &HandObject) -> Option<Phrase> {
    let id = card.id;
    if legal.lands.contains(&id)
        || legal.castable.contains(&id)
        || legal.suspendable.contains(&id)
        || legal.foretellable.contains(&id)
        || legal.abilities.iter().any(|(source, _)| *source == id)
        || duel.reachable.contains(&id)
        || duel.suspend_reach.contains(&id)
        || duel.foretell_reach.contains(&id)
        || duel.ability_reach.contains(&id)
    {
        return None;
    }
    Some(match crate::input::hand_refusal(duel, id)? {
        Phrase::CardWrongTime => Phrase::GuideMain,
        Phrase::CardCostsUnavailable if card.types.contains(TypeSet::LAND) => Phrase::GuideNoLand,
        // Missing legal action alone is not proof of insufficient mana.
        Phrase::CardCostsUnavailable if !legal.payable.contains(&id) => Phrase::GuideNoPlay,
        reason => reason,
    })
}

fn grouped(names: impl Iterator<Item = String>) -> String {
    let mut groups: Vec<(String, usize)> = Vec::new();
    for name in names {
        if let Some((_, n)) = groups.iter_mut().find(|(s, _)| *s == name) {
            *n += 1;
        } else {
            groups.push((name, 1));
        }
    }
    groups
        .into_iter()
        .map(|(name, n)| {
            if n == 1 {
                name
            } else {
                format!("{n}× {name}")
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

fn follow(preview: &Preview, view: &PlayerView, texts: &CardTexts, lang: Lang) -> String {
    let hand = decision::hand(view);
    let next = preview
        .follow
        .iter()
        .filter_map(|id| hand.iter().find(|h| h.id == *id))
        .map(|h| {
            crate::face::face_name(h.id, usize::from(h.card.face), view, Some(texts))
                .unwrap_or_else(|| h.name.clone())
        });
    let names = grouped(next);
    if names.is_empty() {
        Phrase::ManaUnusedHint.text(lang).to_owned()
    } else {
        format!("{} · {names}", Phrase::ManaPossibleFollow.text(lang))
    }
}
