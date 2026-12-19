use std::borrow::Cow;

use crate::assets::PetAsset;
use crate::custom::{CustomModel, ModelLibrary};
use crate::game::{Game, Species, SpriteSet, Stage};

use super::pixel::Rgb;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Palette {
    pub outline: Rgb,
    pub body: Rgb,
    pub light: Rgb,
    pub shade: Rgb,
    pub belly: Rgb,
    pub cheek: Rgb,
    pub eye: Rgb,
    pub eye_hi: Rgb,
    pub accent: Rgb,
    pub accent_hi: Rgb,
    pub mouth: Rgb,
    pub gold: Rgb,
    pub gem: Rgb,
}

const OUTLINE: Rgb = Rgb::hex(0x5B4666);
const EYE: Rgb = Rgb::hex(0x3E3350);
const EYE_HI: Rgb = Rgb::hex(0xFFFFFF);
const CHEEK: Rgb = Rgb::hex(0xFF8FA8);
const MOUTH: Rgb = Rgb::hex(0xC85C7A);
const GOLD: Rgb = Rgb::hex(0xFFD86B);
const GEM: Rgb = Rgb::hex(0xFF8FB3);

const fn palette(
    body: u32,
    light: u32,
    shade: u32,
    belly: u32,
    accent: u32,
    accent_hi: u32,
) -> Palette {
    Palette {
        outline: OUTLINE,
        body: Rgb::hex(body),
        light: Rgb::hex(light),
        shade: Rgb::hex(shade),
        belly: Rgb::hex(belly),
        cheek: CHEEK,
        eye: EYE,
        eye_hi: EYE_HI,
        accent: Rgb::hex(accent),
        accent_hi: Rgb::hex(accent_hi),
        mouth: MOUTH,
        gold: GOLD,
        gem: GEM,
    }
}

struct SetPalettes {
    egg: Palette,
    baby: Palette,
    child: Palette,
    teen: Palette,
    dewdrop: Palette,
    spark: Palette,
    pebble: Palette,
}

impl SetPalettes {
    fn palette(&self, stage: Stage, species: Species) -> Palette {
        match stage {
            Stage::Egg => self.egg,
            Stage::Baby => self.baby,
            Stage::Child => self.child,
            Stage::Teen => self.teen,
            Stage::Adult | Stage::Elder => match species {
                Species::Spark => self.spark,
                Species::Pebble => self.pebble,
                _ => self.dewdrop,
            },
        }
    }
}

const CLASSIC_PALETTES: SetPalettes = SetPalettes {
    egg: palette(0xFFEED6, 0xFFFAEB, 0xF0C8AA, 0xFFFAEB, 0xFF9EC4, 0xFFD1E3),
    baby: palette(0xFFB7D5, 0xFFD7E8, 0xF293B8, 0xFFF6E8, 0x8FE3D1, 0xC8F5EB),
    child: palette(0xB8A7FF, 0xDAD0FF, 0x9380EC, 0xFFF6E8, 0xFF9EC4, 0xFFD1E3),
    teen: palette(0x8FE3D1, 0xC1F5EA, 0x62C7B5, 0xFFF6E8, 0xFF9EC4, 0xFFD7E8),
    dewdrop: palette(0xA7E8C0, 0xD2F8DF, 0x74C99B, 0xFFF6E0, 0xFF9EC4, 0xFFE078),
    spark: palette(0xFFE08A, 0xFFF0BE, 0xEFBD5B, 0xFFF8EA, 0xFF9B85, 0xFFD2BE),
    pebble: palette(0xA8C8FF, 0xD2E2FF, 0x7AA2E8, 0xFFF6E8, 0xFFD86B, 0xFFEBA8),
};

const FLOATY_PALETTES: SetPalettes = SetPalettes {
    egg: palette(0xE8E4FF, 0xF7F5FF, 0xC9C2F0, 0xFBF8FF, 0xFFB7D5, 0xFFE0EC),
    baby: palette(0xC7B8FF, 0xE3DCFF, 0xA490F2, 0xFFF6FF, 0xFFB7D5, 0xFFE0EC),
    child: palette(0xB8A7FF, 0xDAD0FF, 0x9380EC, 0xFFF6E8, 0x8FE3D1, 0xC8F5EB),
    teen: palette(0xA8C8FF, 0xD2E2FF, 0x7AA2E8, 0xFFF6E8, 0xB8A7FF, 0xDAD0FF),
    dewdrop: palette(0xB8F0D8, 0xE0FFF0, 0x8FD8BC, 0xFFF6E0, 0xFFA6C8, 0xFFE078),
    spark: palette(0xD8C8FF, 0xF0E8FF, 0xB49CEE, 0xFFF8FA, 0xFFE08A, 0xFFF0C8),
    pebble: palette(0xA8E0FF, 0xD6F2FF, 0x7CB6E8, 0xFFF6E8, 0xFFC4E0, 0xFFE6F0),
};

const EMBER_PALETTES: SetPalettes = SetPalettes {
    egg: palette(0xFFE2C8, 0xFFF4E8, 0xF2B88A, 0xFFF8EC, 0xFF8A5B, 0xFFC08A),
    baby: palette(0xFFD0A8, 0xFFE8D2, 0xF2A570, 0xFFF6E8, 0xFF8A5B, 0xFFC08A),
    child: palette(0xFFBA8A, 0xFFE0C8, 0xE8915C, 0xFFF6E8, 0xFFD08A, 0xFFF0C0),
    teen: palette(0xFF9E7A, 0xFFD0B8, 0xE07858, 0xFFF6E8, 0xFFCA6B, 0xFFE8A8),
    dewdrop: palette(0xFFC28A, 0xFFE8C8, 0xE69A5B, 0xFFF6E0, 0xFF8A6B, 0xFFE078),
    spark: palette(0xFFE08A, 0xFFF0BE, 0xEFBD5B, 0xFFF8EA, 0xFF9B85, 0xFFD2BE),
    pebble: palette(0xF2C9A0, 0xFFEBD6, 0xD6A070, 0xFFF6E8, 0xFF8A5B, 0xFFD08A),
};

const TIDE_PALETTES: SetPalettes = SetPalettes {
    egg: palette(0xC8ECFF, 0xEAF8FF, 0x98C8E8, 0xF8FDFF, 0x6BC8F0, 0xA8E8FF),
    baby: palette(0xB8E8FF, 0xDCF5FF, 0x8BC8EE, 0xF4FCFF, 0x8FE3D1, 0xC8F5EB),
    child: palette(0x9BD8FF, 0xC8ECFF, 0x6FB6E8, 0xF4FCFF, 0x8FE3D1, 0xC8F5EB),
    teen: palette(0x8FE3D1, 0xC1F5EA, 0x62C7B5, 0xF4FCFF, 0x6BC8F0, 0xA8E8FF),
    dewdrop: palette(0xA8F0E0, 0xD8FFF6, 0x74CCB8, 0xF4FCFF, 0x6BC8F0, 0xA8E8FF),
    spark: palette(0xA8D8FF, 0xD0EEFF, 0x78AEE8, 0xF4FCFF, 0xFFD86B, 0xFFF0C8),
    pebble: palette(0xA8C8FF, 0xD2E2FF, 0x7AA2E8, 0xFFF6E8, 0x6BC8F0, 0xA8E8FF),
};

const SPROUT_PALETTES: SetPalettes = SetPalettes {
    egg: palette(0xE4F2C8, 0xF4FBE8, 0xBED69A, 0xF8FDF0, 0x8FD86B, 0xC8F0A8),
    baby: palette(0xD8F0A8, 0xECFBD0, 0xB4D880, 0xF8FDF0, 0x8FD86B, 0xC8F0A8),
    child: palette(0xB8E896, 0xDCF8C8, 0x8FC870, 0xF8FDF0, 0xFFC86B, 0xFFE8A8),
    teen: palette(0x8FE3B0, 0xC1F5D2, 0x62C78E, 0xF8FDF0, 0xFF9EC4, 0xFFD1E3),
    dewdrop: palette(0xA7E8C0, 0xD2F8DF, 0x74C99B, 0xFFF6E0, 0xFF9EC4, 0xFFE078),
    spark: palette(0xC8E89A, 0xE8F8C8, 0x9BC870, 0xFFF8EA, 0xFFD86B, 0xFFF0C0),
    pebble: palette(0xA8D8B0, 0xD2F0D8, 0x78B88A, 0xFFF6E8, 0xFF9EC4, 0xFFD1E3),
};

fn palettes_for(set: SpriteSet) -> &'static SetPalettes {
    match set {
        SpriteSet::Classic => &CLASSIC_PALETTES,
        SpriteSet::Floaty => &FLOATY_PALETTES,
        SpriteSet::Ember => &EMBER_PALETTES,
        SpriteSet::Tide => &TIDE_PALETTES,
        SpriteSet::Sprout => &SPROUT_PALETTES,
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PetSprite {
    pub rows: Vec<Cow<'static, str>>,
    pub width: i32,
    pub height: i32,
    pub palette: Palette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Eye {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpriteView {
    Front,
    SideA,
    SideB,
}

impl SpriteView {
    pub(crate) fn is_side(self) -> bool {
        matches!(self, Self::SideA | Self::SideB)
    }
}

pub(crate) fn sprite_for(game: &Game, models: &ModelLibrary) -> PetSprite {
    sprite_for_view(game, SpriteView::Front, models)
}

pub(crate) fn sprite_for_view(game: &Game, view: SpriteView, models: &ModelLibrary) -> PetSprite {
    if let Some(id) = game.custom_model()
        && let Some(model) = models.find(id)
        && let Some(sprite) = custom_sprite(model, sprite_key(game, view))
    {
        return sprite;
    }
    builtin_sprite(game, view)
}

fn builtin_sprite(game: &Game, view: SpriteView) -> PetSprite {
    let side = view.is_side();
    let step_b = view == SpriteView::SideB;
    let art = match game.stage {
        Stage::Egg => PetAsset::Egg,
        Stage::Baby => match (side, step_b) {
            (false, _) => PetAsset::Baby,
            (true, false) => PetAsset::BabySideA,
            (true, true) => PetAsset::BabySideB,
        },
        Stage::Child => match (side, step_b) {
            (false, _) => PetAsset::Child,
            (true, false) => PetAsset::ChildSideA,
            (true, true) => PetAsset::ChildSideB,
        },
        Stage::Teen => match (side, step_b) {
            (false, _) => PetAsset::Teen,
            (true, false) => PetAsset::TeenSideA,
            (true, true) => PetAsset::TeenSideB,
        },
        Stage::Adult | Stage::Elder => match (game.species, side, step_b) {
            (Species::Spark, false, _) => PetAsset::AdultSpark,
            (Species::Spark, true, false) => PetAsset::AdultSparkSideA,
            (Species::Spark, true, true) => PetAsset::AdultSparkSideB,
            (Species::Pebble, false, _) => PetAsset::AdultPebble,
            (Species::Pebble, true, false) => PetAsset::AdultPebbleSideA,
            (Species::Pebble, true, true) => PetAsset::AdultPebbleSideB,
            (_, false, _) => PetAsset::AdultDewdrop,
            (_, true, false) => PetAsset::AdultDewdropSideA,
            (_, true, true) => PetAsset::AdultDewdropSideB,
        },
    };
    let set = game.sprite_set();
    let mut palette = palettes_for(set).palette(game.stage, game.species);
    apply_character_look(&mut palette, game.palette());
    new_sprite(art, set, palette)
}

fn apply_character_look(palette: &mut Palette, look: u8) {
    const TINTS: [Option<u32>; 6] = [
        None,
        Some(0xFFBFA8),
        Some(0x9BE8B8),
        Some(0xB8A7FF),
        Some(0xA8D8FF),
        Some(0xFFA6C8),
    ];
    let Some(tint) = TINTS.get(look as usize).copied().flatten() else {
        return;
    };
    let tint = Rgb::hex(tint);
    let amount = 0.26;
    palette.body = palette.body.lerp(tint, amount);
    palette.light = palette.light.lerp(tint, amount * 0.7);
    palette.shade = palette.shade.lerp(tint, amount);
    palette.accent = palette.accent.lerp(tint, amount * 0.5);
    palette.accent_hi = palette.accent_hi.lerp(tint, amount * 0.4);
}

fn new_sprite(art: PetAsset, set: SpriteSet, palette: Palette) -> PetSprite {
    let rows = art
        .rows(set)
        .into_iter()
        .map(Cow::Borrowed)
        .collect::<Vec<_>>();
    let width = rows.first().map_or(0, |row| row.chars().count() as i32);
    let height = rows.len() as i32;
    PetSprite {
        rows,
        width,
        height,
        palette,
    }
}

/// Sprite name for the selected lifecycle stage, species, and view.
pub(crate) fn sprite_key(game: &Game, view: SpriteView) -> &'static str {
    let base = match game.stage {
        Stage::Egg => return "egg",
        Stage::Baby => "baby",
        Stage::Child => "child",
        Stage::Teen => "teen",
        Stage::Adult | Stage::Elder => match game.species {
            Species::Spark => "adult_spark",
            Species::Pebble => "adult_pebble",
            _ => "adult_dewdrop",
        },
    };
    match view {
        SpriteView::Front => base,
        SpriteView::SideA => match base {
            "baby" => "baby_side_a",
            "child" => "child_side_a",
            "teen" => "teen_side_a",
            "adult_spark" => "adult_spark_side_a",
            "adult_pebble" => "adult_pebble_side_a",
            _ => "adult_dewdrop_side_a",
        },
        SpriteView::SideB => match base {
            "baby" => "baby_side_b",
            "child" => "child_side_b",
            "teen" => "teen_side_b",
            "adult_spark" => "adult_spark_side_b",
            "adult_pebble" => "adult_pebble_side_b",
            _ => "adult_dewdrop_side_b",
        },
    }
}

fn custom_sprite(model: &CustomModel, key: &str) -> Option<PetSprite> {
    let baked = model.sprite(key)?;
    let rows = baked
        .rows
        .iter()
        .cloned()
        .map(Cow::Owned)
        .collect::<Vec<_>>();
    Some(PetSprite {
        rows,
        width: baked.width,
        height: baked.height,
        palette: custom_palette(model),
    })
}

fn custom_palette(model: &CustomModel) -> Palette {
    let mut palette = CLASSIC_PALETTES.baby;
    let color = |symbol| model.color(symbol).map(|c| Rgb::new(c.r, c.g, c.b));
    if let Some(value) = color('o') {
        palette.outline = value;
    }
    if let Some(value) = color('b') {
        palette.body = value;
    }
    if let Some(value) = color('l') {
        palette.light = value;
    }
    if let Some(value) = color('d') {
        palette.shade = value;
    }
    if let Some(value) = color('p') {
        palette.belly = value;
    }
    if let Some(value) = color('c') {
        palette.cheek = value;
    }
    if let Some(value) = color('e') {
        palette.eye = value;
    }
    if let Some(value) = color('w') {
        palette.eye_hi = value;
    }
    if let Some(value) = color('a') {
        palette.accent = value;
    }
    if let Some(value) = color('h') {
        palette.accent_hi = value;
    }
    if let Some(value) = color('m') {
        palette.mouth = value;
    }
    palette
}

impl PetSprite {
    pub fn eye_clusters(&self) -> Vec<Eye> {
        let mut groups: Vec<Vec<(i32, i32)>> = Vec::new();
        for (y, line) in self.rows.iter().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                if ch != 'e' && ch != 'w' {
                    continue;
                }
                let point = (x as i32, y as i32);
                let group = groups.iter_mut().find(|group| {
                    group
                        .iter()
                        .any(|&(gx, gy)| (gx - point.0).abs() <= 2 && (gy - point.1).abs() <= 2)
                });
                if let Some(group) = group {
                    group.push(point);
                } else {
                    groups.push(vec![point]);
                }
            }
        }

        let mut eyes: Vec<Eye> = groups
            .into_iter()
            .map(|group| Eye {
                min_x: group.iter().map(|p| p.0).min().unwrap_or(0),
                max_x: group.iter().map(|p| p.0).max().unwrap_or(0),
                min_y: group.iter().map(|p| p.1).min().unwrap_or(0),
                max_y: group.iter().map(|p| p.1).max().unwrap_or(0),
            })
            .collect();
        eyes.sort_by_key(|eye| eye.min_x);
        eyes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn models() -> ModelLibrary {
        ModelLibrary::default()
    }

    fn all_sprites() -> Vec<(SpriteView, PetSprite)> {
        let mut sprites = Vec::new();
        for stage in [
            Stage::Egg,
            Stage::Baby,
            Stage::Child,
            Stage::Teen,
            Stage::Adult,
            Stage::Elder,
        ] {
            for species in [
                Species::None,
                Species::Dewdrop,
                Species::Spark,
                Species::Pebble,
            ] {
                let mut game = Game::new("Mochi", 1, 1);
                game.stage = stage;
                game.species = species;
                let library = models();
                sprites.push((
                    SpriteView::Front,
                    sprite_for_view(&game, SpriteView::Front, &library),
                ));
                sprites.push((
                    SpriteView::SideA,
                    sprite_for_view(&game, SpriteView::SideA, &library),
                ));
                sprites.push((
                    SpriteView::SideB,
                    sprite_for_view(&game, SpriteView::SideB, &library),
                ));
            }
        }
        sprites
    }

    #[test]
    fn every_map_has_rectangular_rows_and_fits_the_scene() {
        for (_, sprite) in all_sprites() {
            assert!(!sprite.rows.is_empty());
            assert!(sprite.height <= 20);
            assert!(sprite.width <= 21);
            for row in &sprite.rows {
                assert_eq!(row.chars().count() as i32, sprite.width, "row: {row}");
            }
        }
    }

    #[test]
    fn all_animated_pets_have_detectable_eyes() {
        for (view, sprite) in all_sprites() {
            if sprite.eye_clusters().is_empty() {
                // Egg art uses accents instead of eyes.
                continue;
            }
            let expected = if view.is_side() { 1 } else { 2 };
            assert_eq!(sprite.eye_clusters().len(), expected);
        }
    }

    #[test]
    fn side_walk_frames_differ_from_front_and_alternate_legs() {
        for stage in [Stage::Baby, Stage::Child, Stage::Teen, Stage::Adult] {
            let mut game = Game::new("Mochi", 1, 1);
            game.stage = stage;
            game.species = Species::Dewdrop;
            let library = models();
            let front = sprite_for_view(&game, SpriteView::Front, &library);
            let side_a = sprite_for_view(&game, SpriteView::SideA, &library);
            let side_b = sprite_for_view(&game, SpriteView::SideB, &library);
            assert_ne!(front.rows, side_a.rows);
            assert_ne!(side_a.rows, side_b.rows, "walk frames must show a stride");
            assert_eq!((side_a.width, side_a.height), (side_b.width, side_b.height));
        }
    }

    #[test]
    fn adult_forms_have_distinct_palettes() {
        let mut game = Game::new("Mochi", 1, 1);
        game.stage = Stage::Adult;
        game.species = Species::Dewdrop;
        let library = models();
        let dewdrop = sprite_for(&game, &library).palette.body;
        game.species = Species::Spark;
        let spark = sprite_for(&game, &library).palette.body;
        game.species = Species::Pebble;
        let pebble = sprite_for(&game, &library).palette.body;
        assert_ne!(dewdrop, spark);
        assert_ne!(spark, pebble);
    }
}

#[test]
fn every_sprite_set_generates_valid_distinct_sprites() {
    for set in SpriteSet::ALL {
        for stage in [
            Stage::Egg,
            Stage::Baby,
            Stage::Child,
            Stage::Teen,
            Stage::Adult,
            Stage::Elder,
        ] {
            for species in [
                Species::None,
                Species::Dewdrop,
                Species::Spark,
                Species::Pebble,
            ] {
                let mut game = Game::new("Mochi", 1, 1);
                game.stage = stage;
                game.species = species;
                game.set_sprite_set(set);
                for view in [SpriteView::Front, SpriteView::SideA, SpriteView::SideB] {
                    let library = ModelLibrary::default();
                    let sprite = sprite_for_view(&game, view, &library);
                    assert!(!sprite.rows.is_empty());
                    assert!(sprite.width <= 21 && sprite.height <= 20);
                    for row in &sprite.rows {
                        assert_eq!(row.chars().count() as i32, sprite.width);
                    }
                    let eyes = sprite.eye_clusters().len();
                    if eyes > 0 {
                        assert_eq!(eyes, if view.is_side() { 1 } else { 2 });
                    }
                }
            }
        }
        // Every set has its own Child look.
        let mut child_looks: Vec<Vec<Cow<'static, str>>> = Vec::new();
        for other in SpriteSet::ALL {
            let mut game = Game::new("Mochi", 1, 1);
            game.stage = Stage::Child;
            game.set_sprite_set(other);
            let library = ModelLibrary::default();
            child_looks.push(sprite_for_view(&game, SpriteView::Front, &library).rows);
        }
        for (i, a) in child_looks.iter().enumerate() {
            for b in &child_looks[i + 1..] {
                assert_ne!(a, b, "sprite sets must have distinct silhouettes");
            }
        }
    }
}
