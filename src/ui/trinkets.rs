//! Wearable trinket art and body-fit profiles.
//!
//! Designs are authored in the pet's art-pixel coordinate space. Rigid items
//! attach to a body landmark, while wraps cover the torso envelope described
//! by [`super::fit::PetRig`]. Both inherit the sprite's scale, flip, bob, and
//! hopping motion.

use crate::game::wardrobe::{Finish, TrinketDesign, TrinketId};

use super::pixel::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Anchor {
    HeadTop,
    EyeLine,
    RightEye,
    Neck,
    Chest,
    ChestSide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WidthRule {
    Fixed(i32),
    Head(i32),
    EyeSpan(i32),
    TorsoTop(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RigidFit {
    pub anchor: Anchor,
    pub width: WidthRule,
    pub side_width: Option<WidthRule>,
    pub dx: i32,
    pub dy: i32,
    pub side_dx: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WrapZone {
    /// Fitted garment following the torso core.
    Core,
    /// Sleeved or draped garment following shoulders and arms.
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WrapHeight {
    /// Cover the whole torso zone (after optional top/bottom offsets).
    Span,
    /// Cover only the first few torso rows.
    Top(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WrapFit {
    pub zone: WrapZone,
    pub height: WrapHeight,
    pub top: i32,
    pub bottom: i32,
    pub flare: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fit {
    Rigid(RigidFit),
    Wrap(WrapFit),
}

const fn rigid(anchor: Anchor, width: WidthRule, dx: i32, dy: i32) -> Fit {
    Fit::Rigid(RigidFit {
        anchor,
        width,
        side_width: None,
        dx,
        dy,
        side_dx: 0,
    })
}

const fn rigid_side(anchor: Anchor, width: WidthRule, dx: i32, dy: i32, side_dx: i32) -> Fit {
    Fit::Rigid(RigidFit {
        anchor,
        width,
        side_width: None,
        dx,
        dy,
        side_dx,
    })
}

const fn wrap(zone: WrapZone, height: WrapHeight) -> Fit {
    Fit::Wrap(WrapFit {
        zone,
        height,
        top: 0,
        bottom: 0,
        flare: 0,
    })
}

/// Where a design attaches and how it follows the character's body.
pub(crate) fn profile(design: TrinketDesign) -> Fit {
    match design {
        TrinketDesign::StarCap => rigid(Anchor::HeadTop, WidthRule::Head(0), 0, 0),
        TrinketDesign::BubbleCrown => rigid(Anchor::HeadTop, WidthRule::Head(0), 0, 0),
        TrinketDesign::HeartBeret => rigid(Anchor::HeadTop, WidthRule::Head(1), 0, 0),
        TrinketDesign::AppleBeret => rigid(Anchor::HeadTop, WidthRule::Head(1), 0, 0),
        TrinketDesign::CozyNightcap => rigid(Anchor::HeadTop, WidthRule::Head(2), 0, 0),
        TrinketDesign::ExplorerHat => rigid(Anchor::HeadTop, WidthRule::Head(3), 0, 0),
        TrinketDesign::GoldenHalo => rigid(Anchor::HeadTop, WidthRule::Head(3), 0, -2),
        TrinketDesign::CupcakeHat => rigid(Anchor::HeadTop, WidthRule::Head(0), 0, 0),
        TrinketDesign::WinnersRosette => rigid(Anchor::ChestSide, WidthRule::Fixed(7), 0, 0),
        TrinketDesign::StudyGlasses => {
            rigid_side(Anchor::EyeLine, WidthRule::EyeSpan(4), 0, -1, -1)
        }
        TrinketDesign::SudsScarf => rigid(Anchor::Neck, WidthRule::TorsoTop(0), 0, 0),
        TrinketDesign::MemoryLocket => rigid_side(Anchor::Chest, WidthRule::TorsoTop(-2), 0, 2, 2),
        TrinketDesign::LuckyBell => rigid_side(Anchor::Chest, WidthRule::TorsoTop(-2), 0, 1, 2),
        TrinketDesign::PearlCollar => rigid(Anchor::Neck, WidthRule::TorsoTop(0), 0, 0),
        TrinketDesign::BowTie => rigid_side(Anchor::Neck, WidthRule::TorsoTop(0), 0, -1, 1),
        TrinketDesign::CometMonocle => Fit::Rigid(RigidFit {
            anchor: Anchor::RightEye,
            width: WidthRule::Fixed(9),
            side_width: Some(WidthRule::Fixed(7)),
            dx: -1,
            dy: -1,
            side_dx: -2,
        }),
        TrinketDesign::BerryBib => wrap(WrapZone::Core, WrapHeight::Top(5)),
        TrinketDesign::MeadowApron => wrap(WrapZone::Core, WrapHeight::Span),
        TrinketDesign::PartyVest => wrap(WrapZone::Core, WrapHeight::Span),
        TrinketDesign::RainPoncho => wrap(WrapZone::Full, WrapHeight::Span),
        TrinketDesign::GardenerOveralls => wrap(WrapZone::Core, WrapHeight::Span),
        TrinketDesign::StarryCape => Fit::Wrap(WrapFit {
            zone: WrapZone::Full,
            height: WrapHeight::Span,
            top: 0,
            bottom: 1,
            flare: 1,
        }),
        TrinketDesign::CloudPajamas => wrap(WrapZone::Full, WrapHeight::Span),
        TrinketDesign::RoyalRuff => wrap(WrapZone::Core, WrapHeight::Top(5)),
    }
}

/// Optional trailing piece painted behind the body in side view.
pub(crate) fn back_profile(design: TrinketDesign) -> Option<RigidFit> {
    match design {
        TrinketDesign::SudsScarf => Some(RigidFit {
            anchor: Anchor::Neck,
            width: WidthRule::Fixed(7),
            side_width: None,
            dx: -4,
            dy: 1,
            side_dx: 0,
        }),
        TrinketDesign::CozyNightcap => Some(RigidFit {
            anchor: Anchor::HeadTop,
            width: WidthRule::Fixed(9),
            side_width: None,
            dx: -4,
            dy: 2,
            side_dx: 0,
        }),
        TrinketDesign::StarryCape => Some(RigidFit {
            anchor: Anchor::Neck,
            width: WidthRule::TorsoTop(2),
            side_width: None,
            dx: -5,
            dy: 0,
            side_dx: 0,
        }),
        _ => None,
    }
}

/// Front-view art rows used by reward thumbnails and catalog tests.
pub(crate) fn front_rows(id: TrinketId) -> Vec<&'static str> {
    crate::assets::trinket_asset(id.design()).front_rows()
}

pub(crate) fn color(ch: char, finish: Finish) -> Option<Rgb> {
    let base = base_color(ch)?;
    Some(match finish {
        Finish::Classic => base,
        Finish::Gilded => {
            if matches!(ch, 'o' | 'k') {
                Rgb::hex(0x5B3A1E)
            } else {
                base.lerp(Rgb::hex(0xFFD15C), 0.58)
            }
        }
        Finish::Moonlit => {
            if matches!(ch, 'o' | 'k') {
                Rgb::hex(0x211B46)
            } else {
                base.lerp(Rgb::hex(0x6E7BFF), 0.55)
            }
        }
        Finish::Rainbow => prism_color(ch).unwrap_or(base),
    })
}

fn prism_color(ch: char) -> Option<Rgb> {
    let color = match ch {
        'o' | 'k' => Rgb::hex(0x3A2460),
        'w' | 'W' => Rgb::hex(0xFFF8E7),
        'r' => Rgb::hex(0xFF4F8B),
        'R' => Rgb::hex(0xC92E6B),
        'p' => Rgb::hex(0xFFA7C9),
        'y' => Rgb::hex(0xA8F060),
        'Y' => Rgb::hex(0xE9FFB0),
        'g' => Rgb::hex(0x42E6C0),
        'G' => Rgb::hex(0x1E9FD0),
        'b' => Rgb::hex(0x9B7BFF),
        'B' => Rgb::hex(0x5B3EE0),
        'c' => Rgb::hex(0x4FD8FF),
        'v' => Rgb::hex(0xFF9CE0),
        'V' => Rgb::hex(0xB84FE0),
        'n' => Rgb::hex(0xFFB86B),
        'N' => Rgb::hex(0xC46A55),
        _ => return None,
    };
    Some(color)
}

fn base_color(ch: char) -> Option<Rgb> {
    let color = match ch {
        'o' | 'k' => Rgb::hex(0x4B3564),
        'w' | 'W' => Rgb::hex(0xFFF8EE),
        'r' => Rgb::hex(0xFF6F91),
        'R' => Rgb::hex(0xD94F76),
        'p' => Rgb::hex(0xFFB8CF),
        'y' => Rgb::hex(0xFFD45E),
        'Y' => Rgb::hex(0xFFF0A8),
        'g' => Rgb::hex(0x8ADB82),
        'G' => Rgb::hex(0x3D9A67),
        'b' => Rgb::hex(0x7FC4FF),
        'B' => Rgb::hex(0x3D7FCC),
        'c' => Rgb::hex(0x7FE6D8),
        'v' => Rgb::hex(0xB9A2FF),
        'V' => Rgb::hex(0x7A5ED1),
        'n' => Rgb::hex(0xC38A5E),
        'N' => Rgb::hex(0x8B5A3C),
        _ => return None,
    };
    Some(color)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_frame(label: &str, rows: &[&str], min_visible: usize) {
        assert!(!rows.is_empty(), "{label} has no art");
        let width = rows[0].chars().count();
        assert!(width >= 5, "{label} is too narrow");
        assert!(width <= 15, "{label} is too wide");
        assert!(rows.len() <= 10, "{label} is too tall");
        for row in rows {
            assert_eq!(
                row.chars().count(),
                width,
                "{label} has a ragged row: {row}"
            );
        }
        let visible = rows
            .iter()
            .flat_map(|row| row.chars())
            .filter(|ch| *ch != '.')
            .count();
        assert!(visible >= min_visible, "{label} is nearly invisible");
        for ch in rows.iter().flat_map(|row| row.chars()) {
            if ch == '.' {
                continue;
            }
            let colors: Vec<Option<Rgb>> = Finish::ALL
                .into_iter()
                .map(|finish| color(ch, finish))
                .collect();
            assert!(
                colors.iter().all(Option::is_some),
                "{label} uses unknown {ch}"
            );
        }
    }

    #[test]
    fn every_trinket_has_rectangular_art_in_assets_for_both_views() {
        for design in TrinketDesign::ALL {
            let name = TrinketId::classic(design).def().name;
            let art = crate::assets::trinket_asset(design);
            let front = art.front_rows();
            let side = art.side_rows();
            check_frame(&format!("{name} front"), &front, 8);
            check_frame(&format!("{name} side"), &side, 6);
            if let Some(back) = art.side_back_rows() {
                check_frame(&format!("{name} side back"), &back, 8);
            }
        }
    }

    #[test]
    fn profile_views_use_distinct_art_where_orientation_matters() {
        for design in [
            TrinketDesign::StarCap,
            TrinketDesign::StudyGlasses,
            TrinketDesign::CloudPajamas,
            TrinketDesign::CozyNightcap,
            TrinketDesign::StarryCape,
            TrinketDesign::CometMonocle,
        ] {
            let art = crate::assets::trinket_asset(design);
            assert_ne!(
                art.front_rows(),
                art.side_rows(),
                "{design:?} must not reuse front art in side view"
            );
        }
        for design in [
            TrinketDesign::SudsScarf,
            TrinketDesign::CozyNightcap,
            TrinketDesign::StarryCape,
        ] {
            assert!(
                crate::assets::trinket_asset(design).side_back.is_some(),
                "{design:?} needs a trailing side layer"
            );
            assert!(back_profile(design).is_some(), "{design:?} back profile");
        }
    }

    #[test]
    fn each_finish_has_a_distinct_palette() {
        for ch in ['r', 'b', 'Y', 'v', 'w'] {
            let colors: Vec<Rgb> = Finish::ALL
                .into_iter()
                .map(|finish| color(ch, finish).expect("known trinket color"))
                .collect();
            for pair in colors.windows(2) {
                assert_ne!(pair[0], pair[1], "{ch} should change with each finish");
            }
        }
    }
}
