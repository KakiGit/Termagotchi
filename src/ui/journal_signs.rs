//! The Star Signs page of the pocket journal. It keeps the paper-and-ink page
//! around a true night-sky window; the constellation itself is painted by the
//! same renderer as the meadow sky.

use crossterm::style::Color as C;
use termforge::EngineGraphics;

use crate::app::App;
use crate::game::star_signs::{STAR_SIGN_COUNT, StarSign};

use super::constellations::{
    PixelRect, SignLayout, SignRender, draw_scatter, draw_sign, paint_night,
};
use super::journal::{Area, SideRow, draw_cursor, draw_sidebar_rows};
use super::pixel::{PixelCanvas, Rgb};
use super::{Canvas, clipped, theme};

const SIGN_ROW: C = theme::rgb(0xE8E5FB);
const SIGN_SOFT: C = theme::rgb(0xDDE2FA);
const SIGN_INK: C = theme::rgb(0x47568F);
const NIGHT_FRAME: C = theme::rgb(0x1B2142);
const NIGHT_CORNER: C = theme::rgb(0x515A88);

pub(super) fn build_rows() -> Vec<SideRow> {
    let mut rows = Vec::with_capacity(STAR_SIGN_COUNT + 1);
    rows.push(SideRow::Header {
        label: "CONSTELLATIONS",
        ink: SIGN_INK,
    });
    rows.extend((0..STAR_SIGN_COUNT).map(SideRow::Item));
    rows
}

pub(super) fn draw_list(canvas: &mut Canvas, app: &App, area: Area) {
    let rows = build_rows();
    let selected_pos = app
        .journal_view
        .sign
        .map_or(usize::MAX, |sign| sign.index() + 1);
    let content_x = area.x + 1;
    let content_w = (area.w - 2).max(8);
    draw_sidebar_rows(
        canvas,
        area,
        &rows,
        selected_pos,
        |canvas, index, y, active| {
            let Some(sign) = StarSign::from_index(index) else {
                return;
            };
            let bg = if active { SIGN_ROW } else { theme::PAPER };
            if active {
                theme::fill_capsule(canvas, content_x, y, content_w, SIGN_ROW, theme::PAPER);
            }
            draw_cursor(canvas, content_x, y, active, bg);
            let chip_x = content_x + 1;
            canvas.paint(chip_x, y, '▐', SIGN_SOFT, bg, false);
            canvas.paint(chip_x + 1, y, '✦', SIGN_INK, SIGN_SOFT, true);
            canvas.paint(chip_x + 2, y, '▌', SIGN_SOFT, bg, false);

            let stars = app.journal.star_signs.stars_for(sign);
            let principal = sign.principal_count();
            let principal_lit = stars.min(principal);
            let companions = stars.saturating_sub(principal);
            let progress = if companions > 0 {
                format!("{principal_lit}/{principal}+")
            } else {
                format!("{principal_lit}/{principal}")
            };
            let pinned = app.journal.star_signs.active() == Some(sign);
            // Leave the last column free for the pinned marker so a star
            // never covers the last digit of the progress count.
            let progress_x = content_x + content_w - 1 - progress.chars().count() as i32;
            let name_x = content_x + 5;
            let name_room = (progress_x - name_x - 1).max(4) as usize;
            canvas.text_on(
                name_x,
                y,
                &clipped(sign.label(), name_room),
                theme::INK,
                bg,
                active,
            );
            let complete = stars >= principal;
            let progress_color = if complete {
                theme::GOLD_INK
            } else if stars > 0 {
                theme::INK
            } else {
                theme::INK_SOFT
            };
            canvas.text_on(progress_x, y, &progress, progress_color, bg, complete);
            if pinned {
                canvas.paint(content_x + content_w - 1, y, '★', theme::GOLD_INK, bg, true);
            }
        },
    );
}

pub(super) fn draw_page(canvas: &mut Canvas, app: &App, area: Area, graphics: &mut EngineGraphics) {
    if area.w < 20 || area.h < 7 {
        draw_tiny_page(canvas, app, area);
        return;
    }
    let selected = app.journal_view.sign;
    let signs = &app.journal.star_signs;
    let active = signs.active();

    let title = selected.map_or("Star Signs", StarSign::label);
    let pill_w = theme::pill_width(title).min(area.w - 4);
    theme::draw_pill(
        canvas,
        area.x + 1,
        area.y,
        &clipped(title, (pill_w - 4).max(3) as usize),
        SIGN_SOFT,
        SIGN_INK,
        theme::PAPER,
        true,
    );
    let right = match selected {
        Some(sign) if active == Some(sign) => "★ IN YOUR SKY".to_string(),
        Some(sign) => format!(
            "{} / {} STARS",
            signs.stars_for(sign),
            sign.principal_count()
        ),
        None => "TWELVE SIGNS".to_string(),
    };
    let right = clipped(&right, (area.w - pill_w - 5).max(3) as usize);
    let right_x = area.x + area.w - 1 - right.chars().count() as i32;
    canvas.text_on(
        right_x,
        area.y,
        &right,
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );

    let subtitle = page_subtitle(app, selected);
    let subtitle = clipped(&subtitle, (area.w - 4).max(3) as usize);
    canvas.center_on(
        area.x,
        area.w,
        area.y + 1,
        &subtitle,
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );

    let frame = Area {
        x: area.x + 1,
        y: area.y + 2,
        w: (area.w - 2).max(4),
        h: (area.h - 4).max(3),
    };
    draw_window(canvas, app, frame, selected, graphics);

    let (status, hint, hint_color) = page_status(app, selected);
    let status = clipped(&status, (area.w - 4).max(3) as usize);
    let hint = clipped(&hint, (area.w - 4).max(3) as usize);
    canvas.center_on(
        area.x,
        area.w,
        area.y + area.h - 2,
        &status,
        theme::INK,
        theme::PAPER,
        true,
    );
    canvas.center_on(
        area.x,
        area.w,
        area.y + area.h - 1,
        &hint,
        hint_color,
        theme::PAPER,
        false,
    );
}

fn page_subtitle(app: &App, selected: Option<StarSign>) -> String {
    let Some(sign) = selected else {
        return "A quiet corner for every goodbye.".to_string();
    };
    let stars = app.journal.star_signs.stars_for(sign);
    let principal = sign.principal_count();
    if stars == 0 {
        "Waiting for its first star.".to_string()
    } else if stars < principal {
        let remaining = principal - stars;
        if remaining == 1 {
            "One more star completes it.".to_string()
        } else {
            format!("{remaining} more stars to complete it.")
        }
    } else {
        let companions = stars - principal;
        if companions == 0 {
            "Constellation complete.".to_string()
        } else if companions == 1 {
            "Complete · 1 companion star".to_string()
        } else {
            format!("Complete · {companions} companion stars")
        }
    }
}

fn page_status(app: &App, selected: Option<StarSign>) -> (String, String, C) {
    let signs = &app.journal.star_signs;
    let Some(sign) = selected else {
        return (
            "No star sign selected".to_string(),
            "↑ ↓ choose a sign · Enter pins it".to_string(),
            theme::INK_SOFT,
        );
    };
    let stars = signs.stars_for(sign);
    let principal = sign.principal_count();
    let companions = stars.saturating_sub(principal);
    let status = if companions > 0 {
        format!("{principal} of {principal} stars lit · {companions} companion")
    } else {
        format!("{stars} of {principal} stars lit")
    };
    if signs.active() == Some(sign) {
        (
            status,
            "✦ In your night sky · Enter unpins".to_string(),
            theme::GOLD_INK,
        )
    } else {
        (
            status,
            "Enter pins it to your night sky".to_string(),
            theme::INK_SOFT,
        )
    }
}

fn draw_tiny_page(canvas: &mut Canvas, app: &App, area: Area) {
    let selected = app.journal_view.sign;
    let title = selected.map_or("Star Signs", StarSign::label);
    canvas.center_on(area.x, area.w, area.y, title, SIGN_INK, theme::PAPER, true);
    let text = selected.map_or("Choose a sign with ↑↓".to_string(), |sign| {
        format!(
            "{} / {} stars · Enter to pin",
            app.journal.star_signs.stars_for(sign),
            sign.principal_count()
        )
    });
    let text = clipped(&text, (area.w - 2).max(3) as usize);
    canvas.center_on(
        area.x,
        area.w,
        area.y + 1,
        &text,
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
}

pub(super) fn draw_compact(
    canvas: &mut Canvas,
    app: &App,
    area: Area,
    graphics: &mut EngineGraphics,
) {
    let selected = app.journal_view.sign;
    let title = selected.map_or("Star Signs", StarSign::label);
    let right = if let Some(sign) = selected {
        if app.journal.star_signs.active() == Some(sign) {
            "★ IN SKY".to_string()
        } else {
            format!("{:02} / {STAR_SIGN_COUNT}", sign.index() + 1)
        }
    } else {
        format!("{STAR_SIGN_COUNT} SIGNS")
    };
    let right_w = right.chars().count() as i32;
    let pill_room = (area.w - right_w - 8).max(8) as usize;
    let pill = clipped(title, pill_room);
    theme::draw_pill(
        canvas,
        area.x + 1,
        area.y,
        &pill,
        SIGN_SOFT,
        SIGN_INK,
        theme::PAPER,
        true,
    );
    canvas.text_on(
        area.x + area.w - 1 - right_w,
        area.y,
        &right,
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );

    let frame = Area {
        x: area.x + 1,
        y: area.y + 1,
        w: (area.w - 2).max(4),
        h: (area.h - 2).max(3),
    };
    draw_window(canvas, app, frame, selected, graphics);

    let status = match selected {
        None => "↑ ↓ choose a star sign".to_string(),
        Some(sign) => {
            let stars = &app.journal.star_signs;
            let pinned = stars.active() == Some(sign);
            if pinned {
                format!("{} · Enter unpins", sign.label())
            } else {
                format!(
                    "{} · {}/{} stars · Enter pins",
                    sign.label(),
                    stars.stars_for(sign),
                    sign.principal_count()
                )
            }
        }
    };
    let status = clipped(&status, (area.w - 3).max(3) as usize);
    canvas.center_on(
        area.x,
        area.w,
        area.y + area.h - 1,
        &status,
        theme::INK_SOFT,
        theme::PAPER,
        false,
    );
}

fn draw_window(
    canvas: &mut Canvas,
    app: &App,
    frame: Area,
    selected: Option<StarSign>,
    graphics: &mut EngineGraphics,
) {
    if frame.w < 3 || frame.h < 3 {
        canvas.fill_rect(
            frame.x,
            frame.y,
            frame.w.max(1),
            frame.h.max(1),
            ' ',
            NIGHT_FRAME,
            NIGHT_FRAME,
        );
        return;
    }
    canvas.fill_rect(
        frame.x,
        frame.y,
        frame.w,
        frame.h,
        ' ',
        NIGHT_FRAME,
        NIGHT_FRAME,
    );
    let inner = frame.inner();
    let mode = graphics.mode();
    let mut pixels = PixelCanvas::for_cells(mode, inner.w, inner.h, Rgb::hex(0x111731));
    paint_night(&mut pixels, 1.0);
    let full = PixelRect::new(0, 0, pixels.width(), pixels.height());
    let calm = super::reduced_motion() || app.capture_mode;
    let twinkle = if calm { 0.0 } else { 1.0 };
    draw_scatter(&mut pixels, full, app.anim_time, twinkle);
    if let Some(sign) = selected {
        let layout = SignLayout::fit(&pixels, full);
        draw_sign(
            &mut pixels,
            &layout,
            sign,
            app.journal.star_signs.stars_for(sign),
            SignRender {
                time: app.anim_time,
                alpha: 1.0,
                twinkle,
                highlight: None,
            },
        );
    }
    if super::colors_enabled() {
        graphics.render_2d(inner.w, inner.h, &pixels.to_rgba());
        graphics.blit(canvas, inner.x, inner.y);
    } else {
        pixels.blit_mono(canvas, inner.x, inner.y);
    }
    // Tiny corner glints make the window feel set into the paper page.
    canvas.paint(frame.x, frame.y, '✦', theme::GOLD, NIGHT_FRAME, true);
    canvas.paint(
        frame.x + frame.w - 1,
        frame.y + frame.h - 1,
        '·',
        NIGHT_CORNER,
        NIGHT_FRAME,
        false,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_maps_to_its_sign() {
        let rows = build_rows();
        assert_eq!(rows.len(), STAR_SIGN_COUNT + 1);
        for (index, row) in rows.iter().skip(1).enumerate() {
            assert!(matches!(row, SideRow::Item(value) if *value == index));
        }
    }
}
