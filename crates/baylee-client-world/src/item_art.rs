//! The game and the authoring tool both use the same local paintings.
use baylee_world_protocol::Item;

/// A 256-pixel square PNG. No path supplied by a player is opened.
#[must_use]
pub fn item_png(item: Item) -> &'static [u8] {
    macro_rules! images {
        ($($variant:ident => $stem:literal),* $(,)?) => {
            match item {
                $(Item::$variant => include_bytes!(concat!(
                    "../../baylee-client/assets/world/icons/", $stem, ".png"
                )),)*
            }
        };
    }
    images! {
        Band => "band",
        Charm => "charm",
        Boots => "boots",
        Mantle => "mantle",
        Pauldrons => "pauldrons",
        Crown => "crown",
        Hood => "hood",
        FrostSignet => "frostsignet",
        BriarBand => "briarband",
        SunSeal => "sunseal",
        Eclipse => "eclipse",
        BoneTorc => "bonetorc",
        Tideglass => "tideglass",
        EmberHeart => "emberheart",
        OracleEye => "oracleeye",
        Swiftsteps => "swiftsteps",
        Irontreads => "irontreads",
        Firewalkers => "firewalkers",
        Voidsteps => "voidsteps",
        BoarCap => "boarcap",
        StarCirclet => "starcirclet",
        SunMask => "sunmask",
        ThornDiadem => "thorndiadem",
        MossCape => "mosscape",
        StormGuard => "stormguard",
        GriffinGuard => "griffinguard",
        PhoenixCloak => "phoenixcloak",
        Nightveil => "nightveil",
        Beeswax => "beeswax",
        MoonPetal => "moonpetal",
        Shard => "shard",
        Amber => "amber",
        FirePlume => "fireplume",
        Emberstone => "emberstone",
        Pearl => "pearl",
        TreetopVillage => "treetopvillage",
        HeroicIntervention => "heroicintervention",
        Hexdrinker => "hexdrinker",
        FaerieConclave => "faerieconclave",
    }
}
