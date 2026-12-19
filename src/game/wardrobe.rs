//! Collectable trinkets and the account-wide dressing wardrobe.
//!
//! Trinkets are cosmetic rewards earned one-for-one from Journal milestones.
//! Ownership and equipped items live in the [`Journal`](super::journal::Journal)
//! so they travel across companions and generations.

use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum TrinketSlot {
    Head,
    Outfit,
    Accessory,
}

impl TrinketSlot {
    pub const ALL: [Self; 3] = [Self::Head, Self::Outfit, Self::Accessory];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Head => "Head",
            Self::Outfit => "Outfit",
            Self::Accessory => "Accessory",
        }
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Outfit => "outfit",
            Self::Accessory => "accessory",
        }
    }

    pub fn from_token(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.token() == text)
    }
}

/// Extra colour editions of each of the 24 base designs. Every finish is a
/// separate collectable, so future task stages keep rewarding new trinkets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(usize)]
pub enum Finish {
    Classic,
    Gilded,
    Moonlit,
    Rainbow,
}

impl Finish {
    pub const ALL: [Self; 4] = [Self::Classic, Self::Gilded, Self::Moonlit, Self::Rainbow];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Gilded => "Gilded",
            Self::Moonlit => "Moonlit",
            Self::Rainbow => "Rainbow",
        }
    }

    pub fn token_suffix(self) -> &'static str {
        match self {
            Self::Classic => "",
            Self::Gilded => "gilded",
            Self::Moonlit => "moonlit",
            Self::Rainbow => "rainbow",
        }
    }
}

/// The 24 wearable designs. Each has a classic trinket plus four recolour
/// editions in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum TrinketDesign {
    StarCap,
    BerryBib,
    WinnersRosette,
    BubbleCrown,
    MeadowApron,
    StudyGlasses,
    HeartBeret,
    PartyVest,
    SudsScarf,
    AppleBeret,
    RainPoncho,
    MemoryLocket,
    CozyNightcap,
    GardenerOveralls,
    LuckyBell,
    ExplorerHat,
    StarryCape,
    PearlCollar,
    GoldenHalo,
    CloudPajamas,
    BowTie,
    CupcakeHat,
    RoyalRuff,
    CometMonocle,
}

impl TrinketDesign {
    pub const ALL: [Self; 24] = [
        Self::StarCap,
        Self::BerryBib,
        Self::WinnersRosette,
        Self::BubbleCrown,
        Self::MeadowApron,
        Self::StudyGlasses,
        Self::HeartBeret,
        Self::PartyVest,
        Self::SudsScarf,
        Self::AppleBeret,
        Self::RainPoncho,
        Self::MemoryLocket,
        Self::CozyNightcap,
        Self::GardenerOveralls,
        Self::LuckyBell,
        Self::ExplorerHat,
        Self::StarryCape,
        Self::PearlCollar,
        Self::GoldenHalo,
        Self::CloudPajamas,
        Self::BowTie,
        Self::CupcakeHat,
        Self::RoyalRuff,
        Self::CometMonocle,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}

/// A specific collectable: one design in one finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrinketId {
    pub design: TrinketDesign,
    pub finish: Finish,
}

#[allow(non_upper_case_globals)]
impl TrinketId {
    pub const StarCap: Self = Self::classic(TrinketDesign::StarCap);
    pub const BerryBib: Self = Self::classic(TrinketDesign::BerryBib);
    pub const WinnersRosette: Self = Self::classic(TrinketDesign::WinnersRosette);
    pub const BubbleCrown: Self = Self::classic(TrinketDesign::BubbleCrown);
    pub const MeadowApron: Self = Self::classic(TrinketDesign::MeadowApron);
    pub const StudyGlasses: Self = Self::classic(TrinketDesign::StudyGlasses);
    pub const HeartBeret: Self = Self::classic(TrinketDesign::HeartBeret);
    pub const PartyVest: Self = Self::classic(TrinketDesign::PartyVest);
    pub const SudsScarf: Self = Self::classic(TrinketDesign::SudsScarf);
    pub const AppleBeret: Self = Self::classic(TrinketDesign::AppleBeret);
    pub const RainPoncho: Self = Self::classic(TrinketDesign::RainPoncho);
    pub const MemoryLocket: Self = Self::classic(TrinketDesign::MemoryLocket);
    pub const CozyNightcap: Self = Self::classic(TrinketDesign::CozyNightcap);
    pub const GardenerOveralls: Self = Self::classic(TrinketDesign::GardenerOveralls);
    pub const LuckyBell: Self = Self::classic(TrinketDesign::LuckyBell);
    pub const ExplorerHat: Self = Self::classic(TrinketDesign::ExplorerHat);
    pub const StarryCape: Self = Self::classic(TrinketDesign::StarryCape);
    pub const PearlCollar: Self = Self::classic(TrinketDesign::PearlCollar);
    pub const GoldenHalo: Self = Self::classic(TrinketDesign::GoldenHalo);
    pub const CloudPajamas: Self = Self::classic(TrinketDesign::CloudPajamas);
    pub const BowTie: Self = Self::classic(TrinketDesign::BowTie);
    pub const CupcakeHat: Self = Self::classic(TrinketDesign::CupcakeHat);
    pub const RoyalRuff: Self = Self::classic(TrinketDesign::RoyalRuff);
    pub const CometMonocle: Self = Self::classic(TrinketDesign::CometMonocle);

    pub const fn new(design: TrinketDesign, finish: Finish) -> Self {
        Self { design, finish }
    }

    pub const fn classic(design: TrinketDesign) -> Self {
        Self::new(design, Finish::Classic)
    }

    pub const fn design(self) -> TrinketDesign {
        self.design
    }

    pub const fn finish(self) -> Finish {
        self.finish
    }

    pub fn def(self) -> &'static TrinketDef {
        &catalog()[self.catalog_index()]
    }

    pub fn token(self) -> &'static str {
        self.def().token
    }

    pub fn from_token(text: &str) -> Option<Self> {
        catalog()
            .iter()
            .find(|def| def.token == text)
            .map(|def| def.id)
    }

    pub fn catalog_index(self) -> usize {
        self.finish.index() * BASE_TRINKET_COUNT + self.design.index()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrinketDef {
    pub id: TrinketId,
    pub token: &'static str,
    pub name: &'static str,
    pub slot: TrinketSlot,
    pub emblem: &'static str,
    pub flavor: &'static str,
}

struct BaseDef {
    design: TrinketDesign,
    token: &'static str,
    name: &'static str,
    slot: TrinketSlot,
    emblem: &'static str,
    flavor: &'static str,
}

pub const BASE_TRINKET_COUNT: usize = 24;
pub const TRINKET_COUNT: usize = BASE_TRINKET_COUNT * Finish::ALL.len();

/// Base designs in reward order. Each finish repeats them in the same order.
const BASE_TRINKETS: [BaseDef; BASE_TRINKET_COUNT] = [
    BaseDef {
        design: TrinketDesign::StarCap,
        token: "star_cap",
        name: "Star Cap",
        slot: TrinketSlot::Head,
        emblem: "✦",
        flavor: "A night-blue cap stitched with one bright wish.",
    },
    BaseDef {
        design: TrinketDesign::BerryBib,
        token: "berry_bib",
        name: "Berry Bib",
        slot: TrinketSlot::Outfit,
        emblem: "♥",
        flavor: "For enthusiastic eaters and very tidy crumbs.",
    },
    BaseDef {
        design: TrinketDesign::WinnersRosette,
        token: "winners_rosette",
        name: "Winner's Rosette",
        slot: TrinketSlot::Accessory,
        emblem: "✿",
        flavor: "A tiny ribbon for every game well played.",
    },
    BaseDef {
        design: TrinketDesign::BubbleCrown,
        token: "bubble_crown",
        name: "Bubble Crown",
        slot: TrinketSlot::Head,
        emblem: "♛",
        flavor: "Squeaky clean and ready to rule the bathtub.",
    },
    BaseDef {
        design: TrinketDesign::MeadowApron,
        token: "meadow_apron",
        name: "Meadow Apron",
        slot: TrinketSlot::Outfit,
        emblem: "❀",
        flavor: "Pockets full of seeds, petals, and possibility.",
    },
    BaseDef {
        design: TrinketDesign::StudyGlasses,
        token: "study_glasses",
        name: "Study Glasses",
        slot: TrinketSlot::Accessory,
        emblem: "○",
        flavor: "For careful readers and curious little scholars.",
    },
    BaseDef {
        design: TrinketDesign::HeartBeret,
        token: "heart_beret",
        name: "Heart Beret",
        slot: TrinketSlot::Head,
        emblem: "♥",
        flavor: "Soft, rosy, and made for gentle afternoons.",
    },
    BaseDef {
        design: TrinketDesign::PartyVest,
        token: "party_vest",
        name: "Party Vest",
        slot: TrinketSlot::Outfit,
        emblem: "♪",
        flavor: "Gold buttons that jingle whenever friends visit.",
    },
    BaseDef {
        design: TrinketDesign::SudsScarf,
        token: "suds_scarf",
        name: "Suds Scarf",
        slot: TrinketSlot::Accessory,
        emblem: "≈",
        flavor: "Wrapped warm with a little bubble or two.",
    },
    BaseDef {
        design: TrinketDesign::AppleBeret,
        token: "apple_beret",
        name: "Apple Beret",
        slot: TrinketSlot::Head,
        emblem: "●",
        flavor: "Crisp red with a fresh green leaf on top.",
    },
    BaseDef {
        design: TrinketDesign::RainPoncho,
        token: "rain_poncho",
        name: "Rain Poncho",
        slot: TrinketSlot::Outfit,
        emblem: "☂",
        flavor: "Sunny yellow for splashing through gray days.",
    },
    BaseDef {
        design: TrinketDesign::MemoryLocket,
        token: "memory_locket",
        name: "Memory Locket",
        slot: TrinketSlot::Accessory,
        emblem: "♡",
        flavor: "Keeps a tiny light from every friend close by.",
    },
    BaseDef {
        design: TrinketDesign::CozyNightcap,
        token: "cozy_nightcap",
        name: "Cozy Nightcap",
        slot: TrinketSlot::Head,
        emblem: "☾",
        flavor: "A floppy lavender cap for slow, dreamy evenings.",
    },
    BaseDef {
        design: TrinketDesign::GardenerOveralls,
        token: "gardener_overalls",
        name: "Gardener Overalls",
        slot: TrinketSlot::Outfit,
        emblem: "✿",
        flavor: "Denim with a pocket just right for flower seeds.",
    },
    BaseDef {
        design: TrinketDesign::LuckyBell,
        token: "lucky_bell",
        name: "Lucky Bell",
        slot: TrinketSlot::Accessory,
        emblem: "♪",
        flavor: "It rings softly whenever something good is near.",
    },
    BaseDef {
        design: TrinketDesign::ExplorerHat,
        token: "explorer_hat",
        name: "Explorer Hat",
        slot: TrinketSlot::Head,
        emblem: "▲",
        flavor: "For mapping every hill, puddle, and cloud.",
    },
    BaseDef {
        design: TrinketDesign::StarryCape,
        token: "starry_cape",
        name: "Starry Cape",
        slot: TrinketSlot::Outfit,
        emblem: "★",
        flavor: "A sweep of midnight sky with a few stars caught inside.",
    },
    BaseDef {
        design: TrinketDesign::PearlCollar,
        token: "pearl_collar",
        name: "Pearl Collar",
        slot: TrinketSlot::Accessory,
        emblem: "●",
        flavor: "A little strand of moonlight for special days.",
    },
    BaseDef {
        design: TrinketDesign::GoldenHalo,
        token: "golden_halo",
        name: "Golden Halo",
        slot: TrinketSlot::Head,
        emblem: "☆",
        flavor: "A warm circle of gold for a very good soul.",
    },
    BaseDef {
        design: TrinketDesign::CloudPajamas,
        token: "cloud_pajamas",
        name: "Cloud Pajamas",
        slot: TrinketSlot::Outfit,
        emblem: "☁",
        flavor: "Fluffy cream sleepwear with sky-blue buttons.",
    },
    BaseDef {
        design: TrinketDesign::BowTie,
        token: "bow_tie",
        name: "Bow Tie",
        slot: TrinketSlot::Accessory,
        emblem: "◆",
        flavor: "Dapper, rosy, and always ready for a party.",
    },
    BaseDef {
        design: TrinketDesign::CupcakeHat,
        token: "cupcake_hat",
        name: "Cupcake Hat",
        slot: TrinketSlot::Head,
        emblem: "♥",
        flavor: "Frosting, sprinkles, and a cherry on top.",
    },
    BaseDef {
        design: TrinketDesign::RoyalRuff,
        token: "royal_ruff",
        name: "Royal Ruff",
        slot: TrinketSlot::Outfit,
        emblem: "✧",
        flavor: "A grand collar for a small, beloved ruler.",
    },
    BaseDef {
        design: TrinketDesign::CometMonocle,
        token: "comet_monocle",
        name: "Comet Monocle",
        slot: TrinketSlot::Accessory,
        emblem: "◉",
        flavor: "For spying constellations in the smallest details.",
    },
];

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The full 96-item catalog, ordered by finish and then base design.
/// The first 24 items are the classic designs, then Gilded, Moonlit,
/// and Rainbow editions.
pub fn catalog() -> &'static [TrinketDef] {
    static CATALOG: OnceLock<Vec<TrinketDef>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            let mut defs = Vec::with_capacity(TRINKET_COUNT);
            for finish in Finish::ALL {
                for base in &BASE_TRINKETS {
                    let id = TrinketId::new(base.design, finish);
                    let (token, name, flavor) = if finish == Finish::Classic {
                        (
                            base.token.to_string(),
                            base.name.to_string(),
                            base.flavor.to_string(),
                        )
                    } else {
                        (
                            format!("{}_{}", base.token, finish.token_suffix()),
                            format!("{} {}", finish.label(), base.name),
                            format!(
                                "A {} edition of {}.",
                                finish.label().to_lowercase(),
                                base.name
                            ),
                        )
                    };
                    defs.push(TrinketDef {
                        id,
                        token: leak(token),
                        name: leak(name),
                        slot: base.slot,
                        emblem: base.emblem,
                        flavor: leak(flavor),
                    });
                }
            }
            defs
        })
        .as_slice()
}

pub fn find_trinket(token: &str) -> Option<&'static TrinketDef> {
    catalog().iter().find(|def| def.token == token)
}

/// Trinkets in the Closet's visible top-to-bottom row order, grouped by slot.
pub fn grouped_trinkets() -> impl Iterator<Item = &'static TrinketDef> {
    TrinketSlot::ALL
        .into_iter()
        .flat_map(|slot| catalog().iter().filter(move |def| def.slot == slot))
}

/// Move through the Closet in its visible row order, wrapping at the ends.
pub fn step_grouped_trinket(current: TrinketId, delta: i32) -> TrinketId {
    let order: Vec<TrinketId> = grouped_trinkets().map(|def| def.id).collect();
    let position = order.iter().position(|id| *id == current).unwrap_or(0);
    order[(position as i32 + delta).rem_euclid(order.len() as i32) as usize]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wardrobe {
    /// Owned trinkets whose Closet highlight has already visited them.
    pub seen: Vec<TrinketId>,
    pub equipped: [Option<TrinketId>; TrinketSlot::ALL.len()],
}

impl Default for Wardrobe {
    fn default() -> Self {
        Self::new()
    }
}

impl Wardrobe {
    pub fn new() -> Self {
        Self {
            seen: Vec::new(),
            equipped: [None; TrinketSlot::ALL.len()],
        }
    }

    pub fn is_seen(&self, id: TrinketId) -> bool {
        self.seen.contains(&id)
    }

    /// Remember that the Closet highlight visited `id`.
    pub fn mark_seen(&mut self, id: TrinketId) -> bool {
        if self.is_seen(id) {
            return false;
        }
        self.seen.push(id);
        self.seen.sort_by_key(|id| id.catalog_index());
        true
    }

    pub fn equipped_in(&self, slot: TrinketSlot) -> Option<TrinketId> {
        self.equipped[slot.index()]
    }

    pub fn is_equipped(&self, id: TrinketId) -> bool {
        self.equipped_in(id.def().slot) == Some(id)
    }

    /// Low-level slot write; callers validate ownership and slot matching.
    pub fn set_equipped(&mut self, slot: TrinketSlot, id: Option<TrinketId>) {
        self.equipped[slot.index()] = id;
    }

    /// Drop seen/equipped references that are not currently owned or valid.
    pub fn sanitize(&mut self, owned: &[TrinketId]) {
        self.seen.retain(|id| owned.contains(id));
        self.seen.sort_by_key(|id| id.catalog_index());
        self.seen.dedup();
        for slot in TrinketSlot::ALL {
            let valid = self.equipped[slot.index()]
                .filter(|id| owned.contains(id) && id.def().slot == slot);
            self.equipped[slot.index()] = valid;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_ids_and_tokens_are_unique_and_balanced() {
        let mut ids: Vec<usize> = catalog().iter().map(|def| def.id.catalog_index()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), TRINKET_COUNT);
        let mut tokens: Vec<&str> = catalog().iter().map(|def| def.token).collect();
        tokens.sort_unstable();
        tokens.dedup();
        assert_eq!(tokens.len(), TRINKET_COUNT);
        for slot in TrinketSlot::ALL {
            let count = catalog().iter().filter(|def| def.slot == slot).count();
            assert_eq!(
                count,
                8 * Finish::ALL.len(),
                "{slot:?} should have eight designs in every finish"
            );
        }
        let gilded_cap = TrinketId::new(TrinketDesign::StarCap, Finish::Gilded);
        assert_eq!(gilded_cap.token(), "star_cap_gilded");
        assert_eq!(gilded_cap.def().name, "Gilded Star Cap");
        assert_eq!(gilded_cap.catalog_index(), BASE_TRINKET_COUNT);
        assert_eq!(TrinketId::from_token("star_cap"), Some(TrinketId::StarCap));
        assert_eq!(TrinketId::from_token("star_cap_gilded"), Some(gilded_cap));
        for def in catalog() {
            assert_eq!(TrinketId::from_token(def.token), Some(def.id));
            assert_eq!(def.id.def().name, def.name);
            assert_eq!(def.emblem.chars().count(), 1);
            assert!(!def.flavor.is_empty());
        }
    }

    #[test]
    fn grouped_navigation_walks_each_slot_top_to_bottom_then_wraps() {
        let order: Vec<TrinketId> = grouped_trinkets().map(|def| def.id).collect();
        assert_eq!(order.len(), TRINKET_COUNT);
        let per_slot = 8 * Finish::ALL.len();
        assert!(
            order[..per_slot]
                .iter()
                .all(|id| id.def().slot == TrinketSlot::Head)
        );
        assert!(
            order[per_slot..per_slot * 2]
                .iter()
                .all(|id| id.def().slot == TrinketSlot::Outfit)
        );
        assert!(
            order[per_slot * 2..]
                .iter()
                .all(|id| id.def().slot == TrinketSlot::Accessory)
        );
        assert_eq!(
            step_grouped_trinket(TrinketId::StarCap, 1),
            TrinketId::BubbleCrown
        );
        assert_eq!(
            step_grouped_trinket(TrinketId::CupcakeHat, 1),
            TrinketId::new(TrinketDesign::StarCap, Finish::Gilded),
            "the last classic hat flows into the first gilded hat"
        );
        let rainbow_cupcake = TrinketId::new(TrinketDesign::CupcakeHat, Finish::Rainbow);
        assert_eq!(
            step_grouped_trinket(rainbow_cupcake, 1),
            TrinketId::BerryBib,
            "the last headwear flows into the first outfit"
        );
        let rainbow_ruff = TrinketId::new(TrinketDesign::RoyalRuff, Finish::Rainbow);
        assert_eq!(
            step_grouped_trinket(rainbow_ruff, 1),
            TrinketId::WinnersRosette,
            "the last outfit flows into the first accessory"
        );
        let rainbow_monocle = TrinketId::new(TrinketDesign::CometMonocle, Finish::Rainbow);
        assert_eq!(
            step_grouped_trinket(rainbow_monocle, 1),
            TrinketId::StarCap,
            "the last accessory wraps to the first hat"
        );
        assert_eq!(
            step_grouped_trinket(TrinketId::StarCap, -1),
            rainbow_monocle
        );
    }

    #[test]
    fn seen_marks_are_unique_and_sorted() {
        let mut wardrobe = Wardrobe::new();
        assert!(!wardrobe.is_seen(TrinketId::StarCap));
        assert!(wardrobe.mark_seen(TrinketId::BubbleCrown));
        assert!(wardrobe.mark_seen(TrinketId::StarCap));
        assert!(!wardrobe.mark_seen(TrinketId::BubbleCrown));
        assert_eq!(
            wardrobe.seen,
            vec![TrinketId::StarCap, TrinketId::BubbleCrown]
        );
    }

    #[test]
    fn sanitize_keeps_only_owned_seen_and_valid_equipment() {
        let owned = vec![TrinketId::StarCap, TrinketId::BerryBib];
        let mut wardrobe = Wardrobe {
            seen: vec![
                TrinketId::BubbleCrown,
                TrinketId::BerryBib,
                TrinketId::BerryBib,
            ],
            equipped: [
                Some(TrinketId::StarCap),
                Some(TrinketId::BerryBib),
                Some(TrinketId::StudyGlasses),
            ],
        };
        wardrobe.sanitize(&owned);
        assert_eq!(wardrobe.seen, vec![TrinketId::BerryBib]);
        assert_eq!(
            wardrobe.equipped,
            [Some(TrinketId::StarCap), Some(TrinketId::BerryBib), None]
        );
    }
}
