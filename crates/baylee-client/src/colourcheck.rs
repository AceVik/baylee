//! What a drawn page's colours are, read off its tree: which of them belong to
//! the blue hour, and whether each word on a card can be read where it stands.
use bevy::prelude::*;

/// What each word needs of its ground (WCAG 2.1, 1.4.3), and a sign (1.4.11).
const WORDS: f32 = 4.5;
const SIGNS: f32 = 3.0;
/// The brightest that stands behind a card: the stone of the sign-in's gate
/// (measured, 24.12.2026) and the fire in the tavern's hearth, as luminances.
const PICTURE: f32 = 0.33;
/// How much of the picture a ground has to cover to be a card's.
const CARD: f32 = 0.85;

/// The darkest and the brightest a ground can be, as luminances.
type Ground = (f32, f32);

/// `colour` laid over `under`, blended in linear light as the UI is.
fn over(colour: Color, under: Ground) -> Ground {
    let (own, thin) = (colour.luminance() * colour.alpha(), 1.0 - colour.alpha());
    (own + under.0 * thin, own + under.1 * thin)
}

/// The lower of `ink`'s contrasts over the ground's darkest and brightest.
fn ratio(ink: Color, ground: Ground) -> f32 {
    let against = |ground: f32| {
        let ink = over(ink, (ground, ground)).0;
        (ink.max(ground) + 0.05) / (ink.min(ground) + 0.05)
    };
    against(ground.0).min(against(ground.1))
}

/// The colours a node fills itself with, one list for each layer. A control's
/// words stand in its middle, clear of the light on its upper edge.
fn fills(world: &World, node: Entity) -> Vec<Vec<Color>> {
    let control = world.get::<crate::ambience::Feel>(node).is_some();
    let flat = world.get::<BackgroundColor>(node).map(|fill| vec![fill.0]);
    let shaded = world.get::<BackgroundGradient>(node);
    let shaded = shaded.into_iter().flat_map(|all| &all.0).map(|one| {
        let stops: Vec<Color> = match one {
            Gradient::Linear(one) => one.stops.iter().map(|stop| stop.color).collect(),
            Gradient::Radial(one) => one.stops.iter().map(|stop| stop.color).collect(),
            Gradient::Conic(one) => one.stops.iter().map(|stop| stop.color).collect(),
        };
        match stops.as_slice() {
            [_, middle @ .., _] if control && !middle.is_empty() => middle.to_vec(),
            _ => stops,
        }
    });
    flat.into_iter().chain(shaded).collect()
}

/// The node and what it stands in, outermost first.
fn line_of(world: &World, node: Entity) -> Vec<Entity> {
    let mut line = vec![node];
    while let Some(parent) = world.get::<ChildOf>(line[line.len() - 1]) {
        line.push(parent.parent());
    }
    line.reverse();
    line
}

/// What stands behind the last of `line` on a page over a picture this bright.
fn ground(world: &World, line: &[Entity], picture: f32) -> Ground {
    line.iter().fold((picture, picture), |mut under, node| {
        for layer in fills(world, *node) {
            let laid = layer.iter().map(|colour| over(*colour, under));
            under = laid
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
                .unwrap_or(under);
        }
        under
    })
}

/// Bluer than it is red, and enough of it to be seen as that. What stands
/// well keeps its teal in every look.
fn is_cool(colour: Color) -> bool {
    let c = colour.to_srgba();
    let teal = crate::shellkit::tokens::READY.to_srgba();
    c.alpha > 0.04
        && c.blue > 0.10
        && c.blue > c.red + 0.03
        && c.with_alpha(1.0) != teal.with_alpha(1.0)
}

/// What is wrong with the page's colours: every cool one, and every word or
/// sign on a card too faint for the ground it stands on. (What stands on the
/// picture itself has plates of its own: `the_plates_hold_the_floors`.) `apart`
/// names what keeps colours of its own or is dimmed on purpose.
pub(crate) fn faults(app: &mut App, apart: impl Fn(&World, Entity) -> bool) -> Vec<String> {
    let world = app.world_mut();
    let nodes: Vec<Entity> = world
        .query_filtered::<Entity, Or<(With<Node>, With<TextColor>)>>()
        .iter(world)
        .collect();
    let mut found = Vec::new();
    for node in nodes {
        let line = line_of(world, node);
        let gone = line.iter().any(|e| {
            world
                .get::<Node>(*e)
                .is_some_and(|node| node.display == Display::None)
        });
        if gone || line.iter().any(|e| apart(world, *e)) {
            continue;
        }
        let said = world.get::<Text>(node).map(|text| text.0.as_str());
        let said = said.or_else(|| world.get::<TextSpan>(node).map(|span| span.0.as_str()));
        let ink = world.get::<TextColor>(node).map(|ink| ink.0);
        let edges = world
            .get::<BorderColor>(node)
            .map(|edge| [edge.top, edge.right, edge.bottom, edge.left]);
        let own = fills(world, node).into_iter().flatten().chain(ink);
        for colour in own
            .chain(edges.into_iter().flatten())
            .filter(|c| is_cool(*c))
        {
            found.push(format!("{} is cool, at {said:?}", named(colour)));
        }
        let (Some(said), Some(ink)) = (said.filter(|said| !said.trim().is_empty()), ink) else {
            continue;
        };
        let lets_through = ground(world, &line, 1.0).1 - ground(world, &line, 0.0).1;
        let sign = said.chars().all(|c| ('\u{e000}'..='\u{f8ff}').contains(&c));
        let floor = if sign { SIGNS } else { WORDS };
        let reads = ratio(ink, ground(world, &line, PICTURE));
        if lets_through <= 1.0 - CARD && reads < floor {
            found.push(format!("{said:?} in {} reads {reads:.2} : 1", named(ink)));
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

fn named(colour: Color) -> String {
    let c = colour.to_srgba();
    format!(
        "({:.2} {:.2} {:.2} / {:.2})",
        c.red, c.green, c.blue, c.alpha
    )
}
