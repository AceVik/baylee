//! A measured part of the hover bubble. No text over the print, no pointer
//! capture and no geometry change between an estimate and its fallback.

use crate::hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold};
use baylee_client_core::{
    Lang, board::KeywordBadge, cardrail, i18n::Phrase, targeting::preview::Impact,
};
use baylee_client_kit::elide::ElideText;
use bevy::prelude::*;

pub(in crate::hud::overlay) const HEIGHT: f32 = 48.;

struct Caption {
    icon: char,
    title: String,
    detail: String,
    keywords: String,
    ink: Color,
}

impl Caption {
    fn new(effect: Impact, lang: Lang) -> Self {
        let word = |p: Phrase| p.text(lang).to_owned();
        let mut title = word(Phrase::ImpactPossible);
        let mut keywords = String::new();
        let (icon, detail) = match effect {
            Impact::Stats {
                before: (p, t),
                after: (np, nt),
                granted,
                ..
            } => {
                keywords = KeywordBadge::from_bits(granted)
                    .into_iter()
                    .filter_map(cardrail::glyph_of)
                    .take(4)
                    .collect();
                if keywords.is_empty() && (p, t) == (np, nt) {
                    (glyph::INFO, word(Phrase::ImpactUnknown))
                } else {
                    (glyph::CREATURE, format!("{p}/{t}  →  {np}/{nt}"))
                }
            }
            Impact::Damage {
                amount,
                before,
                after,
                ..
            } => {
                title = format!("{} · {} {amount}", title, word(Phrase::RailDamage));
                let left = if effect.lethal() {
                    Phrase::ImpactLethal
                } else {
                    Phrase::ImpactLeft
                };
                (glyph::ENERGY, format!("{}  {before} → {after}", word(left)))
            }
            Impact::LifeLoss {
                amount,
                before,
                after,
            } => {
                title = Phrase::RunLoses.fill(lang, &[&amount.to_string()]);
                let left = if effect.lethal() {
                    Phrase::ImpactLethal
                } else {
                    Phrase::ImpactLeft
                };
                (glyph::HEART, format!("{}  {before} → {after}", word(left)))
            }
            Impact::DestroyAndHit(hit) => {
                title = format!("{} · {}", title, word(Phrase::ImpactDestroy));
                (
                    glyph::ENERGY,
                    format!(
                        "{}  {} → {}",
                        word(Phrase::ImpactController),
                        hit.before,
                        hit.after()
                    ),
                )
            }
            Impact::Protected => (glyph::SHIELD, word(Phrase::ImpactProtected)),
            Impact::Destroy => (glyph::SKULL, word(Phrase::ImpactDestroy)),
            Impact::Return => (glyph::HAND, word(Phrase::ImpactReturn)),
            Impact::Counter => (glyph::BAN, word(Phrase::ImpactCounter)),
            Impact::Tap => (glyph::REFRESH, word(Phrase::ImpactTap)),
            Impact::Untap => (glyph::REFRESH, word(Phrase::RailUntap)),
            Impact::Exile(None) => (glyph::EXILE, word(Phrase::BrowseExile)),
            Impact::Exile(Some(gain)) => {
                title = format!("{} · {}", title, word(Phrase::BrowseExile));
                (
                    glyph::HEART,
                    format!("{}  +{gain}", word(Phrase::ImpactController)),
                )
            }
            Impact::Unknown => (glyph::INFO, word(Phrase::ImpactUnknown)),
        };
        let (icon, ink) = if effect.lethal() {
            (glyph::SKULL, palette::DANGER)
        } else {
            (icon, palette::CANDLE)
        };
        Self {
            icon,
            title,
            detail,
            keywords,
            ink,
        }
    }
}

pub(in crate::hud::overlay) fn spawn(
    commands: &mut Commands,
    fonts: &UiFonts,
    effect: Impact,
    lang: Lang,
    width: f32,
) -> Entity {
    let c = Caption::new(effect, lang);
    let size = (width / 16.).clamp(11., 15.);
    let frame = commands
        .spawn((
            Node {
                width: px(width),
                height: px(HEIGHT),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(2),
                padding: UiRect::horizontal(px(4)),
                border: UiRect::top(px(1)),
                border_radius: BorderRadius::all(px(7)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(c.ink.with_alpha(0.65)),
            BackgroundColor(palette::DOCK_GROUND),
            Pickable::IGNORE,
        ))
        .id();
    let title = commands
        .spawn((
            ElideText::new(&c.title),
            Text::new(c.title),
            tf(fonts, size.min(12.)),
            TextColor(palette::DOCK_INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(5),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(c.icon.to_string()),
            icon_tf(fonts, size),
            TextColor(c.ink),
            Pickable::IGNORE,
        ))
        .id();
    let copy = commands
        .spawn((
            Node {
                min_width: px(0),
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let text = commands
        .spawn((
            ElideText::new(&c.detail),
            Text::new(c.detail),
            tf_bold(fonts, size),
            TextColor(c.ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(copy).add_child(text);
    commands.entity(row).add_children(&[icon, copy]);
    if !c.keywords.is_empty() {
        let marks = commands
            .spawn((
                Text::new(c.keywords),
                crate::manaui::mana_tf(fonts, size),
                TextColor(c.ink),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_child(marks);
    }
    commands.entity(frame).add_children(&[title, row]);
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lethal_has_an_explicit_symbol_and_the_before_and_after_numbers() {
        let effect = Impact::Damage {
            amount: 3,
            before: 3,
            after: 0,
            lethal: true,
        };
        let c = Caption::new(effect, Lang::De);
        assert_eq!(c.icon, glyph::SKULL);
        assert!(c.title.contains('3'));
        assert!(c.detail.contains("3 → 0"));
        assert_ne!(c.detail, Caption::new(Impact::Unknown, Lang::De).detail);
    }

    /// Hagra Diabolist and Tuktuk Scrapper: the loss, and what destroying
    /// the artifact does to its controller.
    #[test]
    fn a_loss_of_life_and_a_hit_on_the_controller_say_their_numbers() {
        use baylee_client_core::targeting::preview::Hit;
        let loss = Impact::LifeLoss {
            amount: 4,
            before: 20,
            after: 16,
        };
        let c = Caption::new(loss, Lang::En);
        assert_eq!(c.title, "Loses 4 life");
        assert!(c.detail.ends_with("20 → 16"), "{}", c.detail);
        let hit = Impact::DestroyAndHit(Hit {
            who: baylee_core::ids::PlayerId::new(1),
            amount: 4,
            before: 3,
        });
        let c = Caption::new(hit, Lang::En);
        assert_eq!(c.icon, glyph::SKULL, "it ends that player");
        assert!(c.detail.ends_with("3 → -1"), "{}", c.detail);
    }
}
