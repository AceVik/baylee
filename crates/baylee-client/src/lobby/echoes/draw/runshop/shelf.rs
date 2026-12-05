#[allow(clippy::wildcard_imports)]
use super::*;
use bevy::ui::{ColorStop, InterpolationColorSpace, LinearGradient};

const OFFER_ITEM_SIZE: f32 = 80.0;
const OFFER_STAND_HEIGHT: f32 = 124.0;
const OFFER_LEDGE_HEIGHT: f32 = 34.0;
const PRICE_NUMERAL_GOLD: Color = Color::srgb(1.0, 0.87, 0.44);
const PRICE_ICON_GOLD: Color = Color::srgb(0.98, 0.80, 0.32);

pub(super) fn draw(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    ui: &Ui,
    run: &api::Run,
    cohort: &api::Cohort,
) {
    let lang = kit.lang();
    let top = row(commands, root, kit);
    landing::market_progress(commands, top, kit, ui);
    let info = commands
        .spawn((
            Text::new(glyph::INFO.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            Pickable::default(),
            ChildOf(top),
        ))
        .id();
    controls::attach_tooltip(commands, info, kit, Phrase::EchoesRunShelfHint.text(lang));
    let spacer = crate::lobby::parts::grow(commands);
    commands.entity(top).add_child(spacer);

    let frozen = run.shop.frozen;
    let locked_in_duel =
        matches!(run.phase, api::Phase::Reserved | api::Phase::Playing) && !ui.settling(run);
    let freeze_available = can(ui, &Command::Freeze { frozen: !frozen });
    icon_control(
        commands,
        top,
        kit,
        ui,
        words::GLYPH_SNOWFLAKE,
        None,
        if frozen {
            IconTone::Frost
        } else {
            IconTone::FrostIdle
        },
        if frozen {
            Phrase::EchoesThawShelfTip
        } else {
            Phrase::EchoesFreezeShelfTip
        }
        .text(lang),
        Action::Freeze,
        freeze_available,
        (!freeze_available && locked_in_duel).then(|| Phrase::EchoesShopLockedInDuel.text(lang)),
    );
    actions(commands, top, kit, ui, run);

    if run.phase == api::Phase::Shop && run.shop.mythic_choice {
        mythic_banner(commands, root, kit, ui, run);
    } else if !matches!(run.phase, api::Phase::Shop | api::Phase::Reward) {
        duel_status_banner(commands, root, kit, ui, run);
    }

    let market = spawn_market_canvas(commands, root, kit, run, frozen);
    for offer in &run.shop.offers {
        offer_tile(commands, market, kit, ui, run, cohort, offer);
    }
    footer(commands, root, kit, ui, run, cohort);
}

fn market_gradient(frozen: bool) -> LinearGradient {
    if frozen {
        LinearGradient::to_bottom(vec![
            ColorStop::percent(Color::srgba(0.036, 0.082, 0.130, 0.96), 0.0),
            ColorStop::percent(Color::srgba(0.052, 0.116, 0.172, 0.95), 48.0),
            ColorStop::percent(Color::srgba(0.024, 0.054, 0.092, 0.98), 100.0),
        ])
        .in_color_space(InterpolationColorSpace::Srgba)
    } else {
        LinearGradient::to_bottom(vec![
            ColorStop::percent(Color::srgba(0.064, 0.043, 0.028, 0.96), 0.0),
            ColorStop::percent(Color::srgba(0.084, 0.056, 0.036, 0.95), 46.0),
            ColorStop::percent(Color::srgba(0.032, 0.022, 0.017, 0.98), 100.0),
        ])
        .in_color_space(InterpolationColorSpace::Srgba)
    }
}

fn spawn_market_canvas(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    run: &api::Run,
    frozen: bool,
) -> Entity {
    let lang = kit.lang();
    let gradient = market_gradient(frozen);
    let market = commands
        .spawn((
            Node {
                display: Display::Grid,
                align_items: AlignItems::End,
                align_content: AlignContent::SpaceEvenly,
                justify_content: JustifyContent::SpaceEvenly,
                grid_template_columns: vec![RepeatedGridTrack::flex(
                    if run.shop.offers.len() > 8 { 6 } else { 4 },
                    1.0,
                )],
                width: percent(100),
                min_height: kit.m.px(298.0),
                flex_grow: 1.0,
                row_gap: kit.m.px(14.0),
                column_gap: kit.m.px(12.0),
                padding: UiRect {
                    left: kit.m.px(18.0),
                    right: kit.m.px(18.0),
                    top: kit.m.px(20.0),
                    bottom: kit.m.px(16.0),
                },
                border: UiRect::all(px_fixed(1.5)),
                border_radius: BorderRadius::all(kit.m.px(12.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BackgroundGradient::from(gradient),
            BorderColor::all(if frozen {
                Color::srgba(0.56, 0.90, 1.0, 0.84)
            } else {
                Color::srgba(0.82, 0.64, 0.30, 0.32)
            }),
            if frozen {
                BoxShadow(vec![ShadowStyle {
                    color: Color::srgba(0.36, 0.82, 1.0, 0.24),
                    x_offset: px_fixed(0.0),
                    y_offset: px_fixed(0.0),
                    spread_radius: px_fixed(1.0),
                    blur_radius: px_fixed(18.0),
                }])
            } else {
                surfaces::elevation_subcard()
            },
            Place::new(run, Anchor::Shelf),
            ChildOf(root),
            Pickable::IGNORE,
        ))
        .id();

    // Subtle inner vignette when warm; GPU-clocked crystalline rime-frost overlay
    // plus floating frost badge when frozen — all absolute so toggling Freeze never
    // shifts item or shelf plank geometry by a single pixel.
    if frozen {
        towerui::shelf_frost(commands, market);
        spawn_frost_badge(commands, market, kit, lang);
    } else {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: kit.m.px(4.0),
                right: kit.m.px(4.0),
                top: kit.m.px(4.0),
                bottom: kit.m.px(4.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(9.0)),
                ..default()
            },
            BorderColor::all(Color::srgba(0.98, 0.78, 0.40, 0.12)),
            Pickable::IGNORE,
            ChildOf(market),
        ));
    }

    market
}

fn spawn_frost_badge(commands: &mut Commands, market: Entity, kit: Kit, lang: Lang) {
    let badge = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: kit.m.px(8.0),
                right: kit.m.px(18.0),
                padding: UiRect::axes(kit.m.px(9.0), kit.m.px(3.0)),
                column_gap: kit.m.px(5.0),
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.11, 0.18, 0.92)),
            BorderColor::all(Color::srgba(0.58, 0.90, 1.0, 0.85)),
            BoxShadow(vec![ShadowStyle {
                color: Color::srgba(0.0, 0.0, 0.0, 0.65),
                x_offset: px_fixed(0.0),
                y_offset: px_fixed(2.0),
                spread_radius: px_fixed(0.0),
                blur_radius: px_fixed(6.0),
            }]),
            ZIndex(3),
            Pickable::IGNORE,
            ChildOf(market),
        ))
        .id();
    let frost_ink = Color::srgb(0.78, 0.96, 1.0);
    commands.spawn((
        Text::new(words::GLYPH_SNOWFLAKE.to_string()),
        crate::hud::icon_tf(kit.fonts, kit.m.small * 0.9),
        TextColor(frost_ink),
        Pickable::IGNORE,
        ChildOf(badge),
    ));
    let text = controls::label(
        commands,
        kit,
        Phrase::EchoesShelfFrozen.text(lang),
        kit.m.small,
        frost_ink,
    );
    commands
        .entity(text)
        .insert(crate::hud::tf_bold(kit.fonts, kit.m.small));
    commands.entity(badge).add_child(text);
}

#[allow(clippy::too_many_arguments)] // Render context plus the authoritative offer.
fn offer_tile(
    commands: &mut Commands,
    market: Entity,
    kit: Kit,
    ui: &Ui,
    run: &api::Run,
    cohort: &api::Cohort,
    offer: &domain::v2::shop::Offer,
) {
    let lang = kit.lang();
    let stand = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::End,
                height: kit.m.px(OFFER_STAND_HEIGHT),
                min_width: px(0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            ChildOf(market),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(stand)
        .insert(Place::new(run, Anchor::Offer(offer.id)));

    let offer_price = offer.goods.price(&cohort.catalog).unwrap_or(0);
    let can_buy = can(
        ui,
        &Command::Buy {
            offer: offer.id,
            delivery: domain::v2::shop::Delivery::Inventory,
        },
    );

    if offer.sold {
        sleek_empty(commands, stand, kit, OFFER_ITEM_SIZE, glyph::CHECK);
    } else {
        let hint = matches!(offer.goods, Goods::Relic(_))
            .then(|| Phrase::EchoesRunEquipmentHint.text(lang));
        let locked_in_duel =
            matches!(run.phase, api::Phase::Reserved | api::Phase::Playing) && !ui.settling(run);
        let unavailable_reason = if !can_buy && locked_in_duel {
            Some(Phrase::EchoesShopLockedInDuel.text(lang))
        } else if !can_buy && offer_price > run.economy.gold {
            Some(Phrase::EchoesNotEnoughGold.text(lang))
        } else {
            None
        };
        let item = object(
            commands,
            stand,
            kit,
            ui,
            offer.goods,
            None,
            hint,
            OFFER_ITEM_SIZE,
            offer_emphasis(run, offer.goods),
            false,
            Action::Purchase(offer.id),
            can_buy,
            unavailable_reason,
        );
        commands
            .entity(item)
            .insert(super::super::super::gestures::Sale::new(run, offer.id));
    }

    // Every object has its own wooden ledge; sold slots retain identical geometry.
    let ledge = commands
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(OFFER_LEDGE_HEIGHT),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            ChildOf(stand),
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        towerui::Decor::Shelf,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        ChildOf(ledge),
        Pickable::IGNORE,
    ));

    let price_badge = spawn_price_pill(
        commands,
        ledge,
        kit,
        offer_price,
        offer_price <= run.economy.gold,
    );
    if offer.sold {
        commands.entity(price_badge).insert(Visibility::Hidden);
    }
}

fn spawn_price_pill(
    commands: &mut Commands,
    ledge: Entity,
    kit: Kit,
    amount: u16,
    affordable: bool,
) -> Entity {
    let pill = commands
        .spawn((
            Node {
                padding: UiRect::axes(kit.m.px(9.0), kit.m.px(2.5)),
                column_gap: kit.m.px(4.5),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.04, 0.03, 0.92)),
            BorderColor::all(if affordable {
                Color::srgba(0.94, 0.76, 0.34, 0.84)
            } else {
                Color::srgba(0.56, 0.46, 0.32, 0.50)
            }),
            BoxShadow(vec![ShadowStyle {
                color: Color::srgba(0.0, 0.0, 0.0, 0.74),
                x_offset: px_fixed(0.0),
                y_offset: px_fixed(2.0),
                spread_radius: px_fixed(0.0),
                blur_radius: px_fixed(6.0),
            }]),
            Pickable::IGNORE,
            ChildOf(ledge),
        ))
        .id();
    let coin_ink = if affordable {
        PRICE_ICON_GOLD
    } else {
        Color::srgb(0.68, 0.58, 0.42)
    };
    let numeral_ink = if affordable {
        PRICE_NUMERAL_GOLD
    } else {
        Color::srgb(0.76, 0.68, 0.54)
    };
    commands.spawn((
        Text::new(glyph::COINS.to_string()),
        crate::hud::icon_tf(kit.fonts, kit.m.small * 0.92),
        TextColor(coin_ink),
        Pickable::IGNORE,
        ChildOf(pill),
    ));
    let numeral = commands
        .spawn((
            Text::new(amount.to_string()),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 1.04),
            TextColor(numeral_ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
            ChildOf(pill),
        ))
        .id();
    let _ = numeral;
    pill
}

fn footer(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    ui: &Ui,
    run: &api::Run,
    cohort: &api::Cohort,
) {
    let lang = kit.lang();
    let footer = row(commands, root, kit);
    let purse = commands
        .spawn((
            Node {
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(5.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.04, 0.03, 0.90)),
            BorderColor::all(Color::srgba(0.94, 0.76, 0.34, 0.72)),
            surfaces::elevation_subcard(),
            Pickable::default(),
            Place::new(run, Anchor::Wallet),
            ChildOf(footer),
        ))
        .id();
    let _wallet = towerui::coin(commands, purse, kit, u32::from(run.economy.gold));
    controls::attach_tooltip(commands, purse, kit, Phrase::EchoesGold.text(lang));

    spare::toggle_button(commands, footer, kit, ui, run, cohort);

    let spacer = crate::lobby::parts::grow(commands);
    commands.entity(footer).add_child(spacer);
    reroll_button(commands, footer, kit, ui, run);
}

fn reroll_copy(
    run: &api::Run,
    settling: bool,
    lang: Lang,
) -> (String, String, Option<&'static str>) {
    let locked_in_duel =
        matches!(run.phase, api::Phase::Reserved | api::Phase::Playing) && !settling;
    if let Some(price) = run.shop.reroll_price() {
        let tip = Phrase::EchoesRefreshPrice.fill(lang, &[&price.to_string()]);
        let reason = if locked_in_duel {
            Some(Phrase::EchoesShopLockedInDuel.text(lang))
        } else if run.shop.frozen {
            Some(Phrase::EchoesShelfFrozen.text(lang))
        } else if price > run.economy.gold {
            Some(Phrase::EchoesNotEnoughGold.text(lang))
        } else {
            None
        };
        (price.to_string(), tip, reason)
    } else {
        let reason = if locked_in_duel {
            Phrase::EchoesShopLockedInDuel.text(lang)
        } else if run.shop.frozen {
            Phrase::EchoesShelfFrozen.text(lang)
        } else {
            Phrase::EchoesRefreshSpent.text(lang)
        };
        ("—".to_owned(), String::new(), Some(reason))
    }
}

fn reroll_button(commands: &mut Commands, footer: Entity, kit: Kit, ui: &Ui, run: &api::Run) {
    let lang = kit.lang();
    let has_price = run.shop.reroll_price().is_some();
    let available = can(ui, &Command::Refresh {})
        && !ui.holding()
        && !ui.model.uncertain()
        && ui.confirmation.is_none();
    let (badge, tooltip, disabled_reason) = reroll_copy(run, ui.settling(run), lang);
    let (rest_bg, rest_rim, rest_ink) = IconTone::Gold.colors();
    let ground = if available {
        rest_bg
    } else {
        tokens::CONTROL.with_alpha(0.55)
    };
    let rim = if available { rest_rim } else { tokens::BORDER };
    let ink = if available {
        rest_ink
    } else {
        tokens::DISABLED
    };

    let face = commands
        .spawn((
            crate::shellkit::Role::Button,
            Node {
                min_height: kit.m.px(28.0),
                padding: UiRect::axes(kit.m.px(10.0), px_fixed(0.0)),
                column_gap: kit.m.px(5.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        Text::new(words::GLYPH_DICE.to_string()),
        crate::hud::icon_tf(kit.fonts, kit.m.small * 0.94),
        TextColor(if available { tokens::INK } else { ink }),
        Pickable::IGNORE,
        ChildOf(face),
    ));
    if has_price {
        commands.spawn((
            Text::new(glyph::COINS.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.88),
            TextColor(if available { PRICE_ICON_GOLD } else { ink }),
            Pickable::IGNORE,
            ChildOf(face),
        ));
    }
    commands.spawn((
        Text::new(badge),
        crate::hud::tf_bold(kit.fonts, kit.m.small),
        TextColor(ink),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
        ChildOf(face),
    ));
    if available {
        commands.entity(face).insert((
            surfaces::elevation_control(),
            crate::ambience::Feel {
                lift: 0.0,
                ..crate::ambience::Feel::new(ground)
            },
            crate::ambience::FeelBorder {
                rest: rim,
                hot: crate::ambience::lighter(rim, 0.30),
                press: tokens::GOLD,
            },
            crate::ambience::FeelShadow,
        ));
    } else {
        commands
            .entity(face)
            .insert(surfaces::elevation_control_disabled());
    }
    let wrapper = controls::hit(commands, kit, face, Press::Echoes(Action::Reroll));
    commands.entity(wrapper).insert((
        super::super::super::keys::stop(Action::Reroll, ui),
        crate::shellkit::focus::Current(false),
    ));
    if !available {
        commands.entity(wrapper).insert(controls::Disabled);
        let why = disabled_reason.unwrap_or_else(|| Phrase::EchoesUnavailable.text(lang));
        let full_tip = if tooltip.is_empty() {
            why.to_owned()
        } else {
            format!("{tooltip} — {why}")
        };
        controls::attach_tooltip(commands, wrapper, kit, &full_tip);
    } else if !tooltip.is_empty() {
        controls::attach_tooltip(commands, wrapper, kit, &tooltip);
    }
    commands.entity(footer).add_child(wrapper);
}

fn offer_emphasis(run: &api::Run, goods: Goods) -> Emphasis {
    let base = match goods {
        Goods::Relic(definition) => match workshop::affinity(&run.economy.inventory, definition) {
            (_, Some(Rarity::Uncommon)) => Emphasis::Uncommon,
            (_, Some(Rarity::Rare)) => Emphasis::Rare,
            (_, Some(Rarity::MythicRare)) => Emphasis::Mythic,
            (0, _) => Emphasis::None,
            _ => Emphasis::Owned,
        },
        _ => Emphasis::None,
    };
    base.frozen_if(run.shop.frozen)
}

fn actions(commands: &mut Commands, top: Entity, kit: Kit, ui: &Ui, run: &api::Run) {
    let lang = kit.lang();
    if run.phase != api::Phase::Shop {
        return;
    }
    let cta = Cta { top, kit, ui };
    if ui.model.hosts().is_empty() {
        cta.spawn(
            commands,
            words::GLYPH_DUEL,
            Phrase::EchoesPlay.text(lang),
            Weight::Gold,
            Action::Resume,
            false,
            Some(Phrase::EchoesNoHost.text(lang)),
        );
    }
    let deck_clean = ui.choices.deck_unchanged(Some(run));
    for host in ui.model.hosts() {
        let title = if ui.model.hosts().len() == 1 {
            Phrase::EchoesPlay.text(lang).to_owned()
        } else {
            Phrase::EchoesPlayAt.fill(lang, &[&host.name])
        };
        cta.spawn(
            commands,
            words::GLYPH_DUEL,
            &title,
            Weight::Gold,
            Action::Play(host.id),
            deck_clean,
            (!deck_clean).then(|| Phrase::EchoesUnsaved.text(lang)),
        );
    }
}

/// One action button placed into a shelf toolbar or status banner.
struct Cta<'a, 'k> {
    top: Entity,
    kit: Kit<'k>,
    ui: &'a Ui,
}

impl Cta<'_, '_> {
    #[allow(clippy::too_many_arguments)]
    fn spawn(
        &self,
        commands: &mut Commands,
        icon: char,
        title: &str,
        weight: Weight,
        action: Action,
        enabled: bool,
        reason: Option<&str>,
    ) {
        let ui = self.ui;
        let blocked = ui.holding()
            || (sends_at_once(action) && ui.model.busy())
            || ui.model.uncertain()
            || ui.confirmation.is_some();
        let btn = controls::button_compact(
            commands,
            self.kit,
            Some(icon),
            title,
            weight,
            if enabled && !blocked {
                Live::Yes
            } else {
                Live::No(reason.unwrap_or_else(|| Phrase::EchoesUnavailable.text(self.kit.lang())))
            },
            Press::Echoes(action),
        );
        commands
            .entity(btn)
            .insert(super::super::super::keys::stop(action, ui));
        commands.entity(self.top).add_child(btn);
    }
}

/// Stage seven's one guaranteed crafting offer, placed in its own wrapping strip
/// below the shelf toolbar so long German button labels never crowd the header.
fn mythic_banner(commands: &mut Commands, root: Entity, kit: Kit, ui: &Ui, run: &api::Run) {
    let lang = kit.lang();
    let strip = commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                row_gap: kit.m.px(8.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(8.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(kit.m.px(10.0)),
                ..default()
            },
            BackgroundColor(tokens::SELECTED),
            BorderColor::all(tokens::GOLD.with_alpha(0.45)),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    let offer = controls::label(
        commands,
        kit,
        Phrase::EchoesMythicOffer.text(lang),
        kit.m.small,
        tokens::GOLD,
    );
    commands
        .entity(offer)
        .insert(crate::hud::tf_bold(kit.fonts, kit.m.small));
    commands.entity(strip).add_child(offer);
    let spacer = crate::lobby::parts::grow(commands);
    commands.entity(strip).add_child(spacer);
    let cta = Cta {
        top: strip,
        kit,
        ui,
    };
    for slot in mythic_slots(domain::v2::shop::slots(run.shop.generator)) {
        let command = Command::ChooseMythic {
            slot,
            replace_pinned: true,
        };
        cta.spawn(
            commands,
            words::icon(Action::Mythic(slot)),
            &Phrase::EchoesReplaceOffer.fill(lang, &[&(u16::from(slot) + 1).to_string()]),
            Weight::Gold,
            Action::Mythic(slot),
            can(ui, &command),
            None,
        );
    }
}

/// Dedicated full-width status banner when a duel is paused/active, verifying,
/// or recovering — kept out of the top toolbar row so multi-line localized copy
/// never squishes, overlaps, or clips, and paired with a clear rejoin action.
fn duel_status_banner(commands: &mut Commands, root: Entity, kit: Kit, ui: &Ui, run: &api::Run) {
    let lang = kit.lang();
    let settling_or_verifying = ui.settling(run) || run.phase == api::Phase::Verifying;
    let paused_duel =
        !settling_or_verifying && matches!(run.phase, api::Phase::Reserved | api::Phase::Playing);
    let quarantined = !settling_or_verifying && run.phase == api::Phase::Quarantined;
    if !settling_or_verifying && !paused_duel && !quarantined {
        return;
    }

    let (bg, border, icon, tint, title, body) =
        banner_theme(run.phase, paused_duel, settling_or_verifying, lang);

    let banner = commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(14.0),
                row_gap: kit.m.px(10.0),
                padding: UiRect::axes(kit.m.px(14.0), kit.m.px(12.0)),
                border: UiRect::all(px_fixed(1.5)),
                border_radius: BorderRadius::all(kit.m.px(10.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();

    let copy = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: kit.m.px(260.0),
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(banner),
        ))
        .id();

    let head = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(7.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(copy),
        ))
        .id();
    commands.spawn((
        Text::new(icon.to_string()),
        crate::hud::icon_tf(kit.fonts, kit.m.small),
        TextColor(tint),
        Pickable::IGNORE,
        ChildOf(head),
    ));
    let heading_node = surfaces::prose(commands, kit, title, false);
    commands.entity(heading_node).insert((
        crate::hud::tf_bold(kit.fonts, kit.m.text),
        TextColor(tint),
        // The rest of the row, not the text's own measure: sized by its
        // content, the title was measured at its narrowest and laid out
        // zero wide, one letter under the other (05.12.2026, 0.3.3).
        Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            flex_basis: px_fixed(0.0),
            min_width: px_fixed(0.0),
            ..default()
        },
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    commands.entity(head).add_child(heading_node);

    widgets::paragraph(
        commands,
        copy,
        kit,
        &body,
        if paused_duel {
            tokens::INK
        } else {
            tokens::MUTED
        },
    );

    if paused_duel || quarantined {
        banner_buttons(commands, banner, kit, ui, run.phase, paused_duel);
    }
}

fn banner_buttons(
    commands: &mut Commands,
    banner: Entity,
    kit: Kit,
    ui: &Ui,
    phase: api::Phase,
    paused_duel: bool,
) {
    let lang = kit.lang();
    let buttons = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::End,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(6.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(banner),
        ))
        .id();
    let cta = Cta {
        top: buttons,
        kit,
        ui,
    };
    if paused_duel {
        cta.spawn(
            commands,
            glyph::ARROW_RIGHT,
            Phrase::EchoesReturnToTable.text(lang),
            Weight::Gold,
            Action::Resume,
            true,
            None,
        );
        if phase != api::Phase::Playing && can(ui, &Command::Abandon {}) {
            cta.spawn(
                commands,
                words::GLYPH_FLAG,
                Phrase::TowerRetire.text(lang),
                Weight::Ghost,
                Action::Abandon,
                true,
                None,
            );
        }
    } else {
        cta.spawn(
            commands,
            glyph::REFRESH,
            Phrase::Refresh.text(lang),
            Weight::Secondary,
            Action::Refresh,
            true,
            None,
        );
        cta.spawn(
            commands,
            words::GLYPH_FLAG,
            Phrase::TowerRetire.text(lang),
            Weight::Danger,
            Action::Abandon,
            can(ui, &Command::Abandon {}),
            None,
        );
    }
}

fn banner_theme(
    phase: api::Phase,
    paused_duel: bool,
    settling_or_verifying: bool,
    lang: Lang,
) -> (Color, Color, char, Color, &'static str, String) {
    if paused_duel {
        (
            tokens::SELECTED,
            tokens::GOLD.with_alpha(0.72),
            words::GLYPH_DUEL,
            tokens::GOLD,
            Phrase::EchoesDuelPausedTitle.text(lang),
            Phrase::EchoesDuelPausedBody.text(lang).to_owned(),
        )
    } else if settling_or_verifying {
        (
            tokens::CONTROL.with_alpha(0.88),
            tokens::ACCENT.with_alpha(0.52),
            glyph::CLOCK,
            tokens::ACCENT,
            Phrase::EchoesVerifyingTitle.text(lang),
            Phrase::EchoesVerifying.text(lang).to_owned(),
        )
    } else {
        (
            tokens::CONTROL.with_alpha(0.90),
            tokens::GOLD.with_alpha(0.48),
            glyph::INFO,
            tokens::GOLD,
            Phrase::EchoesQuarantinedTitle.text(lang),
            format!(
                "{} {}",
                words::phase(phase).text(lang),
                Phrase::EchoesQuarantinedChoice.text(lang)
            ),
        )
    }
}
