//! How good the connection to a gateway is, as four bars.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use crate::shellkit::controls::Kit;
use baylee_client_core::lobby::gateway_info::{BARS, strength};

/// The bars of the gateway at `url`, whose last answer took `millis`, beside
/// words `small` high. All four stand there in outline before the answer, so
/// that nothing moves aside when it comes.
pub(super) fn bars(
    commands: &mut Commands,
    kit: Kit,
    url: &str,
    millis: Option<u32>,
    small: f32,
) -> Entity {
    let look = kit.look();
    let lit = millis.map_or(0, strength);
    let ink = match lit {
        3.. => look.ready,
        2 => palette::ACTIVE,
        _ => palette::DANGER,
    };
    let bars = commands
        .spawn((
            Node {
                flex_shrink: 0.0,
                align_items: AlignItems::FlexEnd,
                column_gap: px((small * 0.16).max(1.5)),
                ..default()
            },
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
            super::super::hint::HoverHint(millis.map_or_else(
                || Phrase::GatewayCheckingShort.text(kit.lang()).to_owned(),
                |millis| {
                    Phrase::GatewayAnswersIn.fill(kit.lang(), &[&kit.lang().grouped(millis.into())])
                },
            )),
        ))
        .id();
    for n in 0..BARS {
        let high = small * (0.34 + 0.26 * f32::from(n));
        let node = Node {
            width: px((small * 0.26).max(2.0)),
            height: px(high),
            border_radius: BorderRadius::all(px(1)),
            ..default()
        };
        let bed = commands
            .spawn((
                node.clone(),
                BackgroundColor(look.ink.with_alpha(0.16)),
                Pickable::IGNORE,
            ))
            .id();
        if n < lit {
            let bar = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(0),
                        ..node
                    },
                    BackgroundColor(ink),
                    UiTransform::default(),
                    motion::Grows {
                        url: url.to_owned(),
                        nth: n,
                        high,
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(bed).add_child(bar);
        }
        commands.entity(bars).add_child(bed);
    }
    bars
}
