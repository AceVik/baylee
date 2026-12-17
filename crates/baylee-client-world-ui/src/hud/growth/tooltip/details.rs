//! Resolve one read-only view for the pointer, keyboard focus and inspector.
//! Use the projected character in the planner exactly as in the actual game.
use super::super::{canopy, expedition};
use super::{Character, Lang, Phrase, Talent, labels};
use baylee_world_protocol::{
    decks,
    rpg::{FOCUS_LIMIT, MASTERY_LIMIT, RUNE_LIMIT, Rune, talent_budget},
};

pub(super) struct Details {
    pub title: &'static str,
    pub category: String,
    pub rank: String,
    pub effect: String,
    pub next: Option<String>,
    pub explanation: &'static str,
    pub action: String,
    pub status: String,
    pub blocked: bool,
    pub budget: Option<String>,
}

impl Details {
    pub(super) fn new(me: &Character, node: Talent, lang: Lang) -> Self {
        let t = &me.rpg.talents;
        let rank = t.rank(node);
        let full = rank >= node.max_rank();
        let free = talent_budget(me.level()).saturating_sub(t.spent());
        let rank_label = Phrase::TalentTipRank.text(lang);
        let (effect, next) = if node.is_socket() {
            socket(me, node, lang)
        } else {
            let effect = labels::at_rank(node, lang, rank.max(1));
            let next = (rank > 0 && !full).then(|| {
                let bonus = labels::at_rank(node, lang, rank + 1);
                format!("{} · {bonus}", Phrase::TalentTipNext.text(lang))
            });
            (effect, next)
        };
        let reason = (!full).then(|| blocked(me, node, free, lang)).flatten();
        let blocked = reason.is_some();
        let status = reason.unwrap_or_else(|| {
            if full {
                Phrase::TalentTipFull
            } else {
                Phrase::TalentTipAvailable
            }
            .text(lang)
            .to_owned()
        });
        let budget = (!full).then(|| {
            // The highlight already visits both sides once, even when they
            // share a root. An upgrade only costs the next point.
            let cost = if rank > 0 {
                1
            } else {
                let path = canopy::path(node);
                Talent::ALL
                    .into_iter()
                    .filter(|&n| path[n as usize] && t.rank(n) == 0)
                    .count()
            };
            format!(
                "{} {cost}   ·   {} {free}",
                Phrase::TalentTipPath.text(lang),
                Phrase::GrowthTalentPoints.text(lang)
            )
        });
        Self {
            title: labels::name(node).text(lang),
            category: labels::category(node, lang),
            rank: format!("{rank_label} {rank}/{}", node.max_rank()),
            effect,
            next,
            explanation: labels::explanation(node).text(lang),
            action: activation(me, node, lang),
            status,
            blocked,
            budget,
        }
    }

    pub(super) fn readable(&self) -> String {
        [
            Some(self.title),
            Some(self.category.as_str()),
            Some(self.rank.as_str()),
            Some(self.effect.as_str()),
            self.next.as_deref(),
            Some(self.explanation),
            Some(self.action.as_str()),
            Some(self.status.as_str()),
            self.budget.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n")
    }
}

fn socket(me: &Character, node: Talent, lang: Lang) -> (String, Option<String>) {
    let tree = node.tree();
    let installed = me.rpg.talents.rune(tree, me.starter);
    let matching = Rune::ALL.into_iter().find(|r| r.affinity() == Some(tree));
    let rune_effect = |rune: Rune| {
        let effects = labels::effects(rune.effects(tree), lang);
        format!("{} · {effects}", labels::rune(rune).text(lang))
    };
    let effect = installed.map_or_else(
        || {
            if me.rpg.talents.rank(node) == 0 {
                Phrase::GrowthSocketHelp.text(lang).to_owned()
            } else {
                format!(
                    "{} · {}",
                    Phrase::GrowthSocket.text(lang),
                    Phrase::ArrangeEmptyPile.text(lang)
                )
            }
        },
        rune_effect,
    );
    let preview = matching.map(|r| {
        let line = if Some(r) == installed {
            labels::rune(r).text(lang).to_owned()
        } else {
            rune_effect(r)
        };
        format!("{} · {line}", Phrase::GrowthResonance.text(lang))
    });
    (effect, preview)
}

fn activation(me: &Character, node: Talent, lang: Lang) -> String {
    let talents = &me.rpg.talents;
    let active = talents.active(node, me.starter);
    let mut parts = Vec::new();
    if node.focus_cost() > 0 {
        let cost = talents.cost(node);
        let next = talents.next_cost(node);
        let focus = Phrase::GrowthFocus.text(lang);
        parts.push(if cost == next {
            format!("{focus} {cost}")
        } else {
            format!("{focus} {cost} → {next}")
        });
    } else if node.is_socket() {
        let count = talents.rune_count(me.starter);
        parts.push(format!(
            "{} {count}/{RUNE_LIMIT}",
            Phrase::GrowthRunes.text(lang)
        ));
    } else {
        parts.push(Phrase::GrowthPassive.text(lang).to_owned());
    }
    if node.focus_cost() > 0 || node.is_socket() {
        parts.push(format!(
            "{} {}",
            Phrase::ChairDeck.text(lang),
            me.starter + 1
        ));
    }
    if active && (node.focus_cost() > 0 || node.is_socket()) {
        parts.push(Phrase::GrowthActive.text(lang).to_owned());
    }
    parts.join("  ·  ")
}

fn blocked(me: &Character, node: Talent, free: u8, lang: Lang) -> Option<String> {
    let t = &me.rpg.talents;
    if node.discounts().is_some() && t.mastery_count() >= MASTERY_LIMIT {
        return Some(Phrase::GrowthMasteryLimit.text(lang).into());
    }
    if !t.prerequisites_met(node) {
        let missing: Vec<_> = node
            .prerequisite()
            .into_iter()
            .chain(node.second_parent())
            .filter(|&p| t.rank(p) == 0)
            .map(|p| labels::name(p).text(lang))
            .collect();
        return Some(format!(
            "{} · {}",
            Phrase::GrowthRequires.text(lang),
            missing.join(" + ")
        ));
    }
    if free == 0 {
        return Some(Phrase::GrowthNoPoints.text(lang).into());
    }
    if node == Talent::Echo && expedition::size(me, me.starter).is_none() {
        return Some(format!(
            "{} · {}",
            Phrase::GrowthRequires.text(lang),
            Phrase::FormatCommander.text(lang)
        ));
    }
    // A focused upgrade must fit every deck that uses it.
    let increase = t.next_cost(node).saturating_sub(t.cost(node));
    if increase == 0 {
        return None;
    }
    let busy = (0u8..)
        .take(decks::STARTERS.len())
        .filter(|&slot| {
            t.active(node, slot) && t.focused(slot).saturating_add(increase) > FOCUS_LIMIT
        })
        .map(|i| (i + 1).to_string())
        .collect::<Vec<_>>()
        .join(", ");
    (!busy.is_empty()).then(|| {
        format!(
            "{} · {} {busy}",
            Phrase::GrowthNoFocus.text(lang),
            Phrase::ShellDecks.text(lang)
        )
    })
}
