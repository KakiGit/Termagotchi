//! Community character packs stored as `.tmesh` files beside the save.
//!
//! A custom model must provide every lifecycle sprite the game can display.
//! Files are parsed and baked in memory with Termforge's software renderer, so
//! installing a model never requires rebuilding the game.

use std::collections::{HashMap, HashSet};
use std::f32::consts::FRAC_PI_2;
use std::fs;
use std::path::Path;

use termforge::{Camera, Framebuffer, Mesh, PixelMode, Rgb, Vec3, Vertex, Viewport};

const GRID: (i32, i32, i32) = (21, 20, 3);
const BACKGROUND: Rgb = Rgb::new(255, 0, 255);
const MAX_MODEL_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TRIANGLES: usize = 300_000;
const MAX_SPRITES: usize = 64;
const ALLOWED_CLASSES: &str = "obldpcewahm";

/// Every sprite a full lifecycle model must contain, with its Tmesh view.
const REQUIRED_SPRITES: [(&str, &str); 19] = [
    ("egg", "front"),
    ("baby", "front"),
    ("baby_side_a", "side"),
    ("baby_side_b", "side"),
    ("child", "front"),
    ("child_side_a", "side"),
    ("child_side_b", "side"),
    ("teen", "front"),
    ("teen_side_a", "side"),
    ("teen_side_b", "side"),
    ("adult_dewdrop", "front"),
    ("adult_dewdrop_side_a", "side"),
    ("adult_dewdrop_side_b", "side"),
    ("adult_spark", "front"),
    ("adult_spark_side_a", "side"),
    ("adult_spark_side_b", "side"),
    ("adult_pebble", "front"),
    ("adult_pebble_side_a", "side"),
    ("adult_pebble_side_b", "side"),
];

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RawTriangle {
    pub class: char,
    pub points: [Vec3; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PaletteClass {
    symbol: char,
    color: Rgb,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BakedSprite {
    pub rows: Vec<String>,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct CustomModel {
    id: String,
    display_name: String,
    classes: Vec<PaletteClass>,
    sprites: HashMap<String, BakedSprite>,
    meshes: HashMap<String, Vec<RawTriangle>>,
}

impl CustomModel {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn color(&self, symbol: char) -> Option<Rgb> {
        self.classes
            .iter()
            .find(|class| class.symbol == symbol)
            .map(|class| class.color)
    }

    pub fn sprite(&self, name: &str) -> Option<&BakedSprite> {
        self.sprites.get(name)
    }

    pub fn triangles(&self, name: &str) -> Option<&[RawTriangle]> {
        self.meshes.get(name).map(Vec::as_slice)
    }
}

/// Valid custom models found next to the save, plus a notice for skipped files.
#[derive(Debug, Default)]
pub(crate) struct ModelLibrary {
    models: Vec<CustomModel>,
    notice: Option<String>,
}

impl ModelLibrary {
    pub fn load(models_dir: &Path) -> Self {
        let entries = match fs::read_dir(models_dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(error) => {
                return Self {
                    models: Vec::new(),
                    notice: Some(format!("Could not read models folder: {error}")),
                };
            }
        };
        let mut paths = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_file()
                    && path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("tmesh"))
            })
            .collect::<Vec<_>>();
        paths.sort();

        let mut library = Self::default();
        for path in paths {
            let Some(file_name) = path.file_name() else {
                continue;
            };
            let id = file_name.to_string_lossy().into_owned();
            let display_name = model_name(&path, &id);
            match load_model(&id, &display_name, &path) {
                Ok(model) => library.models.push(model),
                Err(error) => {
                    let message = format!("Skipped custom model {id}: {error}");
                    library.notice = Some(match library.notice.take() {
                        Some(previous) => format!("{previous}; {message}"),
                        None => message,
                    });
                }
            }
        }
        library
    }

    pub fn models(&self) -> &[CustomModel] {
        &self.models
    }

    pub fn find(&self, id: &str) -> Option<&CustomModel> {
        self.models.iter().find(|model| model.id == id)
    }

    /// First skipped-file notice, suitable for a one-line UI hint.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }
}

fn model_name(path: &Path, fallback: &str) -> String {
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let cleaned = stem
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect::<String>();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        fallback.to_string()
    } else {
        cleaned.to_string()
    }
}

fn load_model(id: &str, display_name: &str, path: &Path) -> Result<CustomModel, String> {
    let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
    if metadata.len() > MAX_MODEL_BYTES {
        return Err(format!(
            "file is too large (limit {} MiB)",
            MAX_MODEL_BYTES / (1024 * 1024)
        ));
    }
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let source = parse(&text)?;
    bake(id, display_name, &source)
}

struct Source {
    grid: (i32, i32, i32),
    background: Rgb,
    classes: Vec<PaletteClass>,
    sprites: Vec<SpriteSource>,
}

struct SpriteSource {
    name: String,
    view: String,
    target_y: f32,
    frame_height: f32,
    triangles: Vec<RawTriangle>,
}

fn parse(text: &str) -> Result<Source, String> {
    let mut source = Source {
        grid: GRID,
        background: BACKGROUND,
        classes: Vec::new(),
        sprites: Vec::new(),
    };
    let mut current: Option<SpriteSource> = None;
    let mut triangle_count = 0usize;

    for (line_no, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts = line.split_whitespace().collect::<Vec<_>>();
        let error = |message: &str| format!("line {}: {message}", line_no + 1);
        match parts[0] {
            "grid" if parts.len() == 4 => {
                source.grid = (
                    integer(parts[1], &error)?,
                    integer(parts[2], &error)?,
                    integer(parts[3], &error)?,
                );
            }
            "bg" if parts.len() == 4 => {
                source.background = parse_rgb(&parts[1..], &error)?;
            }
            "class" if parts.len() == 5 => {
                let symbol = one_char(parts[1], &error)?;
                if !ALLOWED_CLASSES.contains(symbol) {
                    return Err(error(&format!("unsupported palette class '{symbol}'")));
                }
                if source.classes.iter().any(|class| class.symbol == symbol) {
                    return Err(error(&format!("duplicate palette class '{symbol}'")));
                }
                source.classes.push(PaletteClass {
                    symbol,
                    color: parse_rgb(&parts[2..], &error)?,
                });
            }
            "sprite" if parts.len() == 5 => {
                if current.is_some() {
                    return Err(error("nested sprite block"));
                }
                if source.sprites.len() >= MAX_SPRITES {
                    return Err(error("too many sprites"));
                }
                let name = parts[1];
                let valid_name = !name.is_empty()
                    && name
                        .chars()
                        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_');
                if !valid_name {
                    return Err(error(
                        "sprite names must use lowercase letters, digits, or '_'",
                    ));
                }
                if source.sprites.iter().any(|sprite| sprite.name == name) {
                    return Err(error(&format!("duplicate sprite '{name}'")));
                }
                let view = parts[2];
                if !matches!(view, "front" | "side") {
                    return Err(error("sprite view must be 'front' or 'side'"));
                }
                let target_y = float(parts[3], &error)?;
                let frame_height = float(parts[4], &error)?;
                if !target_y.is_finite() || !frame_height.is_finite() || frame_height <= 0.0 {
                    return Err(error("invalid sprite framing"));
                }
                current = Some(SpriteSource {
                    name: name.to_string(),
                    view: view.to_string(),
                    target_y,
                    frame_height,
                    triangles: Vec::new(),
                });
            }
            "tri" if parts.len() == 11 => {
                let sprite = current
                    .as_mut()
                    .ok_or_else(|| error("tri outside sprite"))?;
                triangle_count += 1;
                if triangle_count > MAX_TRIANGLES {
                    return Err(error("too many triangles"));
                }
                sprite.triangles.push(parse_triangle(&parts[1..], &error)?);
            }
            "endsprite" if parts.len() == 1 => {
                let sprite = current
                    .take()
                    .ok_or_else(|| error("endsprite without sprite"))?;
                source.sprites.push(sprite);
            }
            directive => {
                return Err(error(&format!(
                    "unknown or malformed directive '{directive}'"
                )));
            }
        }
    }
    if current.is_some() {
        return Err("unterminated sprite block".to_string());
    }
    validate(&source)?;
    Ok(source)
}

fn validate(source: &Source) -> Result<(), String> {
    if source.grid != GRID {
        return Err(format!("grid must be {} {} {}", GRID.0, GRID.1, GRID.2));
    }
    if source.classes.is_empty() {
        return Err("model declares no palette classes".to_string());
    }
    let declared = source
        .classes
        .iter()
        .map(|class| class.symbol)
        .collect::<HashSet<_>>();
    for sprite in &source.sprites {
        for triangle in &sprite.triangles {
            if !declared.contains(&triangle.class) {
                return Err(format!(
                    "sprite {} uses undeclared class '{}'",
                    sprite.name, triangle.class
                ));
            }
        }
    }
    for (name, view) in REQUIRED_SPRITES {
        let sprite = source
            .sprites
            .iter()
            .find(|sprite| sprite.name == name)
            .ok_or_else(|| format!("missing required sprite '{name}'"))?;
        if sprite.view != view {
            return Err(format!(
                "sprite '{name}' must use view '{view}', not '{}'",
                sprite.view
            ));
        }
        if sprite.triangles.is_empty() {
            return Err(format!("sprite '{name}' has no geometry"));
        }
    }
    Ok(())
}

fn bake(id: &str, display_name: &str, source: &Source) -> Result<CustomModel, String> {
    let colors = source
        .classes
        .iter()
        .map(|class| (class.symbol, class.color))
        .collect::<HashMap<_, _>>();
    let mut sprites = HashMap::new();
    let mut meshes = HashMap::new();
    for (name, _) in REQUIRED_SPRITES {
        let sprite = source
            .sprites
            .iter()
            .find(|sprite| sprite.name == name)
            .ok_or_else(|| format!("missing required sprite '{name}'"))?;
        let baked = render_sprite(source, sprite, &colors)
            .map_err(|error| format!("sprite '{name}': {error}"))?;
        if baked.rows.is_empty() || baked.width <= 0 || baked.height <= 0 {
            return Err(format!("sprite '{name}' rendered empty"));
        }
        let unknown = baked.rows.iter().flat_map(|row| row.chars()).find(|ch| {
            *ch != 'o' && *ch != '.' && !source.classes.iter().any(|class| class.symbol == *ch)
        });
        if let Some(symbol) = unknown {
            return Err(format!("sprite '{name}' produced unknown class '{symbol}'"));
        }
        sprites.insert(name.to_string(), baked);
        meshes.insert(name.to_string(), sprite.triangles.clone());
    }
    Ok(CustomModel {
        id: id.to_string(),
        display_name: display_name.to_string(),
        classes: source.classes.clone(),
        sprites,
        meshes,
    })
}

fn render_sprite(
    source: &Source,
    sprite: &SpriteSource,
    colors: &HashMap<char, Rgb>,
) -> Result<BakedSprite, String> {
    let mut mesh = Mesh::new();
    for triangle in &sprite.triangles {
        let color = *colors
            .get(&triangle.class)
            .ok_or_else(|| format!("unknown class '{}'", triangle.class))?;
        let [a, b, c] = triangle.points;
        let normal = (b - a).cross(c - a).normalize();
        if normal.length() < 1e-4 {
            continue;
        }
        let base = mesh.vertices.len() as u32;
        for point in [a, b, c] {
            mesh.vertices.push(Vertex::new(point, normal, color));
        }
        mesh.indices.extend([base, base + 1, base + 2]);
    }
    if mesh.indices.is_empty() {
        return Err("all triangles are degenerate".to_string());
    }
    let (grid_w, grid_h, supersample) = source.grid;
    let pixel_w = grid_w * supersample;
    let pixel_h = grid_h * supersample;
    let mut viewport = Viewport::new_software(pixel_w, pixel_h / 2, PixelMode::HalfBlock);
    let camera = camera_for(sprite, source.grid);
    viewport.render(&mesh, &camera, source.background);
    Ok(quantize(
        viewport.framebuffer(),
        &source.classes,
        grid_w,
        grid_h,
        source.background,
    ))
}

/// Convert a software-rendered frame to the compact sprite grid used by the
/// game. This mirrors Termforge's sprite pipeline, which is not part of the
/// released engine crate yet.
fn quantize(
    framebuffer: &Framebuffer,
    classes: &[PaletteClass],
    width: i32,
    height: i32,
    background: Rgb,
) -> BakedSprite {
    let src_w = framebuffer.width();
    let src_h = framebuffer.height();
    let pixel_classes = framebuffer
        .pixels()
        .iter()
        .map(|&pixel| {
            if close_to(pixel, background) {
                None
            } else {
                classify_pixel(pixel, classes)
            }
        })
        .collect::<Vec<_>>();
    let mut grid = downsample(&pixel_classes, src_w, src_h, width, height, classes);
    add_outline(&mut grid, width, height);
    let rows = (0..height)
        .map(|y| {
            (0..width)
                .map(|x| grid[(y * width + x) as usize].unwrap_or('.'))
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    trim(rows, width, height)
}

fn close_to(pixel: Rgb, background: Rgb) -> bool {
    pixel.r.abs_diff(background.r) <= 3
        && pixel.g.abs_diff(background.g) <= 3
        && pixel.b.abs_diff(background.b) <= 3
}

fn classify_pixel(pixel: Rgb, classes: &[PaletteClass]) -> Option<char> {
    let rgb = [f32::from(pixel.r), f32::from(pixel.g), f32::from(pixel.b)];
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    if max < 1.0 {
        return None;
    }
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let saturation = (max - min) / max;
    let mut best: Option<(f32, char)> = None;
    for class in classes {
        let proto = [
            f32::from(class.color.r),
            f32::from(class.color.g),
            f32::from(class.color.b),
        ];
        let proto_max = proto[0].max(proto[1]).max(proto[2]).max(1.0);
        let proto_sat = (proto_max - proto[0].min(proto[1]).min(proto[2])) / proto_max;
        let hue_distance = normalized_distance(rgb, max, proto, proto_max);
        let shade = if proto_sat < 0.12 {
            brightness_penalty(max, proto_max)
        } else if saturation < 0.12 {
            1.0
        } else {
            0.0
        };
        let score = hue_distance * 4.0 + shade;
        if best.is_none_or(|(current, _)| score < current) {
            best = Some((score, class.symbol));
        }
    }
    best.map(|(_, symbol)| symbol)
}

fn normalized_distance(rgb: [f32; 3], max: f32, proto: [f32; 3], proto_max: f32) -> f32 {
    let mut distance = 0.0;
    for channel in 0..3 {
        let a = rgb[channel] / max;
        let b = proto[channel] / proto_max;
        distance += (a - b) * (a - b);
    }
    distance
}

fn brightness_penalty(max: f32, proto_max: f32) -> f32 {
    let low = proto_max * 0.35;
    let high = proto_max * 1.32;
    if max < low {
        (low - max) / 255.0
    } else if max > high {
        (max - high) / 255.0
    } else {
        0.0
    }
}

fn downsample(
    pixel_classes: &[Option<char>],
    src_w: i32,
    src_h: i32,
    width: i32,
    height: i32,
    classes: &[PaletteClass],
) -> Vec<Option<char>> {
    let mut grid = vec![None; (width * height) as usize];
    for y in 0..height {
        for x in 0..width {
            let x0 = x * src_w / width;
            let x1 = (((x + 1) * src_w + width - 1) / width)
                .min(src_w)
                .max(x0 + 1);
            let y0 = y * src_h / height;
            let y1 = (((y + 1) * src_h + height - 1) / height)
                .min(src_h)
                .max(y0 + 1);
            let total = (x1 - x0) * (y1 - y0);
            let mut counts = vec![0_i32; classes.len()];
            let mut transparent = 0_i32;
            for sy in y0..y1 {
                for sx in x0..x1 {
                    match pixel_classes[(sy * src_w + sx) as usize] {
                        None => transparent += 1,
                        Some(symbol) => {
                            if let Some(index) =
                                classes.iter().position(|class| class.symbol == symbol)
                            {
                                counts[index] += 1;
                            }
                        }
                    }
                }
            }
            if transparent * 2 > total {
                continue;
            }
            let mut best = None;
            for (index, &count) in counts.iter().enumerate() {
                if count > 0 && best.is_none_or(|(_, best_count)| count > best_count) {
                    best = Some((index, count));
                }
            }
            if let Some((index, _)) = best {
                grid[(y * width + x) as usize] = Some(classes[index].symbol);
            }
        }
    }
    grid
}

fn add_outline(grid: &mut [Option<char>], width: i32, height: i32) {
    let source = grid.to_vec();
    let occupied = |x: i32, y: i32| -> bool {
        if x < 0 || y < 0 || x >= width || y >= height {
            return false;
        }
        source[(y * width + x) as usize].is_some()
    };
    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) as usize;
            if source[index].is_some() {
                continue;
            }
            if occupied(x - 1, y) || occupied(x + 1, y) || occupied(x, y - 1) || occupied(x, y + 1)
            {
                grid[index] = Some('o');
            }
        }
    }
}

fn trim(rows: Vec<String>, width: i32, height: i32) -> BakedSprite {
    let mut min_x = width;
    let mut max_x = -1;
    let mut min_y = height;
    let mut max_y = -1;
    for (y, row) in rows.iter().enumerate() {
        for (x, cell) in row.chars().enumerate() {
            if cell != '.' {
                min_x = min_x.min(x as i32);
                max_x = max_x.max(x as i32);
                min_y = min_y.min(y as i32);
                max_y = max_y.max(y as i32);
            }
        }
    }
    if max_x < min_x || max_y < min_y {
        return BakedSprite {
            rows: Vec::new(),
            width: 0,
            height: 0,
        };
    }
    let trimmed = (min_y..=max_y)
        .map(|y| {
            rows[y as usize]
                .chars()
                .skip(min_x as usize)
                .take((max_x - min_x + 1) as usize)
                .collect()
        })
        .collect();
    BakedSprite {
        rows: trimmed,
        width: max_x - min_x + 1,
        height: max_y - min_y + 1,
    }
}

fn camera_for(sprite: &SpriteSource, grid: (i32, i32, i32)) -> Camera {
    let fov_y = 0.10_f32;
    let distance = sprite.frame_height / (2.0 * (fov_y * 0.5).tan());
    let yaw = if sprite.view == "side" {
        -FRAC_PI_2
    } else {
        0.0
    };
    let (grid_w, grid_h, supersample) = grid;
    let aspect = grid_w as f32 / grid_h as f32;
    let visible_width = sprite.frame_height * aspect;
    let pixel_count = (grid_w * supersample).max(2) as f32;
    let shift = 0.5 * visible_width / (pixel_count - 1.0);
    let target = if yaw == 0.0 {
        Vec3::new(-shift, sprite.target_y, 0.0)
    } else {
        Vec3::new(0.0, sprite.target_y, -shift)
    };
    Camera {
        yaw,
        pitch: 0.0,
        distance,
        target,
        fov_y,
    }
}

fn parse_rgb(parts: &[&str], error: &impl Fn(&str) -> String) -> Result<Rgb, String> {
    let r = integer(parts[0], error)?;
    let g = integer(parts[1], error)?;
    let b = integer(parts[2], error)?;
    Ok(Rgb::new(
        r.clamp(0, 255) as u8,
        g.clamp(0, 255) as u8,
        b.clamp(0, 255) as u8,
    ))
}

fn parse_triangle(parts: &[&str], error: &impl Fn(&str) -> String) -> Result<RawTriangle, String> {
    let class = one_char(parts[0], error)?;
    let mut values = [0.0_f32; 9];
    for (index, value) in values.iter_mut().enumerate() {
        *value = float(parts[index + 1], error)?;
        if !value.is_finite() {
            return Err(error("non-finite coordinate"));
        }
    }
    Ok(RawTriangle {
        class,
        points: [
            Vec3::new(values[0], values[1], values[2]),
            Vec3::new(values[3], values[4], values[5]),
            Vec3::new(values[6], values[7], values[8]),
        ],
    })
}

fn integer(part: &str, error: &impl Fn(&str) -> String) -> Result<i32, String> {
    part.parse()
        .map_err(|_| error(&format!("invalid integer '{part}'")))
}

fn float(part: &str, error: &impl Fn(&str) -> String) -> Result<f32, String> {
    part.parse()
        .map_err(|_| error(&format!("invalid number '{part}'")))
}

fn one_char(part: &str, error: &impl Fn(&str) -> String) -> Result<char, String> {
    let mut chars = part.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) => Ok(ch),
        _ => Err(error(&format!("expected one character, got '{part}'"))),
    }
}

/// Minimal valid lifecycle model for tests outside this module.
#[cfg(test)]
pub(crate) fn sample_model_text(label: &str) -> String {
    let geometry = triangle_block();
    let mut text = format!(
        "# synthetic custom model\n\
         grid 21 20 3\n\
         bg 255 0 255\n\
         class o 40 30 50\n\
         class b 120 200 180\n\
         class e 30 60 90\n\
         class w 240 240 240\n\
         sprite extra_{label} front 1.0 2.0\n{geometry}endsprite\n"
    );
    for (name, view) in REQUIRED_SPRITES {
        text.push_str(&format!(
            "sprite {name} {view} 1.0 2.0\n{geometry}endsprite\n"
        ));
    }
    text
}

/// A small cube visible from every view, with eyes poking out on the front.
#[cfg(test)]
fn triangle_block() -> String {
    let faces = [
        ([-0.5, 0.0, 0.5], [0.5, 0.0, 0.5], [0.5, 1.0, 0.5]),
        ([-0.5, 0.0, -0.5], [0.5, 1.0, -0.5], [0.5, 0.0, -0.5]),
        ([-0.5, 0.0, -0.5], [-0.5, 1.0, -0.5], [-0.5, 1.0, 0.5]),
        ([0.5, 0.0, 0.5], [0.5, 1.0, 0.5], [0.5, 1.0, -0.5]),
        ([-0.5, 1.0, 0.5], [0.5, 1.0, 0.5], [0.5, 1.0, -0.5]),
        ([-0.5, 0.0, -0.5], [0.5, 0.0, -0.5], [0.5, 0.0, 0.5]),
    ];
    let mut out = String::new();
    for (a, b, c) in faces {
        for points in [[a, b, c], [a, c, b]] {
            out.push_str(&format!(
                "tri b {} {} {} {} {} {} {} {} {}\n",
                points[0][0],
                points[0][1],
                points[0][2],
                points[1][0],
                points[1][1],
                points[1][2],
                points[2][0],
                points[2][1],
                points[2][2],
            ));
        }
    }
    for class in ['e', 'w'] {
        out.push_str(&format!(
            "tri {class} -0.2 0.55 0.55 0.2 0.55 0.55 0.0 0.75 0.55\n\
             tri {class} -0.2 0.55 0.55 0.0 0.75 0.55 0.2 0.55 0.55\n"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "termagotchi-custom-test-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(path.join("models")).expect("create temp models");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn block(name: &str, view: &str) -> String {
        format!(
            "sprite {name} {view} 1.0 2.0\n\
             tri b -0.5 0.0 0.0 0.5 0.0 0.0 0.5 1.0 0.0\n\
             tri b -0.5 0.0 0.0 0.5 1.0 0.0 -0.5 1.0 0.0\n\
             endsprite\n"
        )
    }

    fn sample_model() -> String {
        sample_model_text("test")
    }

    fn write_model(dir: &TempDir, file: &str, text: &str) {
        fs::write(dir.0.join("models").join(file), text).expect("write tmesh");
    }

    #[test]
    fn valid_model_bakes_every_required_sprite() {
        let dir = TempDir::new();
        write_model(&dir, "Miku.tmesh", &sample_model());
        let library = ModelLibrary::load(&dir.0.join("models"));
        assert!(library.notice().is_none(), "{:?}", library.notice());
        assert_eq!(library.models().len(), 1);
        let model = &library.models()[0];
        assert_eq!(model.display_name(), "Miku");
        assert_eq!(model.color('b'), Some(Rgb::new(120, 200, 180)));
        for (name, _) in REQUIRED_SPRITES {
            let sprite = model.sprite(name).expect("required sprite");
            assert!(!sprite.rows.is_empty());
            assert!(sprite.width <= 21 && sprite.height <= 20);
            assert!(model.triangles(name).is_some());
        }
    }

    #[test]
    fn missing_required_sprite_is_skipped_with_a_notice() {
        let dir = TempDir::new();
        let mut broken = String::from(
            "# synthetic custom model\ngrid 21 20 3\nbg 255 0 255\nclass o 40 30 50\nclass b 120 200 180\n",
        );
        for (name, view) in REQUIRED_SPRITES {
            if name != "teen_side_b" {
                broken.push_str(&block(name, view));
            }
        }
        write_model(&dir, "Broken.tmesh", &broken);
        let library = ModelLibrary::load(&dir.0.join("models"));
        assert!(library.models().is_empty());
        assert!(
            library
                .notice()
                .is_some_and(|notice| notice.contains("teen_side_b"))
        );
    }

    #[test]
    fn unknown_class_and_wrong_grid_are_rejected() {
        let dir = TempDir::new();
        write_model(
            &dir,
            "BadClass.tmesh",
            &sample_model().replace("class b 120 200 180", "class z 120 200 180"),
        );
        write_model(
            &dir,
            "BadGrid.tmesh",
            &sample_model().replace("grid 21 20 3", "grid 40 40 3"),
        );
        let library = ModelLibrary::load(&dir.0.join("models"));
        assert!(library.models().is_empty());
        let notice = library.notice().expect("notice");
        assert!(notice.contains("BadClass.tmesh"));
        assert!(notice.contains("BadGrid.tmesh"));
    }

    #[test]
    fn missing_models_folder_is_silently_empty() {
        let dir = TempDir::new();
        let library = ModelLibrary::load(&dir.0.join("absent"));
        assert!(library.models().is_empty());
        assert!(library.notice().is_none());
    }
}
