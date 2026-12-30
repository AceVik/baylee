//! What a card's three dots offer: its address and the answer's time to read,
//! and to copy the address, put the gateway first or take it off the list.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use crate::hud::tf_bold;
use crate::shellkit::controls::Kit;

/// Draws the menu of the card at `at`, hanging from its dots.
pub(in crate::lobby) fn draw(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    anchor: Entity,
    at: usize,
    scroll: &Scrolled,
) {
    let Some(card) = card::Card::of(state, at) else {
        return;
    };
    let lang = kit.lang();
    let first = card.mark == Some(card::Mark::Default);
    let press = |press| Press::Front(FrontPress::OfGateway(press, at));
    let action = |phrase: Phrase, action, glyph| {
        let mut item = menus::item(phrase.text(lang), press(action));
        item.glyph = Some(glyph);
        item
    };
    let mut items = vec![action(
        Phrase::GatewayCopyAddress,
        GatewayPress::CopyAddress,
        '\u{f56e}',
    )];
    // One gateway alone is first without being told.
    if first || state.displayed_gateways().len() > 1 {
        items.push(action(
            if first {
                Phrase::GatewayNoDefault
            } else {
                Phrase::GatewayMakeDefault
            },
            GatewayPress::Default(!first),
            '\u{f005}',
        ));
    }
    let mut forget = menus::danger(
        Phrase::ForgetGateway.text(lang),
        press(GatewayPress::Forget),
    );
    forget.glyph = Some('\u{f1f8}');
    items.push(forget);
    let head = head(commands, kit, &card);
    menus::draw_headed(commands, root, kit, anchor, head, items, scroll);
}

/// What the card has no room for. Under a finger there is no pointer to ask
/// with, so everything a tooltip says stands here too.
fn head(commands: &mut Commands, kit: Kit, card: &card::Card) -> Entity {
    let look = kit.look();
    let lang = kit.lang();
    let head = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(3.0),
                max_width: kit.m.px(400.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(6.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mut facts = Vec::new();
    if let Some(millis) = card.millis {
        facts.push(Phrase::GatewayAnswersIn.fill(lang, &[&lang.grouped(millis.into())]));
    }
    facts.extend(card.version.clone());
    if card.official {
        facts.push(Phrase::GatewayOfficialBadge.text(lang).to_owned());
    }
    if card.local {
        facts.push(Phrase::GatewayLocalHint.text(lang).to_owned());
    }
    let line = |commands: &mut Commands, text: String, font: TextFont, ink: Color| {
        // A name or an address may be one long word; a sentence breaks between
        // its words only.
        let breaks = if text.contains(' ') {
            bevy::text::LineBreak::WordBoundary
        } else {
            bevy::text::LineBreak::WordOrCharacter
        };
        let line = commands
            .spawn((
                Text::new(text),
                TextLayout::new(Justify::Left, breaks),
                font,
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(head).add_child(line);
    };
    let small = tf(kit.fonts, kit.m.small);
    line(
        commands,
        card.name.clone(),
        tf_bold(kit.fonts, kit.m.text),
        look.ink,
    );
    if card.name != card.url {
        line(commands, card.url.clone(), small.clone(), look.muted);
    }
    if !facts.is_empty() {
        line(commands, facts.join("  ·  "), small.clone(), look.muted);
    }
    let counted = counts(commands, kit, &card.counted(lang));
    commands.entity(head).add_child(counted);
    if card.ranked {
        line(
            commands,
            Phrase::GatewayRankedHint.text(lang).to_owned(),
            small.clone(),
            look.muted,
        );
    }
    if let Some(said) = card.said.filter(|_| card.stand != card::Stand::Asking) {
        line(commands, said.whole(), small, look.ink);
    }
    head
}

/// The counts beside each other. Each is a text of its own, so that a line ends
/// between two of them: inside one text not even a space that forbids it keeps
/// a number with its word, once the space is what does not fit.
fn counts(commands: &mut Commands, kit: Kit, counted: &[String]) -> Entity {
    let row = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (nth, count) in counted.iter().enumerate() {
        let more = if nth + 1 < counted.len() { "  ·" } else { "" };
        let count = commands
            .spawn((
                Text::new(format!("{count}{more}")),
                TextLayout::no_wrap(),
                tf(kit.fonts, kit.m.small),
                TextColor(kit.look().ink),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_child(count);
    }
    row
}

/// What a card's menu does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum GatewayPress {
    /// Puts its address on the clipboard.
    CopyAddress,
    /// Puts it first in the list, or no longer.
    Default(bool),
    /// Asks, in the confirm dialog, whether it leaves the list.
    Forget,
}

impl GatewayPress {
    pub(in crate::lobby) fn handle(
        self,
        at: usize,
        state: &mut LobbyState,
        settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
    ) {
        let Some(url) = state.displayed_gateways().get(at).cloned() else {
            return;
        };
        // A pointer's press shuts every menu (`clicks`), a key's does not.
        state.menu = None;
        match self {
            Self::CopyAddress => state.clipboard_out = Some(url),
            Self::Default(first) => {
                state.make_default(first.then_some(url));
                if let Some(settings) = settings.as_mut() {
                    super::super::systems::keep_gateways(state, settings);
                }
            }
            Self::Forget => state.confirmation = Some(confirm::Destructive::ForgetGateway(url)),
        }
    }
}
