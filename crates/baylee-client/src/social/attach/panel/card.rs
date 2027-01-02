//! Card hits and the three short lists a player sees before typing.
use super::super::{Action, ChatUi, LobbyState, Pick, SocialHost, cards::hover};
use super::{
    ChatPress, P, Paint, Parts, Selected, UiButton, fpx, glyph, result, tf, tf_bold, window, z, zpx,
};
use crate::{
    lobby::{preview::editions::Catalog, thumbnails},
    social::rows::ChatCardLink,
};
use baylee_client_core::{
    deckbuilder::PoolCard,
    social::{BodyPrint, SuggestItem},
};
use bevy::{prelude::*, ui::CalculatedClip};

#[derive(Component)]
pub(super) struct Editions(u32);

type Shown<'w, 's> = Query<
    'w,
    's,
    (
        &'static Editions,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        Option<&'static CalculatedClip>,
    ),
>;

pub(super) fn editions(
    mut host: ResMut<SocialHost>,
    ui: Res<ChatUi>,
    lobby: Option<Res<LobbyState>>,
    mut catalog: Local<Catalog>,
    rows: Shown,
) {
    if rows.is_empty() || !ui.shown() {
        return;
    }
    let (Some(m), Some(state)) = (host.bypass_change_detection().machine.as_mut(), lobby) else {
        return;
    };
    for (id, size, at, clip) in &rows {
        let bounds = Rect::from_center_size(at.translation, size.size);
        if bounds.is_empty()
            || clip
                .and_then(crate::shellkit::clip_bounds)
                .is_some_and(|r| bounds.intersect(r).is_empty())
        {
            continue;
        }
        if let Some(prints) = state
            .lobby
            .builder()
            .cached_printings(id.0)
            .or_else(|| catalog.for_chat(&state, id.0))
        {
            m.composer_mut().editions(id.0, prints);
        }
    }
}

impl Paint<'_> {
    pub(super) fn card(&self, c: &mut Commands, row: Entity, pick: &Pick) -> bool {
        let composer = self.m.composer();
        let Some(SuggestItem::Card(slot)) = self.s.items.get(pick.row) else {
            return false;
        };
        let Some(card) = composer.pool_card(*slot) else {
            return false;
        };
        let print = composer
            .candidates()
            .cards
            .get(*slot)
            .and_then(|r| r.print.as_ref())
            .map(|p| BodyPrint {
                scryfall_id: p.scryfall_id.clone(),
                lang: p.lang.clone(),
            })
            .filter(BodyPrint::valid);
        let art = hover(card.index, print.as_ref());
        let img = thumbnails::spawn_sized(c, &art, zpx(37.), zpx(52.), zpx(3.));
        c.entity(row)
            .insert((
                ChatCardLink {
                    card: card.index,
                    face: 0,
                    print,
                },
                art,
            ))
            .add_child(img)
            .entry::<Node>()
            .and_modify(|mut n| {
                n.height = fpx(60.);
                n.column_gap = zpx(6.);
                n.padding = UiRect::horizontal(zpx(4.));
            });
        let names = c
            .spawn((
                Node {
                    flex_grow: 1.,
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.entity(row).add_child(names);
        let title = self.label(c, names, &card.name, self.inks.ink, 13.);
        c.entity(title).insert(tf_bold(self.fonts, z(13.)));
        self.about(c, names, card);
        if let Some(mana) = crate::manaui::spawn_cost(c, self.fonts, &card.mana_cost, z(13.)) {
            c.entity(row).add_child(mana);
        }
        let edition = composer.edition(*slot);
        if edition.is_none() {
            c.entity(row).insert(Editions(card.index));
        }
        if let Some((set, n)) = edition.filter(|(_, n)| *n > 0) {
            if n > 1 {
                let b = self.action(c, row, pick, Action::Printing, glyph::LAYERS, P::LinkPrint);
                self.label(c, b, set, self.inks.soft, 10.);
            } else {
                self.label(c, row, set, self.inks.soft, 10.);
            }
        }
        self.action(c, row, pick, Action::Picture, glyph::SEND, P::LinkPicture);
        true
    }

    /// What stands under a found card's name, in one line: a second runs into
    /// the next row.
    fn about(&self, c: &mut Commands, names: Entity, card: &PoolCard) {
        let about = c
            .spawn((
                Node {
                    min_width: px(0),
                    column_gap: zpx(6.),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.entity(names).add_child(about);
        if let Some(why) = card.waiting() {
            // First, and never cut: the picture is small for its sign.
            let word = self.label(
                c,
                about,
                why.badge().text(self.lang),
                crate::shellkit::tokens::DANGER,
                10.,
            );
            c.entity(word)
                .insert(tf_bold(self.fonts, z(10.)))
                .entry::<Node>()
                .and_modify(|mut n| n.flex_shrink = 0.);
        }
        let mut said = Vec::with_capacity(2);
        if card.english_name != card.name {
            said.push(card.english_name.as_str());
        }
        if card.waiting().is_none() {
            said.push(card.type_line.as_str());
        }
        if !said.is_empty() {
            self.label(c, about, &said.join(" \u{b7} "), self.inks.soft, 10.);
        }
    }

    fn action(
        &self,
        c: &mut Commands,
        row: Entity,
        pick: &Pick,
        action: Action,
        sign: char,
        words: P,
    ) -> Entity {
        let press = ChatPress::Suggestion(Pick {
            action,
            ..pick.clone()
        });
        let b = self.button(c, row, press, sign, self.inks.accent, Color::NONE);
        c.entity(b)
            .insert(crate::social::hint_bundle(words.text(self.lang)));
        b
    }

    pub(super) fn groups(&self, c: &mut Commands, parts: &mut Parts) {
        let key = window::key_of(&(
            self.s.highlight,
            &self.s.items,
            self.m.composer().nearby().groups(),
        ));
        if parts.rows.first().is_some_and(|r| r.0 == key) {
            return;
        }
        for (_, e) in parts.rows.drain(..) {
            c.entity(e).try_despawn();
        }
        let mut i = 0;
        for (phrase, count) in [P::LinkTable, P::LinkRecent, P::LinkLastDeck]
            .into_iter()
            .zip(self.m.composer().nearby_counts())
            .filter(|(_, count)| *count > 0)
        {
            let line = c
                .spawn(Node {
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: zpx(4.),
                    row_gap: zpx(3.),
                    min_height: fpx(44.),
                    flex_shrink: 0.,
                    ..default()
                })
                .id();
            c.entity(parts.results).add_child(line);
            parts.rows.push((key, line));
            // The names share a width, so the cards begin on one line.
            let name = self.label(c, line, phrase.text(self.lang), self.inks.soft, 11.);
            c.entity(name)
                .entry::<Node>()
                .and_modify(|mut n| n.min_width = zpx(92.));
            for index in i..i + count {
                let Some(pick) = result(self.m, index) else {
                    continue;
                };
                let active = self.s.highlight == index;
                let bg = if active {
                    self.inks.lit
                } else {
                    self.inks.field
                };
                let chip = c
                    .spawn((
                        Node {
                            min_width: fpx(44.),
                            height: fpx(44.),
                            max_width: percent(100),
                            align_items: AlignItems::Center,
                            column_gap: zpx(6.),
                            padding: UiRect::new(zpx(3.), zpx(9.), px(0), px(0)),
                            border_radius: BorderRadius::all(zpx(8.)),
                            ..default()
                        },
                        UiButton,
                        ChatPress::Suggestion(pick.clone()),
                        BackgroundColor(bg),
                    ))
                    .id();
                if let Some(SuggestItem::Card(slot)) = self.s.items.get(index)
                    && let Some(card) = self.m.composer().candidates().cards.get(*slot)
                {
                    let art = hover(card.card.get(), None);
                    let img = thumbnails::spawn_sized(c, &art, zpx(27.), zpx(38.), zpx(3.));
                    c.entity(chip).add_child(img).insert(ChatCardLink {
                        card: card.card.get(),
                        face: card.face,
                        print: None,
                    });
                }
                if active {
                    c.entity(line).insert(Selected);
                }
                c.entity(line).add_child(chip);
                self.label(c, chip, &pick.label, self.inks.ink, 12.);
            }
            i += count;
        }
        let hint = c
            .spawn((
                Text::new(P::LinkCardHint.text(self.lang)),
                tf(self.fonts, z(11.)),
                TextColor(self.inks.soft),
                Node {
                    flex_shrink: 0.,
                    margin: UiRect::axes(zpx(2.), zpx(8.)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.entity(parts.results).add_child(hint);
        parts.rows.push((key, hint));
    }
}
