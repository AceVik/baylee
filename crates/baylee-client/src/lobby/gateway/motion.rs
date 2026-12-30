//! What moves in the choice of the gateway: the cards come in one after the
//! other, a card that changes places glides there, and the bars grow when
//! the answer is in. Each of them once, and then nothing moves.
//!
//! The lobby stands its tree up anew at every change, so what has already
//! been seen is remembered by address and not on the nodes.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use crate::shellkit::metrics::px_fixed;
use bevy::platform::collections::HashMap;

/// How long one card takes to stand.
const CARD: f32 = 0.17;
/// How much later the next one begins, and how many begin one after the
/// other: the rest come with the last of them.
const AFTER: f32 = 0.022;
const IN_TURN: usize = 5;
/// How long a card takes to its new place.
const GLIDE: f32 = 0.22;
/// How long a bar takes to stand, and how much later the next begins.
const BAR: f32 = 0.16;
const NEXT_BAR: f32 = 0.05;
/// How far through the door the list is when its cards begin to come.
const THROUGH: f32 = 0.62;

/// A node that belongs to the gateway at this address: its card or its dots.
#[derive(Component, Clone, PartialEq, Eq, Debug)]
pub(super) struct OfGateway(pub(super) String);

/// A card's cell, which comes in and changes places.
#[derive(Component, Clone, PartialEq, Eq, Debug)]
pub(super) struct Comes {
    pub(super) url: String,
    /// Its place in the list.
    pub(super) nth: usize,
}

/// A lit bar, and how high it is.
#[derive(Component, Clone, PartialEq, Debug)]
pub(super) struct Grows {
    pub(super) url: String,
    pub(super) nth: u8,
    pub(super) high: f32,
}

/// The cards' grid: how many stand beside each other, and the room between.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(super) struct Grid {
    pub(super) columns: usize,
    pub(super) gap: f32,
}

/// A card that has been seen.
struct Seen {
    age: f32,
    nth: usize,
    /// How far it still is from its place, in cards across and down.
    off: Vec2,
    /// How long it has been on its way there.
    gliding: f32,
    /// The pass it was last on screen in.
    pass: u32,
}

impl Seen {
    fn at(nth: usize) -> Self {
        Self {
            age: 0.0,
            nth,
            off: Vec2::ZERO,
            gliding: GLIDE,
            pass: 0,
        }
    }
}

/// What has been seen, by address.
#[derive(Resource, Default)]
pub(super) struct Moves {
    cards: HashMap<String, Seen>,
    /// How long a card's bars have been growing, and the pass they were last
    /// on screen in.
    bars: HashMap<String, (f32, u32)>,
    /// A card with the room beside and under it, as last laid out.
    stride: Vec2,
    /// How often [`play`] has gone over the list. At rest it does not.
    pass: u32,
    /// Everything stood in its place at the end of the last pass.
    rests: bool,
}

/// A card or a bar that stands anew, or a card laid out anew: a way is as long
/// as a card is wide.
type Stood = Or<(
    Changed<Comes>,
    Changed<Grows>,
    (With<Comes>, Changed<ComputedNode>),
)>;

/// What is on the page now and was not before, or is gone.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Turns<'w, 's> {
    stood: Query<'w, 's, (), Stood>,
    cards_gone: RemovedComponents<'w, 's, Comes>,
    bars_gone: RemovedComponents<'w, 's, Grows>,
}

impl Turns<'_, '_> {
    fn any(&mut self) -> bool {
        // Both are read, or what one of them says would be news next time.
        let gone = self.cards_gone.read().count() + self.bars_gone.read().count();
        gone > 0 || !self.stood.is_empty()
    }
}

/// The way of something that comes to rest.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

#[allow(clippy::cast_precision_loss)] // a place in a short list
fn place(nth: usize, columns: usize) -> Vec2 {
    Vec2::new((nth % columns) as f32, (nth / columns) as f32)
}

/// Writes this frame's places. Before the layout, so a card that was only
/// just stood up is never seen where it does not belong yet. Once everything
/// stands, nothing is gone over until the page changes.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub(super) fn play(
    time: Res<Time>,
    reduce: Option<Res<baylee_client_kit::motion::ReduceMotion>>,
    door: Res<crate::lobby::front::FrontMotion>,
    mut moves: ResMut<Moves>,
    mut turns: Turns,
    grids: Query<&Grid>,
    mut cards: Query<(&Comes, &ComputedNode, &mut UiTransform, &mut Visibility), Without<Grows>>,
    mut bars: Query<(&Grows, &mut UiTransform), Without<Comes>>,
) {
    if !turns.any() && moves.rests {
        return;
    }
    let still = baylee_client_kit::motion::ReduceMotion::on(reduce.as_deref());
    let step = time.delta_secs().min(0.05);
    let Moves {
        cards: seen,
        bars: grown,
        stride,
        pass,
        rests,
    } = &mut *moves;
    *pass = pass.wrapping_add(1);
    *rests = true;
    let grid = grids.iter().next().copied().unwrap_or(Grid {
        columns: 1,
        gap: 0.0,
    });
    // The list on its way in from the account's side: its cards wait for it.
    let waits = door.moving() && door.progress() > 1.0 - THROUGH;
    for (card, node, mut transform, mut shown) in &mut cards {
        let laid = node.size() * node.inverse_scale_factor();
        if laid.x > 0.0 {
            *stride = laid + grid.gap;
        }
        let known = seen
            .entry_ref(card.url.as_str())
            .or_insert_with(|| Seen::at(card.nth));
        known.pass = *pass;
        if known.nth != card.nth {
            // From where it is now, not from where it was going.
            let left = known.off * (1.0 - ease(known.gliding / GLIDE));
            known.off = left + place(known.nth, grid.columns) - place(card.nth, grid.columns);
            known.nth = card.nth;
            known.gliding = 0.0;
        }
        if still {
            known.age = f32::MAX;
            known.gliding = GLIDE;
        } else if !waits {
            known.age += step;
            known.gliding = (known.gliding + step).min(GLIDE);
        }
        #[allow(clippy::cast_precision_loss)] // at most IN_TURN
        let begins = card.nth.min(IN_TURN) as f32 * AFTER;
        let come = ease((known.age - begins) / CARD);
        *rests &= known.age >= begins + CARD && known.gliding >= GLIDE;
        let away = known.off * *stride * (1.0 - ease(known.gliding / GLIDE));
        transform.set_if_neq(UiTransform {
            translation: Val2::px(away.x, away.y + 12.0 * (1.0 - come)),
            scale: Vec2::splat(0.90 + 0.10 * come),
            ..default()
        });
        shown.set_if_neq(if known.age < begins || known.age <= 0.0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    seen.retain(|_, card| card.pass == *pass);
    for (bar, mut transform) in &mut bars {
        let (age, last) = grown
            .entry_ref(bar.url.as_str())
            .or_insert_with(|| (0.0, *pass));
        // The bars of one card are as old as each other.
        if still {
            *age = f32::MAX;
        } else if *last != *pass && !waits {
            *age += step;
        }
        *last = *pass;
        let begins = f32::from(bar.nth) * NEXT_BAR;
        *rests &= *age >= begins + BAR;
        let up = ease((*age - begins) / BAR);
        transform.set_if_neq(UiTransform {
            // It stands on its foot: what it is short of goes at the top.
            translation: Val2::new(px_fixed(0.0), px_fixed(bar.high * (1.0 - up) * 0.5)),
            scale: Vec2::new(1.0, up),
            ..default()
        });
    }
    grown.retain(|_, (_, last)| *last == *pass);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(20),
            ))
            .init_resource::<Moves>()
            .init_resource::<crate::lobby::front::FrontMotion>()
            .add_systems(PostUpdate, play);
        app
    }

    fn cell(app: &mut App, url: &str, nth: usize) -> Entity {
        app.world_mut()
            .spawn((
                Comes {
                    url: url.to_owned(),
                    nth,
                },
                Node::default(),
                UiTransform::default(),
            ))
            .id()
    }

    fn rests(app: &App, card: Entity) -> bool {
        app.world().get::<Visibility>(card) == Some(&Visibility::Inherited)
            && app
                .world()
                .get::<UiTransform>(card)
                .is_some_and(|at| at.scale == Vec2::ONE && at.translation == Val2::px(0.0, 0.0))
    }

    /// Twenty cards all stand within three tenths of a second, one that the
    /// tree draws anew does not come in again, and at rest nothing is written.
    #[test]
    fn the_cards_come_in_once_and_quickly() {
        let mut app = app();
        let cards: Vec<Entity> = (0..20)
            .map(|nth| cell(&mut app, &format!("https://{nth}.example"), nth))
            .collect();
        app.update();
        assert!(!rests(&app, cards[19]), "it is not there at once");
        for _ in 0..15 {
            app.update();
        }
        assert!(cards.iter().all(|card| rests(&app, *card)));
        app.world_mut().despawn(cards[0]);
        let again = cell(&mut app, "https://0.example", 0);
        app.update();
        assert!(rests(&app, again), "the same card, drawn anew");
        let tick = app.world_mut().change_tick();
        app.update();
        let written = app
            .world()
            .entity(again)
            .get_ref::<UiTransform>()
            .is_some_and(|at| {
                at.last_changed()
                    .is_newer_than(tick, app.world().read_change_tick())
            });
        assert!(!written, "nothing moves for ever");
    }

    /// A list at rest costs nothing: nobody goes over it until a card comes,
    /// goes or changes places, and then until all of them stand again.
    #[test]
    fn a_list_at_rest_is_left_alone() {
        for still in [false, true] {
            let mut app = app();
            app.insert_resource(baylee_client_kit::motion::ReduceMotion(still));
            let passes = |app: &mut App, frames: u32| {
                let before = app.world().resource::<Moves>().pass;
                for _ in 0..frames {
                    app.update();
                }
                app.world().resource::<Moves>().pass - before
            };
            let first = cell(&mut app, "https://a.example", 0);
            let second = cell(&mut app, "https://b.example", 1);
            app.world_mut().spawn((
                Grows {
                    url: "https://a.example".to_owned(),
                    nth: 3,
                    high: 10.0,
                },
                UiTransform::default(),
            ));
            passes(&mut app, 40);
            assert!(rests(&app, first) && rests(&app, second));
            assert_eq!(passes(&mut app, 20), 0, "motion reduced: {still}");

            app.world_mut().get_mut::<Comes>(first).expect("it").nth = 1;
            app.world_mut().get_mut::<Comes>(second).expect("it").nth = 0;
            assert!(passes(&mut app, 1) == 1 && passes(&mut app, 40) < 40);
            assert!(rests(&app, first) && rests(&app, second));
            app.world_mut().despawn(second);
            assert!(passes(&mut app, 3) > 0);
            let seen = &app.world().resource::<Moves>().cards;
            assert!(!seen.contains_key("https://b.example"), "it is forgotten");
            assert_eq!(passes(&mut app, 20), 0);
        }
    }

    /// Whoever wants no motion sees the cards and the bars where they belong
    /// from the first frame.
    #[test]
    fn with_motion_reduced_everything_stands_at_once() {
        let mut app = app();
        app.insert_resource(baylee_client_kit::motion::ReduceMotion(true));
        let card = cell(&mut app, "https://a.example", 4);
        let bar = app
            .world_mut()
            .spawn((
                Grows {
                    url: "https://a.example".to_owned(),
                    nth: 3,
                    high: 10.0,
                },
                UiTransform::default(),
            ))
            .id();
        app.update();
        app.update();
        assert!(rests(&app, card));
        assert_eq!(
            app.world().get::<UiTransform>(bar).map(|at| at.scale),
            Some(Vec2::ONE)
        );
    }
}
