use std::f64::consts::{PI, TAU};

use crossterm::style::Color as C;

use crate::app::{Effect, EffectKind};
use crate::assets::AssetId;
use crate::custom::ModelLibrary;
use crate::game::star_signs::StarSign;
use crate::game::wardrobe::{TrinketId, TrinketSlot};
use crate::game::{Game, ItemKind, MINI_COLUMNS, MINI_ROWS, MiniGame, SpriteSet, Stage};
use crate::walk::{Facing, WalkFrame};
use termforge::EngineGraphics;

use super::constellations::{PixelRect, SignLayout, SignRender, draw_scatter_dust, draw_sign};
use super::fit::{FittedLayer, PetRig, fit_trinket, fit_trinket_back};
use super::pixel::{PixelCanvas, Rgb, hash2};
use super::sprites::{PetSprite, SpriteView, sprite_for, sprite_for_view};
use super::{Canvas, blit_cells};

pub(crate) type WornTrinkets = [Option<TrinketId>; TrinketSlot::ALL.len()];

const HEART: Rgb = Rgb::hex(0xFF7FA8);
const HEART_LIGHT: Rgb = Rgb::hex(0xFFB7D5);
const GOLD: Rgb = Rgb::hex(0xFFD86B);
const AQUA: Rgb = Rgb::hex(0x8FE3D1);
const LAVENDER: Rgb = Rgb::hex(0xB8A7FF);
const WHITE: Rgb = Rgb::hex(0xFFFDF8);
const COOKIE: Rgb = Rgb::hex(0xD99A6C);
const BUBBLE: Rgb = Rgb::hex(0xE8FBFF);
const MINT: Rgb = Rgb::hex(0x9BE8B8);
const SICK_TINT: Rgb = Rgb::hex(0xB7D8B2);
const PAPER: Rgb = Rgb::hex(0xFFF8EB);
const INK: Rgb = Rgb::hex(0x4A3B5C);
const BUBBLE_EDGE: Rgb = Rgb::hex(0xFF8FB3);
const BUBBLE_SHADOW: Rgb = Rgb::hex(0x2D2452);

const HATCH_CRACK_AGE: f64 = 44.0;

#[derive(Debug, Clone, Copy)]
struct Colors {
    sky_top: Rgb,
    sky_mid: Rgb,
    sky_low: Rgb,
    sky_horizon: Rgb,
    celestial: Rgb,
    cloud: Rgb,
    cloud_shade: Rgb,
    hill_far: Rgb,
    hill_near: Rgb,
    ground_top: Rgb,
    ground_bottom: Rgb,
    flower: Rgb,
    flower_alt: Rgb,
    flower_center: Rgb,
    petal: Rgb,
    firefly: Rgb,
    star: Rgb,
    shadow: Rgb,
    bird: Rgb,
}

const DAY: Colors = Colors {
    sky_top: Rgb::hex(0x7CC6FF),
    sky_mid: Rgb::hex(0xA8B8FF),
    sky_low: Rgb::hex(0xFFB9D9),
    sky_horizon: Rgb::hex(0xFFE6B8),
    celestial: Rgb::hex(0xFFF1A8),
    cloud: Rgb::hex(0xFFFFFF),
    cloud_shade: Rgb::hex(0xE3D6F7),
    hill_far: Rgb::hex(0x9CA8E8),
    hill_near: Rgb::hex(0x7FD3B0),
    ground_top: Rgb::hex(0xA8E6B8),
    ground_bottom: Rgb::hex(0x7CCB9A),
    flower: Rgb::hex(0xFF9EC4),
    flower_alt: Rgb::hex(0xFFF6E8),
    flower_center: Rgb::hex(0xFFD86B),
    petal: Rgb::hex(0xFFC4DC),
    firefly: Rgb::hex(0xE8FF9C),
    star: Rgb::hex(0xFFF6D8),
    shadow: Rgb::hex(0x4C3D6B),
    bird: Rgb::hex(0x5B6AA8),
};

const NIGHT: Colors = Colors {
    sky_top: Rgb::hex(0x171B45),
    sky_mid: Rgb::hex(0x2B2E68),
    sky_low: Rgb::hex(0x514685),
    sky_horizon: Rgb::hex(0x7B5F9F),
    celestial: Rgb::hex(0xFFF6D8),
    cloud: Rgb::hex(0x8E92D8),
    cloud_shade: Rgb::hex(0x6D70B8),
    hill_far: Rgb::hex(0x3D417E),
    hill_near: Rgb::hex(0x2F5E76),
    ground_top: Rgb::hex(0x3F7E84),
    ground_bottom: Rgb::hex(0x28596A),
    flower: Rgb::hex(0xC9B9E8),
    flower_alt: Rgb::hex(0xE8E2FF),
    flower_center: Rgb::hex(0xFFE29A),
    petal: Rgb::hex(0x8E7FC4),
    firefly: Rgb::hex(0xE8FF9C),
    star: Rgb::hex(0xFFF6D8),
    shadow: Rgb::hex(0x14122C),
    bird: Rgb::hex(0xA9B4F0),
};

impl Colors {
    fn mix(night: f64) -> Self {
        let t = night.clamp(0.0, 1.0);
        macro_rules! blend {
            ($field:ident) => {
                DAY.$field.lerp(NIGHT.$field, t)
            };
        }
        Self {
            sky_top: blend!(sky_top),
            sky_mid: blend!(sky_mid),
            sky_low: blend!(sky_low),
            sky_horizon: blend!(sky_horizon),
            celestial: blend!(celestial),
            cloud: blend!(cloud),
            cloud_shade: blend!(cloud_shade),
            hill_far: blend!(hill_far),
            hill_near: blend!(hill_near),
            ground_top: blend!(ground_top),
            ground_bottom: blend!(ground_bottom),
            flower: blend!(flower),
            flower_alt: blend!(flower_alt),
            flower_center: blend!(flower_center),
            petal: blend!(petal),
            firefly: blend!(firefly),
            star: blend!(star),
            shadow: blend!(shadow),
            bird: blend!(bird),
        }
    }

    fn sky_at(&self, fraction: f64) -> Rgb {
        let banded = ((fraction.clamp(0.0, 1.0) * 24.0).floor() / 24.0).clamp(0.0, 1.0);
        if banded < 0.45 {
            self.sky_top.lerp(self.sky_mid, banded / 0.45)
        } else if banded < 0.78 {
            self.sky_mid.lerp(self.sky_low, (banded - 0.45) / 0.33)
        } else {
            self.sky_low.lerp(self.sky_horizon, (banded - 0.78) / 0.22)
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Metrics {
    center_x: i32,
    base_top: i32,
    width: i32,
    height: i32,
    scale: i32,
    hscale: i32,
    /// Foreground/background size factor, 1.0 at the back of the meadow.
    zoom: f64,
}

/// Foreground pets grow by this much; the back keeps the base pixel density.
const DEPTH_ZOOM: f64 = 0.14;

/// Compose the full pixel-art scene, blit it to the canvas, then overlay the
/// speech bubble. `scene_rows` is a count of terminal rows.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_scene(
    canvas: &mut Canvas,
    graphics: &mut EngineGraphics,
    scene_top: i32,
    scene_rows: i32,
    game: &Game,
    models: &ModelLibrary,
    trinkets: &WornTrinkets,
    anim: f64,
    wander: f64,
    walk: WalkFrame,
    night: f64,
    constellation: Option<(StarSign, u32)>,
    effect: Option<Effect>,
    bubble: Option<&str>,
    color: bool,
    reduce_motion: bool,
) {
    let width = canvas.width();
    draw_scene_in(
        canvas,
        graphics,
        0,
        scene_top,
        width,
        scene_rows,
        game,
        models,
        trinkets,
        anim,
        wander,
        walk,
        night,
        constellation,
        effect,
        bubble,
        BUBBLE_EDGE.color(),
        color,
        reduce_motion,
    );
}

/// Draw the scene into an arbitrary cell rectangle, keeping overlays on the
/// target canvas. Used by the handheld shell to place the meadow in its screen.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_scene_in(
    canvas: &mut Canvas,
    graphics: &mut EngineGraphics,
    area_x: i32,
    area_y: i32,
    area_w: i32,
    area_h: i32,
    game: &Game,
    models: &ModelLibrary,
    trinkets: &WornTrinkets,
    anim: f64,
    wander: f64,
    walk: WalkFrame,
    night: f64,
    constellation: Option<(StarSign, u32)>,
    effect: Option<Effect>,
    bubble: Option<&str>,
    bubble_edge: C,
    color: bool,
    reduce_motion: bool,
) {
    if area_w < 1 || area_h < 1 {
        return;
    }
    let cell_w = area_w;
    let scene_rows = area_h;
    let mode = graphics.mode();
    let colors = Colors::mix(night);
    let mut pixels = PixelCanvas::for_cells(mode, cell_w, scene_rows.max(1), colors.sky_top);
    let w = pixels.width();
    let pixel_h = pixels.height();
    let motion = if reduce_motion { 0.2 } else { 1.0 };
    let ambient_t = anim * motion;
    let pet_t = anim * if reduce_motion { 0.45 } else { 1.0 };

    let horizon = ((f64::from(pixel_h) * 0.66).round() as i32).clamp(6, (pixel_h - 6).max(6));
    let ground_y = if pixel_h < 28 {
        pixel_h
    } else {
        pixel_h - (pixel_h / 7).max(5)
    };

    let scale = if pixel_h >= 60 && cell_w >= 100 { 2 } else { 1 };
    let hscale = pixels.horizontal_scale();
    let front_sprite = sprite_for(game, models);
    // Size the horizontal walk lane from the widest view at its nearest
    // depth, so turning or stepping forward can never push a sprite offscreen.
    let mut lane_w = front_sprite.width;
    let mut lane_h = front_sprite.height;
    if game.stage != Stage::Egg {
        for side in [SpriteView::SideA, SpriteView::SideB] {
            let sprite = sprite_for_view(game, side, models);
            lane_w = lane_w.max(sprite.width);
            lane_h = lane_h.max(sprite.height);
        }
    }
    let depth_layout = depth_layout(ground_y, pixel_h, lane_h, scale);
    let walk_width =
        (((lane_w * scale) as f64 * depth_layout.max_zoom()).round() as i32).max(1) * hscale;
    let margin = (3 * scale * hscale).max(2);
    let min_center = margin + walk_width / 2;
    let max_center = (w - margin - walk_width / 2).max(min_center);
    let span = max_center - min_center;
    let walk = visible_walk(game, effect, walk, span, reduce_motion);
    let view = if game.stage == Stage::Egg || walk.facing == Facing::Front {
        SpriteView::Front
    } else if (wander * 8.0).sin() >= 0.0 {
        SpriteView::SideA
    } else {
        SpriteView::SideB
    };
    let sprite = if view == SpriteView::Front {
        front_sprite
    } else {
        sprite_for_view(game, view, models)
    };
    let center_x = min_center + (span as f64 * walk.x.clamp(0.0, 1.0)).round() as i32;
    let depth = walk.depth.clamp(0.0, 1.0);
    let zoom = 1.0 + depth_layout.growth * depth;
    let baseline_y = depth_layout.far_y
        + ((depth_layout.near_y - depth_layout.far_y) as f64 * depth).round() as i32;
    let metrics = pet_metrics(w, baseline_y, &sprite, scale, hscale, center_x, zoom);

    let sky = Sky {
        horizon,
        pixel_h,
        scale,
    };
    draw_sky(&mut pixels, &colors, &sky);
    if constellation.is_some() {
        draw_scene_dust(&mut pixels, &sky, ambient_t, night, reduce_motion);
    } else {
        draw_stars(&mut pixels, &colors, &sky, ambient_t, night);
    }
    draw_celestial(&mut pixels, &colors, &sky, night);
    draw_clouds(&mut pixels, &colors, &sky, ambient_t, night);
    if let Some((sign, lit)) = constellation {
        draw_scene_constellation(
            &mut pixels,
            &sky,
            sign,
            lit,
            ambient_t,
            night,
            reduce_motion,
        );
    }
    draw_birds(&mut pixels, &colors, &sky, ambient_t, night);
    draw_hills(&mut pixels, &colors, &sky);
    draw_ground(&mut pixels, &colors, &sky);
    draw_flowers(&mut pixels, &colors, horizon, pixel_h, w, ambient_t);
    draw_petals(&mut pixels, &colors, horizon, w, ambient_t, night);
    draw_fireflies(&mut pixels, &colors, horizon, pixel_h, w, ambient_t, night);

    let pose = pet_pose(metrics, game, effect, pet_t, wander, walk, reduce_motion);
    let feet_y = baseline_y.clamp(0, pixel_h - 1);
    draw_shadow(
        &mut pixels,
        &colors,
        pose.metrics,
        feet_y,
        pet_t,
        game,
        reduce_motion,
    );
    if walk.walking {
        let direction = match walk.facing {
            Facing::Right => -1.0,
            Facing::Left => 1.0,
            Facing::Front => 0.0,
        };
        draw_walk_dust(
            &mut pixels,
            &colors,
            pose.metrics,
            feet_y,
            wander,
            direction,
        );
    }
    if game.alive && game.stage != Stage::Egg {
        // Companion ornaments sit behind the pet so translucent sparkles and
        // wings never tint the pet's palette near its ears or face.
        draw_fairy(&mut pixels, pose.metrics, ambient_t);
    }
    let flip = walk.facing == Facing::Left;
    let pet = draw_pet(
        &mut pixels,
        &sprite,
        game,
        trinkets,
        anim,
        pet_t,
        pose,
        view,
        flip,
        wander,
        walk,
    );
    if !game.alive {
        draw_halo(&mut pixels, pet, &sprite);
    }
    if let Some(effect) = effect {
        let progress = (effect.age / effect.duration).clamp(0.0, 1.0);
        draw_effect(
            &mut pixels,
            effect.kind,
            progress,
            pet,
            pet_t,
            reduce_motion,
        );
    }

    let mut surface = Canvas::new(cell_w as u16, scene_rows as u16);
    if color {
        graphics.render_2d(cell_w, scene_rows.max(1), &pixels.to_rgba());
        graphics.blit(&mut surface, 0, 0);
    } else {
        pixels.blit_mono(&mut surface, 0, 0);
    }
    blit_cells(canvas, &surface, area_x, area_y);

    if let Some(text) = bubble {
        // Anchor the bubble to the ground-level pet top so strolling and
        // hopping do not make the bubble jitter vertically.
        let anchor = Metrics {
            base_top: metrics.base_top,
            ..pet
        };
        // Only float a bubble when there is a little clear sky above the pet.
        if anchor.base_top.max(0) / 2 >= 3 {
            draw_bubble_at(
                canvas,
                area_x,
                area_y,
                cell_w,
                anchor,
                text,
                hscale,
                bubble_edge,
            );
        }
    }
}

struct Sky {
    horizon: i32,
    pixel_h: i32,
    scale: i32,
}

#[derive(Debug, Clone, Copy)]
struct DepthLayout {
    far_y: i32,
    near_y: i32,
    growth: f64,
}

impl DepthLayout {
    fn max_zoom(self) -> f64 {
        1.0 + self.growth
    }
}

fn depth_layout(ground_y: i32, pixel_h: i32, max_sprite_h: i32, scale: i32) -> DepthLayout {
    let ground_rows = (pixel_h - ground_y).max(1);
    let far_y = (ground_y - (ground_rows / 5).max(1)).max(2);
    let near_limit = if ground_y >= pixel_h {
        ground_y
    } else {
        (pixel_h - 2).max(far_y)
    };
    let near_y = (ground_y + (ground_rows * 38 / 100).max(1)).min(near_limit);
    let nominal_h = (max_sprite_h * scale).max(1);
    // Do not let the nearer, larger pet grow through the top of the meadow.
    let growth = (f64::from(near_y) / f64::from(nominal_h) - 1.0).clamp(0.0, DEPTH_ZOOM);
    DepthLayout {
        far_y,
        near_y: near_y.max(far_y),
        growth,
    }
}

fn visible_walk(
    game: &Game,
    effect: Option<Effect>,
    walk: WalkFrame,
    span: i32,
    reduce_motion: bool,
) -> WalkFrame {
    if reduce_motion || game.stage == Stage::Egg || span <= 1 {
        return WalkFrame::still();
    }
    if !game.alive || game.asleep || effect.is_some() {
        return WalkFrame {
            facing: Facing::Front,
            walking: false,
            pause_t: 0.0,
            ..walk
        };
    }
    walk
}

fn pet_metrics(
    width: i32,
    baseline_y: i32,
    sprite: &PetSprite,
    scale: i32,
    hscale: i32,
    center_x: i32,
    zoom: f64,
) -> Metrics {
    let pet_w = (((sprite.width * scale) as f64 * zoom).round().max(1.0) as i32) * hscale;
    let pet_h = ((sprite.height * scale) as f64 * zoom).round().max(1.0) as i32;
    let min_center = pet_w / 2;
    let max_center = (width - pet_w / 2).max(min_center);
    Metrics {
        center_x: center_x.clamp(min_center, max_center),
        base_top: (baseline_y - pet_h).max(0),
        width: pet_w,
        height: pet_h,
        scale,
        hscale,
        zoom,
    }
}

fn draw_sky(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky) {
    let width = pixels.width();
    for y in 0..sky.horizon {
        let fraction = (f64::from(y) + 0.5) / f64::from(sky.horizon);
        pixels.fill_rect(0, y, width, 1, colors.sky_at(fraction));
    }
}

fn draw_stars(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky, ambient_t: f64, night: f64) {
    if night <= 0.03 {
        return;
    }
    let width = pixels.width();
    let star_count = (width / 4).max(12);
    let max_y = ((sky.horizon as f64) * 0.72).max(2.0) as i32;
    for index in 0..star_count {
        let h1 = hash2(index, 17);
        let h2 = hash2(index, 29);
        let x = (h1 % width.max(1) as u32) as i32;
        let y = (h2 % max_y.max(1) as u32) as i32;
        let phase = fraction(hash2(index, 43)) * TAU;
        let twinkle = 0.5 + 0.5 * (ambient_t * 1.8 + phase).sin();
        let alpha = night * (0.35 + 0.65 * twinkle);
        if index % 6 == 0 {
            pixels.sparkle(x, y, colors.star, sky.scale, alpha * 0.75);
        } else {
            pixels.blend(x, y, colors.star, alpha);
        }
    }
}

/// A sparse layer of faint dust keeps a pinned sky deep without competing
/// with the constellation.
fn draw_scene_dust(
    pixels: &mut PixelCanvas,
    sky: &Sky,
    ambient_t: f64,
    night: f64,
    reduce_motion: bool,
) {
    if night <= 0.03 {
        return;
    }
    let height = ((f64::from(sky.horizon) * 0.82).round() as i32).max(4);
    let rect = PixelRect::new(0, 1, pixels.width(), height);
    draw_scatter_dust(
        pixels,
        rect,
        ambient_t,
        if reduce_motion { 0.0 } else { 1.0 },
        night,
    );
}

/// A pinned star sign replaces the random star field at night. The figure is
/// fitted into the open sky left of the moon and above the horizon, so the
/// same shape reads clearly at every terminal size.
fn draw_scene_constellation(
    pixels: &mut PixelCanvas,
    sky: &Sky,
    sign: StarSign,
    lit: u32,
    ambient_t: f64,
    night: f64,
    reduce_motion: bool,
) {
    if night <= 0.03 {
        return;
    }
    let hscale = pixels.horizontal_scale();
    let width = pixels.width();
    let left = 2 * hscale;
    let top = 2;
    let bottom = ((f64::from(sky.horizon) * 0.78).round() as i32).max(top + 8);
    let moon_x = (width as f64 * 0.81) as i32;
    let moon_radius = 3 * sky.scale;
    let right = (moon_x - (moon_radius * 2 + 4) * hscale).max(left + 12);
    // On short screens the pet rises into the lower sky, so bias the figure
    // toward the open left side instead of centering it behind the ears.
    let available = right - left;
    let width = if sky.pixel_h < 48 {
        available * 3 / 4
    } else {
        available
    };
    let rect = PixelRect::new(left, top, width.max(12), bottom - top);
    let layout = SignLayout::fit(pixels, rect);
    draw_sign(
        pixels,
        &layout,
        sign,
        lit,
        SignRender {
            time: ambient_t,
            alpha: night,
            twinkle: if reduce_motion { 0.0 } else { 1.0 },
            highlight: None,
        },
    );
}

fn draw_celestial(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky, night: f64) {
    let width = pixels.width();
    let cx = (width as f64 * 0.81) as i32;
    let cy = ((sky.horizon as f64 * 0.25) as i32).max(5 + sky.scale);
    let radius = 3 * sky.scale;
    let sun_alpha = (1.0 - night).powf(1.3);
    let moon_alpha = night.powf(1.3);

    if sun_alpha > 0.02 {
        pixels.circle_blend(cx, cy, radius * 2 + 2, colors.celestial, 0.10 * sun_alpha);
        pixels.circle_blend(cx, cy, radius + 2, colors.celestial, 0.25 * sun_alpha);
        pixels.circle_blend(cx, cy, radius, colors.celestial, sun_alpha);
    }
    if moon_alpha > 0.02 {
        pixels.circle_blend(cx, cy, radius * 2 + 2, colors.celestial, 0.08 * moon_alpha);
        pixels.circle_blend(cx, cy, radius + 2, colors.celestial, 0.18 * moon_alpha);
        pixels.circle_blend(cx, cy, radius, colors.celestial, moon_alpha);
        // A little crater/shadow makes the moon read as a moon, not a second sun.
        let hx = pixels.horizontal_scale();
        pixels.circle_blend(
            cx + (radius / 2) * hx,
            cy - radius / 3,
            radius / 2,
            Rgb::hex(0xE6D7B8),
            0.35 * moon_alpha,
        );
        pixels.circle_blend(
            cx - (radius / 2) * hx,
            cy + radius / 3,
            radius / 3,
            Rgb::hex(0xE6D7B8),
            0.28 * moon_alpha,
        );
    }
}

fn draw_clouds(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky, ambient_t: f64, night: f64) {
    let cloud = AssetId::Cloud.rows();
    let width = pixels.width();
    let hx = pixels.horizontal_scale();
    let s = sky.scale;
    let cell_w = 13 * s * hx;
    let span = width + cell_w * 2;
    let alpha = 1.0 - 0.42 * night;

    for index in 0..3 {
        let base = width / 6 + index * width / 3;
        let speed = (1.3 + index as f64 * 0.35) * f64::from(s * hx);
        let x = ((base + (ambient_t * speed) as i32).rem_euclid(span.max(1))) - cell_w;
        let y = ((sky.horizon as f64 * (0.18 + index as f64 * 0.11)) as i32).max(2);
        for (row, line) in cloud.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let color = match ch {
                    'X' => colors.cloud,
                    's' => colors.cloud_shade,
                    _ => continue,
                };
                pixels.blend_rect(
                    x + col as i32 * s * hx,
                    y + row as i32 * s,
                    s * hx,
                    s,
                    color,
                    alpha,
                );
            }
        }
    }
}

fn draw_birds(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky, ambient_t: f64, night: f64) {
    let alpha = (1.0 - night).max(0.0) * 0.8;
    if alpha < 0.08 {
        return;
    }
    let width = pixels.width();
    let hx = pixels.horizontal_scale();
    let margin = 12 * hx;
    for index in 0..2 {
        let speed = (5.0 + index as f64 * 1.4) * f64::from(hx);
        let x = ((ambient_t * speed + index as f64 * width as f64 * 0.5)
            .rem_euclid(width as f64 + f64::from(margin * 2))
            - f64::from(margin)) as i32;
        let y = (sky.horizon as f64 * (0.34 + index as f64 * 0.09)
            + (ambient_t * 2.0 + index as f64).sin() * 2.0) as i32;
        let up = (ambient_t * 6.0 + index as f64).sin() > 0.0;
        let wing_y = if up { y - 1 } else { y + 1 };
        pixels.blend(x - 2 * hx, wing_y, colors.bird, alpha);
        pixels.blend(x - hx, y, colors.bird, alpha);
        pixels.blend(x, y, colors.bird, alpha);
        pixels.blend(x + hx, y, colors.bird, alpha);
        pixels.blend(x + 2 * hx, wing_y, colors.bird, alpha);
    }
}

fn draw_hills(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky) {
    let width = pixels.width();
    let base = (f64::from(sky.horizon) * 0.10).max(2.0);

    let hx = f64::from(pixels.horizontal_scale());
    for x in 0..width {
        let f = f64::from(x) / hx;
        let far_height =
            base * (1.05 + 0.85 * (f * 0.055 + 0.7).sin()) + base * 0.5 * (f * 0.14 + 2.1).sin();
        let far_top = (f64::from(sky.horizon) - far_height.max(0.0)).round() as i32;
        for y in far_top.max(0)..sky.horizon {
            pixels.set(x, y, colors.hill_far);
        }
        pixels.blend(x, far_top.max(0), colors.hill_far.lerp(WHITE, 0.25), 0.55);
    }

    for x in 0..width {
        let f = f64::from(x) / hx;
        let near_height =
            base * (0.55 + 0.55 * (f * 0.085 + 2.6).sin()) + base * 0.32 * (f * 0.21 + 0.2).sin();
        let near_top = (f64::from(sky.horizon) - near_height.max(0.0)).round() as i32;
        for y in near_top.max(0)..sky.horizon {
            pixels.set(x, y, colors.hill_near);
        }
        pixels.blend(x, near_top.max(0), colors.hill_near.lerp(WHITE, 0.3), 0.6);
    }
}

fn draw_ground(pixels: &mut PixelCanvas, colors: &Colors, sky: &Sky) {
    let width = pixels.width();
    let ground_rows = (sky.pixel_h - sky.horizon).max(1);
    for y in sky.horizon..sky.pixel_h {
        let raw = f64::from(y - sky.horizon) / f64::from(ground_rows - 1).max(1.0);
        let banded = ((raw * 6.0).floor() / 6.0).clamp(0.0, 1.0);
        pixels.fill_rect(
            0,
            y,
            width,
            1,
            colors.ground_top.lerp(colors.ground_bottom, banded),
        );
    }
    pixels.fill_rect(
        0,
        sky.horizon,
        width,
        1,
        colors.ground_top.lerp(WHITE, 0.25),
    );

    // A few soft tufts so the field does not feel like a flat rectangle.
    let hx = pixels.horizontal_scale();
    let tufts = (width / (8 * hx)).max(4);
    for index in 0..tufts {
        let h1 = hash2(index, 61);
        let h2 = hash2(index, 67);
        let x = (h1 % width.max(1) as u32) as i32;
        let y = sky.horizon + 2 + (h2 % (ground_rows - 4).max(1) as u32) as i32;
        let color = colors.ground_bottom.shade(0.9);
        pixels.blend(x, y, color, 0.7);
        pixels.blend(x + hx, y - 1, color, 0.55);
        pixels.blend(x + 2 * hx, y, color, 0.6);
    }
}

fn draw_flowers(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    horizon: i32,
    pixel_h: i32,
    width: i32,
    ambient_t: f64,
) {
    let hx = pixels.horizontal_scale();
    let count = (width / (13 * hx)).max(4);
    let band = (pixel_h - horizon - 5).max(2);
    for index in 0..count {
        let h1 = hash2(index, 71);
        let h2 = hash2(index, 73);
        let margin = 4 * hx;
        let fx = margin + (h1 % (width - margin * 2).max(1) as u32) as i32;
        let fy = horizon + 3 + (h2 % band as u32) as i32;
        let sway =
            ((ambient_t * 1.3 + index as f64 * 0.8).sin() * 1.1 * f64::from(hx)).round() as i32;
        let x = fx + sway;
        let big = h2.is_multiple_of(3);
        let petal = if h2.is_multiple_of(2) {
            colors.flower
        } else {
            colors.flower_alt
        };
        let stem = colors.ground_bottom.shade(0.8);
        pixels.blend_rect(x, fy + 1, hx, 1, stem, 0.8);
        pixels.blend_rect(x, fy + 3, hx, 1, stem, 0.7);

        pixels.fill_rect(x, fy, hx, 1, colors.flower_center);
        for (dx, dy) in [(-hx, 0), (hx, 0), (0, -1), (0, 1)] {
            pixels.fill_rect(x + dx, fy + dy, hx, 1, petal);
        }
        if big {
            for (dx, dy) in [(-hx, -1), (hx, -1), (-hx, 1), (hx, 1)] {
                pixels.blend_rect(x + dx, fy + dy, hx, 1, petal, 0.85);
            }
        }
    }
}

fn draw_petals(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    horizon: i32,
    width: i32,
    ambient_t: f64,
    night: f64,
) {
    let alpha = 1.0 - night;
    if alpha < 0.05 {
        return;
    }
    let hx = pixels.horizontal_scale();
    let count = 11;
    for index in 0..count {
        let h1 = hash2(index, 83);
        let h2 = hash2(index, 89);
        let x = ((fraction(h1) * f64::from(width)
            + ambient_t * 4.0 * f64::from(hx)
            + (ambient_t * 1.3 + index as f64).sin() * 11.0 * f64::from(hx))
        .rem_euclid(f64::from(width))) as i32;
        let speed = 4.0 + fraction(h2) * 5.0;
        let y = ((fraction(h2) * f64::from(horizon) + ambient_t * speed)
            .rem_euclid(f64::from(horizon))) as i32;
        pixels.blend_rect(x, y, hx, 1, colors.petal, alpha);
        pixels.blend_rect(x + hx, y, hx, 1, colors.petal, alpha * 0.6);
        if index % 3 == 0 {
            pixels.blend_rect(x, y + 1, hx, 1, colors.petal, alpha * 0.5);
        }
    }
}

fn draw_fireflies(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    horizon: i32,
    pixel_h: i32,
    width: i32,
    ambient_t: f64,
    night: f64,
) {
    if night < 0.06 {
        return;
    }
    let hx = pixels.horizontal_scale();
    let count = 12;
    let top = horizon + 2;
    let band = (pixel_h - top - 3).max(2);
    for index in 0..count {
        let h1 = hash2(index, 97);
        let h2 = hash2(index, 101);
        let margin = 4 * hx;
        let x = margin
            + (h1 % (width - margin * 2).max(1) as u32) as i32
            + ((ambient_t * 1.1 + index as f64).sin() * 3.0 * f64::from(hx)).round() as i32;
        let y = top
            + (h2 % band as u32) as i32
            + ((ambient_t * 1.7 + index as f64 * 0.7).cos() * 2.0).round() as i32;
        let pulse = 0.35 + 0.65 * (ambient_t * 2.1 + index as f64).sin().abs();
        let alpha = night * pulse;
        pixels.blend_rect(x, y, hx, 1, colors.firefly, alpha);
        pixels.blend_rect(x + hx, y, hx, 1, colors.firefly, alpha * 0.35);
        pixels.blend_rect(x, y - 1, hx, 1, colors.firefly, alpha * 0.3);
    }
}

fn draw_shadow(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    metrics: Metrics,
    ground_y: i32,
    pet_t: f64,
    game: &Game,
    reduce_motion: bool,
) {
    let hop = if game.stage == Stage::Egg || !game.alive || reduce_motion {
        0.0
    } else {
        (pet_t * 2.0).sin().max(0.0) * 1.5 * f64::from(metrics.scale)
    };
    let (rx_factor, alpha) = if game.sprite_set().floats() {
        (0.24, 0.24)
    } else {
        (0.30, 0.34)
    };
    let rx = ((metrics.width as f64) * rx_factor * (1.0 - hop * 0.06)).round() as i32;
    let ry = (2 * metrics.scale).max(2);
    pixels.ellipse_blend(
        metrics.center_x,
        ground_y,
        rx.max(3 * metrics.hscale),
        ry,
        colors.shadow,
        alpha,
    );
}

fn draw_walk_dust(
    pixels: &mut PixelCanvas,
    colors: &Colors,
    pet: Metrics,
    ground_y: i32,
    wander: f64,
    direction: f64,
) {
    if direction == 0.0 {
        return;
    }
    let s = pet.scale;
    let sf = f64::from(s);
    let hx = pixels.horizontal_scale();
    for index in 0..3 {
        let phase = (wander * 2.3 + index as f64 * 0.31).rem_euclid(1.0);
        let alpha = (1.0 - phase) * 0.5;
        let travel = f64::from(pet.width) * 0.36 + phase * 10.0 * sf * f64::from(hx);
        let x = pet.center_x + (direction * travel).round() as i32;
        let y = ground_y - (1 + index % 2) * s - (phase * 2.5 * sf) as i32;
        pixels.blend_rect(x, y, (s * hx).max(1), s.max(1), colors.cloud, alpha);
    }
}

#[derive(Debug, Clone, Copy)]
struct PetPose {
    metrics: Metrics,
    waking_happy: bool,
}

fn pet_pose(
    metrics: Metrics,
    game: &Game,
    effect: Option<Effect>,
    pet_t: f64,
    wander: f64,
    walk: WalkFrame,
    reduce_motion: bool,
) -> PetPose {
    let s = metrics.scale;
    let sf = f64::from(s);
    let hx = metrics.hscale;
    let mut dx = 0.0_f64;
    let mut dy = 0.0_f64;
    let alive = game.alive;
    let waking_happy = alive
        && !game.asleep
        && effect.is_some_and(|effect| {
            matches!(
                effect.kind,
                EffectKind::Pet | EffectKind::Treat | EffectKind::Play
            ) && effect.age < effect.duration * 0.55
        });
    let hopping = alive
        && !game.asleep
        && effect.is_some_and(|effect| {
            matches!(
                effect.kind,
                EffectKind::Meal
                    | EffectKind::Treat
                    | EffectKind::Clean
                    | EffectKind::Medicine
                    | EffectKind::Train
                    | EffectKind::Pet
                    | EffectKind::Play
                    | EffectKind::Hatch
                    | EffectKind::Evolve
            )
        });

    if alive && game.stage != Stage::Egg {
        let floats = game.sprite_set().floats();
        if game.asleep {
            dy = (pet_t * 1.2).sin() * 0.6 * sf;
            if floats {
                dy -= 1.0 * sf;
            }
        } else {
            if floats {
                let hover = if walk.walking {
                    1.9 + (wander * 4.0).sin() * 0.45
                } else {
                    1.7 + (pet_t * 2.0).sin() * 0.45
                };
                dy -= hover * sf;
                if walk.walking {
                    dx += (wander * 4.0).sin() * 0.3 * sf;
                }
            } else if walk.walking {
                let step = (wander * 8.0).sin().abs();
                dy -= step * 1.2 * sf;
                dx += (wander * 4.0).sin() * 0.35 * sf;
            } else {
                dy = (pet_t * 2.0).sin() * 0.8 * sf;
                if game.mood() == "Happy" && effect.is_none() {
                    dy -= (pet_t * 4.0).sin().abs() * 1.4 * sf;
                }
                if walk.facing == Facing::Front
                    && effect.is_none()
                    && walk.pause_t > 0.0
                    && walk.pause_t < 0.32
                {
                    let u = walk.pause_t / 0.32;
                    dy -= (u * PI).sin() * 1.6 * sf;
                }
            }
            if hopping && let Some(effect) = effect {
                let progress = (effect.age / effect.duration).clamp(0.0, 1.0);
                let height = match effect.kind {
                    EffectKind::Hatch | EffectKind::Evolve => 6.0,
                    EffectKind::Pet | EffectKind::Treat | EffectKind::Play => 4.0,
                    EffectKind::Train => 3.0,
                    EffectKind::Clean => 2.0,
                    EffectKind::Meal => 1.5,
                    EffectKind::Medicine => 1.0,
                };
                dy -= (progress * PI).sin().abs() * height * sf;
                match effect.kind {
                    EffectKind::Clean => dx += (progress * TAU * 2.0).sin() * 2.0 * sf,
                    EffectKind::Medicine | EffectKind::Train if !reduce_motion => {
                        dx += (progress * PI * 10.0).sin() * 0.8 * sf;
                    }
                    _ => {}
                }
            }
            if game.sick && !reduce_motion {
                dx += (pet_t * 17.0).sin() * 0.9 * sf;
                dy += 0.6;
            }
        }
    }

    // Align the pet to the cell pixel grid so HD quadrant cells never split
    // an art column across two neighboring pixels.
    let mut ox = metrics.center_x - metrics.width / 2 + (dx * f64::from(hx)).round() as i32;
    ox -= ox.rem_euclid(hx);
    let oy = metrics.base_top + dy.round() as i32;
    PetPose {
        metrics: Metrics {
            center_x: ox + metrics.width / 2,
            base_top: oy,
            width: metrics.width,
            height: metrics.height,
            scale: s,
            hscale: hx,
            zoom: metrics.zoom,
        },
        waking_happy,
    }
}

/// Maps art-grid cells onto the pet's current on-screen rectangle. Horizontal
/// edges land on whole terminal columns (times the pixel mode's horizontal
/// scale) so HD quadrant cells never split an art column, while vertical edges
/// use the real pixel rows. Growing for the foreground only ever widens cells,
/// so no art row or column is dropped.
#[derive(Debug, Clone, Copy)]
struct PetProjection {
    left: i32,
    top: i32,
    hscale: i32,
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
}

fn scaled_edge(position: i32, destination: i32, source: i32) -> i32 {
    let product = position.unsigned_abs() * destination.unsigned_abs() + source.unsigned_abs() / 2;
    let rounded = (product / source.unsigned_abs()) as i32;
    if position * source < 0 {
        -rounded
    } else {
        rounded
    }
}

impl PetProjection {
    fn new(sprite: &PetSprite, metrics: Metrics) -> Self {
        let hscale = metrics.hscale;
        let left = (metrics.center_x - metrics.width / 2).div_euclid(hscale);
        Self {
            left,
            top: metrics.base_top,
            hscale,
            src_w: sprite.width.max(1),
            src_h: sprite.height.max(1),
            dst_w: metrics.width / hscale,
            dst_h: metrics.height,
        }
    }

    fn paint(&self, pixels: &mut PixelCanvas, art_x: i32, art_y: i32, color: Rgb) {
        let x0 = scaled_edge(art_x, self.dst_w, self.src_w);
        let x1 = scaled_edge(art_x + 1, self.dst_w, self.src_w);
        let y0 = scaled_edge(art_y, self.dst_h, self.src_h);
        let y1 = scaled_edge(art_y + 1, self.dst_h, self.src_h);
        pixels.fill_rect(
            (self.left + x0) * self.hscale,
            self.top + y0,
            (x1 - x0) * self.hscale,
            y1 - y0,
            color,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_pet(
    pixels: &mut PixelCanvas,
    sprite: &PetSprite,
    game: &Game,
    trinkets_worn: &WornTrinkets,
    anim: f64,
    pet_t: f64,
    pose: PetPose,
    view: SpriteView,
    flip: bool,
    wander: f64,
    walk: WalkFrame,
) -> Metrics {
    let metrics = pose.metrics;
    let s = metrics.scale;
    let sf = f64::from(s);
    let projection = PetProjection::new(sprite, metrics);
    let alive = game.alive;
    let egg_urgent = game.stage == Stage::Egg && game.age >= HATCH_CRACK_AGE;
    let egg_angle = if egg_urgent { 7.5 } else { 3.2 };
    let egg_amp = if egg_urgent { 0.26 } else { 0.11 };

    let closed = !alive || game.asleep || pose.waking_happy || blinking(pet_t);
    let sick_tint = alive && game.sick && !game.asleep;
    let eyes = sprite.eye_clusters();
    let center_row = f64::from(sprite.height) * 0.5;
    let cx = sprite.width / 2;

    let map_x = |art_x: i32| -> i32 {
        if flip {
            sprite.width - 1 - art_x
        } else {
            art_x
        }
    };
    let row_shift = |art_y: i32| -> i32 {
        if game.stage == Stage::Egg {
            (((f64::from(art_y) - center_row) * egg_amp * (anim * egg_angle).sin()) * sf).round()
                as i32
        } else if walk.walking && view.is_side() {
            (((f64::from(art_y) - center_row) * 0.085 * (wander * 4.0).sin()) * sf).round() as i32
        } else {
            0
        }
    };

    let rig = (alive && game.stage != Stage::Egg).then(|| PetRig::from_sprite(sprite, view));
    if let Some(rig) = &rig {
        for slot in [
            TrinketSlot::Outfit,
            TrinketSlot::Accessory,
            TrinketSlot::Head,
        ] {
            let Some(id) = trinkets_worn[slot.index()] else {
                continue;
            };
            let Some(fitted) = fit_trinket_back(rig, id, view) else {
                continue;
            };
            draw_trinket(pixels, sprite, &fitted, projection, flip, &row_shift);
        }
    }

    for (art_y, row) in sprite.rows.iter().enumerate() {
        let shift = row_shift(art_y as i32);
        for (art_x, ch) in row.chars().enumerate() {
            let mapped = if ch == 'e' || ch == 'w' { 'b' } else { ch };
            let Some(color) = map_pet_color(mapped, &sprite.palette, sick_tint) else {
                continue;
            };
            let draw_x = map_x(art_x as i32);
            projection.paint(pixels, draw_x + shift, art_y as i32, color);
        }
    }

    if alive && !closed {
        for (art_y, row) in sprite.rows.iter().enumerate() {
            let shift = row_shift(art_y as i32);
            for (art_x, ch) in row.chars().enumerate() {
                let color = match ch {
                    'e' => sprite.palette.eye,
                    'w' => sprite.palette.eye_hi,
                    _ => continue,
                };
                projection.paint(pixels, map_x(art_x as i32) + shift, art_y as i32, color);
            }
        }
    } else {
        for eye in &eyes {
            let shift = row_shift(eye.max_y);
            for art_x in eye.min_x..=eye.max_x {
                projection.paint(pixels, map_x(art_x) + shift, eye.max_y, sprite.palette.eye);
            }
        }
    }

    if egg_urgent && alive {
        let crack = [(cx, 5), (cx - 1, 6), (cx, 7), (cx + 1, 8), (cx, 9)];
        let shift = row_shift(7);
        for (art_x, art_y) in crack {
            projection.paint(pixels, map_x(art_x) + shift, art_y, sprite.palette.outline);
        }
    }

    if game.stage == Stage::Elder && alive && trinkets_worn[TrinketSlot::Head.index()].is_none() {
        let shift = row_shift(1);
        for art_x in (cx - 3)..=(cx + 3) {
            projection.paint(pixels, map_x(art_x) + shift, 2, sprite.palette.gold);
        }
        for art_x in [cx - 3, cx, cx + 3] {
            projection.paint(pixels, map_x(art_x) + shift, 1, sprite.palette.gold);
        }
        projection.paint(pixels, map_x(cx) + shift, 2, sprite.palette.gem);
    }

    if let Some(rig) = &rig {
        for slot in [
            TrinketSlot::Outfit,
            TrinketSlot::Accessory,
            TrinketSlot::Head,
        ] {
            let Some(id) = trinkets_worn[slot.index()] else {
                continue;
            };
            let fitted = fit_trinket(rig, id, view);
            draw_trinket(pixels, sprite, &fitted, projection, flip, &row_shift);
        }
    }

    metrics
}

#[allow(clippy::too_many_arguments)]
fn draw_trinket(
    pixels: &mut PixelCanvas,
    sprite: &PetSprite,
    fitted: &FittedLayer,
    projection: PetProjection,
    flip: bool,
    row_shift: &impl Fn(i32) -> i32,
) {
    for cell in &fitted.cells {
        let mapped = if flip {
            sprite.width - 1 - cell.x
        } else {
            cell.x
        };
        projection.paint(pixels, mapped + row_shift(cell.y), cell.y, cell.color);
    }
}

/// Draw a still, front-facing companion preview as half-block cells.
/// Used by the Journal's Closet page so try-on matches the meadow renderer.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_pet_preview(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    rows: i32,
    game: &Game,
    models: &ModelLibrary,
    worn: &WornTrinkets,
) {
    draw_pet_preview_view(
        canvas,
        x,
        y,
        width,
        rows,
        game,
        models,
        worn,
        SpriteView::Front,
    );
}

/// Same preview renderer with an explicit view, used by visual QA sheets.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_pet_preview_view(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    rows: i32,
    game: &Game,
    models: &ModelLibrary,
    worn: &WornTrinkets,
    view: SpriteView,
) {
    if width < 8 || rows < 5 {
        return;
    }
    let paper = Rgb::hex(0xFFF8EB);
    let mut pixels = PixelCanvas::new(width, rows * 2, paper);
    let sprite = if view == SpriteView::Front {
        sprite_for(game, models)
    } else {
        sprite_for_view(game, view, models)
    };
    // The Closet passes larger boxes on roomy terminals; render crisper
    // pixel art there instead of stretching the 1x preview.
    let scale = if width >= 57 && rows >= 30 {
        3
    } else if width >= 40 && rows >= 20 {
        2
    } else {
        1
    };
    let base_left = ((width - sprite.width * scale) / 2).max(0);
    let base_top = ((rows * 2 - sprite.height * scale).max(0)) / 2;
    let metrics = Metrics {
        center_x: base_left + sprite.width * scale / 2,
        base_top,
        width: sprite.width * scale,
        height: sprite.height * scale,
        scale,
        hscale: 1,
        zoom: 1.0,
    };
    let pose = PetPose {
        metrics,
        waking_happy: false,
    };
    let walk = WalkFrame::still();
    draw_pet(
        &mut pixels,
        &sprite,
        game,
        worn,
        0.0,
        0.0,
        pose,
        view,
        false,
        0.0,
        walk,
    );
    for cell_y in 0..rows {
        for cell_x in 0..width {
            let top = pixels.get(cell_x, cell_y * 2).unwrap_or(paper).color();
            let bottom = pixels.get(cell_x, cell_y * 2 + 1).unwrap_or(paper).color();
            canvas.paint(x + cell_x, y + cell_y, '▀', top, bottom, false);
        }
    }
}

pub(crate) fn map_pet_color(
    ch: char,
    palette: &super::sprites::Palette,
    sick: bool,
) -> Option<Rgb> {
    let color = match ch {
        'o' => palette.outline,
        'b' => palette.body,
        'l' => palette.light,
        'd' => palette.shade,
        'p' => palette.belly,
        'c' => palette.cheek,
        'a' => palette.accent,
        'h' => palette.accent_hi,
        'm' => palette.mouth,
        _ => return None,
    };
    if sick && ch != 'o' {
        Some(color.lerp(SICK_TINT, 0.30))
    } else {
        Some(color)
    }
}

fn paint_art_pixel(pixels: &mut PixelCanvas, x: i32, y: i32, scale: i32, color: Rgb) {
    let width = scale * pixels.horizontal_scale();
    pixels.fill_rect(x, y, width, scale, color);
}

fn blinking(t: f64) -> bool {
    let phase = (t + 0.7) % 4.3;
    phase > 4.12
}

fn draw_fairy(pixels: &mut PixelCanvas, pet: Metrics, ambient_t: f64) {
    let sf = f64::from(pet.scale);
    let angle = ambient_t * 0.45 + 0.55;
    let fx = pet.center_x + (angle.cos() * f64::from(pet.width) * 0.95) as i32;
    let fy = pet.base_top
        + (f64::from(pet.height) * 0.28) as i32
        + (ambient_t * 1.9).sin().mul_add(3.0 * sf, 0.0) as i32
        - (angle.sin() * 3.0 * sf) as i32;
    let flap = if (ambient_t * 11.0).sin() > 0.0 {
        -1
    } else {
        1
    };
    let wing = Rgb::hex(0xFFC4E0);
    let core = Rgb::hex(0xFFF6C8);
    let hx = pixels.horizontal_scale();

    pixels.blend_rect(
        fx - 2 * pet.scale * hx,
        fy + flap * pet.scale,
        pet.scale * hx,
        1,
        wing,
        0.85,
    );
    pixels.blend_rect(
        fx + 2 * pet.scale * hx,
        fy + flap * pet.scale,
        pet.scale * hx,
        1,
        wing,
        0.85,
    );
    pixels.sparkle(fx, fy, GOLD, 2 * pet.scale, 0.65);
    pixels.fill_rect(fx, fy, pet.scale * hx, pet.scale, core);
}

fn draw_halo(pixels: &mut PixelCanvas, pet: Metrics, sprite: &PetSprite) {
    if pet.base_top < 5 * pet.scale {
        return;
    }
    let cy = pet.base_top - 3 * pet.scale;
    let rx = 5 * pet.scale * pet.hscale;
    let ry = (1.5 * f64::from(pet.scale)).round() as i32;
    for step in 0..20 {
        let angle = f64::from(step) / 20.0 * TAU;
        let x = pet.center_x + (angle.cos() * f64::from(rx)).round() as i32;
        let y = cy + (angle.sin() * f64::from(ry.max(1))).round() as i32;
        pixels.blend(x, y, sprite.palette.gold, 0.9);
    }
}

fn draw_effect(
    pixels: &mut PixelCanvas,
    kind: EffectKind,
    progress: f64,
    pet: Metrics,
    ambient_t: f64,
    _reduce_motion: bool,
) {
    let s = pet.scale;
    let sf = f64::from(s);
    let hxf = f64::from(pet.hscale);
    let px_w = s * pet.hscale;
    let fade = (1.0 - progress).clamp(0.0, 1.0);
    let cx = pet.center_x;

    match kind {
        EffectKind::Meal => {
            for index in 0..8 {
                let h1 = hash2(index, 201);
                let h2 = hash2(index, 203);
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                let x = cx
                    + (side * (f64::from(pet.width) * 0.45 + progress * 16.0 * sf * hxf)
                        + (fraction(h1) - 0.5) * 8.0 * sf * hxf) as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.55) as i32
                    - ((progress * 13.0 - progress * progress * 8.0) * sf) as i32
                    + (fraction(h2) * 8.0 * sf) as i32;
                let color = match index % 3 {
                    0 => GOLD,
                    1 => COOKIE,
                    _ => WHITE,
                };
                if fade > 0.08 {
                    pixels.fill_rect(x, y, px_w, s, color);
                }
            }
        }
        EffectKind::Treat | EffectKind::Pet => {
            let count = if kind == EffectKind::Treat { 4 } else { 3 };
            for index in 0..count {
                let start = index as f64 * 0.09;
                if progress < start {
                    continue;
                }
                let local = ((progress - start) / (1.0 - start)).clamp(0.0, 1.0);
                let x = cx
                    + ((index as f64 - (count as f64 - 1.0) * 0.5) * f64::from(pet.width) * 0.30
                        + (ambient_t * 2.4 + index as f64).sin() * 4.0 * sf * hxf)
                        as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.15) as i32
                    - (local * (18.0 + index as f64 * 3.0) * sf) as i32;
                if local < 0.94 {
                    draw_heart(
                        pixels,
                        x,
                        y,
                        s,
                        if index % 2 == 0 { HEART } else { HEART_LIGHT },
                    );
                }
            }
            for index in 0..3 {
                let x = cx + ((index as f64 - 1.0) * f64::from(pet.width) * 0.62) as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.28) as i32
                    - (progress * 12.0 * sf) as i32;
                pixels.sparkle(x, y, GOLD, s, fade * 0.9);
            }
        }
        EffectKind::Clean => {
            for index in 0..10 {
                let h1 = hash2(index, 301);
                let h2 = hash2(index, 307);
                let side = fraction(h1) - 0.5;
                let x = cx + (side * f64::from(pet.width) * 1.3) as i32;
                let base = pet.base_top
                    + (f64::from(pet.height) * 0.8) as i32
                    + (fraction(h2) * f64::from(pet.height) * 0.25) as i32;
                let y = base - (progress * (18.0 + fraction(h2) * 16.0) * sf) as i32
                    + ((ambient_t * 4.0 + index as f64).sin() * 2.0 * sf) as i32;
                let radius = ((1.0 + fraction(h2) * 2.0) * sf).round() as i32;
                if fade > 0.06 {
                    draw_bubble_px(pixels, x, y, radius.max(1), progress * TAU + index as f64);
                }
            }
            for index in 0..4 {
                let x = cx + ((index as f64 - 1.5) * f64::from(pet.width) * 0.5) as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.3) as i32
                    - (progress * 10.0 * sf) as i32;
                pixels.sparkle(x, y, AQUA, s, fade);
            }
        }
        EffectKind::Medicine => {
            for index in 0..5 {
                let h1 = hash2(index, 401);
                let x = cx + ((fraction(h1) - 0.5) * f64::from(pet.width) * 1.1) as i32;
                let y = pet.base_top + (f64::from(pet.height) * 0.6) as i32
                    - (progress * (12.0 + index as f64 * 2.0) * sf) as i32;
                let color = if index % 2 == 0 { MINT } else { GOLD };
                pixels.sparkle(x, y, color, (1 + s / 2).min(2), fade * 0.95);
            }
        }
        EffectKind::Train => {
            for index in 0..5 {
                let angle = ambient_t * 3.2 + index as f64 * TAU / 5.0;
                let x = cx + (angle.cos() * f64::from(pet.width) * 0.75) as i32;
                let y = pet.base_top
                    + (f64::from(pet.height) * 0.42) as i32
                    + (angle.sin() * f64::from(pet.height) * 0.28) as i32
                    - (progress * 6.0 * sf) as i32;
                pixels.sparkle(x, y, GOLD, s, fade);
                pixels.sparkle(x, y, LAVENDER, (s - 1).max(1), fade * 0.6);
            }
        }
        EffectKind::Play => {
            let confetti = [HEART, GOLD, AQUA, LAVENDER, WHITE, HEART_LIGHT];
            for index in 0..20 {
                let h1 = hash2(index, 501);
                let h2 = hash2(index, 503);
                let x = cx
                    + ((fraction(h1) - 0.5) * f64::from(pet.width) * 2.1
                        + (progress * 7.0 + index as f64).sin() * 3.0 * sf * hxf)
                        as i32;
                let y = pet.base_top - (10.0 * sf) as i32
                    + (progress * (f64::from(pet.height) + 28.0 * sf)) as i32
                    + (fraction(h2) * 10.0 * sf) as i32;
                if progress < 0.97 {
                    let color = confetti[index as usize % confetti.len()];
                    pixels.fill_rect(x, y, px_w, s.max(1), color);
                }
            }
        }
        EffectKind::Hatch | EffectKind::Evolve => {
            let confetti = [HEART, GOLD, AQUA, LAVENDER, WHITE, HEART_LIGHT];
            let count = if kind == EffectKind::Evolve { 28 } else { 22 };
            for index in 0..count {
                let h1 = hash2(index, 601);
                let angle = index as f64 / count as f64 * TAU + 0.35;
                let speed = 12.0 + fraction(h1) * 22.0;
                let distance = progress.sqrt() * speed * sf;
                let x = cx + (angle.cos() * distance * hxf) as i32;
                let y = pet.base_top
                    + (f64::from(pet.height) * 0.5) as i32
                    + (angle.sin() * distance * 0.8) as i32
                    + (progress * progress * 8.0 * sf) as i32;
                if fade > 0.04 {
                    pixels.fill_rect(
                        x,
                        y,
                        px_w,
                        s.max(1),
                        confetti[index as usize % confetti.len()],
                    );
                }
            }
            for index in 0..6 {
                let angle = index as f64 / 6.0 * TAU + progress * 2.0;
                let distance = (10.0 + progress * f64::from(pet.width) * 0.9) * sf;
                let x = cx + (angle.cos() * distance * hxf) as i32;
                let y = pet.base_top
                    + (f64::from(pet.height) * 0.5) as i32
                    + (angle.sin() * distance * 0.65) as i32;
                pixels.sparkle(x, y, WHITE, s, fade);
            }
        }
    }
}

fn draw_heart(pixels: &mut PixelCanvas, cx: i32, cy: i32, scale: i32, color: Rgb) {
    let mask = AssetId::Heart.rows();
    let hx = pixels.horizontal_scale();
    let width = scale * hx;
    for (row, line) in mask.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == 'X' {
                pixels.fill_rect(
                    cx + (col as i32 - 2) * width,
                    cy + row as i32 * scale,
                    width,
                    scale,
                    color,
                );
            }
        }
    }
}

fn draw_bubble_px(pixels: &mut PixelCanvas, cx: i32, cy: i32, radius: i32, phase: f64) {
    let hx = f64::from(pixels.horizontal_scale());
    for step in 0..14 {
        let angle = f64::from(step) / 14.0 * TAU + phase;
        let x = cx + (angle.cos() * f64::from(radius) * hx).round() as i32;
        let y = cy + (angle.sin() * f64::from(radius) * 0.85).round() as i32;
        pixels.blend(x, y, BUBBLE, 0.9);
    }
    pixels.blend(
        cx - (f64::from(radius) * hx / 2.0).round() as i32,
        cy - radius / 2,
        WHITE,
        0.9,
    );
}

fn fraction(hash: u32) -> f64 {
    f64::from(hash) / f64::from(u32::MAX)
}

fn wrap_text(text: &str, width: usize, max_lines: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let word_len = word.chars().count();
        let current_len = current.chars().count();
        let needed = if current.is_empty() {
            word_len
        } else {
            current_len + 1 + word_len
        };
        if needed <= width || current.is_empty() {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            let keep = width.saturating_sub(3);
            let mut shortened: String = last.chars().take(keep).collect();
            shortened.push_str("...");
            *last = shortened;
        }
    }
    lines
}

fn backdrop_shade(canvas: &Canvas, x: i32, y: i32) -> Option<C> {
    let C::Rgb { r, g, b } = canvas.get(x, y)?.bg else {
        return None;
    };
    let shade = |value: u8| (f64::from(value) * 0.78).round() as u8;
    Some(C::Rgb {
        r: shade(r),
        g: shade(g),
        b: shade(b),
    })
}

#[allow(clippy::too_many_arguments)]
fn draw_bubble_at(
    canvas: &mut Canvas,
    offset_x: i32,
    scene_top: i32,
    width: i32,
    pet: Metrics,
    text: &str,
    hscale: i32,
    edge: C,
) {
    let max_inner = (width - 10).clamp(16, 42) as usize;
    let lines = wrap_text(text, max_inner, 2);
    if lines.is_empty() {
        return;
    }
    let inner_w = lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(1)
        .max(1) as i32;
    let bubble_w = inner_w + 6;
    let bubble_h = lines.len() as i32 + 2;
    let pet_top_rel = (pet.base_top.max(0)) / 2;
    let top_rel = (pet_top_rel - lines.len() as i32 - 3).max(1);
    let bottom_rel = top_rel + bubble_h - 1;
    let tail_rel = bottom_rel + 1;
    let pet_col = pet.center_x / hscale.max(1);
    let local_x = (pet_col - bubble_w / 2).clamp(1, (width - bubble_w - 1).max(1));
    let x = offset_x + local_x;
    let tail_x = offset_x + pet_col.clamp(local_x + 2, (local_x + bubble_w - 3).max(local_x + 2));
    let y = scene_top + top_rel;

    let paper = PAPER.color();
    let ink = INK.color();
    let shadow = BUBBLE_SHADOW.color();

    // A soft drop shadow tinted from whatever sky or meadow sits behind the
    // note makes the bubble feel lifted out of the scene instead of pasted on.
    let shadow_x = x + bubble_w;
    for row in y + 1..=y + bubble_h {
        if let Some(bg) = backdrop_shade(canvas, shadow_x, row) {
            canvas.paint(shadow_x, row, '▌', shadow, bg, false);
        }
    }
    for col in x + 2..x + bubble_w {
        if col == tail_x {
            continue;
        }
        if let Some(bg) = backdrop_shade(canvas, col, y + bubble_h) {
            canvas.paint(col, y + bubble_h, '▀', shadow, bg, false);
        }
    }

    canvas.fill_rect(x, y, bubble_w, bubble_h, ' ', ink, paper);
    let right = x + bubble_w - 1;
    let bottom = y + bubble_h - 1;
    canvas.paint(x, y, '╭', edge, paper, false);
    canvas.paint(right, y, '╮', edge, paper, false);
    canvas.paint(x, bottom, '╰', edge, paper, false);
    canvas.paint(right, bottom, '╯', edge, paper, false);
    for col in x + 1..right {
        canvas.paint(col, y, '─', edge, paper, false);
        canvas.paint(col, bottom, '─', edge, paper, false);
    }
    for row in y + 1..bottom {
        canvas.paint(x, row, '│', edge, paper, false);
        canvas.paint(right, row, '│', edge, paper, false);
    }
    for (index, line) in lines.iter().enumerate() {
        let text_x = x + 3 + (inner_w - line.chars().count() as i32) / 2;
        canvas.text_on(text_x, y + 1 + index as i32, line, ink, paper, true);
    }
    let tail_y = scene_top + tail_rel;
    if let Some(bg) = canvas.get(tail_x, tail_y).map(|cell| cell.bg) {
        canvas.paint(tail_x, tail_y, '▼', edge, bg, true);
    }
}

/// One family's voice for each everyday bubble situation.
struct BubbleVoice {
    sick: &'static str,
    hungry: &'static str,
    sleepy: &'static str,
    dirty: &'static str,
    lonely: &'static str,
    shy: &'static str,
    happy: &'static str,
    tired: &'static str,
    idle: &'static str,
}

const CLASSIC_VOICE: BubbleVoice = BubbleVoice {
    sick: "I don't feel so well...",
    hungry: "My tummy is rumbling...",
    sleepy: "So sleepy...",
    dirty: "I could use a bubble bath!",
    lonely: "Will you play with me?",
    shy: "Hi! I'm glad you're here!",
    happy: "Today is a lovely day!",
    tired: "Maybe a little nap soon...",
    idle: "What shall we do next?",
};

const FLOATY_VOICE: BubbleVoice = BubbleVoice {
    sick: "My wisp feels a little dim...",
    hungry: "A tiny dream snack would be lovely...",
    sleepy: "My wisp is getting sleepy...",
    dirty: "A soft cloud bath sounds nice...",
    lonely: "Will you drift beside me for a while?",
    shy: "Hello, new friend... I'm glad you're here.",
    happy: "The clouds are extra soft today...",
    tired: "Maybe I'll float a little lower...",
    idle: "I wonder where the wisp is going...",
};

const EMBER_VOICE: BubbleVoice = BubbleVoice {
    sick: "My flame is burning low...",
    hungry: "My fire needs a little snack...",
    sleepy: "Just resting my paws by the hearth...",
    dirty: "A warm bubbly bath would feel nice...",
    lonely: "Stay close and play with me?",
    shy: "Stay close, okay? I'm glad you're here.",
    happy: "Home feels warm when you're here.",
    tired: "Just resting my paws for a moment...",
    idle: "I'll keep the hearth glowing for us.",
};

const TIDE_VOICE: BubbleVoice = BubbleVoice {
    sick: "The tide inside me feels rough...",
    hungry: "My tummy sounds like the tide!",
    sleepy: "The waves are making me drowsy...",
    dirty: "Time for a splashy bubble bath!",
    lonely: "Play with me? I'll do a little dance!",
    shy: "Hi! I washed up right beside you!",
    happy: "Let's make a splash today!",
    tired: "Five more minutes, then a little nap...",
    idle: "I found a shiny thing! Want to see?",
};

const SPROUT_VOICE: BubbleVoice = BubbleVoice {
    sick: "My leaves are feeling a bit droopy...",
    hungry: "A little sunshine and a snack, please.",
    sleepy: "Even gardens need a little rest...",
    dirty: "A fresh sprinkle would be lovely.",
    lonely: "Will you grow and play with me?",
    shy: "I'm glad to grow beside you.",
    happy: "Everything is blooming nicely today.",
    tired: "I'll just settle my roots for a bit...",
    idle: "Let's grow something lovely together.",
};

fn bubble_voice(set: SpriteSet) -> &'static BubbleVoice {
    match set {
        SpriteSet::Classic => &CLASSIC_VOICE,
        SpriteSet::Floaty => &FLOATY_VOICE,
        SpriteSet::Ember => &EMBER_VOICE,
        SpriteSet::Tide => &TIDE_VOICE,
        SpriteSet::Sprout => &SPROUT_VOICE,
    }
}

/// Default friendly line for the bubble when no event has been logged yet.
pub(crate) fn default_bubble(game: &Game) -> String {
    if !game.alive {
        return "I had a lovely time.".to_string();
    }
    if game.stage == Stage::Egg {
        return "Something is wiggling inside...".to_string();
    }
    if game.asleep {
        return "Zzz... sweet dreams...".to_string();
    }
    let voice = bubble_voice(game.sprite_set());
    if game.sick {
        return voice.sick.to_string();
    }
    if game.satiety < 20.0 {
        return voice.hungry.to_string();
    }
    if game.energy < 20.0 {
        return voice.sleepy.to_string();
    }
    if game.hygiene < 20.0 {
        return voice.dirty.to_string();
    }
    if game.happiness < 25.0 {
        return voice.lonely.to_string();
    }
    if game.bond < 20.0 {
        return voice.shy.to_string();
    }
    match game.mood() {
        "Happy" => voice.happy.to_string(),
        "Tired" => voice.tired.to_string(),
        _ => voice.idle.to_string(),
    }
}

/// The pixel-art catching mini-game: a moonlit meadow, falling pixel treats,
/// and a basket with a little catch flash.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_minigame_scene(
    canvas: &mut Canvas,
    graphics: &mut EngineGraphics,
    scene_top: i32,
    scene_rows: i32,
    mini: &MiniGame,
    anim: f64,
    color: bool,
    reduce_motion: bool,
) {
    let cell_w = canvas.width();
    let mode = graphics.mode();
    let night = 0.72;
    let colors = Colors::mix(night);
    let mut pixels = PixelCanvas::for_cells(mode, cell_w, scene_rows.max(1), colors.sky_top);
    let w = pixels.width();
    let pixel_h = pixels.height();
    let hscale = pixels.horizontal_scale();
    let ambient_t = anim * if reduce_motion { 0.25 } else { 1.0 };

    let horizon = ((f64::from(pixel_h) * 0.72).round() as i32).clamp(6, (pixel_h - 6).max(6));
    let ground_y = pixel_h - (pixel_h / 8).max(2);
    let scale = if pixel_h >= 60 && cell_w >= 100 { 2 } else { 1 };
    let sky = Sky {
        horizon,
        pixel_h,
        scale,
    };

    draw_sky(&mut pixels, &colors, &sky);
    draw_stars(&mut pixels, &colors, &sky, ambient_t, night);
    draw_celestial(&mut pixels, &colors, &sky, night);
    draw_clouds(&mut pixels, &colors, &sky, ambient_t, night);
    draw_hills(&mut pixels, &colors, &sky);
    draw_ground(&mut pixels, &colors, &sky);
    draw_flowers(&mut pixels, &colors, horizon, pixel_h, w, ambient_t);
    draw_fireflies(&mut pixels, &colors, horizon, pixel_h, w, ambient_t, night);

    let margin = if cell_w >= 100 {
        18
    } else if cell_w >= 70 {
        8
    } else {
        5
    } * hscale;
    let span = f64::from((w - margin * 2).max(1));
    let columns = (MINI_COLUMNS.max(2) - 1) as f64;
    let column_x =
        |col: f64| -> i32 { margin + (col.clamp(0.0, columns) / columns * span).round() as i32 };
    let top_y = (f64::from(pixel_h) * 0.12).round() as i32;
    let catch_y = (ground_y - 5 * scale).max(top_y + 12 * scale);

    for item in &mini.items {
        let px = column_x(item.col as f64);
        let progress = (item.y / MINI_ROWS).clamp(0.0, 1.0);
        let py = top_y + ((catch_y - top_y) as f64 * progress).round() as i32;
        let trail = item_color(item.kind);
        pixels.blend_rect(px, py - 2 * scale, hscale, 1, trail, 0.35);
        pixels.blend_rect(px, py - 4 * scale, hscale, 1, trail, 0.18);
        if item.kind == ItemKind::Golden {
            pixels.sparkle(px + 3 * scale * hscale, py - 3 * scale, GOLD, scale, 0.8);
        }
        draw_mini_item(&mut pixels, item.kind, px, py, scale);
    }

    let basket_x = column_x(mini.player as f64);
    pixels.ellipse_blend(
        basket_x,
        ground_y,
        6 * scale * hscale,
        (2 * scale).max(2),
        colors.shadow,
        0.38,
    );
    draw_basket(&mut pixels, basket_x, ground_y - 6 * scale, scale);

    if let Some(kind) = mini.last_catch {
        let fade = (1.0 - mini.catch_age / 0.45).clamp(0.0, 1.0);
        if fade > 0.02 {
            let burst = match kind {
                ItemKind::Fruit => MINT,
                ItemKind::Star => GOLD,
                ItemKind::Golden => Rgb::hex(0xFFE58A),
                ItemKind::Rock => Rgb::hex(0xFF8FA8),
            };
            let cx = basket_x;
            let cy = catch_y - (8.0 * (1.0 - fade) * f64::from(scale)) as i32;
            pixels.sparkle(cx, cy, burst, 2 + scale, fade);
            for index in 0..4 {
                let angle = index as f64 / 4.0 * TAU + 0.4;
                let radius = (6.0 + (1.0 - fade) * 12.0) * f64::from(scale);
                pixels.fill_rect(
                    cx + (angle.cos() * radius * f64::from(hscale)) as i32,
                    cy + (angle.sin() * radius * 0.7) as i32,
                    scale * hscale,
                    scale,
                    burst,
                );
            }
        }
    }

    if color {
        graphics.render_2d(cell_w, scene_rows.max(1), &pixels.to_rgba());
        graphics.blit(canvas, 0, scene_top);
    } else {
        pixels.blit_mono(canvas, 0, scene_top);
    }
}

fn item_color(kind: ItemKind) -> Rgb {
    match kind {
        ItemKind::Fruit => Rgb::hex(0xFF7FA8),
        ItemKind::Star => Rgb::hex(0xFFD86B),
        ItemKind::Golden => Rgb::hex(0xFFF1A8),
        ItemKind::Rock => Rgb::hex(0x9AA0B8),
    }
}

fn draw_mini_item(pixels: &mut PixelCanvas, kind: ItemKind, cx: i32, cy: i32, scale: i32) {
    let mask = match kind {
        ItemKind::Fruit => AssetId::Fruit.rows(),
        ItemKind::Star | ItemKind::Golden => AssetId::Star.rows(),
        ItemKind::Rock => AssetId::Rock.rows(),
    };
    let hscale = pixels.horizontal_scale();
    let left = cx - 2 * scale * hscale;
    let top = cy - 2 * scale;
    for (row, line) in mask.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match (kind, ch) {
                (ItemKind::Fruit, 'g') => Rgb::hex(0x62C7B5),
                (ItemKind::Fruit, 'r') => Rgb::hex(0xFF7FA8),
                (ItemKind::Fruit, 'w') => Rgb::hex(0xFFD1E3),
                (ItemKind::Fruit, 'd') => Rgb::hex(0xD95886),
                (ItemKind::Star, 'y') => Rgb::hex(0xFFD86B),
                (ItemKind::Star, 'w') => Rgb::hex(0xFFF6D8),
                (ItemKind::Star, 'h') => Rgb::hex(0xFFF6D8),
                (ItemKind::Golden, 'y') => Rgb::hex(0xFFC94D),
                (ItemKind::Golden, 'w') => Rgb::hex(0xFFFFE8),
                (ItemKind::Golden, 'h') => Rgb::hex(0xFFE58A),
                (ItemKind::Rock, 'g') => Rgb::hex(0x9AA0B8),
                (ItemKind::Rock, 'w') => Rgb::hex(0xD8DEEE),
                (ItemKind::Rock, 'd') => Rgb::hex(0x6E7594),
                _ => continue,
            };
            paint_art_pixel(
                pixels,
                left + col as i32 * scale * hscale,
                top + row as i32 * scale,
                scale,
                color,
            );
        }
    }
}

fn draw_basket(pixels: &mut PixelCanvas, cx: i32, top: i32, scale: i32) {
    let basket = AssetId::Basket.rows();
    let hscale = pixels.horizontal_scale();
    let left = cx - 4 * scale * hscale;
    for (row, line) in basket.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                'w' => Rgb::hex(0xFFEED6),
                'b' => Rgb::hex(0xD99A6C),
                'g' => Rgb::hex(0xB8784C),
                _ => continue,
            };
            paint_art_pixel(
                pixels,
                left + col as i32 * scale * hscale,
                top + row as i32 * scale,
                scale,
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_keeps_at_most_two_short_lines() {
        let lines = wrap_text(
            "Mochi loved the game! Score 12. Happiness is up, energy is down.",
            30,
            2,
        );
        assert!(lines.len() <= 2);
        assert!(lines.iter().all(|line| line.chars().count() <= 30));
    }

    #[test]
    fn wrapping_truncates_with_an_ellipsis_when_needed() {
        let text = "one two three four five six seven eight nine ten eleven twelve";
        let lines = wrap_text(text, 12, 2);
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with("..."));
        assert!(lines[1].chars().count() <= 12);
    }

    #[test]
    fn default_bubble_matches_the_pet_state() {
        let mut game = Game::new("Mochi", 1, 1);
        assert!(default_bubble(&game).contains("wiggling"));
        game.stage = Stage::Child;
        game.satiety = 10.0;
        assert!(default_bubble(&game).contains("tummy"));
        game.satiety = 80.0;
        game.asleep = true;
        assert!(default_bubble(&game).contains("Zzz"));
    }

    #[test]
    fn default_bubble_speaks_in_each_family_voice() {
        let mut game = Game::new("Mochi", 1, 1);
        game.stage = Stage::Child;
        game.satiety = 80.0;
        game.happiness = 85.0;
        game.energy = 80.0;
        game.hygiene = 80.0;
        game.bond = 80.0;
        let mut lines = std::collections::HashSet::new();
        for set in SpriteSet::ALL {
            game.set_sprite_set(set);
            let line = default_bubble(&game);
            assert!(
                lines.insert(line.clone()),
                "duplicate line for {set:?}: {line}"
            );
        }
        game.set_sprite_set(SpriteSet::Ember);
        assert!(default_bubble(&game).contains("warm"));
        game.set_sprite_set(SpriteSet::Floaty);
        assert!(default_bubble(&game).contains("clouds"));
        game.set_sprite_set(SpriteSet::Sprout);
        assert!(default_bubble(&game).contains("blooming"));
        game.set_sprite_set(SpriteSet::Tide);
        assert!(default_bubble(&game).contains("splash"));
    }
    #[test]
    fn visible_walk_stills_for_egg_sleep_reduced_motion_and_effects() {
        let mut game = Game::new("Mochi", 1, 1);
        let moving = WalkFrame {
            x: 0.82,
            depth: 0.7,
            facing: Facing::Left,
            walking: true,
            pause_t: 0.0,
        };
        let egg = visible_walk(&game, None, moving, 100, false);
        assert_eq!(egg, WalkFrame::still());

        game.stage = Stage::Child;
        game.asleep = true;
        let asleep = visible_walk(&game, None, moving, 100, false);
        assert_eq!(asleep.facing, Facing::Front);
        assert!(!asleep.walking);
        assert_eq!(asleep.pause_t, 0.0);
        assert_eq!(asleep.x, moving.x);
        assert_eq!(asleep.depth, moving.depth);

        game.asleep = false;
        let calm = visible_walk(&game, None, moving, 100, true);
        assert_eq!(calm, WalkFrame::still());

        let effect = Effect {
            kind: EffectKind::Pet,
            age: 0.4,
            duration: 1.2,
        };
        let care = visible_walk(&game, Some(effect), moving, 100, false);
        assert_eq!(care.facing, Facing::Front);
        assert!(!care.walking);
        assert_eq!(care.x, moving.x);
        assert_eq!(care.depth, moving.depth);

        let tiny = visible_walk(&game, None, moving, 1, false);
        assert_eq!(tiny, WalkFrame::still());
    }

    #[test]
    fn depth_layout_fits_the_ground_band_and_grows_toward_the_front() {
        let layout = depth_layout(36, 42, 22, 1);
        assert!(layout.near_y > layout.far_y);
        assert_eq!(layout.far_y, 35);
        assert!(layout.near_y <= 40);
        assert!((layout.growth - DEPTH_ZOOM).abs() < 1e-9);
        assert!(layout.max_zoom() > 1.0);

        // A cramped meadow may reduce or drop the grow factor, never invert.
        let tiny = depth_layout(17, 22, 30, 1);
        assert!(tiny.growth >= 0.0 && tiny.growth <= DEPTH_ZOOM);
        assert!(tiny.near_y >= tiny.far_y);

        let sprite = PetSprite {
            rows: vec!["ooo".into(), "ooo".into(), "ooo".into(), "ooo".into()],
            width: 3,
            height: 4,
            palette: crate::ui::sprites::Palette {
                outline: Rgb::new(0, 0, 0),
                body: Rgb::new(0, 0, 0),
                light: Rgb::new(0, 0, 0),
                shade: Rgb::new(0, 0, 0),
                belly: Rgb::new(0, 0, 0),
                cheek: Rgb::new(0, 0, 0),
                eye: Rgb::new(0, 0, 0),
                eye_hi: Rgb::new(0, 0, 0),
                accent: Rgb::new(0, 0, 0),
                accent_hi: Rgb::new(0, 0, 0),
                mouth: Rgb::new(0, 0, 0),
                gold: Rgb::new(0, 0, 0),
                gem: Rgb::new(0, 0, 0),
            },
        };
        let back = pet_metrics(120, layout.far_y, &sprite, 2, 2, 60, 1.0);
        let front = pet_metrics(120, layout.near_y, &sprite, 2, 2, 60, layout.max_zoom());
        assert!(front.width > back.width);
        assert!(front.height > back.height);
        assert!(front.base_top > 0);
        assert_eq!(back.width, sprite.width * 2 * 2);
        assert_eq!(back.height, sprite.height * 2);
    }

    #[test]
    fn pet_projection_covers_exact_destination_without_losing_cells() {
        // A 3-column art grid growing from 3 to 4 columns spreads the extra
        // column over whole edges; every art column keeps at least one pixel.
        for dst in [3, 4, 5, 6, 7] {
            let edges: Vec<i32> = (0..=3).map(|x| scaled_edge(x, dst, 3)).collect();
            assert_eq!(edges[0], 0);
            assert_eq!(*edges.last().unwrap(), dst);
            assert!(edges.windows(2).all(|pair| pair[1] > pair[0]));
        }
    }
}
