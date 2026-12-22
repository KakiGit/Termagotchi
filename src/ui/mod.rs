mod art;
mod constellations;
mod debug;
mod fit;
mod frame;
mod journal;
mod journal_signs;
mod pixel;
mod result;
mod scene;
mod skin;
mod sprites;
mod star_ceremony;
mod studio;
mod theme;
mod trinkets;

pub(crate) use journal::{JournalClick, click_at as journal_click_at};
pub(crate) use skin::SkinId;
pub use termforge::{Canvas, Cell};

use std::env;
use std::fmt::Write as _;

use crossterm::style::Color as C;

use crate::app::{App, Mode};
use crate::game::{DeathCause, Game, MiniGame, Species, Stage, format_age};
use crate::walk::WalkFrame;
use termforge::{EngineGraphics, PixelMode, colors_enabled as engine_colors_enabled};

pub const MIN_WIDTH: i32 = 50;
pub const MIN_HEIGHT: i32 = 13;

const fn rgb(hex: u32) -> C {
    C::Rgb {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
    }
}

const BAR_BG: C = rgb(0x241B38);
const BAR_BG_ALT: C = rgb(0x30244A);
const BAR_INK: C = rgb(0xFFF4E6);
const BAR_MUTED: C = rgb(0xB9AED6);
const BAR_GOLD: C = rgb(0xFFD86B);
const BAR_ALERT: C = rgb(0xFF8FA3);
const PAPER: C = rgb(0xFFF8EB);
const INK: C = rgb(0x4A3B5C);
const DARK_BG: C = rgb(0x201832);
const DARK_RULE: C = rgb(0x473A6B);
const CUSTOM_MODEL_WARNING: &str = "Warning: custom model may cause visual or gameplay issues.";
const CUSTOM_MODEL_WARNING_COMPACT: &str = "Warning: custom model may cause issues.";

const ACTIONS: [(&str, &str, &str, C); 8] = [
    ("1", "▲", "Meal", rgb(0xFFC9B5)),
    ("2", "★", "Treat", rgb(0xFF9EC4)),
    ("3", "♪", "Play", rgb(0xCDB4F6)),
    ("4", "✿", "Clean", rgb(0xA8E6CF)),
    ("5", "☾", "Sleep", rgb(0xA8C8FF)),
    ("6", "+", "Med", rgb(0x8FE3D1)),
    ("7", "↑", "Train", rgb(0xFFE7A3)),
    ("8", "♥", "Pet", rgb(0xFFD1E3)),
];

pub fn render(app: &App, width: u16, height: u16) -> Canvas {
    render_with_mode(app, width, height, PixelMode::Quadrant)
}

/// Deterministic software-rendered preview (used by tests and capture tools).
pub fn render_with_mode(app: &App, width: u16, height: u16, mode: PixelMode) -> Canvas {
    let mut canvas = Canvas::new(width, height);
    if !colors_enabled() {
        canvas = canvas.without_color();
    }
    let mut graphics = EngineGraphics::headless(mode);
    render_into(app, &mut canvas, &mut graphics);
    canvas
}

/// Draw the game into an engine-owned canvas using the engine's shared
/// backend and resolution mode.
pub fn render_into(app: &App, canvas: &mut Canvas, graphics: &mut EngineGraphics) {
    if canvas.width() < MIN_WIDTH || canvas.height() < MIN_HEIGHT {
        draw_too_small(canvas);
        return;
    }
    let color = colors_enabled();

    match app.mode() {
        Mode::NameEntry => draw_name_entry(canvas, app, color, graphics),
        Mode::Active => draw_main(canvas, app, color, graphics),
        Mode::Help => draw_help(canvas),
        Mode::ConfirmQuit => {
            draw_below_confirm(canvas, app, color, graphics);
            draw_confirm(canvas, app);
        }
        Mode::MiniGame => draw_mini(canvas, app, color, graphics),
        Mode::MiniResult => result::draw_result(canvas, app, color, graphics),
        Mode::Recover => draw_recover(canvas, app),
        Mode::Dead => draw_dead(canvas, app, color, graphics),
        Mode::Studio => studio::draw_studio(canvas, app, color, graphics),
        Mode::Journal => journal::draw_journal(canvas, app, graphics),
    }
}

fn colors_enabled() -> bool {
    engine_colors_enabled()
}

/// Copy every painted cell from an off-screen canvas into a target rectangle.
fn blit_cells(target: &mut Canvas, source: &Canvas, x: i32, y: i32) {
    for row in 0..source.height() {
        for col in 0..source.width() {
            if let Some(cell) = source.get(col, row) {
                target.paint(x + col, y + row, cell.ch, cell.fg, cell.bg, cell.bold);
            }
        }
    }
}

pub(crate) fn action_at(
    skin: SkinId,
    width: u16,
    height: u16,
    column: u16,
    row: u16,
) -> Option<usize> {
    frame::action_at(skin, width, height, column, row)
}

pub(crate) fn footer_key_at(
    skin: SkinId,
    width: u16,
    height: u16,
    column: u16,
    row: u16,
) -> Option<char> {
    frame::footer_key_at(skin, width, height, column, row)
}

/// Click on the confirm dialog's action row: true = confirm, false = cancel.
pub(crate) fn confirm_choice_at(width: u16, height: u16, column: u16, row: u16) -> Option<bool> {
    let (w, h) = (i32::from(width), i32::from(height));
    let box_width = 54.min(w - 4);
    let box_height = 7;
    let box_x = (w - box_width) / 2;
    let box_y = (h - box_height) / 2;
    let (column, row) = (i32::from(column), i32::from(row));
    if row != box_y + 4 || column < box_x + 1 || column >= box_x + box_width - 1 {
        return None;
    }
    Some(column < box_x + box_width / 2)
}

pub(crate) fn style_picker_skin_at(
    width: u16,
    height: u16,
    column: u16,
    row: u16,
) -> Option<SkinId> {
    frame::style_picker_skin_at(
        i32::from(width),
        i32::from(height),
        i32::from(column),
        i32::from(row),
    )
}

pub(crate) fn reduced_motion() -> bool {
    ["TERMAGOTCHI_REDUCED_MOTION", "NO_MOTION"]
        .iter()
        .any(|name| env::var_os(name).is_some_and(|value| !value.is_empty()))
}

pub(crate) fn star_ceremony_duration(calm: bool) -> f64 {
    star_ceremony::duration(calm)
}

fn compact_layout(canvas: &Canvas) -> bool {
    canvas.width() < 64 || canvas.height() < 15
}

fn draw_below_confirm(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    match app.confirm_return {
        Mode::NameEntry => draw_name_entry(canvas, app, color, graphics),
        Mode::Dead => draw_dead(canvas, app, color, graphics),
        Mode::Recover => draw_recover(canvas, app),
        Mode::Help => draw_help(canvas),
        Mode::Studio => studio::draw_studio(canvas, app, color, graphics),
        Mode::Journal => journal::draw_journal(canvas, app, graphics),
        Mode::MiniResult => result::draw_result(canvas, app, color, graphics),
        _ => draw_main(canvas, app, color, graphics),
    }
}

fn draw_too_small(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    let y = (h / 2).saturating_sub(2);
    canvas.center(0, w, y, "Terminal too small", C::Yellow, true);
    canvas.center(
        0,
        w,
        y + 2,
        &format!("Need at least {MIN_WIDTH} x {MIN_HEIGHT} cells."),
        C::Reset,
        false,
    );
    canvas.center(
        0,
        w,
        y + 3,
        &format!("Current: {w} x {h}."),
        C::DarkGrey,
        false,
    );
}

fn stage_index(stage: Stage) -> usize {
    match stage {
        Stage::Egg => 0,
        Stage::Baby => 1,
        Stage::Child => 2,
        Stage::Teen => 3,
        Stage::Adult => 4,
        Stage::Elder => 5,
    }
}

fn header_stage(game: &Game) -> String {
    let adult = matches!(game.stage, Stage::Adult | Stage::Elder);
    if adult && game.species != Species::None {
        format!("{} {}", game.species.label(), game.stage.label())
    } else {
        game.stage.label().to_string()
    }
}

fn needs_attention(game: &Game) -> bool {
    game.alive
        && !game.asleep
        && (game.sick
            || game.satiety < 20.0
            || game.happiness < 20.0
            || game.energy < 20.0
            || game.hygiene < 20.0
            || game.health < 25.0)
}

const DIM_HUD: C = theme::rgb(0x7F72A8);

/// The persistent in-game HUD ribbon: nameplate, stage pips, bond hearts, and
/// day/generation, framed on dark plum with a central glass capsule.
fn draw_status_ribbon(canvas: &mut Canvas, app: &App, compact: bool) {
    let w = canvas.width();
    let game = app.game();
    let bg = theme::TWILIGHT;
    canvas.fill_rect(0, 1, w, 1, ' ', theme::CREAM, bg);
    canvas.paint(0, 1, '▐', theme::GOLD, bg, false);
    canvas.paint(w - 1, 1, '▌', theme::GOLD, bg, false);

    let spaced = !compact;
    let pips_w = 6 + if spaced { 5 } else { 0 };
    let capsule_w = pips_w + 2 + 5 + 4;
    let capsule_x = ((w - capsule_w) / 2).max(1);
    theme::fill_capsule(canvas, capsule_x, 1, capsule_w, theme::TWILIGHT_SOFT, bg);

    let reached = stage_index(game.stage) as i32;
    let mut x = capsule_x + 2;
    for stage in 0..6 {
        let (ch, fg) = if stage <= reached {
            ('●', theme::GOLD)
        } else {
            ('○', DIM_HUD)
        };
        canvas.paint(x, 1, ch, fg, theme::TWILIGHT_SOFT, false);
        x += 1;
        if spaced && stage < 5 {
            canvas.paint(x, 1, ' ', theme::CREAM, theme::TWILIGHT_SOFT, false);
            x += 1;
        }
    }
    x += 2;
    let hearts = (game.bond / 20.0).round().clamp(0.0, 5.0) as usize;
    for index in 0..5 {
        let (ch, fg) = if index < hearts {
            ('♥', theme::ROSE)
        } else {
            ('♡', DIM_HUD)
        };
        canvas.paint(x, 1, ch, fg, theme::TWILIGHT_SOFT, false);
        x += 1;
    }

    let stage = header_stage(game);
    let left_room = (capsule_x - 6).max(4) as usize;
    let title = format!("{} · {}", game.name, stage);
    let left = if compact {
        clipped(&game.name, left_room)
    } else {
        clipped(&title, left_room)
    };
    canvas.text_on(2, 1, "✦", theme::GOLD, bg, true);
    canvas.text_on(4, 1, &left, theme::CREAM, bg, true);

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
    canvas.text_on(right_x, 1, day, theme::GOLD, bg, true);
    canvas.text_on(right_x + 2, 1, &generation, theme::CREAM_MUTED, bg, false);

    if needs_attention(game) {
        let alert_x = capsule_x + capsule_w + 2;
        if alert_x + 5 < right_x {
            theme::draw_pill(
                canvas,
                alert_x,
                1,
                "!",
                theme::ALERT,
                theme::CREAM,
                bg,
                true,
            );
        }
    }
}

/// A compact fallback tag when the scene has no sky room for the bubble.
fn draw_message_ribbon(canvas: &mut Canvas, y: i32, message: &str) {
    let w = canvas.width();
    let text = clipped(message, (w - 10).max(1) as usize);
    let tag_w = (text.chars().count() as i32 + 6).min(w - 4).max(8);
    let x = (w - tag_w) / 2;
    canvas.fill_rect(x, y, tag_w, 1, ' ', theme::INK, theme::PAPER);
    canvas.paint(x, y, '▐', theme::ROSE, theme::PAPER, false);
    canvas.paint(x + tag_w - 1, y, '▌', theme::ROSE, theme::PAPER, false);
    canvas.text_on(x + 2, y, &text, theme::INK, theme::PAPER, true);
}

/// The top and bottom action bars: a dark wooden rail holding pastel
/// capsule buttons with dark keycap chips.
fn draw_action_rail(canvas: &mut Canvas, y: i32, actions: &[(&str, &str, &str, C)]) {
    let w = canvas.width();
    let rail = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, rail);
    let compact = w < 64;
    let margin = if compact { 0 } else { 1 };
    let gap = 1;
    let count = actions.len() as i32;
    let usable = (w - margin * 2 - gap * (count - 1)).max(count);
    let base = usable / count;
    let extra = usable % count;
    let mut x = margin;
    for (index, (key, icon, label, color)) in actions.iter().enumerate() {
        let width = base + i32::from((index as i32) < extra);
        draw_action_button(canvas, x, y, width, key, icon, label, *color, rail, compact);
        x += width + gap;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_action_button(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    key: &str,
    icon: &str,
    label: &str,
    color: C,
    rail: C,
    compact: bool,
) {
    canvas.paint(x, y, '▐', color, rail, false);
    canvas.paint(x + width - 1, y, '▌', color, rail, false);
    if width <= 2 {
        return;
    }
    let inner_x = x + 1;
    let inner_w = width - 2;
    canvas.fill_rect(inner_x, y, inner_w, 1, ' ', theme::INK, color);
    let label_w = label.chars().count() as i32;
    let content_w = if compact { 4 + label_w } else { 6 + label_w };
    let start = inner_x + ((inner_w - content_w) / 2).max(0);
    theme::draw_keycap(canvas, start, y, key, theme::CREAM, theme::INK, color);
    let icon_x = if compact { start + 3 } else { start + 4 };
    let label_x = if compact { start + 4 } else { start + 6 };
    canvas.text_on(icon_x, y, icon, theme::INK, color, true);
    let room = (inner_x + inner_w - label_x).max(0) as usize;
    canvas.text_on(label_x, y, &clipped(label, room), theme::INK, color, true);
}

fn draw_control_bar(canvas: &mut Canvas, y: i32, message: &str) {
    let w = canvas.width();
    let bg = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, bg);
    canvas.paint(0, y, '▐', theme::TWILIGHT_RULE, bg, false);
    canvas.paint(w - 1, y, '▌', theme::TWILIGHT_RULE, bg, false);
    let hints = [
        ("T", "Style"),
        ("H", "Help"),
        ("J", "Journal"),
        ("V", "Studio"),
        ("S", "Save"),
        ("Q", "Quit"),
    ];
    let mut x = 1;
    for (key, label) in hints {
        let needs = 3 + 1 + label.chars().count() as i32 + 1;
        if x + needs > w - 2 {
            break;
        }
        x += theme::draw_key_hint(
            canvas,
            x,
            y,
            key,
            label,
            theme::KEYCAP_BG,
            theme::KEYCAP_FG,
            theme::CREAM_MUTED,
            bg,
        ) + 1;
    }
    if x + 6 < w {
        canvas.paint(x, y, '│', theme::TWILIGHT_RULE, bg, false);
        x += 2;
        let available = (w - 1 - x).max(0) as usize;
        if available >= 4 && !message.is_empty() {
            canvas.text_on(x, y, &clipped(message, available), theme::CREAM, bg, false);
        }
    }
}

fn draw_hint_bar(canvas: &mut Canvas, y: i32, left: &str, message: &str) {
    let w = canvas.width();
    let bg = theme::TWILIGHT;
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, bg);
    canvas.paint(0, y, '▐', theme::GOLD, bg, false);
    canvas.paint(w - 1, y, '▌', theme::GOLD, bg, false);
    let left_w = left.chars().count() as i32;
    canvas.text_on(2, y, left, theme::GOLD, bg, true);
    let msg_x = 2 + left_w + 3;
    let available = (w - 2 - msg_x).max(0) as usize;
    if available >= 4 && !message.is_empty() {
        let text = clipped(message, available);
        canvas.text_on(msg_x, y, &text, theme::CREAM, bg, false);
    }
}

fn draw_footer_line(canvas: &mut Canvas, y: i32, text: &str, fg: C, bold: bool) {
    let w = canvas.width();
    let bg = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, y, w, 1, ' ', fg, bg);
    canvas.center_on(0, w, y, text, fg, bg, bold);
}

fn draw_panel(canvas: &mut Canvas, x: i32, y: i32, width: i32, height: i32, bg: C, edge: C) {
    if width < 2 || height < 2 {
        return;
    }
    canvas.fill_rect(x, y, width, height, ' ', theme::INK, bg);
    let right = x + width - 1;
    let bottom = y + height - 1;
    for col in x + 1..right {
        canvas.paint(col, y, '─', edge, bg, false);
        canvas.paint(col, bottom, '─', edge, bg, false);
    }
    for row in y + 1..bottom {
        canvas.paint(x, row, '│', edge, bg, false);
        canvas.paint(right, row, '│', edge, bg, false);
    }
    for (col, row, ch) in [
        (x, y, '╭'),
        (right, y, '╮'),
        (x, bottom, '╰'),
        (right, bottom, '╯'),
    ] {
        canvas.paint(col, row, ch, edge, bg, false);
    }
}

fn draw_main(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let layout = frame::main_layout(app.frame_skin(), canvas.width(), canvas.height());
    if layout.chrome == frame::Chrome::Frameless {
        draw_main_classic(canvas, app, color, graphics);
    } else {
        frame::draw_main_frame(canvas, app, color, graphics, &layout);
    }
    if app.style_picker_open() {
        frame::draw_style_picker(canvas, app);
    }
    if app.debug.is_open() {
        debug::draw_debug_console(canvas, &app.debug, app.game());
    }
}

fn draw_main_classic(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let compact = compact_layout(canvas);
    let height = canvas.height();
    let (scene_rows, bottom_row, hint_row) = if compact {
        (height - 2, height - 1, None)
    } else {
        (height - 3, height - 2, Some(height - 1))
    };
    let game = app.game();
    let worn = app.worn_trinkets();
    let fresh = app.recent_message().map(str::to_owned);
    let bubble = if app.capture_mode || (compact && fresh.is_some()) {
        None
    } else {
        Some(fresh.unwrap_or_else(|| scene::default_bubble(game)))
    };
    scene::draw_scene(
        canvas,
        graphics,
        1,
        scene_rows,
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
        color,
        reduced_motion() || app.capture_mode,
    );
    draw_status_ribbon(canvas, app, compact);
    if compact
        && !app.capture_mode
        && app.toasts.is_empty()
        && let Some(message) = app.recent_message()
    {
        draw_message_ribbon(canvas, 2, message);
    }
    draw_action_rail(canvas, 0, &ACTIONS[..4]);
    draw_action_rail(canvas, bottom_row, &ACTIONS[4..]);
    if let Some(toast) = app.toasts.front() {
        draw_toast(canvas, toast, 2);
    }
    if let Some(y) = hint_row {
        let message = app
            .messages()
            .back()
            .map(String::as_str)
            .unwrap_or_else(|| context_hint(game));
        draw_control_bar(canvas, y, message);
    }
}

/// A small gold-edged ribbon for newly earned progress, floating over the sky.
fn draw_toast(canvas: &mut Canvas, toast: &crate::app::Toast, y: i32) {
    draw_toast_in(canvas, 0, canvas.width(), y, toast);
}

fn draw_toast_in(
    canvas: &mut Canvas,
    left: i32,
    available: i32,
    y: i32,
    toast: &crate::app::Toast,
) {
    let line = format!("{}  {} · {}", toast.icon, toast.title, toast.detail);
    let text = clipped(&line, (available - 10).max(1) as usize);
    let inner = text.chars().count() as i32;
    let width = (inner + 6).min(available - 4).max(8);
    let x = left + (available - width) / 2;
    canvas.fill_rect(x, y, width, 1, ' ', theme::INK, theme::PAPER);
    canvas.paint(x, y, '▐', theme::GOLD, theme::PAPER, false);
    canvas.paint(x + width - 1, y, '▌', theme::GOLD, theme::PAPER, false);
    canvas.text_on(x + 2, y, &text, theme::INK, theme::PAPER, true);
}

fn context_hint(game: &Game) -> &'static str {
    if !game.alive {
        "This pet has passed on."
    } else if game.stage == Stage::Egg {
        "Your egg is warming. Hatches soon!"
    } else if game.asleep {
        "Asleep. Press [5] to wake."
    } else if game.sick {
        "Sick. Press [6] for medicine."
    } else if game.energy < 20.0 {
        "Tired. Press [5] to let it sleep."
    } else if game.satiety < 20.0 {
        "Hungry. Press [1] for a meal."
    } else if game.hygiene < 20.0 {
        "Dirty. Press [4] to clean up."
    } else {
        "Actions explain themselves if blocked."
    }
}

fn name_preview_game(app: &App) -> Game {
    let mut game = Game::new("Preview", 1, 1);
    game.stage = Stage::Child;
    game.species = Species::Dewdrop;
    game.age = 1_800.0;
    game.palette = 0;
    game.set_sprite_set(app.name_set);
    game.set_custom_model(app.name_custom.clone());
    game
}

fn draw_name_entry(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let compact = canvas.width() < 72 || canvas.height() < 20;
    if compact {
        draw_name_entry_compact(canvas, app, color, graphics);
    } else {
        draw_name_entry_full(canvas, app, color, graphics);
    }
}

fn draw_name_entry_full(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
) {
    let w = canvas.width();
    let height = canvas.height();
    let preview = name_preview_game(app);
    scene::draw_scene(
        canvas,
        graphics,
        1,
        height - 2,
        &preview,
        &app.models,
        &[None; 3],
        app.anim_time,
        app.anim_time,
        WalkFrame::still(),
        0.0,
        None,
        None,
        None,
        color,
        reduced_motion(),
    );
    let bg = theme::TWILIGHT;
    canvas.fill_rect(0, 0, w, 1, ' ', theme::CREAM, bg);
    canvas.paint(0, 0, '▐', theme::GOLD, bg, false);
    canvas.paint(w - 1, 0, '▌', theme::GOLD, bg, false);
    canvas.text_on(2, 0, "✦", theme::GOLD, bg, true);
    canvas.text_on(4, 0, "TERMAGOTCHI", theme::CREAM, bg, true);
    let tag = "A little friend is on the way";
    theme::draw_pill(
        canvas,
        w - 2 - theme::pill_width(tag),
        0,
        tag,
        theme::LAVENDER_SOFT,
        theme::LAVENDER_INK,
        bg,
        true,
    );

    let box_width = (w - 12).clamp(50, 70);
    let x = (w - box_width) / 2;
    let y = 2;
    theme::draw_paper_shadow(canvas, x, y, box_width, 10);
    draw_panel(
        canvas,
        x,
        y,
        box_width,
        10,
        theme::PAPER,
        theme::rgb(0xF0B7C8),
    );
    draw_name_fields(canvas, app, x + 1, box_width - 2, y, false);
    draw_footer_line(
        canvas,
        height - 1,
        "A cozy pixel friend is waiting to hatch",
        BAR_MUTED,
        false,
    );
}

fn draw_name_entry_compact(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
) {
    let w = canvas.width();
    let height = canvas.height();

    let bg = theme::TWILIGHT;
    canvas.fill_rect(0, 0, w, 1, ' ', theme::CREAM, bg);
    canvas.text_on(1, 0, "✦", theme::GOLD, bg, true);
    canvas.text_on(3, 0, "TERMAGOTCHI", theme::CREAM, bg, true);
    let right = "New friend";
    theme::draw_pill(
        canvas,
        w - 1 - theme::pill_width(right),
        0,
        right,
        theme::GOLD_SOFT,
        theme::GOLD_INK,
        bg,
        true,
    );

    canvas.fill_rect(0, 1, w, 5, ' ', theme::INK, theme::PAPER);
    draw_name_fields(canvas, app, 0, w, 1, true);

    let scene_rows = (height - 7).max(1);
    let preview = name_preview_game(app);
    scene::draw_scene(
        canvas,
        graphics,
        6,
        scene_rows,
        &preview,
        &app.models,
        &[None; 3],
        app.anim_time,
        app.anim_time,
        WalkFrame::still(),
        0.0,
        None,
        None,
        None,
        color,
        reduced_motion(),
    );
    let alert = app.name_custom_model().is_some() || app.models.notice().is_some();
    let hint = if app.name_custom_model().is_some() {
        CUSTOM_MODEL_WARNING_COMPACT.to_string()
    } else if let Some(notice) = app.models.notice() {
        notice.to_string()
    } else if app.has_game {
        "Tab ideas  ←/→ model  Enter begin  Esc back".to_string()
    } else {
        "Tab ideas  ←/→ model  Enter begin  Ctrl-C quit".to_string()
    };
    draw_footer_line(
        canvas,
        height - 1,
        &clipped(&hint, w as usize),
        if alert { BAR_ALERT } else { BAR_MUTED },
        alert,
    );
}

fn draw_name_fields(canvas: &mut Canvas, app: &App, x: i32, width: i32, y: i32, compact: bool) {
    let generation = if app.has_game {
        format!("Generation {} - a new beginning.", app.name_generation)
    } else {
        format!("Generation {} - your first egg.", app.name_generation)
    };
    let default_name = app
        .name_suggestions
        .first()
        .map(String::as_str)
        .unwrap_or("Mochi");
    let title_y = if compact { y } else { y + 1 };
    let prompt_y = if compact { y + 1 } else { y + 2 };
    let input_y = if compact { y + 2 } else { y + 3 };
    let set_y = if compact { y + 3 } else { y + 6 };
    let ideas_y = y + 4;
    canvas.center_on(
        x,
        width,
        title_y,
        &generation,
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    let prompt = format!("Name your pet (Enter for {default_name}):");
    canvas.center_on(
        x,
        width,
        prompt_y,
        &clipped(&prompt, width.max(1) as usize),
        theme::INK,
        theme::PAPER,
        true,
    );
    canvas.center_on(
        x,
        width,
        input_y,
        &format!("{}_", app.name_input),
        theme::ROSE_INK,
        theme::PAPER,
        true,
    );
    let mut ideas = String::from("Ideas: ");
    for (index, name) in app.name_suggestions.iter().enumerate() {
        if index > 0 {
            ideas.push_str(" · ");
        }
        if index == app.name_suggestion_index {
            ideas.push('[');
            ideas.push_str(name);
            ideas.push(']');
        } else {
            ideas.push_str(name);
        }
    }
    ideas.push_str("  [Tab]");
    canvas.center_on(
        x,
        width,
        ideas_y,
        &clipped(&ideas, width.max(1) as usize),
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
    let set_line = if compact {
        format!("Model: ‹ {} ›  ←/→", app.name_model_label())
    } else {
        format!("Model: ‹ {} ›   ←/→ change", app.name_model_label())
    };
    canvas.center_on(
        x,
        width,
        set_y,
        &clipped(&set_line, width.max(1) as usize),
        theme::ROSE_INK,
        theme::PAPER,
        true,
    );
    if !compact {
        let (detail, color) = if app.name_custom_model().is_some() {
            (CUSTOM_MODEL_WARNING.to_string(), theme::ROSE_INK)
        } else if let Some(notice) = app.models.notice() {
            (notice.to_string(), theme::ROSE_INK)
        } else {
            (app.name_set.blurb().to_string(), theme::INK_SOFT)
        };
        canvas.center_on(
            x,
            width,
            y + 7,
            &clipped(&detail, width.max(1) as usize),
            color,
            theme::PAPER,
            false,
        );
        canvas.center_on(
            x,
            width,
            y + 8,
            "Tab: name idea   ←/→: model   Enter: begin   Ctrl-C: quit",
            theme::INK_SOFT,
            theme::PAPER,
            false,
        );
    }
}

#[derive(Debug, Clone, Copy)]
struct Area {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

fn draw_help(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    canvas.fill_rect(0, 0, w, h, ' ', theme::CREAM, theme::TWILIGHT);
    canvas.text_on(2, 0, "✦", theme::GOLD, theme::TWILIGHT, true);
    canvas.text_on(4, 0, "HOW TO PLAY", theme::CREAM, theme::TWILIGHT, true);
    let badge = "FIELD NOTES";
    let bx = (w - 2 - theme::pill_width(badge)).max(20);
    if bx > 4 + 11 + 2 {
        theme::draw_pill(
            canvas,
            bx,
            0,
            badge,
            theme::LAVENDER_SOFT,
            theme::LAVENDER_INK,
            theme::TWILIGHT,
            true,
        );
    }
    if w >= 72 && h >= 23 {
        draw_help_full(canvas);
    } else {
        draw_help_compact(canvas);
    }
    draw_help_footer(canvas, h - 1);
}

fn draw_help_full(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    theme::draw_ornament_rule(
        canvas,
        2,
        1,
        w - 4,
        theme::TWILIGHT_RULE,
        theme::GOLD,
        theme::TWILIGHT,
    );
    let page_x = 2;
    let page_y = 3;
    let page_w = w - 4;
    let page_h = h - 6;
    theme::draw_paper_shadow(canvas, page_x, page_y, page_w, page_h);
    draw_panel(
        canvas,
        page_x,
        page_y,
        page_w,
        page_h,
        theme::PAPER,
        theme::rgb(0xF0B7C8),
    );
    let area = Area {
        x: page_x + 1,
        y: page_y + 1,
        w: page_w - 2,
        h: page_h - 2,
    };
    let gap = 3;
    let col_w = (area.w - 4 - gap) / 2;
    let left_x = area.x + 2;
    let right_x = left_x + col_w + gap;

    draw_help_section(canvas, left_x, area.y + 1, col_w, "CARE", theme::ROSE_INK);
    let care: [(&str, &str, C); 9] = [
        ("▲", "Meal    (1) restores satiety", theme::GOLD_INK),
        ("★", "Treat   (2) sweet happiness", theme::ROSE_INK),
        ("♪", "Play    (3) Catch the Stars", theme::LAVENDER_INK),
        ("✿", "Clean   (4) freshens up", theme::MINT_INK),
        ("☾", "Sleep   (5) restores energy", theme::LAVENDER_INK),
        ("+", "Medicine (6) cures illness", theme::MINT_INK),
        ("↑", "Train   (7) discipline up", theme::GOLD_INK),
        ("♥", "Pet     (8) bond up", theme::ROSE_INK),
        ("✦", "V Studio · J Journal · T Style", theme::LAVENDER_INK),
    ];
    for (index, (icon, text, color)) in care.iter().enumerate() {
        let y = area.y + 3 + index as i32;
        canvas.text_on(left_x, y, icon, *color, theme::PAPER, true);
        canvas.text_on(
            left_x + 2,
            y,
            &clipped(text, (col_w - 2).max(4) as usize),
            theme::INK,
            theme::PAPER,
            false,
        );
    }

    draw_help_section(canvas, right_x, area.y + 1, col_w, "LIFE", theme::MINT_INK);
    let life = [
        "Egg → Baby → Child → Teen",
        "→ Adult → Elder in 48h",
        "Spark · Dewdrop · Pebble",
        "Care shapes the adult form.",
        "Away needs slow down (8h).",
        "Neglect can't kill away.",
    ];
    for (index, text) in life.iter().enumerate() {
        let y = area.y + 3 + index as i32;
        canvas.paint(right_x, y, '·', theme::GOLD_INK, theme::PAPER, true);
        canvas.text_on(
            right_x + 2,
            y,
            &clipped(text, (col_w - 2).max(4) as usize),
            theme::INK,
            theme::PAPER,
            false,
        );
    }
    draw_help_section(
        canvas,
        right_x,
        area.y + 10,
        col_w,
        "SAVES",
        theme::GOLD_INK,
    );
    let saves = ["Autosave on every action.", "S save · Q quit · Esc back"];
    for (index, text) in saves.iter().enumerate() {
        let y = area.y + 12 + index as i32;
        canvas.paint(right_x, y, '·', theme::GOLD_INK, theme::PAPER, true);
        canvas.text_on(
            right_x + 2,
            y,
            &clipped(text, (col_w - 2).max(4) as usize),
            theme::INK,
            theme::PAPER,
            false,
        );
    }

    if area.h >= 16 {
        theme::draw_ornament_rule(
            canvas,
            area.x + 2,
            area.y + area.h - 2,
            area.w - 4,
            theme::PAPER_RULE,
            theme::GOLD_INK,
            theme::PAPER,
        );
    }
    canvas.center_on(
        area.x,
        area.w,
        area.y + area.h - 1,
        "No streaks to lose. Wishes wait for you.",
        theme::ROSE_INK,
        theme::PAPER,
        true,
    );
}

fn draw_help_compact(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    let page_x = 1;
    let page_y = 1;
    let page_w = w - 2;
    let page_h = h - 2;
    draw_panel(
        canvas,
        page_x,
        page_y,
        page_w,
        page_h,
        theme::PAPER,
        theme::rgb(0xF0B7C8),
    );
    let x = page_x + 2;
    let width = (page_w - 4).max(8) as usize;
    let y = page_y + 1;
    draw_help_section(canvas, x, y, page_w - 4, "CARE", theme::ROSE_INK);
    let lines = [
        "1 Meal  2 Treat  3 Play  4 Clean",
        "5 Sleep  6 Medicine  7 Train  8 Pet",
        "V Studio · J Journal · T Style · H Help",
    ];
    for (index, line) in lines.iter().enumerate() {
        canvas.text_on(
            x,
            y + 1 + index as i32,
            &clipped(line, width),
            theme::INK,
            theme::PAPER,
            false,
        );
    }
    draw_help_section(canvas, x, y + 5, page_w - 4, "LIFE", theme::MINT_INK);
    let life = [
        "Egg → Baby → Child → Teen",
        "→ Adult → Elder in 48h",
        "Spark · Dewdrop · Pebble · S save",
    ];
    for (index, line) in life.iter().enumerate() {
        canvas.text_on(
            x,
            y + 6 + index as i32,
            &clipped(line, width),
            theme::INK,
            theme::PAPER,
            false,
        );
    }
}

fn draw_help_section(canvas: &mut Canvas, x: i32, y: i32, width: i32, label: &str, ink: C) {
    canvas.paint(x, y, '◆', ink, theme::PAPER, false);
    canvas.text_on(x + 2, y, label, ink, theme::PAPER, true);
    let line_x = x + 3 + label.chars().count() as i32;
    if line_x < x + width {
        canvas.fill_rect(
            line_x,
            y,
            x + width - line_x,
            1,
            '─',
            theme::PAPER_RULE,
            theme::PAPER,
        );
    }
}

fn draw_help_footer(canvas: &mut Canvas, y: i32) {
    let w = canvas.width();
    let bg = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, bg);
    let labels = ["H", "Esc", "Enter"];
    let mut widths = Vec::new();
    for key in labels {
        widths.push(key.chars().count() as i32 + 2 + 1 + 5);
    }
    let total = widths.iter().sum::<i32>() + 2 * (labels.len() as i32 - 1);
    let mut x = ((w - total) / 2).max(1);
    for key in labels {
        x += theme::draw_key_hint(
            canvas,
            x,
            y,
            key,
            "Close",
            theme::KEYCAP_BG,
            theme::KEYCAP_FG,
            theme::CREAM_MUTED,
            bg,
        ) + 2;
    }
}

fn draw_mini(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let Some(mini) = app.mini() else {
        draw_main(canvas, app, color, graphics);
        return;
    };
    let compact = compact_layout(canvas);
    let height = canvas.height();
    let (scene_rows, legend_y, hint_y) = if compact {
        (height - 2, None, Some(height - 1))
    } else {
        (height - 3, Some(height - 2), Some(height - 1))
    };
    scene::draw_minigame_scene(
        canvas,
        graphics,
        1,
        scene_rows,
        mini,
        app.anim_time,
        color,
        reduced_motion(),
    );
    draw_mini_top(canvas, mini, app.journal.best_score());
    if let Some(y) = legend_y {
        draw_mini_legend(canvas, y);
    }
    if let Some(y) = hint_y {
        if compact {
            draw_mini_tip_compact(canvas, y);
        } else {
            draw_mini_controls(canvas, y);
        }
    }
}

fn draw_mini_top(canvas: &mut Canvas, mini: &MiniGame, best: u32) {
    let w = canvas.width();
    let bg = theme::TWILIGHT;
    canvas.fill_rect(0, 0, w, 1, ' ', theme::CREAM, bg);
    canvas.paint(0, 0, '▐', theme::GOLD, bg, false);
    canvas.paint(w - 1, 0, '▌', theme::GOLD, bg, false);
    let title = if w >= 60 { "CATCH THE STARS" } else { "STARS" };
    canvas.text_on(2, 0, "✦", theme::GOLD, bg, true);
    canvas.text_on(4, 0, title, theme::CREAM, bg, true);

    let wide = w >= 64;
    let time_text = if wide {
        format!("Time {:>4.1}s", mini.time_left())
    } else {
        format!("{:>4.1}s", mini.time_left())
    };
    let score_text = if wide {
        format!("Score {}", mini.score)
    } else {
        format!("{} pts", mini.score)
    };
    let time_len = time_text.chars().count() as i32;
    let score_gap = if wide { 3 } else { 2 };
    let content_w = time_len + score_gap + score_text.chars().count() as i32;
    let cap_w = content_w + 4;
    let left_end = 4 + title.chars().count() as i32 + 2;
    let rx = (w - 1 - cap_w).max(left_end + 2);
    theme::fill_capsule(canvas, rx, 0, cap_w, theme::TWILIGHT_SOFT, bg);
    let urgent = mini.time_left() < 4.0;
    canvas.text_on(
        rx + 2,
        0,
        &time_text,
        if urgent {
            theme::ALERT
        } else {
            theme::CREAM_MUTED
        },
        theme::TWILIGHT_SOFT,
        urgent,
    );
    canvas.text_on(
        rx + 2 + time_len + score_gap,
        0,
        &score_text,
        theme::GOLD,
        theme::TWILIGHT_SOFT,
        true,
    );

    let limit = rx - 2;
    let token_gap = if wide { 2 } else { 1 };
    let mut x = left_end;
    if mini.combo >= 2 {
        let text = format!("x{}", mini.combo);
        let width = theme::pill_width(&text);
        if x + width <= limit {
            let pill_bg = if mini.combo >= 5 {
                theme::ROSE
            } else {
                theme::LAVENDER
            };
            theme::draw_pill(canvas, x, 0, &text, pill_bg, theme::INK, bg, true);
            x += width + token_gap;
        }
    }
    if x + 3 <= limit {
        let rating = mini.current_rating();
        for index in 0..3 {
            let filled = (index as u32) < rating;
            let (ch, fg) = if filled {
                ('★', theme::GOLD)
            } else {
                ('☆', DIM_HUD)
            };
            canvas.paint(x + index, 0, ch, fg, bg, filled);
        }
        x += 3 + token_gap;
    }
    if best > 0 {
        let text = format!("Best {best}");
        if wide {
            let width = theme::pill_width(&text);
            if x + width <= limit {
                theme::draw_pill(
                    canvas,
                    x,
                    0,
                    &text,
                    theme::TWILIGHT_SOFT,
                    theme::CREAM_MUTED,
                    bg,
                    false,
                );
            }
        } else if x + text.chars().count() as i32 <= limit {
            canvas.text_on(x, 0, &text, theme::CREAM_MUTED, bg, false);
        }
    }
}

fn draw_mini_legend(canvas: &mut Canvas, y: i32) {
    let w = canvas.width();
    let rail = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, rail);
    let parts = [
        ("● Fruit +2", theme::ROSE_SOFT, theme::ROSE_INK),
        ("★ Star +4", theme::GOLD_SOFT, theme::GOLD_INK),
        ("✧ Gold +8", theme::GOLD, theme::INK),
        ("▲ Rock -3", theme::LAVENDER_SOFT, theme::INK_SOFT),
    ];
    let gap = 2;
    let total: i32 = parts
        .iter()
        .map(|(text, _, _)| theme::pill_width(text))
        .sum::<i32>()
        + gap * (parts.len() as i32 - 1);
    let mut x = ((w - total) / 2).max(1);
    for (text, bg, fg) in parts {
        let width = theme::draw_pill(canvas, x, y, text, bg, fg, rail, true);
        x += width + gap;
    }
}

fn draw_mini_controls(canvas: &mut Canvas, y: i32) {
    let w = canvas.width();
    let bg = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, bg);
    let total = 36;
    let mut x = ((w - total) / 2).max(1);
    for key in ["A", "D"] {
        x += theme::draw_keycap(canvas, x, y, key, theme::KEYCAP_BG, theme::KEYCAP_FG, bg) + 1;
    }
    canvas.text_on(x, y, "or", theme::CREAM_MUTED, bg, false);
    x += 3;
    for key in ["←", "→"] {
        x += theme::draw_keycap(canvas, x, y, key, theme::KEYCAP_BG, theme::KEYCAP_FG, bg) + 1;
    }
    canvas.text_on(x, y, "Move", theme::CREAM_MUTED, bg, false);
    x += 7;
    x += theme::draw_keycap(canvas, x, y, "Esc", theme::KEYCAP_BG, theme::KEYCAP_FG, bg) + 1;
    canvas.text_on(x, y, "Stop", theme::CREAM_MUTED, bg, false);
}

fn draw_mini_tip_compact(canvas: &mut Canvas, y: i32) {
    let w = canvas.width();
    let bg = theme::TWILIGHT_DEEP;
    canvas.fill_rect(0, y, w, 1, ' ', theme::CREAM, bg);
    let parts: [(&str, C); 11] = [
        ("●+2", theme::ROSE),
        ("  ", theme::CREAM_MUTED),
        ("★+4", theme::GOLD),
        ("  ", theme::CREAM_MUTED),
        ("✧+8", theme::GOLD),
        ("  ", theme::CREAM_MUTED),
        ("▲-3", theme::LAVENDER),
        ("   ", theme::CREAM_MUTED),
        ("A/D Move", theme::CREAM),
        ("  ", theme::CREAM_MUTED),
        ("Esc Stop", theme::CREAM_MUTED),
    ];
    let total: i32 = parts
        .iter()
        .map(|(text, _)| text.chars().count() as i32)
        .sum();
    let mut x = ((w - total) / 2).max(1);
    for (text, color) in parts {
        canvas.text_on(x, y, text, color, bg, true);
        x += text.chars().count() as i32;
    }
}

fn draw_dead(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    if let Some(ceremony) = app.star_ceremony.as_ref() {
        star_ceremony::draw(canvas, app, color, graphics, ceremony);
        return;
    }
    let full = canvas.width() >= 72 && canvas.height() >= 22;
    if full {
        draw_dead_full(canvas, app, color, graphics);
    } else {
        draw_dead_compact(canvas, app, color, graphics);
    }
}

fn draw_dead_full(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let game = app.game();
    let worn = app.worn_trinkets();
    let w = canvas.width();
    let height = canvas.height();
    scene::draw_scene(
        canvas,
        graphics,
        1,
        height - 2,
        game,
        &app.models,
        &worn,
        app.anim_time,
        app.wander_time,
        app.walk_frame(),
        1.0,
        app.sky_constellation(),
        app.effect,
        None,
        color,
        reduced_motion(),
    );
    let bg = theme::TWILIGHT;
    canvas.fill_rect(0, 0, w, 1, ' ', theme::CREAM, bg);
    canvas.paint(0, 0, '▐', theme::GOLD, bg, false);
    canvas.paint(w - 1, 0, '▌', theme::GOLD, bg, false);
    canvas.text_on(2, 0, "✦", theme::GOLD, bg, true);
    canvas.text_on(4, 0, "TERMAGOTCHI", theme::CREAM, bg, true);
    canvas.center_on(
        0,
        w,
        0,
        &format!("Remembering {}", game.name),
        theme::GOLD,
        bg,
        true,
    );

    let box_width = (w - 12).clamp(52, 72);
    let x = (w - box_width) / 2;
    let y = 2;
    theme::draw_paper_shadow(canvas, x, y, box_width, 6);
    draw_panel(
        canvas,
        x,
        y,
        box_width,
        6,
        theme::PAPER,
        theme::rgb(0xF0B7C8),
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        &format!("Remembering {}", game.name),
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 2,
        &format!(
            "{} lived {} and reached the {} stage.",
            game.name,
            format_age(game.age),
            game.stage.label()
        ),
        INK,
        PAPER,
        false,
    );
    let cause = game.death.map_or("Unknown", DeathCause::label);
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 3,
        &format!(
            "Cause: {cause}    Care mistakes: {}    Generation: {}",
            game.care_mistakes, game.generation
        ),
        INK,
        PAPER,
        false,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 4,
        "A new egg is ready when you are.",
        INK,
        PAPER,
        false,
    );

    let next_generation = game.generation.saturating_add(1);
    let left = format!("[N] Hatch generation {next_generation}     [Q] Quit");
    draw_hint_bar(
        canvas,
        height - 1,
        &left,
        "A little light stays in your pocket.",
    );
}

fn draw_dead_compact(canvas: &mut Canvas, app: &App, color: bool, graphics: &mut EngineGraphics) {
    let game = app.game();
    let w = canvas.width();
    let height = canvas.height();
    let bg = theme::TWILIGHT;
    canvas.fill_rect(0, 0, w, 1, ' ', theme::CREAM, bg);
    canvas.text_on(1, 0, "✦", theme::GOLD, bg, true);
    canvas.center_on(
        0,
        w,
        0,
        &clipped(
            &format!("Remembering {}", game.name),
            (w - 6).max(1) as usize,
        ),
        theme::GOLD,
        bg,
        true,
    );

    canvas.fill_rect(0, 1, w, 2, ' ', theme::INK, theme::PAPER);
    let lived = format!(
        "{} lived {} and reached the {} stage.",
        game.name,
        format_age(game.age),
        game.stage.label()
    );
    canvas.center_on(
        0,
        w,
        1,
        &clipped(&lived, (w - 2).max(1) as usize),
        INK,
        PAPER,
        false,
    );
    let cause = game.death.map_or("Unknown", DeathCause::label);
    let details = format!(
        "Cause: {cause}  Care mistakes: {}  Gen: {}",
        game.care_mistakes, game.generation
    );
    canvas.center_on(
        0,
        w,
        2,
        &clipped(&details, (w - 2).max(1) as usize),
        INK,
        PAPER,
        false,
    );

    let scene_rows = height - 4;
    let worn = app.worn_trinkets();
    scene::draw_scene(
        canvas,
        graphics,
        3,
        scene_rows,
        game,
        &app.models,
        &worn,
        app.anim_time,
        app.wander_time,
        app.walk_frame(),
        1.0,
        app.sky_constellation(),
        app.effect,
        None,
        color,
        reduced_motion(),
    );
    let next_generation = game.generation.saturating_add(1);
    draw_footer_line(
        canvas,
        height - 1,
        &format!("[N] Hatch generation {next_generation}   [Q] Quit"),
        BAR_GOLD,
        true,
    );
}

fn draw_recover(canvas: &mut Canvas, app: &App) {
    let full = canvas.width() >= 72 && canvas.height() >= 20;
    if full {
        draw_recover_full(canvas, app);
    } else {
        draw_recover_compact(canvas, app);
    }
}

fn draw_recover_full(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let max_chars = (w - 8).max(0) as usize;
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, DARK_BG);
    canvas.text_on(2, 0, "✦ TERMAGOTCHI", BAR_GOLD, DARK_BG, true);
    canvas.fill_rect(1, 1, w - 2, 1, '─', DARK_RULE, DARK_BG);
    canvas.center_on(
        0,
        w,
        4,
        "The save file could not be read.",
        BAR_GOLD,
        DARK_BG,
        true,
    );
    canvas.center_on(
        0,
        w,
        6,
        &format!("({})", clipped(&app.recovery_message, max_chars)),
        BAR_MUTED,
        DARK_BG,
        false,
    );
    canvas.center_on(
        0,
        w,
        8,
        &format!(
            "Save: {}",
            clipped(&app.store_path().display().to_string(), max_chars)
        ),
        BAR_MUTED,
        DARK_BG,
        false,
    );

    let has_backup = app.recovery_backup.is_some();
    if has_backup {
        canvas.center_on(
            0,
            w,
            11,
            "A valid backup from the previous save is available.",
            rgb(0xA8E6CF),
            DARK_BG,
            false,
        );
        canvas.center_on(
            0,
            w,
            14,
            "[B] Restore backup     [N] Start a new pet     [Q] Quit",
            BAR_GOLD,
            DARK_BG,
            true,
        );
    } else {
        canvas.center_on(
            0,
            w,
            11,
            "No valid backup is available.",
            BAR_ALERT,
            DARK_BG,
            false,
        );
        canvas.center_on(
            0,
            w,
            14,
            "[N] Start a new pet     [Q] Quit",
            BAR_GOLD,
            DARK_BG,
            true,
        );
    }
    canvas.center_on(
        0,
        w,
        17,
        "The unreadable file stays on disk until you start a new pet.",
        BAR_INK,
        DARK_BG,
        false,
    );
    canvas.center_on(
        0,
        w,
        18,
        "Starting a new pet or restoring writes the save again.",
        BAR_INK,
        DARK_BG,
        false,
    );
    canvas.center_on(
        0,
        w,
        h - 1,
        "Q or Esc quits without writing anything.",
        BAR_MUTED,
        DARK_BG,
        false,
    );
}

fn draw_recover_compact(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let max_chars = (w - 4).max(0) as usize;
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, DARK_BG);
    canvas.text_on(2, 0, "✦ TERMAGOTCHI", BAR_GOLD, DARK_BG, true);
    canvas.fill_rect(1, 1, w - 2, 1, '─', DARK_RULE, DARK_BG);
    canvas.center_on(
        0,
        w,
        2,
        "The save file could not be read.",
        BAR_GOLD,
        DARK_BG,
        true,
    );
    canvas.center_on(
        0,
        w,
        3,
        &format!("({})", clipped(&app.recovery_message, max_chars)),
        BAR_MUTED,
        DARK_BG,
        false,
    );
    canvas.center_on(
        0,
        w,
        4,
        &format!(
            "Save: {}",
            clipped(&app.store_path().display().to_string(), max_chars)
        ),
        BAR_MUTED,
        DARK_BG,
        false,
    );

    let has_backup = app.recovery_backup.is_some();
    if has_backup {
        canvas.center_on(
            0,
            w,
            6,
            "A valid backup is available.",
            rgb(0xA8E6CF),
            DARK_BG,
            false,
        );
        canvas.center_on(
            0,
            w,
            8,
            "[B] Restore backup  [N] New pet  [Q] Quit",
            BAR_GOLD,
            DARK_BG,
            true,
        );
    } else {
        canvas.center_on(
            0,
            w,
            6,
            "No valid backup is available.",
            BAR_ALERT,
            DARK_BG,
            false,
        );
        canvas.center_on(
            0,
            w,
            8,
            "[N] Start a new pet  [Q] Quit",
            BAR_GOLD,
            DARK_BG,
            true,
        );
    }
    let note = if h >= 14 {
        "Starting new or restoring rewrites the save."
    } else {
        "Starting fresh rewrites the save."
    };
    canvas.center_on(0, w, h - 3, note, BAR_INK, DARK_BG, false);
    canvas.center_on(
        0,
        w,
        h - 1,
        "Q or Esc quits without writing anything.",
        BAR_MUTED,
        DARK_BG,
        false,
    );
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
    let _ = write!(out, "...");
    out
}

fn draw_confirm(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let box_width = 54.min(w - 4);
    let box_height = 7;
    let x = (w - box_width) / 2;
    let y = (h - box_height) / 2;
    theme::draw_paper_shadow(canvas, x, y, box_width, box_height);
    draw_panel(
        canvas,
        x,
        y,
        box_width,
        box_height,
        theme::PAPER,
        theme::rgb(0xF0B7C8),
    );

    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        "Quit Termagotchi?",
        theme::ROSE_INK,
        theme::PAPER,
        true,
    );
    let subtitle = if app.has_game {
        "Your progress will be saved."
    } else {
        "No pet has been created yet."
    };
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 2,
        subtitle,
        theme::INK,
        theme::PAPER,
        false,
    );

    let actions = if app.has_game {
        "[Y] Save and quit      [N] Keep playing"
    } else {
        "[Y] Quit      [N] Go back"
    };
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 4,
        actions,
        theme::INK,
        theme::PAPER,
        true,
    );
}

#[cfg(test)]
mod tests;
