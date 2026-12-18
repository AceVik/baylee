//! Two original image sheets shared by the graph and its inspector.
#[allow(
    clippy::wildcard_imports,
    reason = "the canopy's shared vocabulary, as in hud/sheet.rs"
)]
use super::*;
use baylee_world_protocol::rpg::Rune;

#[derive(Clone, Copy)]
pub(super) enum Motif {
    Sigil(u8),
    Branch(u8),
}

impl Motif {
    fn rune(rune: Rune) -> Self {
        Self::Sigil(match rune {
            Rune::Prism => 10,
            Rune::Heart => 1,
            Rune::Fang => 2,
            Rune::Star => 3,
            Rune::Crown => 4,
            Rune::Feather => 5,
            Rune::Ember => 6,
        })
    }

    #[allow(
        clippy::enum_glob_use,
        clippy::match_same_arms,
        reason = "one row per talent: a table, and two talents may share a picture"
    )]
    pub(super) fn for_node(me: &Character, node: Talent) -> Self {
        use Motif::{Branch as B, Sigil as S};
        use Talent::*;
        match node {
            Foresight => S(0),
            SecondChance => B(0),
            Preparation => B(2),
            ExpandedMind => B(3),
            Signature => B(5),
            Echo => B(1),
            Insight => S(8),
            Clarity => S(10),
            Oracle => S(12),
            Memory => S(3),
            Starlight => B(22),
            Sanctuary => B(11),
            Archmage => B(4),
            Hardy => S(1),
            Recovery => S(14),
            InnerStrength => B(7),
            Unyielding => B(8),
            Mending => B(6),
            Endurance => B(9),
            Lifebloom => S(15),
            Bulwark => S(9),
            Resolve => S(6),
            Kinship => S(13),
            Immortal => B(10),
            Provisions => B(12),
            Companion => S(2),
            Treasure => B(13),
            Bond => B(17),
            Pack => B(14),
            Offering => B(26),
            Wildcall => B(15),
            Hoard => S(11),
            Pact => S(1),
            Fortune => B(19),
            Beastlord => B(16),
            Lucky => B(18),
            GoldFinder => S(11),
            CardHunter => B(1),
            Scholar => S(8),
            Prosperity => B(24),
            Curiosity => S(0),
            Windfall => B(22),
            Archivist => B(2),
            Omen => B(23),
            Patronage => B(27),
            Destiny => S(3),
            Haggling => B(21),
            Barter => B(29),
            Diplomacy => B(2),
            Contacts => B(25),
            Appraisal => B(27),
            Influence => B(26),
            Silks => B(24),
            Embassy => B(11),
            Caravan => B(28),
            Wayfarer => B(20),
            Guildmaster => S(4),
            Tracking => B(20),
            LightStep => B(30),
            Stealth => B(31),
            Portal => B(32),
            Sprint => S(13),
            Ambush => B(33),
            Horizon => B(34),
            Moonwalk => S(12),
            Pathfinder => S(5),
            Stargazer => S(3),
            Trailblazer => B(35),
            MysticSocket | SurvivalSocket | SummoningSocket | FateSocket | TradeSocket
            | ExplorationSocket => me
                .rpg
                .talents
                .rune(node.tree(), me.starter)
                .map_or(S(10), Self::rune),
        }
    }

    pub(super) fn image(self, ui: &Canvas, tint: Color) -> ImageNode {
        let (handle, index, across) = match self {
            Self::Sigil(i) => (&ui.art.talismans, i, 4),
            Self::Branch(i) => (&ui.art.branches, i, 6),
        };
        let tile = 1254. / f32::from(across);
        let x = f32::from(index % across) * tile;
        let y = f32::from(index / across) * tile;
        ImageNode {
            rect: Some(Rect::new(x + 2., y + 2., x + tile - 2., y + tile - 2.)),
            color: tint,
            ..ImageNode::new(handle.clone())
        }
    }
}

impl Canvas<'_, '_, '_> {
    fn growth_emblem(&mut self, parent: Entity, motif: Motif, size: f32) {
        let side = self.kit.m.px(size);
        let face = self.node(
            parent,
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                border_radius: BorderRadius::MAX,
                border: UiRect::all(px_fixed(1.)),
                ..default()
            },
        );
        let image = motif.image(self, Color::WHITE);
        self.cmd
            .entity(face)
            .insert((image, BorderColor::all(tokens::BRONZE)));
    }

    pub(in crate::hud::growth) fn talent_image(
        &mut self,
        parent: Entity,
        me: &Character,
        node: Talent,
        size: f32,
    ) {
        self.growth_emblem(parent, Motif::for_node(me, node), size);
    }

    pub(in crate::hud::growth) fn rune_image(&mut self, parent: Entity, rune: Rune, size: f32) {
        self.growth_emblem(parent, Motif::rune(rune), size);
    }
}
