//! Responsive handheld-shell rendering shared by the main screen, the style
//! picker, and the framed Pocket Journal.
//!
//! Layout is computed once and reused for both painting and mouse hit-testing,
//! so a button's visible rectangle is always its clickable rectangle.

use super::art;
use super::skin::{self, FrameSkin, SkinId};
use super::{ACTIONS, Canvas, clipped, draw_panel, journal, scene, theme};
use crate::app::App;
use termforge::EngineGraphics;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Chrome {
    Frameless,
    Slim,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct MainLayout {
    pub chrome: Chrome,
    pub side: i32,
    pub header_y: i32,
    pub screen: Rect,
    pub deck_y: i32,
    pub footer_y: i32,
    pub actions: [Rect; 8],
}

fn chrome_for(skin: SkinId, width: i32, height: i32) -> Chrome {
    if skin == SkinId::Frameless {
        Chrome::Frameless
    } else if width >= 76 && height >= 22 {
        Chrome::Full
    } else if width >= 64 && height >= 18 {
        Chrome::Slim
    } else {
        Chrome::Frameless
    }
}

fn side_width(width: i32) -> i32 {
    if width >= 112 {
        11
    } else if width >= 96 {
        9
    } else if width >= 76 {
        7
    } else {
        1
    }
}

fn frameless_layout(width: i32, height: i32) -> MainLayout {
    let compact = width < 64 || height < 15;
    let top = 0;
    let bottom = if compact { height - 1 } else { height - 2 };
    let margin = i32::from(!compact);
    let gap = 1;
    let usable = (width - margin * 2 - gap * 3).max(4);
    let base = usable / 4;
    let extra = usable % 4;
    let mut actions = [Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    }; 8];
    for row in 0..2 {
        let mut x = margin;
        for slot in 0..4 {
            let w = base + i32::from((slot as i32) < extra);
            actions[row * 4 + slot] = Rect {
                x,
                y: if row == 0 { top } else { bottom },
                w,
                h: 1,
            };
            x += w + gap;
        }
    }
    MainLayout {
        chrome: Chrome::Frameless,
        side: 0,
        header_y: 0,
        screen: Rect {
            x: 0,
            y: 1,
            w: width,
            h: height.saturating_sub(4),
        },
        deck_y: bottom,
        footer_y: height - 1,
        actions,
    }
}

pub(crate) fn main_layout(skin: SkinId, width: i32, height: i32) -> MainLayout {
    let chrome = chrome_for(skin, width, height);
    if chrome == Chrome::Frameless {
        return frameless_layout(width, height);
    }
    let full = chrome == Chrome::Full;
    let side = side_width(width);
    let screen_x = side + 1;
    let screen_w = width - 2 * (side + 1);
    let header_y = i32::from(full);
    let screen_y = if full { 3 } else { 2 };
    let screen_h = if full { height - 8 } else { height - 7 };
    let deck_y = screen_y + screen_h + 1;
    // Every key is a small rounded lozenge with one cell of breathing room.
    let gap = 1;
    let button_w = ((screen_w - gap * 7) / 8).max(1);
    let used = button_w * 8 + gap * 7;
    let start = screen_x + (screen_w - used) / 2;
    let mut actions = [Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    }; 8];
    for (index, action) in actions.iter_mut().enumerate() {
        *action = Rect {
            x: start + index as i32 * (button_w + gap),
            y: deck_y,
            w: button_w,
            h: 3,
        };
    }
    MainLayout {
        chrome,
        side,
        header_y,
        screen: Rect {
            x: screen_x,
            y: screen_y,
            w: screen_w,
            h: screen_h,
        },
        deck_y,
        footer_y: height - 1,
        actions,
    }
}

pub(crate) fn action_at(
    skin: SkinId,
    width: u16,
    height: u16,
    column: u16,
    row: u16,
) -> Option<usize> {
    let layout = main_layout(skin, i32::from(width), i32::from(height));
    let (x, y) = (i32::from(column), i32::from(row));
    layout.actions.iter().position(|rect| rect.contains(x, y))
}

/// Hotkey label under the mouse on the main screen's footer bar.
pub(crate) fn footer_key_at(
    skin: SkinId,
    width: u16,
    height: u16,
    column: u16,
    row: u16,
) -> Option<char> {
    let layout = main_layout(skin, i32::from(width), i32::from(height));
    let (x, target_row) = (i32::from(column), i32::from(row));
    let width = i32::from(width);
    if layout.chrome != Chrome::Frameless {
        if target_row != layout.footer_y {
            return None;
        }
        let hints = [
            ("H", "Help"),
            ("J", "Journal"),
            ("T", "Style"),
            ("V", "Studio"),
            ("S", "Save"),
            ("Q", "Quit"),
        ];
        let widths: Vec<i32> = hints
            .iter()
            .map(|(key, label)| key.len() as i32 + 3 + label.len() as i32)
            .collect();
        let total = widths.iter().sum::<i32>() + (hints.len() as i32 - 1);
        let mut cursor = ((width - total) / 2).max(1);
        for ((key, _), hint_w) in hints.iter().zip(widths) {
            if cursor + hint_w > width - 1 {
                break;
            }
            if x >= cursor && x < cursor + hint_w {
                return key.chars().next();
            }
            cursor += hint_w + 1;
        }
        return None;
    }
    if width < 64 || i32::from(height) < 15 || target_row != i32::from(height) - 1 {
        return None;
    }
    let hints = [
        ("T", "Style"),
        ("H", "Help"),
        ("J", "Journal"),
        ("V", "Studio"),
        ("S", "Save"),
        ("Q", "Quit"),
    ];
    let mut cursor = 1;
    for (key, label) in hints {
        let needs = 3 + 1 + label.len() as i32 + 1;
        if cursor + needs > width - 2 {
            break;
        }
        let used = key.len() as i32 + 2 + 1 + label.len() as i32;
        if x >= cursor && x < cursor + used {
            return key.chars().next();
        }
        cursor += used + 1;
    }
    None
}

pub(crate) fn draw_main_frame(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
    layout: &MainLayout,
) {
    let Some(skin) = skin::frame(app.frame_skin()) else {
        return;
    };
    draw_shell(canvas, skin, layout);
    draw_header(canvas, app, skin, layout);
    draw_side_panels(
        canvas,
        skin,
        layout.side,
        if layout.chrome == Chrome::Full { 2 } else { 1 },
    );
    draw_bezel(canvas, skin, layout);
    let game = app.game();
    let worn = app.worn_trinkets();
    let bubble = (!app.capture_mode).then(|| {
        app.recent_message()
            .map(str::to_owned)
            .unwrap_or_else(|| scene::default_bubble(game))
    });
    scene::draw_scene_in(
        canvas,
        graphics,
        layout.screen.x,
        layout.screen.y,
        layout.screen.w,
        layout.screen.h,
        game,
        &app.models,
        &worn,
        app.anim_time,
        app.wander_time,
        app.walk_frame(),
        app.night,
        app.sky_constellation(),
        app.effect,
        bubble.as_deref(),
        skin.art_primary,
        color,
        super::reduced_motion() || app.capture_mode,
    );
    draw_deck(canvas, skin, layout);
    draw_footer(canvas, skin, layout);
    let overlay_y = layout.screen.y + 1;
    if let Some(toast) = app.toasts.front() {
        super::draw_toast_in(canvas, layout.screen.x, layout.screen.w, overlay_y, toast);
    }
}

fn paint_pattern(canvas: &mut Canvas, skin: &FrameSkin, x: i32, y: i32, width: i32, height: i32) {
    for row in y..y + height {
        for col in x..x + width {
            let bg = skin::pattern_color(skin, col, row);
            canvas.paint(col, row, ' ', skin.ink, bg, false);
        }
    }
}

fn draw_shell(canvas: &mut Canvas, skin: &FrameSkin, layout: &MainLayout) {
    let (w, h) = (canvas.width(), canvas.height());
    let full = layout.chrome == Chrome::Full;
    let rail_top = if full { 2 } else { 1 };
    canvas.fill_rect(0, 0, w, h, ' ', skin.ink, skin.shell);
    canvas.fill_rect(1, layout.header_y, w - 2, 1, ' ', skin.ink, skin.shell_hi);

    let side = layout.side;
    let rail_w = side - 1;
    if rail_w > 0 {
        paint_pattern(canvas, skin, 1, rail_top, rail_w, h - rail_top - 1);
        paint_pattern(canvas, skin, w - side, rail_top, rail_w, h - rail_top - 1);
        paint_pattern(canvas, skin, side, layout.deck_y, w - side * 2, 3);
    } else {
        paint_pattern(canvas, skin, 1, layout.deck_y, w - 2, 3);
    }

    if full {
        canvas.fill_rect(1, 0, w - 2, 1, '─', skin.border, skin.shell);
        canvas.paint(0, 0, '╭', skin.border, skin.shell, false);
        canvas.paint(w - 1, 0, '╮', skin.border, skin.shell, false);
        for x in [w / 4, (w * 3) / 4] {
            if x > 1 && x < w - 2 {
                canvas.paint(x, 0, '✦', skin.button_edge, skin.shell, true);
            }
        }
        let brand = "TERMAGOTCHI";
        let brand_w = brand.chars().count() as i32;
        let brand_x = (w - brand_w) / 2;
        canvas.text_on(brand_x, 0, brand, skin.ink, skin.shell, true);
        for x in [brand_x - 2, brand_x + brand_w + 2] {
            if x > 1 && x < w - 2 {
                canvas.paint(x, 0, '♥', skin.heart, skin.shell, true);
            }
        }
    } else {
        canvas.paint(0, 0, '╭', skin.border, skin.shell_hi, false);
        canvas.paint(w - 1, 0, '╮', skin.border, skin.shell_hi, false);
    }
    for y in 1..h - 1 {
        let bg = if y == layout.header_y {
            skin.shell_hi
        } else {
            skin.shell
        };
        canvas.paint(0, y, '│', skin.border, bg, false);
        canvas.paint(w - 1, y, '│', skin.border, bg, false);
    }
}

fn draw_side_panels(canvas: &mut Canvas, skin: &FrameSkin, side: i32, rail_top: i32) {
    if side <= 1 {
        return;
    }
    let (w, h) = (canvas.width(), canvas.height());
    let rail_w = side - 1;
    let rail_h = h - rail_top - 1;
    let left = Rect {
        x: 1,
        y: rail_top,
        w: rail_w,
        h: rail_h,
    };
    let right = Rect {
        x: w - side,
        y: rail_top,
        w: rail_w,
        h: rail_h,
    };
    for (panel, stickers, flip) in [
        (left, &skin.left_stickers, false),
        (right, &skin.right_stickers, true),
    ] {
        draw_panel_marks(canvas, skin, panel, flip);
        draw_panel_stickers(canvas, skin, panel, stickers);
    }
}

fn draw_panel_marks(canvas: &mut Canvas, skin: &FrameSkin, panel: Rect, flip: bool) {
    let marks = [
        ('+', skin.heart),
        ('·', skin.button_edge),
        ('✦', skin.accent),
        ('+', skin.heart),
        ('·', skin.button_edge),
    ];
    let steps = (marks.len() - 1) as i32;
    for (index, (ch, color)) in marks.iter().enumerate() {
        let y = panel.y + (index as i32 * (panel.h - 1)) / steps;
        let on_left = (index % 2 == 0) ^ flip;
        let x = if on_left {
            panel.x
        } else {
            panel.x + panel.w - 1
        };
        let bg = skin::pattern_color(skin, x, y);
        canvas.paint(x, y, *ch, *color, bg, true);
    }
}

fn draw_panel_stickers(
    canvas: &mut Canvas,
    skin: &FrameSkin,
    panel: Rect,
    stickers: &[art::ArtId],
) {
    for (index, &id) in stickers.iter().enumerate() {
        let sprite = art::sprite(id);
        let center = panel.y + ((index as i32 * 2 + 1) * panel.h) / 8;
        let max_top = panel.y + (panel.h - sprite.cells_high()).max(0);
        let top = (center - sprite.cells_high() / 2).clamp(panel.y, max_top);
        let x = panel.x + (panel.w - sprite.width()) / 2;
        art::draw_sticker(canvas, skin, id, x, top);
    }
}

fn draw_header(canvas: &mut Canvas, app: &App, skin: &FrameSkin, layout: &MainLayout) {
    let y = layout.header_y;
    let w = canvas.width();
    let bg = skin.shell_hi;
    let game = app.game();
    let day = if app.night > 0.5 || !game.alive {
        "☾"
    } else {
        "☀"
    };
    let generation = if w >= 60 {
        format!("Gen {}", game.generation)
    } else {
        format!("G{}", game.generation)
    };
    let right_w = 2 + generation.chars().count() as i32;
    let right_x = w - 1 - right_w;
    canvas.text_on(right_x, y, day, skin.ink, bg, true);
    canvas.text_on(right_x + 2, y, &generation, skin.muted, bg, false);

    let spaced = layout.chrome == Chrome::Full && w >= 78;
    let pips_w = 6 + if spaced { 5 } else { 0 };
    let gap = 2;
    let total = pips_w + gap + 5;
    let center_x = (w - total) / 2;
    let reached = super::stage_index(game.stage) as i32;
    let mut x = center_x;
    for stage in 0..6 {
        let (ch, fg) = if stage <= reached {
            ('●', skin.ink)
        } else {
            ('○', skin.muted)
        };
        canvas.paint(x, y, ch, fg, bg, false);
        x += 1;
        if spaced && stage < 5 {
            x += 1;
        }
    }
    x += gap;
    let hearts = (game.bond / 20.0).round().clamp(0.0, 5.0) as usize;
    for index in 0..5 {
        let (ch, fg) = if index < hearts {
            ('♥', skin.heart)
        } else {
            ('♡', skin.muted)
        };
        canvas.paint(x, y, ch, fg, bg, false);
        x += 1;
    }
    if super::needs_attention(game) {
        canvas.paint(x + 1, y, '!', skin.alert, bg, true);
    }

    let stage_label = if app.capture_mode {
        game.sprite_set().label().to_string()
    } else {
        super::header_stage(game).to_string()
    };
    let title = format!("{} · {stage_label}", game.name);
    let room = (center_x - 3 - 2).max(4) as usize;
    canvas.text_on(2, y, "✦", skin.button_edge, bg, true);
    canvas.text_on(4, y, &clipped(&title, room), skin.ink, bg, true);
}

fn draw_bezel(canvas: &mut Canvas, skin: &FrameSkin, layout: &MainLayout) {
    let w = canvas.width();
    let left = layout.side;
    let right = w - layout.side - 1;
    let top = layout.screen.y - 1;
    let bottom = layout.screen.y + layout.screen.h;
    let width = right - left + 1;
    for (y, corner_left, corner_right) in [(top, '╭', '╮'), (bottom, '╰', '╯')] {
        canvas.fill_rect(left + 1, y, width - 2, 1, '─', skin.bezel, skin.bezel_bg);
        canvas.paint(left, y, corner_left, skin.bezel, skin.bezel_bg, false);
        canvas.paint(right, y, corner_right, skin.bezel, skin.bezel_bg, false);
    }
    for y in layout.screen.y..layout.screen.y + layout.screen.h {
        canvas.paint(left, y, '│', skin.bezel, skin.bezel_bg, false);
        canvas.paint(right, y, '│', skin.bezel, skin.bezel_bg, false);
    }
}

fn draw_deck(canvas: &mut Canvas, skin: &FrameSkin, layout: &MainLayout) {
    for (index, rect) in layout.actions.iter().enumerate() {
        let (key, icon, label, _) = ACTIONS[index];
        draw_round_button(canvas, skin, *rect, key, icon, label);
    }
}

fn cell_bg(canvas: &Canvas, x: i32, y: i32) -> crossterm::style::Color {
    canvas
        .get(x, y)
        .map_or(crossterm::style::Color::Reset, |cell| cell.bg)
}

fn draw_round_button(
    canvas: &mut Canvas,
    skin: &FrameSkin,
    rect: Rect,
    key: &str,
    icon: &str,
    label: &str,
) {
    let (x, y, w) = (rect.x, rect.y, rect.w);
    let ink = skin.button_ink;
    // Read the patterned backdrop before painting so the rounded corners blend
    // into whichever stripe sits behind the key.
    let top_left = cell_bg(canvas, x, y);
    let top_right = cell_bg(canvas, x + w - 1, y);
    let bottom_left = cell_bg(canvas, x, y + 2);
    let bottom_right = cell_bg(canvas, x + w - 1, y + 2);

    canvas.paint(x, y, '▗', skin.button_hi, top_left, false);
    canvas.fill_rect(x + 1, y, w - 2, 1, ' ', ink, skin.button_hi);
    canvas.paint(x + w - 1, y, '▖', skin.button_hi, top_right, false);
    if let Some(ch) = key.chars().next() {
        canvas.paint(x + 1, y, ch, ink, skin.button_hi, true);
    }
    if let Some(ch) = icon.chars().next() {
        canvas.paint(x + w - 2, y, ch, ink, skin.button_hi, true);
    }

    canvas.fill_rect(x, y + 1, w, 1, ' ', ink, skin.button);
    canvas.center_on(
        x,
        w,
        y + 1,
        &clipped(label, w.max(0) as usize),
        ink,
        skin.button,
        true,
    );

    canvas.paint(x, y + 2, '▝', skin.button_lo, bottom_left, false);
    canvas.fill_rect(x + 1, y + 2, w - 2, 1, ' ', ink, skin.button_lo);
    canvas.paint(x + w - 1, y + 2, '▘', skin.button_lo, bottom_right, false);
}

fn draw_footer(canvas: &mut Canvas, skin: &FrameSkin, layout: &MainLayout) {
    let w = canvas.width();
    let y = layout.footer_y;
    canvas.fill_rect(0, y, w, 1, ' ', skin.ink, skin.shell_lo);
    canvas.paint(0, y, '╰', skin.border, skin.shell_lo, false);
    canvas.paint(w - 1, y, '╯', skin.border, skin.shell_lo, false);
    let hints = [
        ("H", "Help"),
        ("J", "Journal"),
        ("T", "Style"),
        ("V", "Studio"),
        ("S", "Save"),
        ("Q", "Quit"),
    ];
    let widths: Vec<i32> = hints
        .iter()
        .map(|(key, label)| key.chars().count() as i32 + 2 + 1 + label.chars().count() as i32)
        .collect();
    let total = widths.iter().sum::<i32>() + (hints.len() as i32 - 1);
    let mut x = ((w - total) / 2).max(1);
    for ((key, label), width) in hints.iter().zip(widths) {
        if x + width > w - 1 {
            break;
        }
        theme::draw_key_hint(
            canvas,
            x,
            y,
            key,
            label,
            skin.bezel_bg,
            theme::CREAM,
            skin.ink,
            skin.shell_lo,
        );
        x += width + 1;
    }
}

// ── Style picker ─────────────────────────────────────────────────────────────

fn picker_panel(width: i32, height: i32) -> Rect {
    let w = (width - 10).clamp(46, 72).min(width - 4);
    let h = 9;
    Rect {
        x: (width - w) / 2,
        y: ((height - h) / 2).max(0),
        w,
        h,
    }
}

fn picker_row(panel: Rect, index: usize) -> Rect {
    let gap = 2;
    let col_w = (panel.w - 4 - gap) / 2;
    Rect {
        x: panel.x + 2 + (index % 2) as i32 * (col_w + gap),
        y: panel.y + 3 + (index / 2) as i32,
        w: col_w,
        h: 1,
    }
}

pub(crate) fn style_picker_skin_at(
    width: i32,
    height: i32,
    column: i32,
    row: i32,
) -> Option<SkinId> {
    let panel = picker_panel(width, height);
    SkinId::ALL
        .into_iter()
        .enumerate()
        .find(|(index, _)| picker_row(panel, *index).contains(column, row))
        .map(|(_, skin)| skin)
}

pub(crate) fn draw_style_picker(canvas: &mut Canvas, app: &App) {
    let (width, height) = (canvas.width(), canvas.height());
    let panel = picker_panel(width, height);
    draw_panel(
        canvas,
        panel.x - 1,
        panel.y - 1,
        panel.w + 2,
        panel.h + 2,
        theme::TWILIGHT_DEEP,
        theme::GOLD,
    );
    let edge = skin::frame(app.frame_skin()).map_or(theme::rgb(0xF0B7C8), |skin| skin.journal.edge);
    draw_panel(
        canvas,
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        theme::PAPER,
        edge,
    );
    canvas.text_on(
        panel.x + 2,
        panel.y + 1,
        "✦",
        theme::GOLD_INK,
        theme::PAPER,
        true,
    );
    canvas.text_on(
        panel.x + 4,
        panel.y + 1,
        "SHELL STYLE",
        theme::INK,
        theme::PAPER,
        true,
    );
    theme::draw_ornament_rule(
        canvas,
        panel.x + 2,
        panel.y + 2,
        panel.w - 4,
        theme::PAPER_RULE,
        theme::GOLD_INK,
        theme::PAPER,
    );

    for (index, style) in SkinId::ALL.into_iter().enumerate() {
        let row = picker_row(panel, index);
        let selected = style == app.frame_skin();
        let bg = if selected {
            theme::rgb(0xFFF0CC)
        } else {
            theme::PAPER
        };
        canvas.fill_rect(row.x, row.y, row.w, 1, ' ', theme::INK, bg);
        canvas.paint(
            row.x,
            row.y,
            if selected { '▶' } else { ' ' },
            edge,
            bg,
            true,
        );
        canvas.text_on(row.x + 2, row.y, style.label(), theme::INK, bg, selected);
        let (dot_a, dot_b) = skin::frame(style)
            .map_or((theme::LAVENDER_INK, theme::ROSE_INK), |frame| {
                (frame.art_primary, frame.button)
            });
        canvas.paint(row.x + row.w - 2, row.y, '●', dot_a, bg, false);
        canvas.paint(row.x + row.w - 1, row.y, '●', dot_b, bg, false);
    }
    let selected = app.frame_skin();
    canvas.center_on(
        panel.x + 2,
        panel.w - 4,
        panel.y + 6,
        &clipped(
            &format!("{} · {}", selected.label(), selected.blurb()),
            (panel.w - 4).max(0) as usize,
        ),
        theme::INK,
        theme::PAPER,
        true,
    );
    canvas.center_on(
        panel.x + 2,
        panel.w - 4,
        panel.y + 7,
        "←→ Preview  Enter Keep  Esc Cancel",
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
}

// ── Framed Journal shell ─────────────────────────────────────────────────────

pub(crate) fn journal_shell(width: i32, height: i32, skin: SkinId) -> Option<Rect> {
    if skin == SkinId::Frameless {
        return None;
    }
    let side = side_width(width);
    let inner_w = width - 2 * (side + 1);
    let inner_h = height - 5;
    (side > 1 && inner_w >= 72 && inner_h >= 20).then_some(Rect {
        x: side + 1,
        y: 3,
        w: inner_w,
        h: inner_h,
    })
}

pub(crate) fn draw_journal_shell(
    canvas: &mut Canvas,
    app: &App,
    skin_id: SkinId,
    skin: &FrameSkin,
    inner: Rect,
) {
    let (w, h) = (canvas.width(), canvas.height());
    let side = inner.x - 1;
    let rail_w = side - 1;
    canvas.fill_rect(0, 0, w, h, ' ', skin.ink, skin.shell);
    canvas.fill_rect(1, 1, w - 2, 1, ' ', skin.ink, skin.shell_hi);
    canvas.fill_rect(1, 0, w - 2, 1, '─', skin.border, skin.shell);
    canvas.paint(0, 0, '╭', skin.border, skin.shell, false);
    canvas.paint(w - 1, 0, '╮', skin.border, skin.shell, false);
    for x in [w / 4, (w * 3) / 4] {
        if x > 1 && x < w - 2 {
            canvas.paint(x, 0, '♥', skin.heart, skin.shell, true);
        }
    }
    if rail_w > 0 {
        paint_pattern(canvas, skin, 1, 2, rail_w, h - 3);
        paint_pattern(canvas, skin, w - side, 2, rail_w, h - 3);
    }
    for y in 1..h - 1 {
        let bg = if y == 1 { skin.shell_hi } else { skin.shell };
        canvas.paint(0, y, '│', skin.border, bg, false);
        canvas.paint(w - 1, y, '│', skin.border, bg, false);
    }
    draw_side_panels(canvas, skin, side, 2);

    canvas.text_on(2, 1, "✦", skin.button_edge, skin.shell_hi, true);
    canvas.text_on(4, 1, "POCKET JOURNAL", skin.ink, skin.shell_hi, true);
    let style = skin_id.label();
    let right_x = (w - 2 - style.chars().count() as i32).max(20);
    canvas.text_on(right_x, 1, style, skin.muted, skin.shell_hi, false);
    let tabs_x = (w - journal::shell_tabs_width()) / 2;
    journal::draw_shell_tabs(canvas, app, tabs_x, 1, skin.shell_hi, skin.muted);

    let left = side;
    let right = w - side - 1;
    let top = 2;
    let bottom = h - 2;
    for (y, corner_left, corner_right) in [(top, '╭', '╮'), (bottom, '╰', '╯')] {
        canvas.fill_rect(
            left + 1,
            y,
            right - left - 1,
            1,
            '─',
            skin.bezel,
            skin.bezel_bg,
        );
        canvas.paint(left, y, corner_left, skin.bezel, skin.bezel_bg, false);
        canvas.paint(right, y, corner_right, skin.bezel, skin.bezel_bg, false);
    }
    for y in inner.y..inner.y + inner.h {
        canvas.paint(left, y, '│', skin.bezel, skin.bezel_bg, false);
        canvas.paint(right, y, '│', skin.bezel, skin.bezel_bg, false);
    }

    canvas.fill_rect(0, h - 1, w, 1, ' ', skin.ink, skin.shell_lo);
    canvas.paint(0, h - 1, '╰', skin.border, skin.shell_lo, false);
    canvas.paint(w - 1, h - 1, '╯', skin.border, skin.shell_lo, false);
    let mut items = vec![
        ("↑↓", "Select"),
        ("←→", "Tabs"),
        ("1-6", "Jump"),
        ("Esc", "Close"),
    ];
    if app.journal_view.tab == crate::app::JournalTab::Signs {
        items.insert(1, ("Enter", "Pin sky"));
    }
    let measure = |items: &[(&str, &str)]| -> i32 {
        let widths: Vec<i32> = items
            .iter()
            .map(|(key, label)| key.chars().count() as i32 + 2 + 1 + label.chars().count() as i32)
            .collect();
        widths.iter().sum::<i32>() + 2 * (items.len() as i32 - 1)
    };
    if measure(&items) > w - 2 {
        items.retain(|(key, _)| *key != "1-6");
    }
    if measure(&items) > w - 2 {
        items.retain(|(key, _)| *key != "←→");
    }
    let widths: Vec<i32> = items
        .iter()
        .map(|(key, label)| key.chars().count() as i32 + 2 + 1 + label.chars().count() as i32)
        .collect();
    let total = widths.iter().sum::<i32>() + 2 * (items.len() as i32 - 1);
    let mut x = ((w - total) / 2).max(1);
    for ((key, label), width) in items.iter().zip(widths) {
        theme::draw_key_hint(
            canvas,
            x,
            h - 1,
            key,
            label,
            skin.bezel_bg,
            theme::CREAM,
            skin.ink,
            skin.shell_lo,
        );
        x += width + 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_tiers_follow_terminal_size_and_skin() {
        let full = main_layout(SkinId::Berry, 80, 24);
        assert_eq!(full.chrome, Chrome::Full);
        assert!(full.screen.w > 60 && full.screen.h >= 14);
        assert!(full.actions.iter().all(|rect| rect.w >= 6 && rect.h == 3));
        assert_eq!(action_at(SkinId::Berry, 80, 24, 0, 0), None);
        let meal = full.actions[0];
        assert_eq!(
            action_at(SkinId::Berry, 80, 24, meal.x as u16, meal.y as u16),
            Some(0)
        );

        let slim = main_layout(SkinId::Berry, 64, 18);
        assert_eq!(slim.chrome, Chrome::Slim);
        assert!(
            slim.actions
                .windows(2)
                .all(|pair| pair[0].x + pair[0].w < pair[1].x)
        );

        assert_eq!(main_layout(SkinId::Berry, 50, 13).chrome, Chrome::Frameless);
        assert_eq!(
            main_layout(SkinId::Frameless, 120, 36).chrome,
            Chrome::Frameless
        );
    }

    #[test]
    fn every_style_picker_row_maps_to_its_skin() {
        let mut found = Vec::new();
        for row in 0..24 {
            for column in 0..80 {
                if let Some(skin) = style_picker_skin_at(80, 24, column, row)
                    && !found.contains(&skin)
                {
                    found.push(skin);
                }
            }
        }
        assert_eq!(found, SkinId::ALL);
    }
}
