//! Fixed task-to-trinket reward map.
//!
//! There are exactly 96 collectables and 96 reward sources:
//! 60 badge tiers, 18 Field Guide looks, 12 Keepsake Album slots, and
//! 6 repeatable Wish achievement stages. The mapping is fixed by canonical
//! source order and a deterministic design/finish shuffle, so completion
//! order can never change which item a task awards.

use std::sync::OnceLock;

use super::journal::{
    BADGES, GUIDE_SPECIES, KEEPSAKE_LIMIT, PALETTE_NAMES, WISH_REWARD_STAGES, find_badge,
    palette_name,
};
use super::wardrobe::{Finish, TrinketDesign, TrinketId};
use super::{Species, star_bar};

/// The task that awards a specific collectable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RewardSource {
    Badge { badge: &'static str, tier: u8 },
    Look { species: Species, palette: u8 },
    Keepsake { slot: u8 },
    WishStage { threshold: u32 },
}

impl RewardSource {
    /// Short source name used in unlock toasts.
    pub fn label(self) -> &'static str {
        match self {
            Self::Badge { .. } => "Badge",
            Self::Look { .. } => "Guide",
            Self::Keepsake { .. } => "Album",
            Self::WishStage { .. } => "Wish",
        }
    }

    /// What the player must complete to earn the mapped trinket.
    pub fn requirement(self) -> String {
        match self {
            Self::Badge { badge, tier } => {
                let def = find_badge(badge).expect("reward source references a known badge");
                format!("Earn {} {}", def.name, star_bar(u32::from(tier) + 1))
            }
            Self::Look { species, palette } => format!(
                "Discover {} {} in the Field Guide",
                palette_name(palette),
                species.label()
            ),
            Self::Keepsake { slot } => {
                format!("Add keepsake {slot} to the Keepsake Album")
            }
            Self::WishStage { threshold } => {
                format!("Complete {threshold} wishes in total")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RewardSlot {
    pub source: RewardSource,
    pub item: TrinketId,
}

/// Canonical order of every reward source.
fn all_sources() -> Vec<RewardSource> {
    let badges = BADGES.iter().flat_map(|def| {
        (0..def.targets.len()).map(move |tier| RewardSource::Badge {
            badge: def.id,
            tier: tier as u8,
        })
    });
    let looks = GUIDE_SPECIES.iter().flat_map(|&species| {
        (0..PALETTE_NAMES.len()).map(move |palette| RewardSource::Look {
            species,
            palette: palette as u8,
        })
    });
    let keepsakes = (1..=KEEPSAKE_LIMIT as u8).map(|slot| RewardSource::Keepsake { slot });
    let wishes = WISH_REWARD_STAGES
        .into_iter()
        .map(|threshold| RewardSource::WishStage { threshold });
    badges.chain(looks).chain(keepsakes).chain(wishes).collect()
}

/// Mix finishes and designs so early tasks already span slots and finishes.
fn mixed_item(index: usize) -> TrinketId {
    let finish_count = Finish::ALL.len();
    let finish = Finish::ALL[index % finish_count];
    let design_count = TrinketDesign::ALL.len();
    let step = index / finish_count;
    let design = TrinketDesign::ALL[(step * 5 + (index % finish_count) * 7) % design_count];
    TrinketId::new(design, finish)
}

pub fn rewards() -> &'static [RewardSlot] {
    static REWARDS: OnceLock<Vec<RewardSlot>> = OnceLock::new();
    REWARDS
        .get_or_init(|| {
            all_sources()
                .into_iter()
                .enumerate()
                .map(|(index, source)| RewardSlot {
                    source,
                    item: mixed_item(index),
                })
                .collect()
        })
        .as_slice()
}

pub fn slot_for(source: RewardSource) -> Option<&'static RewardSlot> {
    rewards().iter().find(|slot| slot.source == source)
}

pub fn item_for(source: RewardSource) -> Option<TrinketId> {
    slot_for(source).map(|slot| slot.item)
}

pub fn source_for(item: TrinketId) -> Option<RewardSource> {
    rewards()
        .iter()
        .find(|slot| slot.item == item)
        .map(|slot| slot.source)
}

pub fn source_order(source: RewardSource) -> usize {
    rewards()
        .iter()
        .position(|slot| slot.source == source)
        .unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::wardrobe::{TrinketSlot, catalog};

    #[test]
    fn every_source_maps_to_exactly_one_unique_catalog_item() {
        let rewards = rewards();
        assert_eq!(rewards.len(), 96);
        assert_eq!(rewards.len(), catalog().len());
        assert_eq!(all_sources().len(), 96);

        let mut sources: Vec<RewardSource> = rewards.iter().map(|slot| slot.source).collect();
        sources.sort_by_key(|source| format!("{source:?}"));
        sources.dedup();
        assert_eq!(sources.len(), 96, "reward sources must be unique");

        let mut items: Vec<usize> = rewards
            .iter()
            .map(|slot| slot.item.catalog_index())
            .collect();
        items.sort_unstable();
        items.dedup();
        assert_eq!(items.len(), 96, "reward items must be unique");

        for slot in rewards {
            assert_eq!(item_for(slot.source), Some(slot.item));
            assert_eq!(source_for(slot.item), Some(slot.source));
            assert!(source_order(slot.source) < 96);
        }
        for def in catalog() {
            assert!(source_for(def.id).is_some(), "{} is unreachable", def.name);
        }
    }

    #[test]
    fn first_badge_tiers_and_examples_are_stable() {
        assert_eq!(
            item_for(RewardSource::Badge {
                badge: "meals",
                tier: 0,
            }),
            Some(TrinketId::StarCap)
        );
        assert_eq!(
            item_for(RewardSource::Badge {
                badge: "meals",
                tier: 1,
            })
            .unwrap()
            .def()
            .name,
            "Gilded Party Vest"
        );
        let classic = RewardSource::Look {
            species: Species::Dewdrop,
            palette: 0,
        };
        let peach = RewardSource::Look {
            species: Species::Dewdrop,
            palette: 1,
        };
        assert_ne!(item_for(classic), item_for(peach));
        assert_eq!(
            item_for(RewardSource::WishStage { threshold: 5 }).map(|id| id.def().slot),
            Some(TrinketSlot::Accessory)
        );
    }

    #[test]
    fn requirements_explain_the_exact_task() {
        assert_eq!(
            RewardSource::Badge {
                badge: "meals",
                tier: 1
            }
            .requirement(),
            "Earn Good Appetite ★★☆"
        );
        assert_eq!(
            RewardSource::Look {
                species: Species::Dewdrop,
                palette: 0
            }
            .requirement(),
            "Discover Classic Dewdrop in the Field Guide"
        );
        assert_eq!(
            RewardSource::Keepsake { slot: 3 }.requirement(),
            "Add keepsake 3 to the Keepsake Album"
        );
        assert_eq!(
            RewardSource::WishStage { threshold: 15 }.requirement(),
            "Complete 15 wishes in total"
        );
        assert_eq!(
            RewardSource::Badge {
                badge: "meals",
                tier: 0
            }
            .label(),
            "Badge"
        );
    }
}
