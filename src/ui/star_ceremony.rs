//! The farewell ceremony: the companion stands in the meadow, shines, breaks
//! into light shards that gather into a new star, and sends that star into its
//! constellation.
//!
//! The animation is a pure function of elapsed time. Progress is already saved
//! by the time this draws, so skipping or quitting can never lose a star.

use std::f64::consts::TAU;

use termforge::EngineGraphics;

use crate::app::{App, StarCeremony};

use super::constellations::{
    PixelRect, STAR_WARM, SignHighlight, SignLayout, SignRender, draw_scatter_dust, draw_sign,
    glow_blend, paint_night,
};
use super::pixel::{PixelCanvas, Rgb, hash2};
use super::scene::map_pet_color;
use super::sprites::{PetSprite, sprite_for};
use super::{Canvas, theme};

const STAND_END: f64 = 0.35;
const SHINE_END: f64 = 0.95;
const SHATTER_END: f64 = 1.8;
const FLIGHT_END: f64 = 2.8;
const LAND_END: f64 = 3.4;
const STAR_RING: Rgb = Rgb::hex(0xFFE6AE);
const SHARD_TRAIL_SECS: f64 = 0.028;

const FAR_HILL: Rgb = Rgb::hex(0x283A67);
const NEAR_HILL: Rgb = Rgb::hex(0x224D60);
const MEADOW_TOP: Rgb = Rgb::hex(0x2C655D);
const MEADOW_LOW: Rgb = Rgb::hex(0x173A41);
const GRASS_LIGHT: Rgb = Rgb::hex(0x4F8C78);
const FLOWER_GOLD: Rgb = Rgb::hex(0xF6D487);
const FLOWER_ROSE: Rgb = Rgb::hex(0xE9A0BC);
const SHADOW: Rgb = Rgb::hex(0x0C1C27);

pub(crate) const fn duration(calm: bool) -> f64 {
    if calm { 2.2 } else { 4.0 }
}

fn meadow_horizon(pixel_h: i32) -> i32 {
    ((f64::from(pixel_h) * 0.64).round() as i32).clamp(6, (pixel_h - 4).max(6))
}

fn ground_line(pixel_h: i32, horizon: i32) -> i32 {
    (pixel_h - 2).max(horizon + 2)
}

pub(crate) fn draw(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
    ceremony: &StarCeremony,
) {
    let w = canvas.width();
    let h = canvas.height();
    if w < 24 || h < 9 {
        draw_fallback(canvas, ceremony);
        return;
    }
    let rows = (h - 2).max(4);
    let mode = graphics.mode();
    let mut pixels = PixelCanvas::for_cells(mode, w, rows, Rgb::hex(0x0D1229));
    paint_night(&mut pixels, 1.0);

    let time = ceremony.age;
    let twinkle = if ceremony.calm { 0.0 } else { 1.0 };
    let horizon = meadow_horizon(pixels.height());
    let ground = ground_line(pixels.height(), horizon);
    let sky = PixelRect::new(0, 0, pixels.width(), horizon.max(1));
    draw_scatter_dust(&mut pixels, sky, time, twinkle, 1.0);
    draw_meadow(&mut pixels, horizon);

    let layout = ceremony_layout(&pixels);
    let target_design = layout
        .placement_design(ceremony.placement.sign, ceremony.placement)
        .unwrap_or((0.5, 0.5));
    let target = layout.point(target_design);
    let hscale = pixels.horizontal_scale();
    let sprite = sprite_for(app.game(), &app.models);
    let pet = PetStage::new(&pixels, &sprite, ground);
    let launch = (pet.center_x, (pet.top - 5).min(horizon - 2).max(4));

    if ceremony.calm {
        draw_final_sign(&mut pixels, &layout, ceremony, 0.0, twinkle);
    } else {
        draw_animated(
            &mut pixels,
            &layout,
            ceremony,
            &sprite,
            &pet,
            launch,
            target,
            Some(target_design),
            time,
            hscale,
        );
    }

    let mut surface = Canvas::new(w as u16, rows as u16);
    if color {
        graphics.render_2d(w, rows, &pixels.to_rgba());
        graphics.blit(&mut surface, 0, 0);
    } else {
        pixels.blit_mono(&mut surface, 0, 0);
    }
    super::blit_cells(canvas, &surface, 0, 1);
    draw_chrome(canvas, ceremony, time);
}

fn draw_fallback(canvas: &mut Canvas, ceremony: &StarCeremony) {
    canvas.fill_rect(
        0,
        0,
        canvas.width(),
        canvas.height(),
        ' ',
        theme::CREAM,
        theme::TWILIGHT_DEEP,
    );
    canvas.center_on(
        0,
        canvas.width(),
        canvas.height() / 2,
        &format!("A new star joined {}", ceremony.placement.sign.label()),
        theme::GOLD,
        theme::TWILIGHT_DEEP,
        true,
    );
}

fn ceremony_layout(pixels: &PixelCanvas) -> SignLayout {
    let hscale = pixels.horizontal_scale();
    let width = pixels.width();
    let height = pixels.height();
    let extent = ((height as f64 * 0.58).round() as i32)
        .clamp(14, (height - 6).max(14))
        .min(width / hscale);
    // The constellation lives in the upper-left sky while the companion
    // stands on the meadow at lower right, leaving a clear diagonal path.
    let center_x = (width as f64 * 0.35).round() as i32;
    let left = (center_x - extent * hscale / 2).max(0);
    let rect = PixelRect::new(left, 2, extent * hscale, extent);
    SignLayout::fit(pixels, rect)
}

#[allow(clippy::too_many_arguments)]
fn draw_animated(
    pixels: &mut PixelCanvas,
    layout: &SignLayout,
    ceremony: &StarCeremony,
    sprite: &PetSprite,
    pet: &PetStage,
    launch: (i32, i32),
    target: (i32, i32),
    target_design: Option<(f32, f32)>,
    time: f64,
    hscale: i32,
) {
    let sign = ceremony.placement.sign;
    let lit_before = ceremony.placement.ordinal.saturating_sub(1);
    let lit_after = ceremony.placement.ordinal;
    let focus = SignHighlight {
        node: ceremony
            .placement
            .principal
            .then_some(ceremony.placement.star_index),
        design: target_design,
        glow: 0.0,
        link: 0.0,
    };

    if time < SHINE_END {
        let standing = time < STAND_END;
        let shine = if standing {
            0.0
        } else {
            ((time - STAND_END) / (SHINE_END - STAND_END)).clamp(0.0, 1.0)
        };
        draw_sign(
            pixels,
            layout,
            sign,
            lit_before,
            SignRender {
                time,
                alpha: 1.0,
                twinkle: 1.0,
                highlight: Some(SignHighlight {
                    glow: 0.12 + 0.12 * shine,
                    ..focus
                }),
            },
        );
        draw_ground_shadow(pixels, pet, 1.0);
        draw_pet_sprite(pixels, sprite, pet, 1.0, shine);
        if !standing {
            draw_shine_sparkles(pixels, sprite, pet, shine);
        }
        return;
    }

    if time < SHATTER_END {
        let shatter = ((time - SHINE_END) / (SHATTER_END - SHINE_END)).clamp(0.0, 1.0);
        draw_sign(
            pixels,
            layout,
            sign,
            lit_before,
            SignRender {
                time,
                alpha: 1.0,
                twinkle: 1.0,
                highlight: Some(SignHighlight {
                    glow: 0.24 + 0.56 * smoothstep(0.0, 1.0, shatter),
                    ..focus
                }),
            },
        );
        let fade = 1.0 - smoothstep(0.0, 0.3, shatter);
        if fade > 0.01 {
            draw_ground_shadow(pixels, pet, fade);
            draw_pet_sprite(pixels, sprite, pet, fade, 1.0);
        }
        draw_shards(pixels, sprite, pet, launch, shatter);
        let forming = smoothstep(0.84, 1.0, shatter);
        if forming > 0.01 {
            draw_forming_star(pixels, launch, forming);
        }
        return;
    }

    if time < FLIGHT_END {
        let flight = ((time - SHATTER_END) / (FLIGHT_END - SHATTER_END)).clamp(0.0, 1.0);
        draw_sign(
            pixels,
            layout,
            sign,
            lit_before,
            SignRender {
                time,
                alpha: 1.0,
                twinkle: 1.0,
                highlight: Some(SignHighlight {
                    glow: 0.25 + 0.75 * flight,
                    ..focus
                }),
            },
        );
        draw_flight(pixels, launch, target, flight, hscale);
        return;
    }

    if time < LAND_END {
        let impact = ((time - FLIGHT_END) / (LAND_END - FLIGHT_END)).clamp(0.0, 1.0);
        draw_sign(
            pixels,
            layout,
            sign,
            lit_after,
            SignRender {
                time,
                alpha: 1.0,
                twinkle: 1.0,
                highlight: Some(SignHighlight {
                    glow: 0.35 + 1.2 * (1.0 - impact).powi(2),
                    link: smoothstep(0.0, 0.65, impact),
                    ..focus
                }),
            },
        );
        draw_impact(pixels, layout, target, impact, hscale);
        draw_arrival(pixels, target, 1.0 - impact);
        return;
    }

    let hold = ((time - LAND_END) / (duration(false) - LAND_END)).clamp(0.0, 1.0);
    draw_sign(
        pixels,
        layout,
        sign,
        lit_after,
        SignRender {
            time,
            alpha: 1.0,
            twinkle: smoothstep(0.0, 1.0, hold),
            highlight: Some(SignHighlight {
                glow: 0.28 * (1.0 - hold),
                link: 1.0,
                ..focus
            }),
        },
    );
}

fn draw_final_sign(
    pixels: &mut PixelCanvas,
    layout: &SignLayout,
    ceremony: &StarCeremony,
    time: f64,
    twinkle: f64,
) {
    draw_sign(
        pixels,
        layout,
        ceremony.placement.sign,
        ceremony.placement.ordinal,
        SignRender {
            time,
            alpha: 1.0,
            twinkle,
            highlight: None,
        },
    );
}

fn draw_meadow(pixels: &mut PixelCanvas, horizon: i32) {
    let width = pixels.width();
    let height = pixels.height();
    if width <= 0 || horizon <= 0 || height <= horizon {
        return;
    }
    // Rolling far hills in two cool night tones.
    for x in 0..width {
        let nx = f64::from(x) / f64::from(width.max(1));
        let bump = ((nx * TAU * 1.7 + 0.3).sin() * 1.6 + (nx * TAU * 3.1 + 1.4).sin() * 0.9).round()
            as i32;
        let top = (horizon - 3 + bump).clamp(1, horizon);
        let span = (horizon - top).max(1);
        for y in top..horizon {
            let t = f64::from(y - top) / f64::from(span);
            pixels.set(x, y, FAR_HILL.lerp(NEAR_HILL, t * 0.7));
        }
    }
    // Foreground meadow with soft dither bands.
    let rows = (height - horizon).max(2);
    for y in horizon..height {
        let t = f64::from(y - horizon) / f64::from(rows - 1);
        let base = MEADOW_TOP.lerp(MEADOW_LOW, t);
        for x in 0..width {
            let color = if (x / 3 + y * 2) % 7 == 0 {
                base.shade(0.93)
            } else if (x / 5 + y) % 9 == 0 {
                base.lerp(GRASS_LIGHT, 0.12)
            } else {
                base
            };
            pixels.set(x, y, color);
        }
    }
    for x in 0..width {
        pixels.blend(x, horizon, GRASS_LIGHT, 0.34);
    }
    // Tufts and a few tiny flowers make the ground read as a place to stand.
    let grass_rows = (height - horizon - 2).max(1) as u32;
    let tufts = (width / 12).clamp(6, 28);
    for index in 0..tufts {
        let seed = index;
        let x = 1 + (hash2(seed, 0x6D1D) % (width.max(2) - 1) as u32) as i32;
        let y = horizon + 1 + (hash2(seed, 0x9E1F) % grass_rows) as i32;
        let blade = 1 + (hash2(seed, 0x51A3) % 2) as i32;
        let shade = f64::from(hash2(seed, 0x7711) & 0xff) / 255.0;
        let color = GRASS_LIGHT.lerp(MEADOW_TOP, shade * 0.45);
        for step in 0..blade {
            pixels.blend(x + step % 2, (y - step).max(horizon + 1), color, 0.55);
        }
        if index % 4 == 0 && rows > 8 {
            let flower = if index % 8 == 0 {
                FLOWER_GOLD
            } else {
                FLOWER_ROSE
            };
            let fy = (y - 1).max(horizon + 1);
            pixels.blend(x, fy, flower, 0.8);
            if pixels.horizontal_scale() > 1 && x + 1 < width {
                pixels.blend(x + 1, fy, flower, 0.55);
            }
        }
    }
}

struct PetStage {
    center_x: i32,
    top: i32,
    base: i32,
    scale: i32,
    hscale: i32,
    sprite_w: i32,
    sprite_h: i32,
}

impl PetStage {
    fn new(pixels: &PixelCanvas, sprite: &PetSprite, ground: i32) -> Self {
        let hscale = pixels.horizontal_scale();
        let scale = if pixels.height() >= 68 && pixels.width() / hscale >= 100 {
            2
        } else {
            1
        };
        let sprite_w = sprite.width * scale * hscale;
        let sprite_h = sprite.height * scale;
        let center_x = (pixels.width() - sprite_w / 2 - 3 * hscale).max(sprite_w / 2);
        let base = ground.clamp(1, (pixels.height() - 1).max(1));
        let top = (base - sprite_h).max(0);
        Self {
            center_x,
            top,
            base,
            scale,
            hscale,
            sprite_w,
            sprite_h,
        }
    }

    fn left(&self) -> i32 {
        self.center_x - self.sprite_w / 2
    }

    fn source(&self, nx: f64, ny: f64) -> (f64, f64) {
        (
            f64::from(self.left()) + nx * f64::from(self.sprite_w),
            f64::from(self.top) + ny * f64::from(self.sprite_h),
        )
    }
}

fn draw_ground_shadow(pixels: &mut PixelCanvas, stage: &PetStage, alpha: f64) {
    if alpha <= 0.01 {
        return;
    }
    let rx = (stage.sprite_w / 3).max(2);
    pixels.ellipse_blend(
        stage.center_x,
        stage.base.saturating_sub(1),
        rx,
        1,
        SHADOW,
        0.42 * alpha,
    );
}

fn draw_pet_sprite(
    pixels: &mut PixelCanvas,
    sprite: &PetSprite,
    stage: &PetStage,
    alpha: f64,
    shine: f64,
) {
    if alpha <= 0.01 {
        return;
    }
    let sx = stage.scale * stage.hscale;
    let sy = stage.scale;
    for (art_y, row) in sprite.rows.iter().enumerate() {
        for (art_x, ch) in row.chars().enumerate() {
            let mapped = if ch == 'e' || ch == 'w' { 'b' } else { ch };
            let Some(mut color) = map_pet_color(mapped, &sprite.palette, false) else {
                continue;
            };
            if shine > 0.0 {
                let wave =
                    0.5 + 0.5 * (art_y as f64 * 0.42 + art_x as f64 * 0.18 - shine * 5.0).sin();
                let bloom = (shine * (0.24 + 0.58 * wave)).min(0.9);
                color = color.lerp(STAR_WARM, bloom);
                if (art_x * 5 + art_y * 3) % 11 == 0 {
                    color = color.lerp(Rgb::new(255, 255, 248), shine * (0.3 + 0.55 * wave));
                }
            }
            let x = stage.left() + art_x as i32 * sx;
            let y = stage.top + art_y as i32 * sy;
            pixels.blend_rect(x, y, sx, sy, color, alpha);
        }
    }
}

fn draw_shine_sparkles(
    pixels: &mut PixelCanvas,
    sprite: &PetSprite,
    stage: &PetStage,
    progress: f64,
) {
    let seeds = shard_seeds(sprite);
    let hscale = pixels.horizontal_scale();
    for (index, seed) in seeds.iter().enumerate() {
        if index % 2 != 0 {
            continue;
        }
        let phase = index as f64 * 0.9;
        let twinkle = 0.5 + 0.5 * (progress * 7.0 + phase).sin();
        let rise = progress * (1.5 + (index % 5) as f64 * 0.65);
        let drift = ((index % 3) as f64 - 1.0) * f64::from(hscale)
            + (progress * 2.0 + phase).sin() * f64::from(hscale);
        let alpha = progress * (0.28 + 0.62 * twinkle);
        if alpha <= 0.05 {
            continue;
        }
        let (sx, sy) = stage.source(seed.x, seed.y);
        let x = (sx + drift).round() as i32;
        let y = ((sy - rise - 1.0).max(1.0)).round() as i32;
        pixels.sparkle(x, y, super::constellations::STAR_GOLD, 1, alpha * 0.75);
        pixels.blend(x, y, super::constellations::STAR_WARM, alpha);
    }
}

struct ShardSeed {
    x: f64,
    y: f64,
    color: Rgb,
}

fn shard_seeds(sprite: &PetSprite) -> Vec<ShardSeed> {
    let mut seeds = Vec::new();
    let width = f64::from(sprite.width.max(1));
    let height = f64::from(sprite.height.max(1));
    for (art_y, row) in sprite.rows.iter().enumerate() {
        for (art_x, ch) in row.chars().enumerate() {
            if (art_x * 3 + art_y * 5) % 7 != 0 {
                continue;
            }
            let mapped = if ch == 'e' || ch == 'w' { 'b' } else { ch };
            let Some(color) = map_pet_color(mapped, &sprite.palette, false) else {
                continue;
            };
            seeds.push(ShardSeed {
                x: (art_x as f64 + 0.5) / width,
                y: (art_y as f64 + 0.5) / height,
                color,
            });
        }
    }
    seeds
}

/// Where a shard is at a given point in the shatter phase. Coordinates are in
/// physical pixels; X is scaled back to canvas pixels by the caller.
fn shard_position(
    stage: &PetStage,
    index: usize,
    seed: &ShardSeed,
    origin: (i32, i32),
    progress: f64,
    hscale: i32,
) -> (f64, f64) {
    let hs = f64::from(hscale);
    let (source_x, source_y) = stage.source(seed.x, seed.y);
    let sx = source_x / hs;
    let sy = source_y;
    let center_x = f64::from(stage.center_x) / hs;
    let center_y = f64::from(stage.top) + f64::from(stage.sprite_h) * 0.5;
    let dx = sx - center_x;
    let dy = sy - center_y;
    let length = (dx * dx + dy * dy).sqrt().max(0.001);
    let nx = dx / length;
    let ny = dy / length;
    let side = if index.is_multiple_of(2) { 1.0 } else { -1.0 };

    let burst = smoothstep(0.0, 0.42, progress);
    let burst_ease = 1.0 - (1.0 - burst).powi(2);
    let spread = 4.0 + (index % 5) as f64 * 0.85;
    let lift = 2.0 + (index % 4) as f64 * 1.15;
    let burst_x = sx + (nx * spread + side * 0.75) * burst_ease;
    let burst_y = sy + (ny * spread - lift) * burst_ease;

    let start = 0.34 + (index % 4) as f64 * 0.018;
    let converge = smoothstep(start, 0.97, progress);
    let ox = f64::from(origin.0) / hs;
    let oy = f64::from(origin.1);
    let rx = burst_x - ox;
    let ry = burst_y - oy;
    let turn = converge * 1.25 * side;
    let (sin, cos) = turn.sin_cos();
    let pos_x = ox + (rx * cos - ry * sin) * (1.0 - converge);
    let pos_y = oy + (rx * sin + ry * cos) * (1.0 - converge);
    (pos_x * hs, pos_y)
}

fn draw_shards(
    pixels: &mut PixelCanvas,
    sprite: &PetSprite,
    stage: &PetStage,
    origin: (i32, i32),
    progress: f64,
) {
    let seeds = shard_seeds(sprite);
    if seeds.is_empty() {
        return;
    }
    let hscale = pixels.horizontal_scale();
    let visibility = smoothstep(0.0, 0.07, progress) * (1.0 - smoothstep(0.93, 1.0, progress));
    if visibility <= 0.01 {
        return;
    }
    let previous = (progress - SHARD_TRAIL_SECS / (SHATTER_END - SHINE_END)).max(0.0);
    let converge = smoothstep(0.34, 0.97, progress);
    for (index, seed) in seeds.iter().enumerate() {
        let (x, y) = shard_position(stage, index, seed, origin, progress, hscale);
        let (px, py) = shard_position(stage, index, seed, origin, previous, hscale);
        let base = seed.color.lerp(STAR_WARM, 0.32 + 0.58 * converge);
        let alpha = visibility * (0.62 + 0.34 * converge);
        for step in 0..3 {
            let t = step as f64 * 0.55;
            let tx = (x + (px - x) * t).round() as i32;
            let ty = (y + (py - y) * t).round() as i32;
            // Shards keep their companion's colors as they peel away, then
            // warm toward ivory as they spiral into the forming star.
            let color = base.lerp(
                Rgb::new(255, 252, 238),
                (converge * 0.28 + step as f64 * 0.05).min(0.6),
            );
            pixels.blend(tx, ty, color, alpha * (1.0 - step as f64 * 0.28));
        }
        let head = (x.round() as i32, y.round() as i32);
        let hot = base.lerp(Rgb::new(255, 251, 234), 0.16 + 0.45 * converge);
        pixels.blend(head.0, head.1, hot, alpha);
        if converge > 0.15 {
            pixels.blend(head.0 + hscale, head.1, base, alpha * 0.32);
        }
    }
}

fn draw_forming_star(pixels: &mut PixelCanvas, origin: (i32, i32), forming: f64) {
    let (x, y) = origin;
    let halo = (2.0 + forming * 2.0).round() as i32;
    glow_blend(
        pixels,
        x,
        y,
        halo,
        super::constellations::STAR_GOLD,
        0.58 * forming,
    );
    glow_blend(
        pixels,
        x,
        y,
        (halo / 2).max(1),
        super::constellations::STAR_WARM,
        0.44 * forming,
    );
    let arm = (1.0 + forming * 2.0).round() as i32;
    pixels.sparkle(x, y, super::constellations::STAR_GOLD, arm, 0.8 * forming);
    pixels.sparkle(
        x,
        y,
        super::constellations::STAR_WARM,
        arm.max(1),
        0.95 * forming,
    );
    pixels.blend(x, y, Rgb::new(255, 255, 250), forming);
}

fn quadratic(p0: (f64, f64), p1: (f64, f64), p2: (f64, f64), t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    (
        u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0,
        u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1,
    )
}

fn flight_control(launch: (i32, i32), target: (i32, i32)) -> (f64, f64) {
    let dx = f64::from(target.0 - launch.0);
    let dy = f64::from(target.1 - launch.1);
    let distance = (dx * dx + dy * dy).sqrt().max(1.0);
    let side = if dx >= 0.0 { 1.0 } else { -1.0 };
    (
        f64::from(launch.0) + dx * 0.3 + side * distance * 0.12,
        f64::from(launch.1) + dy * 0.32 - distance * 0.16,
    )
}

fn draw_flight(
    pixels: &mut PixelCanvas,
    launch: (i32, i32),
    target: (i32, i32),
    progress: f64,
    hscale: i32,
) {
    let p0 = (f64::from(launch.0), f64::from(launch.1));
    let p2 = (f64::from(target.0), f64::from(target.1));
    let p1 = flight_control(launch, target);
    let eased = smoothstep(0.0, 1.0, progress);
    // A fading wake behind the star.
    for trail in (1..=5).rev() {
        let t = (eased - trail as f64 * 0.06).max(0.0);
        if t <= 0.0 {
            continue;
        }
        let (x, y) = quadratic(p0, p1, p2, t);
        let fade = (1.0 - trail as f64 / 6.5) * (0.3 + 0.6 * progress);
        let px = x.round() as i32;
        let py = y.round() as i32;
        pixels.blend(px, py, super::constellations::STAR_GOLD, fade * 0.8);
        pixels.blend(
            px + hscale,
            py,
            super::constellations::STAR_GOLD,
            fade * 0.34,
        );
        if trail <= 2 {
            pixels.blend(px, py - 1, super::constellations::STAR_WARM, fade * 0.55);
        }
    }
    let (x, y) = quadratic(p0, p1, p2, eased);
    let cx = x.round() as i32;
    let cy = y.round() as i32;
    let birth = smoothstep(0.0, 0.16, progress);
    let scale = (0.55 + 0.45 * birth) * (0.9 + 0.1 * (progress * std::f64::consts::PI).sin());
    let halo = (3.5 * scale).round().clamp(2.0, 4.0) as i32;
    glow_blend(
        pixels,
        cx,
        cy,
        halo,
        super::constellations::STAR_GOLD,
        0.62 * birth,
    );
    glow_blend(
        pixels,
        cx,
        cy,
        (halo / 2).max(1),
        super::constellations::STAR_WARM,
        0.42 * birth,
    );
    let arm = (2.0 + 2.0 * progress).round() as i32;
    pixels.sparkle(cx, cy, super::constellations::STAR_GOLD, arm, 0.82 * birth);
    pixels.sparkle(
        cx,
        cy,
        super::constellations::STAR_WARM,
        (arm - 1).max(1),
        0.96 * birth,
    );
    pixels.blend(cx, cy, Rgb::new(255, 255, 250), birth);
}

fn draw_impact(
    pixels: &mut PixelCanvas,
    layout: &SignLayout,
    target: (i32, i32),
    impact: f64,
    hscale: i32,
) {
    let (x, y) = target;
    let unit = layout.unit();
    let fade = (1.0 - impact).powf(1.3);
    let radius = 3.0 + impact * unit * 0.56;
    pixels.ring_blend(x, y, radius, 0.6, STAR_RING, 0.95 * fade);
    if impact > 0.12 {
        let second = (impact - 0.12) / 0.88;
        pixels.ring_blend(
            x,
            y,
            2.0 + second * unit * 0.36,
            0.5,
            super::constellations::STAR_WARM,
            0.7 * (1.0 - second).powf(1.3),
        );
    }
    let sparks = 8;
    for index in 0..sparks {
        let angle = index as f64 / sparks as f64 * TAU + 0.35;
        let distance = 3.0 + smoothstep(0.0, 1.0, impact) * unit * 0.38;
        let px = x + (angle.cos() * distance * f64::from(hscale)).round() as i32;
        let py = y + (angle.sin() * distance).round() as i32;
        let color = if index % 2 == 0 {
            super::constellations::STAR_WARM
        } else {
            super::constellations::STAR_GOLD
        };
        pixels.blend(px, py, color, 0.85 * fade);
        if impact < 0.45 {
            pixels.blend(px - hscale, py, color, 0.25 * fade);
        }
    }
}

fn draw_arrival(pixels: &mut PixelCanvas, target: (i32, i32), fade: f64) {
    let (x, y) = target;
    if fade <= 0.01 {
        return;
    }
    glow_blend(
        pixels,
        x,
        y,
        2,
        super::constellations::STAR_WARM,
        0.5 * fade,
    );
    let arm = 2 + (fade * 3.0).round() as i32;
    pixels.sparkle(x, y, super::constellations::STAR_WARM, arm, 0.9 * fade);
}

fn draw_chrome(canvas: &mut Canvas, ceremony: &StarCeremony, time: f64) {
    let w = canvas.width();
    let h = canvas.height();
    let bg = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, 0, w, 1, ' ', theme::CREAM, bg);
    canvas.text_on(2, 0, "✦", theme::GOLD, bg, true);
    canvas.text_on(4, 0, "STAR SIGNS", theme::GOLD, bg, true);
    let right = format!(
        "{} · {}",
        ceremony.pet_name,
        ceremony.placement.sign.label()
    );
    let right_clipped = super::clipped(&right, (w - 24).max(6) as usize);
    let right_x = (w - 2 - right_clipped.chars().count() as i32).max(20);
    canvas.text_on(right_x, 0, &right_clipped, theme::CREAM_MUTED, bg, false);

    canvas.fill_rect(0, h - 1, w, 1, ' ', theme::CREAM, bg);
    let hint = if ceremony.calm {
        format!("A new star joined {}.", ceremony.placement.sign.label())
    } else if time < STAND_END {
        "A quiet farewell in the meadow".to_string()
    } else if time < SHINE_END {
        format!("{} is shining   ·   any key to skip", ceremony.pet_name)
    } else if time < SHATTER_END {
        "Breaking into light   ·   any key to skip".to_string()
    } else if time < FLIGHT_END {
        format!(
            "Flying to {}   ·   any key to skip",
            ceremony.placement.sign.label()
        )
    } else {
        format!(
            "A new star in {}   ·   any key to skip",
            ceremony.placement.sign.label()
        )
    };
    let hint = super::clipped(&hint, (w - 4).max(8) as usize);
    canvas.center_on(1, w - 2, h - 1, &hint, theme::GOLD_SOFT, bg, false);
}

fn smoothstep(edge0: f64, edge1: f64, value: f64) -> f64 {
    if edge1 <= edge0 {
        return if value >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::star_signs::StarSigns;

    #[test]
    fn ceremony_timeline_is_ordered_and_finishes() {
        const { assert!(STAND_END < SHINE_END) };
        const { assert!(SHINE_END < SHATTER_END) };
        const { assert!(SHATTER_END < FLIGHT_END) };
        const { assert!(FLIGHT_END < LAND_END) };
        const { assert!(LAND_END < duration(false)) };
        const { assert!(duration(true) < duration(false)) };
    }

    #[test]
    fn every_award_has_a_design_target() {
        let mut stars = StarSigns::new();
        let mut generation = 0;
        for _ in 0..120 {
            generation += 1;
            let placement = stars.award(generation).expect("star");
            let design = if placement.principal {
                placement
                    .sign
                    .def()
                    .nodes
                    .get(placement.star_index)
                    .copied()
            } else {
                placement.sign.companion_point(placement.star_index as u32)
            };
            assert!(
                design.is_some(),
                "{} {:?}",
                placement.sign.label(),
                placement
            );
        }
    }

    #[test]
    fn shards_peel_from_the_sprite_and_gather_at_the_new_star() {
        use crate::custom::ModelLibrary;
        use crate::game::Game;
        use termforge::PixelMode;

        let pixels = PixelCanvas::for_cells(PixelMode::Quadrant, 100, 26, Rgb::hex(0x0D1229));
        let game = Game::new("Mochi", 1, 1);
        let sprite = sprite_for(&game, &ModelLibrary::default());
        let horizon = meadow_horizon(pixels.height());
        let pet = PetStage::new(&pixels, &sprite, ground_line(pixels.height(), horizon));
        let origin = (pet.center_x, 10);
        let hscale = pixels.horizontal_scale();
        let seeds = shard_seeds(&sprite);
        assert!(!seeds.is_empty());
        for (index, seed) in seeds.iter().enumerate() {
            let (sx, sy) = pet.source(seed.x, seed.y);
            let (x0, y0) = shard_position(&pet, index, seed, origin, 0.0, hscale);
            assert!((x0 - sx).abs() < 0.01 && (y0 - sy).abs() < 0.01);
            let (x1, y1) = shard_position(&pet, index, seed, origin, 1.0, hscale);
            assert!((x1 - f64::from(origin.0)).abs() < 0.01);
            assert!((y1 - f64::from(origin.1)).abs() < 0.01);
        }
    }
}
