use crossterm::style::Color;

use termforge::PixelMode;

use super::Canvas;

/// A 24-bit color used only while composing pixel-art scenes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const fn hex(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xff) as u8,
            g: ((value >> 8) & 0xff) as u8,
            b: (value & 0xff) as u8,
        }
    }

    pub fn lerp(self, other: Self, amount: f64) -> Self {
        let t = amount.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| -> u8 {
            (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round() as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
        }
    }

    pub fn shade(self, factor: f64) -> Self {
        let scale =
            |value: u8| -> u8 { (f64::from(value) * factor).clamp(0.0, 255.0).round() as u8 };
        Self {
            r: scale(self.r),
            g: scale(self.g),
            b: scale(self.b),
        }
    }

    pub fn luminance(self) -> f64 {
        (0.2126 * f64::from(self.r) + 0.7152 * f64::from(self.g) + 0.0722 * f64::from(self.b))
            / 255.0
    }

    pub fn color(self) -> Color {
        Color::Rgb {
            r: self.r,
            g: self.g,
            b: self.b,
        }
    }
}

/// Deterministic integer hash for scattering stars and flowers.
pub(crate) fn hash2(x: i32, y: i32) -> u32 {
    let mut value = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7FEB_352D);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846C_A68B);
    value ^ (value >> 16)
}

/// A grid of RGB pixels. One terminal cell holds two vertical pixels, so scene
/// heights are always even and the same number of terminal rows.
#[derive(Debug, Clone)]
pub(crate) struct PixelCanvas {
    width: i32,
    height: i32,
    horizontal_scale: i32,
    pixels: Vec<Rgb>,
}

impl PixelCanvas {
    #[allow(dead_code)]
    pub fn new(width: i32, height: i32, fill: Rgb) -> Self {
        let width = width.max(0);
        let height = height.max(0);
        Self {
            width,
            height,
            horizontal_scale: 1,
            pixels: vec![fill; (width as usize) * (height as usize)],
        }
    }

    /// Create a pixel surface for a rectangle measured in terminal cells using
    /// the engine's active resolution mode.
    pub fn for_cells(mode: PixelMode, cells_width: i32, cells_height: i32, fill: Rgb) -> Self {
        let horizontal_scale = mode.horizontal_scale();
        let width = cells_width.max(0) * horizontal_scale;
        let height = cells_height.max(0) * 2;
        Self {
            width,
            height,
            horizontal_scale,
            pixels: vec![fill; (width as usize) * (height as usize)],
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn horizontal_scale(&self) -> i32 {
        self.horizontal_scale
    }

    pub fn to_rgba(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.pixels.len() * 4);
        for pixel in &self.pixels {
            out.extend_from_slice(&[pixel.r, pixel.g, pixel.b, 255]);
        }
        out
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        self.index(x, y).map(|idx| self.pixels[idx])
    }

    pub fn set(&mut self, x: i32, y: i32, color: Rgb) {
        if let Some(idx) = self.index(x, y) {
            self.pixels[idx] = color;
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, amount: f64) {
        let Some(idx) = self.index(x, y) else {
            return;
        };
        self.pixels[idx] = self.pixels[idx].lerp(color, amount);
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Rgb) {
        for row in y..y + height {
            for col in x..x + width {
                self.set(col, row, color);
            }
        }
    }

    pub fn blend_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Rgb, amount: f64) {
        for row in y..y + height {
            for col in x..x + width {
                self.blend(col, row, color, amount);
            }
        }
    }

    pub fn circle_blend(&mut self, cx: i32, cy: i32, radius: i32, color: Rgb, amount: f64) {
        let radius_sq = radius * radius;
        let rx = radius * self.horizontal_scale;
        for dy in -radius..=radius {
            for dx in -rx..=rx {
                let nx = f64::from(dx) / f64::from(self.horizontal_scale);
                if nx * nx + f64::from(dy * dy) <= f64::from(radius_sq) {
                    self.blend(cx + dx, cy + dy, color, amount);
                }
            }
        }
    }

    /// A thin, softly anti-aliased ring whose radius is measured in physical
    /// pixels (compensated for the terminal's horizontal scale).
    pub fn ring_blend(
        &mut self,
        cx: i32,
        cy: i32,
        radius: f64,
        thickness: f64,
        color: Rgb,
        amount: f64,
    ) {
        if radius <= 0.0 || amount <= 0.0 {
            return;
        }
        let outer = radius + thickness;
        let rx = (outer * f64::from(self.horizontal_scale())).ceil() as i32;
        let ry = outer.ceil() as i32;
        let inner = (radius - thickness).max(0.0);
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let nx = f64::from(dx) / f64::from(self.horizontal_scale());
                let distance = (nx * nx + f64::from(dy * dy)).sqrt();
                if distance > outer || distance < inner {
                    continue;
                }
                let edge = 1.0 - ((distance - radius).abs() / thickness).clamp(0.0, 1.0);
                self.blend(cx + dx, cy + dy, color, amount * (0.35 + 0.65 * edge));
            }
        }
    }

    pub fn ellipse_blend(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgb, amount: f64) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let nx = f64::from(dx) / f64::from(rx);
                let ny = f64::from(dy) / f64::from(ry);
                if nx * nx + ny * ny <= 1.0 {
                    self.blend(cx + dx, cy + dy, color, amount);
                }
            }
        }
    }

    /// A four-point twinkle. `size` is the arm length in pixels.
    pub fn sparkle(&mut self, cx: i32, cy: i32, color: Rgb, size: i32, amount: f64) {
        let hsize = size * self.horizontal_scale;
        for offset in -hsize..=hsize {
            let falloff = 1.0 - f64::from(offset.abs()) / f64::from(hsize + 1);
            self.blend(cx + offset, cy, color, amount * falloff);
        }
        for offset in -size..=size {
            let falloff = 1.0 - f64::from(offset.abs()) / f64::from(size + 1);
            self.blend(cx, cy + offset, color, amount * falloff);
        }
    }

    /// Monochrome fallback for `NO_COLOR`: quantize each cell's brightness to a
    /// small ASCII ramp so shapes, writing, and motion remain readable.
    pub fn blit_mono(&self, canvas: &mut Canvas, ox: i32, oy: i32) {
        const RAMP: [char; 8] = [' ', ' ', '.', ':', '+', '*', '#', '@'];
        let scale = self.horizontal_scale;
        let cols = self.width / scale;
        let rows = (self.height + 1) / 2;
        for cell_y in 0..rows {
            for x in 0..cols {
                let mut total = 0.0;
                let mut peak: f64 = 0.0;
                for sy in 0..2 {
                    for sx in 0..scale {
                        let pixel = self
                            .get(x * scale + sx, cell_y * 2 + sy)
                            .unwrap_or(Rgb::new(0, 0, 0));
                        let luminance = pixel.luminance();
                        total += luminance;
                        peak = peak.max(luminance);
                    }
                }
                let average = total / (2.0 * f64::from(scale));
                // Favour the brightest pixel in the cell. Averaging alone
                // erases one-pixel stars and thin constellation threads.
                let brightness = peak * 0.65 + average * 0.35;
                let index = ((brightness - 0.12).max(0.0) / 0.88 * 7.0).round() as usize;
                canvas.put(
                    ox + x,
                    oy + cell_y,
                    RAMP[index.min(RAMP.len() - 1)],
                    Color::Reset,
                );
            }
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        Some((y * self.width + x) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_blending_stays_in_range() {
        let a = Rgb::hex(0x102030);
        let b = Rgb::hex(0xF0E0D0);
        let mid = a.lerp(b, 0.5);
        assert_eq!(mid, Rgb::new(0x80, 0x80, 0x80));
        assert_eq!(a.lerp(b, 5.0), b);
        assert_eq!(Rgb::new(200, 100, 50).shade(0.5), Rgb::new(100, 50, 25));
    }

    #[test]
    fn pixels_are_clipped_to_the_canvas() {
        let mut pixels = PixelCanvas::new(4, 4, Rgb::new(0, 0, 0));
        pixels.fill_rect(-2, 3, 10, 10, Rgb::new(255, 255, 255));
        assert_eq!(pixels.get(0, 3), Some(Rgb::new(255, 255, 255)));
        assert_eq!(pixels.get(0, 2), Some(Rgb::new(0, 0, 0)));
        assert_eq!(pixels.get(10, 10), None);
    }

    #[test]
    fn deterministic_hash_is_stable() {
        assert_eq!(hash2(4, 9), hash2(4, 9));
        assert_ne!(hash2(4, 9), hash2(9, 4));
    }
}
