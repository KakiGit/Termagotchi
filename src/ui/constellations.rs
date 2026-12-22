//! Shared star-sign drawing for the Journal preview, the meadow sky, and the
//! farewell ceremony. Everything here works on the engine's pixel canvas, so
//! every surface gets the same geometry and resolution handling.

use crate::game::star_signs::{STAR_DESIGN_MAX, STAR_DESIGN_MIN, StarPlacement, StarSign};

use super::pixel::{PixelCanvas, Rgb, hash2};

const STAR_SPAN: f64 = (STAR_DESIGN_MAX - STAR_DESIGN_MIN) as f64;
const DESIGN_MID: f32 = (STAR_DESIGN_MAX + STAR_DESIGN_MIN) * 0.5;

pub(crate) const STAR_WARM: Rgb = Rgb::hex(0xFFF3D2);
pub(crate) const STAR_GOLD: Rgb = Rgb::hex(0xF6C56D);
pub(crate) const STAR_COMPANION: Rgb = Rgb::hex(0xC9DDFF);
pub(crate) const STAR_UNLIT: Rgb = Rgb::hex(0x7C88A6);
const STAR_LINE_WARM: Rgb = Rgb::hex(0xD8BE8D);
const STAR_LINE_UNLIT: Rgb = Rgb::hex(0x7B88AD);

/// A pixel rectangle in the coordinate space of a `PixelCanvas`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PixelRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl PixelRect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            x,
            y,
            w: w.max(0),
            h: h.max(0),
        }
    }
}

/// The common frame in which every sign is drawn. Coordinates use equal
/// horizontal and vertical design units; the layout converts those into
/// terminal pixels using the renderer's horizontal scale so the figure keeps
/// its proportions in half-block and HD modes alike.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SignLayout {
    center_x: f64,
    center_y: f64,
    unit: f64,
    hscale: f64,
}

impl SignLayout {
    pub fn fit(pixels: &PixelCanvas, rect: PixelRect) -> Self {
        let hscale = f64::from(pixels.horizontal_scale());
        let width_units = f64::from(rect.w) / hscale;
        let height_units = f64::from(rect.h);
        let unit = (width_units.min(height_units) / STAR_SPAN).max(0.0);
        Self {
            center_x: f64::from(rect.x) + f64::from(rect.w) * 0.5,
            center_y: f64::from(rect.y) + f64::from(rect.h) * 0.5,
            unit,
            hscale,
        }
    }

    pub fn point(&self, design: (f32, f32)) -> (i32, i32) {
        let x = self.center_x + f64::from(design.0 - DESIGN_MID) * self.unit * self.hscale;
        let y = self.center_y + f64::from(design.1 - DESIGN_MID) * self.unit;
        (x.round() as i32, y.round() as i32)
    }

    pub(crate) fn placement_design(
        &self,
        sign: StarSign,
        placement: StarPlacement,
    ) -> Option<(f32, f32)> {
        if placement.principal {
            sign.def().nodes.get(placement.star_index).copied()
        } else {
            sign.companion_point(placement.star_index as u32)
        }
    }

    pub fn unit(&self) -> f64 {
        self.unit
    }
}

/// Optional focus used by the ceremony while a star is arriving.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SignHighlight {
    pub node: Option<usize>,
    pub design: Option<(f32, f32)>,
    /// Extra glow around the target, 0..1+.
    pub glow: f64,
    /// How strongly edges joined to the target warm up, 0..1.
    pub link: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SignRender {
    pub time: f64,
    pub alpha: f64,
    /// 0 freezes twinkles into a calm still frame.
    pub twinkle: f64,
    pub highlight: Option<SignHighlight>,
}

impl Default for SignRender {
    fn default() -> Self {
        Self {
            time: 0.0,
            alpha: 1.0,
            twinkle: 1.0,
            highlight: None,
        }
    }
}

/// Paint the night gradient used behind the Journal preview and ceremony.
pub(crate) fn paint_night(pixels: &mut PixelCanvas, alpha: f64) {
    if alpha <= 0.0 {
        return;
    }
    let width = pixels.width();
    let height = pixels.height();
    let top = Rgb::hex(0x111731);
    let middle = Rgb::hex(0x1C2548);
    let bottom = Rgb::hex(0x332B58);
    for y in 0..height {
        let t = if height <= 1 {
            0.5
        } else {
            f64::from(y) / f64::from(height - 1)
        };
        let color = if t < 0.58 {
            top.lerp(middle, t / 0.58)
        } else {
            middle.lerp(bottom, (t - 0.58) / 0.42)
        };
        for x in 0..width {
            let existing = pixels.get(x, y).unwrap_or(top);
            pixels.set(x, y, existing.lerp(color, alpha));
        }
    }
}

/// A composed scatter of stars for an unpinned preview. It is deliberately
/// calm and deterministic: opening the tab should not flash a new sky.
pub(crate) fn draw_scatter(pixels: &mut PixelCanvas, rect: PixelRect, time: f64, twinkle: f64) {
    draw_scatter_field(pixels, rect, time, twinkle, 88, 1.08);
}

/// A much quieter scatter for behind a constellation, so the figure remains
/// the hero while the sky still feels deep.
pub(crate) fn draw_scatter_dust(
    pixels: &mut PixelCanvas,
    rect: PixelRect,
    time: f64,
    twinkle: f64,
    alpha: f64,
) {
    draw_scatter_field(
        pixels,
        rect,
        time,
        twinkle,
        360,
        0.42 * alpha.clamp(0.0, 1.0),
    );
}

fn draw_scatter_field(
    pixels: &mut PixelCanvas,
    rect: PixelRect,
    time: f64,
    twinkle: f64,
    area_per_star: i32,
    strength: f64,
) {
    if rect.w <= 0 || rect.h <= 0 {
        return;
    }
    let area = rect.w * rect.h;
    let count = (area / area_per_star.max(1)).clamp(8, 90);
    let hscale = pixels.horizontal_scale();
    for index in 0..count {
        let seed = index as u32;
        let x = rect.x + (hash2(seed as i32, 0x51A7) % rect.w.max(1) as u32) as i32;
        let y = rect.y + (hash2(seed as i32, 0x9E37) % rect.h.max(1) as u32) as i32;
        let phase = f64::from(hash2(seed as i32, 0x7F4A) & 0xff) / 255.0 * std::f64::consts::TAU;
        let wave = 0.5 + 0.5 * (time * 1.15 + phase).sin();
        let alpha = (0.24 + 0.34 * (0.35 + 0.65 * wave * twinkle)) * strength;
        pixels.blend(x, y, STAR_WARM, alpha);
        // Tiny plus-shaped glints keep sparse scatter from looking like noise.
        if index % 9 == 0 && rect.w > 20 {
            let arm = if rect.w > 80 { 2 } else { 1 };
            pixels.sparkle(x, y, STAR_GOLD, arm.max(1), alpha * 0.55);
        } else if index % 5 == 0 {
            pixels.blend(x + hscale, y, STAR_WARM, alpha * 0.35);
        }
    }
}

/// A stepped concentric glow. Hard-edged single circles look like discs on
/// the pixel grid; overlapping a handful of decreasing circles produces a
/// soft falloff without needing per-pixel shaders.
pub(crate) fn glow_blend(
    pixels: &mut PixelCanvas,
    cx: i32,
    cy: i32,
    radius: i32,
    color: Rgb,
    amount: f64,
) {
    if radius <= 0 || amount <= 0.0 {
        return;
    }
    for layer in (1..=5).rev() {
        let r = ((radius * layer + 4) / 5).max(1);
        pixels.circle_blend(cx, cy, r, color, amount * 0.2);
    }
}

/// Draw one constellation into `pixels`. `lit` counts all stars earned for the
/// sign, canonical stars first and companions after the figure is complete.
pub(crate) fn draw_sign(
    pixels: &mut PixelCanvas,
    layout: &SignLayout,
    sign: StarSign,
    lit: u32,
    render: SignRender,
) {
    if render.alpha <= 0.01 || layout.unit() <= 0.1 {
        return;
    }
    let def = sign.def();
    let principal_lit = lit.min(sign.principal_count()) as usize;
    let companion_lit = lit.saturating_sub(sign.principal_count()) as usize;
    let alpha = render.alpha.clamp(0.0, 1.0);

    draw_connections(pixels, layout, sign, principal_lit, render, alpha);
    draw_companions(pixels, layout, sign, companion_lit, render, alpha);
    draw_principal_stars(pixels, layout, sign, principal_lit, render, alpha);
    draw_highlight(pixels, layout, render, alpha);
    let _ = def;
}

fn draw_connections(
    pixels: &mut PixelCanvas,
    layout: &SignLayout,
    sign: StarSign,
    principal_lit: usize,
    render: SignRender,
    alpha: f64,
) {
    let def = sign.def();
    let highlight = render.highlight;
    for &(a, b) in def.edges {
        let a = a as usize;
        let b = b as usize;
        let both_lit = a < principal_lit && b < principal_lit;
        let mut color = if both_lit {
            STAR_LINE_WARM
        } else {
            STAR_LINE_UNLIT
        };
        let mut amount = if both_lit { 0.92 } else { 0.42 };
        if let Some(focus) = highlight
            && focus.node.is_some_and(|node| node == a || node == b)
            && focus.link > 0.0
        {
            color = STAR_LINE_WARM;
            amount = amount + (0.95 - amount) * focus.link.clamp(0.0, 1.0);
        }
        let (x0, y0) = layout.point(def.nodes[a]);
        let (x1, y1) = layout.point(def.nodes[b]);
        draw_soft_line(pixels, x0, y0, x1, y1, color, amount * alpha);
    }
}

fn draw_companions(
    pixels: &mut PixelCanvas,
    layout: &SignLayout,
    sign: StarSign,
    count: usize,
    render: SignRender,
    alpha: f64,
) {
    if count == 0 {
        return;
    }
    let points = sign.companion_points(count);
    let unit = layout.unit();
    let halo = (unit * 0.085).round().clamp(1.0, 4.0) as i32;
    for (index, &design) in points.iter().enumerate() {
        let (x, y) = layout.point(design);
        let phase = index as f64 * 1.31 + f64::from(sign.index() as u8) * 0.63;
        let wave = 0.5 + 0.5 * (render.time * 0.9 + phase).sin();
        let breathe = (0.78 + 0.22 * wave * render.twinkle) * alpha;
        glow_blend(pixels, x, y, halo, STAR_COMPANION, 0.4 * breathe);
        pixels.blend(x, y, STAR_COMPANION, 0.94 * breathe);
        if unit >= 17.0 {
            pixels.sparkle(x, y, STAR_COMPANION, 1, 0.62 * breathe);
        } else if unit >= 9.0 {
            pixels.blend(x - 1, y, STAR_COMPANION, 0.42 * breathe);
            pixels.blend(x + 1, y, STAR_COMPANION, 0.42 * breathe);
            pixels.blend(x, y - 1, STAR_COMPANION, 0.42 * breathe);
            pixels.blend(x, y + 1, STAR_COMPANION, 0.42 * breathe);
        }
    }
}

fn draw_principal_stars(
    pixels: &mut PixelCanvas,
    layout: &SignLayout,
    sign: StarSign,
    lit: usize,
    render: SignRender,
    alpha: f64,
) {
    let def = sign.def();
    let unit = layout.unit();
    let base_halo = (unit * 0.1).round().clamp(2.0, 6.0) as i32;
    let base_arm = if unit >= 22.0 {
        3
    } else if unit >= 11.0 {
        2
    } else {
        1
    };
    for (index, &design) in def.nodes.iter().enumerate() {
        let (x, y) = layout.point(design);
        let is_lit = index < lit;
        if !is_lit {
            draw_unlit_star(pixels, x, y, unit, alpha);
            continue;
        }
        let phase = index as f64 * 0.93 + f64::from(sign.index() as u8) * 0.57;
        let wave = 0.5 + 0.5 * (render.time * 0.82 + phase).sin();
        let breathe = (0.9 + 0.1 * wave * render.twinkle) * alpha;
        let anchor = index == 0;
        let halo = base_halo + if anchor { 1 } else { 0 };
        glow_blend(pixels, x, y, halo, STAR_GOLD, 0.5 * breathe);
        pixels.circle_blend(x, y, 1, STAR_WARM, 0.36 * breathe);
        let arm = base_arm + if anchor { 1 } else { 0 };
        pixels.sparkle(
            x,
            y,
            STAR_GOLD,
            arm,
            (if anchor { 0.82 } else { 0.68 }) * breathe,
        );
        pixels.sparkle(
            x,
            y,
            STAR_WARM,
            arm.saturating_sub(1).max(1),
            0.92 * breathe,
        );
        pixels.blend(x, y, Rgb::new(255, 255, 250), 0.85 * breathe);
    }
}

fn draw_unlit_star(pixels: &mut PixelCanvas, x: i32, y: i32, unit: f64, alpha: f64) {
    let strength = 0.88 * alpha;
    pixels.blend(x, y, STAR_UNLIT.lerp(Rgb::hex(0xA7B0C5), 0.25), strength);
    if unit >= 9.0 {
        let soft = 0.24 * alpha;
        pixels.blend(x - 1, y, STAR_UNLIT, soft);
        pixels.blend(x + 1, y, STAR_UNLIT, soft);
        pixels.blend(x, y - 1, STAR_UNLIT, soft);
        pixels.blend(x, y + 1, STAR_UNLIT, soft);
    }
}

fn draw_highlight(pixels: &mut PixelCanvas, layout: &SignLayout, render: SignRender, alpha: f64) {
    let Some(focus) = render.highlight else {
        return;
    };
    let Some(design) = focus.design else {
        return;
    };
    if focus.glow <= 0.01 {
        return;
    }
    let (x, y) = layout.point(design);
    let unit = layout.unit();
    let glow = focus.glow * alpha;
    let halo = (unit * 0.17).round().clamp(2.0, 7.0) as i32;
    glow_blend(pixels, x, y, halo, STAR_GOLD, (0.34 * glow).min(0.6));
    glow_blend(
        pixels,
        x,
        y,
        (halo / 2).max(1),
        STAR_WARM,
        (0.26 * glow).min(0.5),
    );
    let arm = (unit * 0.16).round().clamp(2.0, 5.0) as i32;
    pixels.sparkle(x, y, STAR_WARM, arm, (0.6 * glow).min(0.85));
}

/// A subtle 1-pixel line. Every second pixel is softened for long spans so a
/// constellation reads as a drawn thread rather than a hard vector stroke.
fn draw_soft_line(
    pixels: &mut PixelCanvas,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
    color: Rgb,
    amount: f64,
) {
    if amount <= 0.002 {
        return;
    }
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut error = dx + dy;
    let mut step = 0u32;
    loop {
        let softened = if step.is_multiple_of(2) {
            amount
        } else {
            amount * 0.84
        };
        pixels.blend(x0, y0, color, softened);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let twice = 2 * error;
        if twice >= dy {
            error += dy;
            x0 += sx;
        }
        if twice <= dx {
            error += dx;
            y0 += sy;
        }
        step = step.wrapping_add(1);
        if step > 4096 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::star_signs::StarSigns;
    use termforge::PixelMode;

    fn preview(mode: PixelMode) -> PixelCanvas {
        let mut pixels = PixelCanvas::for_cells(mode, 60, 18, Rgb::hex(0x111731));
        paint_night(&mut pixels, 1.0);
        pixels
    }

    #[test]
    fn fit_keeps_a_square_figure_square_in_physical_space() {
        for mode in [PixelMode::HalfBlock, PixelMode::Quadrant] {
            let pixels = preview(mode);
            let layout = SignLayout::fit(
                &pixels,
                PixelRect::new(0, 0, pixels.width(), pixels.height()),
            );
            let (x0, y0) = layout.point((0.0, 0.0));
            let (x1, y1) = layout.point((1.0, 1.0));
            let physical_w = f64::from((x1 - x0).abs()) / f64::from(pixels.horizontal_scale());
            let physical_h = f64::from((y1 - y0).abs());
            assert!(
                (physical_w - physical_h).abs() <= 2.0,
                "{mode:?}: {physical_w} vs {physical_h}"
            );
        }
    }

    #[test]
    fn every_sign_draws_within_its_rect() {
        let mut pixels = PixelCanvas::for_cells(PixelMode::Quadrant, 50, 16, Rgb::hex(0x111731));
        let rect = PixelRect::new(0, 0, pixels.width(), pixels.height());
        let layout = SignLayout::fit(&pixels, rect);
        let mut stars = StarSigns::new();
        for generation in 1..=150 {
            if let Some(placement) = stars.award(generation) {
                let point = layout
                    .placement_design(placement.sign, placement)
                    .map_or((0, 0), |design| layout.point(design));
                assert!(point.0 >= 0 && point.0 < pixels.width());
                assert!(point.1 >= 0 && point.1 < pixels.height());
            }
        }
        for sign in StarSign::ALL {
            let lit = stars.stars_for(sign);
            draw_sign(
                &mut pixels,
                &layout,
                sign,
                lit,
                SignRender {
                    time: 2.4,
                    ..SignRender::default()
                },
            );
        }
    }
}
