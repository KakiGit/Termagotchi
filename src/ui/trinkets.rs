//! Wearable trinket overlay art and placement hints.
//!
//! Overlays are authored in the pet's art-pixel coordinate space, so they
//! inherit the same scale, flip, walk bob, and hopping motion as the sprite.

use crate::game::wardrobe::{Finish, TrinketDesign, TrinketId};

use super::pixel::Rgb;

#[derive(Debug, Clone, Copy)]
pub(crate) struct TrinketArt {
    pub rows: &'static [&'static str],
    /// Horizontal offset from the sprite center.
    pub dx: i32,
    /// Vertical offset from the slot's natural anchor.
    pub dy: i32,
    /// Extra horizontal offset for side-view sprites.
    pub side_dx: i32,
}

impl TrinketArt {
    pub fn width(&self) -> i32 {
        self.rows
            .iter()
            .map(|row| row.chars().count() as i32)
            .max()
            .unwrap_or(0)
    }

    #[cfg(test)]
    pub fn height(&self) -> i32 {
        self.rows.len() as i32
    }
}

macro_rules! art {
    ($rows:expr, $dx:expr, $dy:expr, $side_dx:expr) => {
        TrinketArt {
            rows: &$rows,
            dx: $dx,
            dy: $dy,
            side_dx: $side_dx,
        }
    };
}

pub(crate) fn art(id: TrinketId) -> TrinketArt {
    match id.design() {
        TrinketDesign::StarCap => art!(
            [
                "....o....",
                "...oyo...",
                "..oYyYo..",
                ".obbbbbo.",
                "oBbbbbBbo"
            ],
            0,
            0,
            0
        ),
        TrinketDesign::BerryBib => art!(
            [
                "o.........o",
                "oowwwwwwwoo",
                ".owwrwrwwo.",
                "..owwwwwwo.",
                "..ooooooo..",
            ],
            0,
            1,
            0
        ),
        TrinketDesign::WinnersRosette => art!(
            ["..oRo..", ".oRrRo.", "oRrrrRo", ".oRrRo.", "..oyo.."],
            4,
            3,
            1
        ),
        TrinketDesign::BubbleCrown => art!(
            [".o..o..o.", ".oyo.oyo.", ".oYyoyYo.", "oYYYYYYYo"],
            0,
            -1,
            0
        ),
        TrinketDesign::MeadowApron => art!(
            [
                "..o.....o..",
                ".oGgggggGo.",
                ".oGgggggGo.",
                ".oGggpggGo.",
                ".oGgggggGo.",
                "..ooooooo..",
            ],
            0,
            0,
            0
        ),
        TrinketDesign::StudyGlasses => art!(
            [".ooo.....ooo.", "o...o...o...o", ".ooo.....ooo."],
            0,
            -1,
            0
        ),
        TrinketDesign::HeartBeret => art!(
            [
                "...o.....",
                "..oRo....",
                ".orrrrRo.",
                "orrrrrrro",
                ".ooooooo.",
            ],
            0,
            -1,
            0
        ),
        TrinketDesign::PartyVest => art!(
            [
                "oVo.....oVo",
                "oVvo...ovVo",
                "oVvvvvvvvVo",
                "oVvYvvvYvVo",
                "oVvvvvvvvVo",
                ".ooooooooo.",
            ],
            0,
            0,
            0
        ),
        TrinketDesign::SudsScarf => art!(
            [
                "occccccccco",
                "ocwcwcwccco",
                ".occcccwwo.",
                "..oocccwo..",
                "...occco...",
            ],
            0,
            1,
            0
        ),
        TrinketDesign::AppleBeret => art!(
            [
                ".....g...",
                "..o.gg...",
                ".oRrrRo..",
                "orrrrrrro",
                ".ooooooo.",
            ],
            0,
            -1,
            0
        ),
        TrinketDesign::RainPoncho => art!(
            [
                "..oYYYYYo..",
                ".oYyyYyyYo.",
                "oYyyyYyyyYo",
                "oYyyyyyyyYo",
                ".ooooooooo.",
            ],
            0,
            0,
            0
        ),
        TrinketDesign::MemoryLocket => art!(
            ["o.......o", ".o..o..o.", "..oYRYo..", "...oRo..."],
            0,
            2,
            0
        ),
        TrinketDesign::CozyNightcap => art!(
            [
                ".....o.....",
                "....oVo....",
                "...ovvvo...",
                "..ovvvvvo..",
                ".ovvvvvvVo.",
                "ovvvvvvvvVo",
            ],
            0,
            -1,
            0
        ),
        TrinketDesign::GardenerOveralls => art!(
            [
                ".oBbo.oBbo.",
                ".oBbbbbbBo.",
                ".oBbbbbbBo.",
                ".oBbYbYbBo.",
                "..oBbbbBo..",
            ],
            0,
            0,
            0
        ),
        TrinketDesign::LuckyBell => art!(
            ["orrrrrrro", "...oyo...", "..oyYyo..", "...oYo..."],
            0,
            2,
            0
        ),
        TrinketDesign::ExplorerHat => art!(
            ["..ooooooo..", ".oYYYYYYYo.", "oYnnnnnnnYo", ".ooooooooo.",],
            0,
            -1,
            0
        ),
        TrinketDesign::StarryCape => art!(
            [
                "oVo.....oVo",
                "oVBvvvvvBVo",
                "oVvBvvvBvVo",
                "oVvvvYvvvVo",
                "oVvvvvvvvVo",
                ".ooooooooo.",
            ],
            0,
            0,
            0
        ),
        TrinketDesign::PearlCollar => art!([".o.o.o.o.o.", "oWoWoWoWoWo", ".o.o.o.o.o."], 0, 1, 0),
        TrinketDesign::GoldenHalo => art!(["..oYYYYYo..", ".oY.....Yo.", "..oYYYYYo.."], 0, -1, 0),
        TrinketDesign::CloudPajamas => art!(
            [
                ".owwo.owwo.",
                ".owwwwwwwo.",
                "owwbwwwbwwo",
                "owwwwwwwwwo",
                ".ooooooooo.",
            ],
            0,
            0,
            0
        ),
        TrinketDesign::BowTie => art!(
            [
                "oo.......oo",
                "oRRo.o.oRRo",
                "oRrrRRRrrRo",
                "oRRo.o.oRRo",
                "oo.......oo",
            ],
            0,
            1,
            0
        ),
        TrinketDesign::CupcakeHat => art!(
            [
                "....r....",
                "...oyo...",
                "..owwwo..",
                ".owwpwwo.",
                "onNnNnNno",
            ],
            0,
            0,
            0
        ),
        TrinketDesign::RoyalRuff => art!(
            [
                ".o.o.o.o.o.",
                "opwppwppwpo",
                "opwwppwwppo",
                ".opppppppo.",
                "..ooooooo..",
            ],
            0,
            0,
            0
        ),
        TrinketDesign::CometMonocle => art!(
            [
                "...ooooo.",
                "..oWWWYo.",
                "..oW...o.",
                "..oY...o.",
                "...ooooo.",
            ],
            2,
            -1,
            1
        ),
    }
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
    use crate::game::wardrobe::{TrinketSlot, catalog};

    #[test]
    fn every_trinket_has_rectangular_art_with_visible_pixels() {
        for def in catalog() {
            let art = art(def.id);
            assert!(!art.rows.is_empty(), "{} has no art", def.name);
            let width = art.rows[0].chars().count();
            assert!(width >= 5, "{} is too narrow", def.name);
            assert!(width <= 15, "{} is too wide", def.name);
            assert!(art.height() <= 8, "{} is too tall", def.name);
            for row in art.rows {
                assert_eq!(
                    row.chars().count(),
                    width,
                    "{} has a ragged row: {row}",
                    def.name
                );
            }
            let visible = art
                .rows
                .iter()
                .flat_map(|row| row.chars())
                .filter(|ch| *ch != '.')
                .count();
            assert!(visible >= 8, "{} is nearly invisible", def.name);
            let outline = art
                .rows
                .iter()
                .flat_map(|row| row.chars())
                .filter(|ch| *ch == 'o')
                .count();
            if def.slot != TrinketSlot::Outfit || def.id.design() == TrinketDesign::StarryCape {
                assert!(outline > 0, "{} should have readable edging", def.name);
            }
            for ch in art.rows.iter().flat_map(|row| row.chars()) {
                if ch == '.' {
                    continue;
                }
                let colors: Vec<Option<Rgb>> = Finish::ALL
                    .into_iter()
                    .map(|finish| color(ch, finish))
                    .collect();
                assert!(
                    colors.iter().all(Option::is_some),
                    "{} uses unknown {ch}",
                    def.name
                );
            }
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
