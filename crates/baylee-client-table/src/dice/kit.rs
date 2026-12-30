//! What dice are drawn with: bodies, meshes, skins and the baked marks, each
//! made once and shared by every die that is alike.

use std::sync::Arc;

use baylee_client_kit::fonts::UiFonts;
use baylee_dice::{
    Marks, Shape, Solid,
    atlas::{Baker, SIGNS, Sheet},
    look::Paint,
    render::{self, DiceMaterial},
    throw::Body,
};
use bevy::{ecs::system::SystemParam, prelude::*};

/// Where a die's shadow stands among what is blended on the table: over the
/// cards' own shadows, under everything that is written on the felt.
const RUNG: f32 = 0.25;

/// A sheet of marks: a picture that is there once its figures' font is.
struct Press {
    sheet: Sheet,
    drawings: &'static [u8],
    picture: Handle<Image>,
    baker: Option<Baker>,
    done: bool,
}

impl Press {
    /// Bakes the next mark; `false` where there is nothing left to do now.
    fn step(
        &mut self,
        fonts: &Assets<Font>,
        figures: &Handle<Font>,
        out: &mut Assets<Image>,
    ) -> bool {
        if self.done {
            return false;
        }
        if self.baker.is_none() {
            let Some(font) = fonts.get(figures) else {
                return false;
            };
            let figures = font.data.data().to_vec();
            self.baker = Baker::new(self.sheet, figures, self.drawings);
            // A figures' font that is none would not have drawn the table.
            self.done = self.baker.is_none();
        }
        let more = self.baker.as_mut().is_some_and(Baker::step);
        if !more && let Some(baker) = self.baker.take() {
            let picture = render::picture(baker.finish());
            // The handle was given out when the first skin was made.
            let _ = out.insert(&self.picture, picture);
            self.done = true;
        }
        more
    }
}

/// A die as it can be thrown: its body for the throw, the rest to draw it.
#[derive(Clone)]
pub(crate) struct Model {
    pub body: Arc<Body>,
    pub mesh: Handle<Mesh>,
    pub skin: Handle<DiceMaterial>,
    /// Its shadow, which every die needs for itself: it follows the throw.
    pub shadow: DiceMaterial,
}

/// Every model made so far.
#[derive(Resource)]
pub(crate) struct Kit {
    presses: Vec<Press>,
    pub ground: Handle<Mesh>,
    models: Vec<((Shape, Marks, Paint), Model)>,
}

const fn sheet(marks: Marks) -> Sheet {
    match marks {
        Marks::Upkeep => Sheet::Upkeep,
        _ => Sheet::Plain,
    }
}

impl Kit {
    /// Adds a sheet with drawings of its own.
    pub(crate) fn press(&mut self, images: &Assets<Image>, sheet: Sheet, drawings: &'static [u8]) {
        self.presses.push(Press {
            sheet,
            drawings,
            picture: images.reserve_handle(),
            baker: None,
            done: false,
        });
    }
}

/// What making a die needs.
#[derive(SystemParam)]
pub(crate) struct Workshop<'w> {
    pub kit: ResMut<'w, Kit>,
    pub materials: ResMut<'w, Assets<DiceMaterial>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    images: ResMut<'w, Assets<Image>>,
    fonts: Res<'w, Assets<Font>>,
    ui: Option<Res<'w, UiFonts>>,
}

impl Workshop<'_> {
    /// Whether every mark is there: dice thrown before would be blank.
    pub(crate) fn ready(&self) -> bool {
        self.kit.presses.iter().all(|press| press.done)
    }

    /// Bakes one more mark. A millisecond or two a frame while the table is
    /// being laid, and nobody waits for it when the first die is thrown.
    pub(crate) fn bake(&mut self) -> bool {
        let Some(ui) = self.ui.as_deref() else {
            return false;
        };
        let kit = &mut *self.kit;
        kit.presses
            .iter_mut()
            .any(|press| press.step(&self.fonts, &ui.bold, &mut self.images))
    }

    /// The die of this shape with these marks in this paint.
    pub(crate) fn model(&mut self, shape: Shape, marks: Marks, paint: Paint) -> Option<Model> {
        let key = (shape, marks, paint);
        if let Some((_, model)) = self.kit.models.iter().find(|(held, _)| *held == key) {
            return Some(model.clone());
        }
        let sheet = sheet(marks);
        let picture = self
            .kit
            .presses
            .iter()
            .find(|press| press.sheet == sheet)?
            .picture
            .clone();
        // A die that differs in its paint alone has the same body.
        let alike = self.kit.models.iter().find(|((s, m, p), _)| {
            *s == shape && *m == marks && (p.rounding() - paint.rounding()).abs() < f32::EPSILON
        });
        let (body, mesh) = match alike {
            Some((_, model)) => (Arc::clone(&model.body), model.mesh.clone()),
            None => {
                let body = Body::new(Solid::new(shape), paint.rounding());
                let mesh = self.meshes.add(render::mesh(&body, marks, sheet));
                (Arc::new(body), mesh)
            }
        };
        let skin = DiceMaterial::die(&paint, &body, sheet, &picture);
        let model = Model {
            shadow: skin.shadow(crate::table::sort_bias(RUNG)),
            skin: self.materials.add(skin),
            body,
            mesh,
        };
        self.kit.models.push((key, model.clone()));
        Some(model)
    }
}

/// The kit with the marks everybody's dice carry, and nothing baked yet.
pub(super) fn lay_out(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    images: Res<Assets<Image>>,
) {
    let mut kit = Kit {
        presses: Vec::new(),
        ground: meshes.add(render::ground()),
        models: Vec::new(),
    };
    kit.press(&images, Sheet::Plain, SIGNS);
    commands.insert_resource(kit);
}

pub(super) fn bake(mut workshop: Workshop) {
    workshop.bake();
}

#[cfg(test)]
impl Kit {
    /// As if every mark had been baked: a test without fonts has none.
    pub(super) fn call_it_baked(&mut self) {
        for press in &mut self.presses {
            press.done = true;
        }
    }
}
