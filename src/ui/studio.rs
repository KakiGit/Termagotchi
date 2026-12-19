//! Interactive 3D companion studio rendered through the shell game engine.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::custom::{ModelLibrary, RawTriangle};
use crate::game::{Game, Species, SpriteSet, Stage};
use termforge::{EngineGraphics, Mesh, Rgb as EngineRgb, Vec3, Vertex};

use super::pixel::Rgb as PixelRgb;
use super::sprites::{Palette, SpriteView, sprite_for, sprite_key};
use super::{BAR_BG, BAR_BG_ALT, BAR_GOLD, BAR_INK, BAR_MUTED, Canvas, DARK_BG};

const STUDIO_DAY_BG: EngineRgb = EngineRgb::hex(0x352A5C);
const STUDIO_NIGHT_BG: EngineRgb = EngineRgb::hex(0x120F2B);
const PEDESTAL_LOW: EngineRgb = EngineRgb::hex(0x2A2148);
const PEDESTAL_TOP: EngineRgb = EngineRgb::hex(0x4A3A78);
const PEDESTAL_RIM: EngineRgb = EngineRgb::hex(0xFFD86B);

pub(crate) fn draw_studio(
    canvas: &mut Canvas,
    app: &crate::app::App,
    _color: bool,
    graphics: &mut EngineGraphics,
) {
    let width = canvas.width();
    let height = canvas.height();
    canvas.fill_rect(0, 0, width, height, ' ', BAR_INK, DARK_BG);
    let view_height = (height - 2).max(1);
    let background = STUDIO_DAY_BG.lerp(STUDIO_NIGHT_BG, app.night as f32);
    let mesh = companion_mesh(app.game(), app.anim_time, &app.models);

    graphics.render_3d(width, view_height, &mesh, &app.studio.camera, background);
    let backend_label = graphics.backend().short_label();
    graphics.blit_scene_image(canvas, 0, 1);

    draw_header(canvas, app, width, &backend_label);
    draw_hint(canvas, width, height);
}

fn draw_header(canvas: &mut Canvas, app: &crate::app::App, width: i32, backend: &str) {
    canvas.fill_rect(0, 0, width, 1, ' ', BAR_GOLD, BAR_BG);
    canvas.text_on(1, 0, "✦ TERMAGOTCHI · 3D STUDIO", BAR_GOLD, BAR_BG, true);
    let badge = if width >= 84 {
        format!("{} · {}", app.game.name, backend)
    } else {
        backend.to_string()
    };
    let max_chars = (width - 28).max(8) as usize;
    let badge = clipped(&badge, max_chars);
    let x = (width - 1 - badge.chars().count() as i32).max(2);
    canvas.text_on(x, 0, &badge, BAR_MUTED, BAR_BG, false);
}

fn draw_hint(canvas: &mut Canvas, width: i32, height: i32) {
    let y = height - 1;
    canvas.fill_rect(0, y, width, 1, ' ', BAR_MUTED, BAR_BG_ALT);
    let hint = if width >= 76 {
        "[Mouse drag] Rotate  [Wheel] Zoom  [R] Reset  [Arrows] Orbit  [V] Back"
    } else {
        "Drag rotate · Wheel zoom · R reset · V back"
    };
    canvas.center_on(0, width, y, hint, BAR_INK, BAR_BG_ALT, false);
}

fn clipped(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    if max_chars <= 3 {
        return text.chars().take(max_chars).collect();
    }
    let mut out: String = text.chars().take(max_chars - 3).collect();
    out.push_str("...");
    out
}

#[derive(Clone, Copy)]
struct PetColors {
    outline: EngineRgb,
    body: EngineRgb,
    light: EngineRgb,
    shade: EngineRgb,
    belly: EngineRgb,
    cheek: EngineRgb,
    eye: EngineRgb,
    eye_hi: EngineRgb,
    accent: EngineRgb,
    accent_hi: EngineRgb,
    mouth: EngineRgb,
}

impl PetColors {
    fn from_palette(palette: &Palette) -> Self {
        Self {
            outline: convert(palette.outline),
            body: convert(palette.body),
            light: convert(palette.light),
            shade: convert(palette.shade),
            belly: convert(palette.belly),
            cheek: convert(palette.cheek),
            eye: convert(palette.eye),
            eye_hi: convert(palette.eye_hi),
            accent: convert(palette.accent),
            accent_hi: convert(palette.accent_hi),
            mouth: convert(palette.mouth),
        }
    }

    fn for_class(self, class: char) -> EngineRgb {
        match class {
            'o' => self.outline,
            'b' => self.body,
            'l' => self.light,
            'd' => self.shade,
            'p' => self.belly,
            'c' => self.cheek,
            'e' => self.eye,
            'w' => self.eye_hi,
            'a' => self.accent,
            'h' => self.accent_hi,
            'm' => self.mouth,
            _ => self.body,
        }
    }
}

fn convert(color: PixelRgb) -> EngineRgb {
    EngineRgb::new(color.r, color.g, color.b)
}

static STUDIO_TMESH: &str = include_str!("../../assets/models/termagotchi.tmesh");

fn studio_models() -> &'static HashMap<String, Vec<RawTriangle>> {
    static MODELS: OnceLock<HashMap<String, Vec<RawTriangle>>> = OnceLock::new();
    MODELS.get_or_init(|| parse_studio_tmesh(STUDIO_TMESH))
}

fn parse_studio_tmesh(text: &str) -> HashMap<String, Vec<RawTriangle>> {
    let mut models = HashMap::new();
    let mut current: Option<(String, Vec<RawTriangle>)> = None;
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("sprite") => {
                let name = parts.next().map(str::to_string);
                let view = parts.next();
                current = match (name, view) {
                    (Some(name), Some("front")) => Some((name, Vec::new())),
                    _ => None,
                };
            }
            Some("tri") => {
                let Some((_, tris)) = current.as_mut() else {
                    continue;
                };
                let Some(class) = parts.next().and_then(|token| token.chars().next()) else {
                    continue;
                };
                let mut values = [0.0_f32; 9];
                let mut complete = true;
                for value in &mut values {
                    match parts.next().and_then(|token| token.parse::<f32>().ok()) {
                        Some(parsed) => *value = parsed,
                        None => {
                            complete = false;
                            break;
                        }
                    }
                }
                if complete {
                    tris.push(RawTriangle {
                        class,
                        points: [
                            Vec3::new(values[0], values[1], values[2]),
                            Vec3::new(values[3], values[4], values[5]),
                            Vec3::new(values[6], values[7], values[8]),
                        ],
                    });
                }
            }
            Some("endsprite") => {
                if let Some((name, tris)) = current.take() {
                    models.insert(name, tris);
                }
            }
            _ => {}
        }
    }
    models
}

fn model_name(game: &Game) -> String {
    if game.stage == Stage::Egg {
        return "egg".to_string();
    }
    let prefix = match game.sprite_set() {
        SpriteSet::Classic => "",
        SpriteSet::Floaty => "floaty_",
        SpriteSet::Ember => "ember_",
        SpriteSet::Tide => "tide_",
        SpriteSet::Sprout => "sprout_",
    };
    let base = match game.stage {
        Stage::Egg => "egg",
        Stage::Baby => "baby",
        Stage::Child => "child",
        Stage::Teen => "teen",
        Stage::Adult | Stage::Elder => match game.species {
            Species::Spark => "adult_spark",
            Species::Pebble => "adult_pebble",
            _ => "adult_dewdrop",
        },
    };
    format!("{prefix}{base}")
}

pub(crate) fn companion_mesh(game: &Game, time: f64, models: &ModelLibrary) -> Mesh {
    let sprite = sprite_for(game, models);
    let colors = PetColors::from_palette(&sprite.palette);
    let mut mesh = pedestal_mesh();
    let lift = if game.stage != Stage::Egg && game.sprite_set().floats() {
        0.10 + (time * 2.0).sin() as f32 * 0.035
    } else {
        0.045 + (time * 2.1).sin() as f32 * 0.025
    };
    let key = sprite_key(game, SpriteView::Front);
    let triangles = match game.custom_model().and_then(|id| models.find(id)) {
        Some(model) => model.triangles(key),
        None => studio_models().get(&model_name(game)).map(Vec::as_slice),
    };
    if let Some(triangles) = triangles {
        append_triangles(&mut mesh, triangles, colors, lift);
    }
    mesh
}

fn pedestal_mesh() -> Mesh {
    let mut mesh = Mesh::new();
    mesh.merge(&Mesh::cylinder(
        Vec3::new(0.0, -0.14, 0.0),
        1.18,
        0.18,
        PEDESTAL_LOW,
        40,
    ));
    mesh.merge(&Mesh::cylinder(
        Vec3::new(0.0, -0.02, 0.0),
        1.05,
        0.08,
        PEDESTAL_TOP,
        40,
    ));
    mesh.merge(&Mesh::cylinder(
        Vec3::new(0.0, 0.015, 0.0),
        1.09,
        0.025,
        PEDESTAL_RIM,
        40,
    ));
    mesh
}

fn append_triangles(mesh: &mut Mesh, triangles: &[RawTriangle], colors: PetColors, lift: f32) {
    for triangle in triangles {
        let [a, b, c] = triangle.points;
        let normal = (b - a).cross(c - a).normalize();
        if normal.length() < 1e-4 {
            continue;
        }
        let color = colors.for_class(triangle.class);
        let base = mesh.vertices.len() as u32;
        for point in [a, b, c] {
            let shifted = Vec3::new(point.x, point.y + lift, point.z);
            mesh.vertices.push(Vertex::new(shifted, normal, color));
        }
        mesh.indices.extend([base, base + 1, base + 2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, SpriteSet};

    #[test]
    fn tmesh_contains_front_models_for_every_family_and_stage() {
        let models = studio_models();
        for family in ["", "floaty_", "ember_", "tide_", "sprout_"] {
            for base in [
                "baby",
                "child",
                "teen",
                "adult_dewdrop",
                "adult_spark",
                "adult_pebble",
            ] {
                let name = format!("{family}{base}");
                assert!(models.contains_key(&name), "missing studio model {name}");
            }
        }
        assert!(models.contains_key("egg"));
    }

    #[test]
    fn studio_mesh_builds_from_tmesh_for_every_family_stage_and_species() {
        for set in SpriteSet::ALL {
            let mut game = Game::new("Mochi", 1, 9);
            game.set_sprite_set(set);
            let library = ModelLibrary::default();
            for (stage, species) in [
                (Stage::Egg, Species::None),
                (Stage::Baby, Species::None),
                (Stage::Child, Species::None),
                (Stage::Teen, Species::None),
                (Stage::Adult, Species::Spark),
                (Stage::Adult, Species::Dewdrop),
                (Stage::Adult, Species::Pebble),
                (Stage::Elder, Species::Spark),
            ] {
                game.stage = stage;
                game.species = species;
                let mesh = companion_mesh(&game, 0.0, &library);
                assert!(
                    !mesh.is_empty(),
                    "missing mesh for {set:?} {stage:?} {species:?}"
                );
                assert!(mesh.triangle_count() > 100);
            }
        }
    }

    #[test]
    fn different_families_have_different_studio_geometry() {
        let mut game = Game::new("Mochi", 1, 9);
        game.stage = Stage::Child;
        let mut shapes = Vec::new();
        let library = ModelLibrary::default();
        for set in SpriteSet::ALL {
            game.set_sprite_set(set);
            let mesh = companion_mesh(&game, 0.0, &library);
            shapes.push(
                mesh.vertices
                    .iter()
                    .map(|vertex| vertex.position)
                    .collect::<Vec<_>>(),
            );
        }
        for (index, shape) in shapes.iter().enumerate() {
            for other in &shapes[index + 1..] {
                assert_ne!(shape, other);
            }
        }
    }
}
