//! A north-up atlas and a camera-aligned travelling chart. Both are part of
//! the existing Adventure input surface, including tab order and modality.

mod ink;
mod markers;
#[cfg(test)]
mod tests;
mod track;

use baylee_client_core::Phrase;
use baylee_client_kit::{controls, glyph, px_fixed, surfaces::ModalScrim, tokens};
use baylee_world_client_core::{Phase, WorldClient, WorldUiSet};
use baylee_world_protocol::{Snapshot, Zone};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future::poll_once},
    ui::UiSystems,
};

use crate::{
    input::{Action, Panel, button},
    projection::{Goal, travel, words, zone_name},
    shell::{Canvas, frame},
};
use track::Chart;

pub(crate) struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            prepare.in_set(WorldUiSet).before(crate::shell::draw),
        )
        .add_systems(
            PostUpdate,
            track::follow
                .before(UiSystems::Prepare)
                .before(UiSystems::Content)
                .before(UiSystems::Layout)
                .before(UiSystems::Stack),
        );
    }
}

#[derive(Resource)]
pub(crate) struct MapArt {
    town: [Handle<Image>; 2],
    forest: [Handle<Image>; 2],
}

type Plates = [Image; 2];

fn region(forest: bool) -> Plates {
    let full = ink::landscape(forest);
    let mini = ink::miniature(&full);
    [texture(ink::SIZE, full), texture(ink::SIZE / 2, mini)]
}

fn texture(side: usize, pixels: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: side as u32,
            height: side as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

// Begin during connection. Upload each chart once, even if a traveller
// crosses the gate many times. Drop them on return to the lobby.
fn prepare(
    mut commands: Commands,
    client: Option<Res<WorldClient>>,
    art: Option<Res<MapArt>>,
    images: Option<ResMut<Assets<Image>>>,
    mut work: Local<Option<Task<[Plates; 2]>>>,
) {
    if client.is_none_or(|c| c.phase == Phase::Off) {
        if art.is_some() {
            commands.remove_resource::<MapArt>();
        }
        *work = None;
        return;
    }
    if art.is_some() {
        return;
    }
    let (Some(mut images), Some(pool)) = (images, AsyncComputeTaskPool::try_get()) else {
        return;
    };
    let task = work.get_or_insert_with(|| pool.spawn(async { [region(false), region(true)] }));
    if let Some([town, forest]) = block_on(poll_once(task)) {
        *work = None;
        commands.insert_resource(MapArt {
            town: town.map(|image| images.add(image)),
            forest: forest.map(|image| images.add(image)),
        });
    }
}

impl Canvas<'_, '_, '_> {
    pub(crate) fn minimap(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        let frame = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                top: m.px(86.),
                right: m.px(20.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(m.px(5.)),
                ..default()
            },
        );
        let label = AccessibleLabel::new(self.tr(Phrase::WorldMap));
        self.cmd.entity(frame).insert((
            Name::new("Adventure · minimap"),
            label,
            button("map", Action::Open(Panel::Map)),
        ));
        let chart = Chart::travelling(m.factor);
        self.plot(frame, view, chart);
        let foot = self.node(
            frame,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: m.px(8.),
                padding: UiRect::top(m.px(5.)),
                ..default()
            },
        );
        self.icon(foot, glyph::COMPASS, m.text, tokens::GOLD);
        self.bold(foot, self.tr(Phrase::WorldMap), tokens::INK);
        if let Some(cap) = controls::key_cap(self.cmd, self.kit, Panel::Map.shortcut()) {
            self.cmd.entity(foot).add_child(cap);
        }
    }

    pub(crate) fn map(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        let veil = self
            .cmd
            .spawn((
                ModalScrim,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(tokens::SCRIM),
                Pickable::default(),
                ChildOf(self.root),
            ))
            .id();
        let width = m.scaled(314.).min(self.size.x * 0.34);
        let side = (self.size.y * 0.93 - m.pad * 2.)
            .min(self.size.x * 0.94 - width - m.pad * 3.)
            .min(m.scaled(950.))
            .max(1.);
        let frame = self.glass(
            veil,
            Node {
                padding: UiRect::all(px_fixed(m.pad)),
                column_gap: px_fixed(m.pad),
                ..default()
            },
        );
        self.cmd
            .entity(frame)
            .insert(Name::new("Adventure · atlas"));
        self.plot(frame, view, Chart::region(side));
        let legend = self.node(
            frame,
            Node {
                width: px_fixed(width),
                height: px_fixed(side),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(m.gap),
                ..default()
            },
        );
        self.headline(legend, glyph::COMPASS, self.tr(zone_name(view.me.zone)));
        self.rule(legend);
        let body = self.scroller(legend);
        self.objective(body, view);
        self.section(body, self.tr(Phrase::WorldMap), "");
        self.key(body, view);
        self.spacer(legend);
        self.rule(legend);
        self.compact(
            legend,
            glyph::CLOSE,
            self.tr(Phrase::ShellClose),
            button("close", Action::Close),
        );
    }

    fn objective(&mut self, body: Entity, view: &Snapshot) {
        let Some(quest) = &view.quest else {
            self.bold(body, self.tr(Phrase::WorldComplete), tokens::GAIN);
            return;
        };
        let goal = Goal::for_quest(view, quest);
        self.title(body, words(&quest.title, self.lang()));
        self.body(body, words(&quest.description, self.lang()));
        let next = if goal == Goal::Win && view.me.zone == Zone::Town {
            travel(view, self.lang())
        } else {
            goal.instruction(view, self.lang())
        };
        self.bold(body, &next, tokens::GOLD);
    }

    fn plot(&mut self, parent: Entity, view: &Snapshot, chart: Chart) {
        let size = chart.size;
        let plot = self.node(
            parent,
            Node {
                width: px_fixed(size.x),
                height: px_fixed(size.y),
                flex_shrink: 0.,
                overflow: Overflow::clip(),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.cmd
            .entity(plot)
            .insert(BackgroundColor(tokens::OPAQUE));
        if let Some(art) = self.map_art {
            let plates = match view.me.zone {
                Zone::Town => &art.town,
                Zone::Forest => &art.forest,
            };
            let image = plates[usize::from(chart.mini)].clone();
            let root = chart.terrain(self.cmd, plot);
            self.cmd.entity(root).insert(ImageNode::new(image));
        }
        self.pins(plot, view, chart);
        if chart.mini {
            self.cmd.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    border: UiRect::all(px_fixed(1.)),
                    ..default()
                },
                frame::rim(),
                Pickable::IGNORE,
                ChildOf(plot),
            ));
        }
    }
}
