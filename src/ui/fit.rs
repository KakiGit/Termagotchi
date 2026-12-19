//! Body-aware trinket fitting.
//!
//! Each sprite is reduced to a tiny 2D "fit rig": head, eyes, neck, torso
//! spans, and hip. Trinket designs then declare where they attach and which
//! part of the body they cover. Outfits are re-rasterised into ordinary
//! art-pixel layers against that rig, so the result stays crisp and inherits
//! the same flip, bob, scaling, and finish palettes as the pet.

use crate::game::wardrobe::{Finish, TrinketId};

use super::pixel::Rgb;
use super::sprites::{PetSprite, SpriteView};
use super::trinkets::{Anchor, Fit, RigidFit, WidthRule, WrapFit, WrapHeight, WrapZone};

const MIN_ITEM_WIDTH: i32 = 5;
const MAX_ITEM_WIDTH: i32 = 21;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    pub left: i32,
    pub right: i32,
}

impl Span {
    fn width(self) -> i32 {
        (self.right - self.left + 1).max(0)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct FittedCell {
    pub x: i32,
    pub y: i32,
    pub color: Rgb,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct FittedLayer {
    pub cells: Vec<FittedCell>,
}

/// Landmarks and row spans for one rendered sprite pose.
#[derive(Debug, Clone)]
pub(crate) struct PetRig {
    pub width: i32,
    pub height: i32,
    pub side: bool,
    pub head_top: i32,
    pub head_center: i32,
    pub head_width: i32,
    pub eye_top: i32,
    pub eye_left: i32,
    pub eye_right: i32,
    pub eye_center_x: i32,
    pub torso_top: i32,
    pub torso_bottom: i32,
    pub torso_center: i32,
    pub core_half: i32,
    grid: Vec<Vec<char>>,
}

impl PetRig {
    pub(crate) fn from_sprite(sprite: &PetSprite, view: SpriteView) -> Self {
        let width = sprite.width.max(1);
        let height = sprite.height.max(1);
        let grid: Vec<Vec<char>> = sprite
            .rows
            .iter()
            .map(|row| row.chars().collect())
            .collect();
        let side = view.is_side();
        let eyes = sprite.eye_clusters();

        let head_top = first_occupied_row(&grid).unwrap_or(0);
        let (eye_left, eye_right, eye_top, eye_bottom) = if eyes.is_empty() {
            let top = head_top;
            let bottom = (head_top + 4).min(height - 1);
            let left = width / 2 - 2;
            let right = width / 2 + 2;
            (left, right, top, bottom)
        } else {
            (
                eyes.iter().map(|eye| eye.min_x).min().unwrap_or(0),
                eyes.iter().map(|eye| eye.max_x).max().unwrap_or(width - 1),
                eyes.iter().map(|eye| eye.min_y).min().unwrap_or(head_top),
                eyes.iter().map(|eye| eye.max_y).max().unwrap_or(head_top),
            )
        };
        let eye_center_x = (eye_left + eye_right + 1) / 2;

        let head_center = if side || eyes.is_empty() {
            top_band_center(&grid, head_top, eye_bottom)
        } else {
            eye_center_x
        };
        let head_width = if side {
            side_head_width(&grid, eye_left, eye_right, eye_top, eye_bottom)
        } else {
            (eye_right - eye_left + 1 + 2).clamp(7, 17)
        };

        let (torso_top, torso_bottom, torso_center, core_half) =
            torso_layout(&grid, eye_bottom, side, head_center, head_width);

        Self {
            width,
            height,
            side,
            head_top,
            head_center,
            head_width,
            eye_top,
            eye_left,
            eye_right,
            eye_center_x,
            torso_top,
            torso_bottom,
            torso_center,
            core_half,
            grid,
        }
    }

    pub(crate) fn eye_span(&self) -> i32 {
        (self.eye_right - self.eye_left + 1).max(1)
    }

    fn run_near(&self, y: i32, x: i32) -> Option<Span> {
        let row = self.grid.get(y as usize)?;
        let mut runs = Vec::new();
        let mut cursor = 0;
        while cursor < self.width {
            if row.get(cursor as usize).is_some_and(|&ch| ch != '.') {
                let start = cursor;
                while row.get((cursor + 1) as usize).is_some_and(|&ch| ch != '.') {
                    cursor += 1;
                }
                runs.push(Span {
                    left: start,
                    right: cursor,
                });
            }
            cursor += 1;
        }
        if runs.iter().any(|run| run.left <= x && x <= run.right) {
            return runs.into_iter().find(|run| run.left <= x && x <= run.right);
        }
        runs.into_iter().min_by_key(|run| {
            if x < run.left {
                run.left - x
            } else {
                x - run.right
            }
        })
    }

    fn core_span_at(&self, y: i32, extra: i32) -> Span {
        let half = self.core_half + extra;
        let raw = Span {
            left: self.torso_center - half,
            right: self.torso_center + half,
        };
        let available = self.run_near(y, self.torso_center);
        match available {
            Some(run) => Span {
                left: raw.left.max(run.left),
                right: raw.right.min(run.right),
            },
            None => raw,
        }
        .clamped(self.width)
    }

    fn full_span_at(&self, y: i32, extra: i32) -> Span {
        if self.side {
            let half = self.core_half + 2 + extra;
            return Span {
                left: self.torso_center - half,
                right: self.torso_center + half,
            }
            .clamped(self.width);
        }
        let Some(run) = self.run_near(y, self.torso_center) else {
            return Span {
                left: self.torso_center - self.core_half - extra,
                right: self.torso_center + self.core_half + extra,
            }
            .clamped(self.width);
        };
        let half = self.core_half + 3;
        Span {
            left: run.left.max(self.torso_center - half) - extra,
            right: run.right.min(self.torso_center + half) + extra,
        }
        .clamped(self.width)
    }

    fn span_at(&self, y: i32, zone: WrapZone, extra: i32) -> Span {
        match zone {
            WrapZone::Core => self.core_span_at(y, extra),
            WrapZone::Full => self.full_span_at(y, extra),
        }
    }
}

impl Span {
    fn clamped(self, width: i32) -> Self {
        Self {
            left: self.left.clamp(0, width - 1),
            right: self.right.clamp(0, width - 1),
        }
    }
}

pub(crate) fn fit_trinket(rig: &PetRig, id: TrinketId, view: SpriteView) -> FittedLayer {
    let asset = crate::assets::trinket_asset(id.design());
    let rows = if view.is_side() {
        asset.side_rows()
    } else {
        asset.front_rows()
    };
    let profile = super::trinkets::profile(id.design());
    let finish = id.finish();
    let cells = match profile {
        Fit::Rigid(rigid) => fit_rigid(rig, &rows, rigid, view, finish),
        Fit::Wrap(wrap) => fit_wrap(rig, &rows, wrap, finish),
    };
    FittedLayer { cells }
}

/// Trailing side-view layer painted behind the body, when the design has one.
pub(crate) fn fit_trinket_back(
    rig: &PetRig,
    id: TrinketId,
    view: SpriteView,
) -> Option<FittedLayer> {
    if !view.is_side() {
        return None;
    }
    let asset = crate::assets::trinket_asset(id.design());
    let rows = asset.side_back_rows()?;
    let back = super::trinkets::back_profile(id.design())?;
    let cells = fit_rigid(rig, &rows, back, view, id.finish());
    Some(FittedLayer { cells })
}

fn fit_rigid(
    rig: &PetRig,
    rows: &[&str],
    fit: RigidFit,
    view: SpriteView,
    finish: Finish,
) -> Vec<FittedCell> {
    let side = view.is_side();
    let rule = if side {
        fit.side_width.unwrap_or(fit.width)
    } else {
        fit.width
    };
    let width = resolve_width(rig, rule).clamp(MIN_ITEM_WIDTH, MAX_ITEM_WIDTH);
    let (anchor_x, anchor_y) = resolve_anchor(rig, fit.anchor);
    let left = anchor_x - width / 2 + fit.dx + if side { fit.side_dx } else { 0 };
    let top = anchor_y + fit.dy;

    let source: Vec<Vec<char>> = rows.iter().map(|row| row.chars().collect()).collect();
    let source_width = source.first().map_or(0, Vec::len) as i32;
    let mut cells = Vec::new();
    for (row, line) in resample_horizontal(&source, source_width, width)
        .iter()
        .enumerate()
    {
        for (col, &ch) in line.iter().enumerate() {
            let Some(color) = super::trinkets::color(ch, finish) else {
                continue;
            };
            cells.push(FittedCell {
                x: left + col as i32,
                y: top + row as i32,
                color,
            });
        }
    }
    cells
}

fn resolve_width(rig: &PetRig, rule: WidthRule) -> i32 {
    match rule {
        WidthRule::Fixed(width) => width,
        WidthRule::Head(extra) => rig.head_width + extra,
        WidthRule::EyeSpan(extra) => rig.eye_span() + extra,
        WidthRule::TorsoTop(extra) => rig.core_span_at(rig.torso_top, 0).width() + extra,
    }
}

fn resolve_anchor(rig: &PetRig, anchor: Anchor) -> (i32, i32) {
    match anchor {
        Anchor::HeadTop => (rig.head_center, rig.head_top),
        Anchor::EyeLine => (rig.eye_center_x, rig.eye_top),
        Anchor::RightEye => {
            if rig.side {
                ((rig.eye_left + rig.eye_right + 1) / 2, rig.eye_top)
            } else {
                (rig.eye_right - 1, rig.eye_top)
            }
        }
        Anchor::Neck => (rig.torso_center, rig.torso_top),
        Anchor::Chest => (rig.torso_center, rig.torso_top),
        Anchor::ChestSide => {
            let span = rig.core_span_at(rig.torso_top, 0);
            ((span.right - 2).max(span.left + 2), rig.torso_top + 1)
        }
    }
}

fn fit_wrap(rig: &PetRig, rows: &[&str], fit: WrapFit, finish: Finish) -> Vec<FittedCell> {
    let y0 = (rig.torso_top + fit.top).max(0);
    let mut y1 = (rig.torso_bottom + fit.bottom).min(rig.height - 1);
    if let WrapHeight::Top(rows) = fit.height {
        y1 = y1.min(y0 + rows.max(3) - 1);
    }
    if y0 > y1 || y1 - y0 + 1 < 3 {
        return Vec::new();
    }

    let spans: Vec<Span> = (y0..=y1)
        .map(|y| rig.span_at(y, fit.zone, fit.flare))
        .collect();
    let min_x = spans.iter().map(|span| span.left).min().unwrap_or(0);
    let max_x = spans.iter().map(|span| span.right).max().unwrap_or(0);
    let region_w = (max_x - min_x + 1).max(1) as usize;
    let region_h = (y1 - y0 + 1) as usize;
    let mut fill: Vec<Vec<Option<char>>> = vec![vec![None; region_w]; region_h];

    let source = fill_rows(rows);
    let interior_rows = region_h.saturating_sub(2);
    if source.is_empty() || interior_rows == 0 {
        return Vec::new();
    }
    for row_offset in 0..interior_rows {
        let y = y0 + 1 + row_offset as i32;
        let span = spans[(y - y0) as usize];
        let interior_cols = span.width() - 2;
        if interior_cols <= 0 {
            continue;
        }
        let source_index = ((2 * row_offset + 1) * source.len()) / (2 * interior_rows);
        let source_row = &source[source_index.min(source.len() - 1)];
        let source_span = source_row.max_x - source_row.min_x + 1;
        for col_offset in 0..interior_cols {
            let source_x = source_row.min_x
                + ((2 * col_offset as usize + 1) * source_span) / (2 * interior_cols as usize);
            let Some(&ch) = source_row
                .cells
                .get(source_x.min(source_row.cells.len() - 1))
            else {
                continue;
            };
            if ch == '.' || ch == 'o' {
                continue;
            }
            let x = span.left + 1 + col_offset;
            fill[(y - y0) as usize][(x - min_x) as usize] = Some(ch);
        }
    }

    let filled: Vec<Vec<bool>> = fill
        .iter()
        .map(|row| row.iter().map(Option::is_some).collect())
        .collect();
    let mut cells = Vec::new();
    for (row, fill_row) in fill.iter().enumerate() {
        for (col, &fill_cell) in fill_row.iter().enumerate() {
            let ch = if let Some(ch) = fill_cell {
                ch
            } else if has_filled_neighbor(&filled, row, col) {
                'o'
            } else {
                continue;
            };
            let Some(color) = super::trinkets::color(ch, finish) else {
                continue;
            };
            cells.push(FittedCell {
                x: min_x + col as i32,
                y: y0 + row as i32,
                color,
            });
        }
    }
    cells
}

struct FillRow {
    cells: Vec<char>,
    min_x: usize,
    max_x: usize,
}

fn fill_rows(rows: &[&str]) -> Vec<FillRow> {
    rows.iter()
        .filter_map(|line| {
            let cells: Vec<char> = line.chars().collect();
            let ink: Vec<usize> = cells
                .iter()
                .enumerate()
                .filter_map(|(x, ch)| (*ch != '.' && *ch != 'o').then_some(x))
                .collect();
            let (min_x, max_x) = (*ink.first()?, *ink.last()?);
            Some(FillRow {
                cells,
                min_x,
                max_x,
            })
        })
        .collect()
}

fn has_filled_neighbor(filled: &[Vec<bool>], row: usize, col: usize) -> bool {
    for dy in -1_i32..=1 {
        for dx in -1_i32..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let y = row as i32 + dy;
            let x = col as i32 + dx;
            if y < 0 || x < 0 {
                continue;
            }
            if filled
                .get(y as usize)
                .and_then(|line| line.get(x as usize))
                .copied()
                .unwrap_or(false)
            {
                return true;
            }
        }
    }
    false
}

/// Stretch only the middle columns of a rigid item so its one-pixel trim and
/// outline keep their original thickness.
fn resample_horizontal(
    source: &[Vec<char>],
    source_width: i32,
    target_width: i32,
) -> Vec<Vec<char>> {
    let source_width = source_width.max(1) as usize;
    let target_width = target_width.max(1) as usize;
    source
        .iter()
        .map(|row| {
            if target_width == source_width {
                return row.clone();
            }
            if target_width < 3 || source_width < 3 {
                return (0..target_width)
                    .map(|col| {
                        let x = (2 * col + 1) * source_width / (2 * target_width);
                        row.get(x).copied().unwrap_or('.')
                    })
                    .collect();
            }
            let mut out = vec!['.'; target_width];
            out[0] = row[0];
            out[target_width - 1] = row[source_width - 1];
            let inner_source = source_width - 2;
            let inner_target = target_width - 2;
            for col in 0..inner_target {
                let source_col = 1 + ((2 * col + 1) * inner_source) / (2 * inner_target);
                out[col + 1] = row[source_col.min(source_width - 2)];
            }
            out
        })
        .collect()
}

fn first_occupied_row(grid: &[Vec<char>]) -> Option<i32> {
    grid.iter()
        .position(|row| row.iter().any(|&ch| ch != '.'))
        .map(|y| y as i32)
}

fn top_band_center(grid: &[Vec<char>], head_top: i32, eye_bottom: i32) -> i32 {
    let mut total = 0_i32;
    let mut count = 0_i32;
    for y in head_top..=eye_bottom.max(head_top) {
        let Some(row) = grid.get(y as usize) else {
            continue;
        };
        let mut left = None;
        let mut right = None;
        for (x, &ch) in row.iter().enumerate() {
            if ch != '.' {
                left.get_or_insert(x as i32);
                right = Some(x as i32);
            }
        }
        if let (Some(left), Some(right)) = (left, right) {
            total += left + right;
            count += 2;
        }
    }
    if count == 0 {
        0
    } else {
        (total + count / 2) / count
    }
}

fn side_head_width(
    grid: &[Vec<char>],
    eye_left: i32,
    eye_right: i32,
    eye_top: i32,
    eye_bottom: i32,
) -> i32 {
    let eye_mid = eye_left + (eye_right - eye_left) / 2;
    let mut widths = Vec::new();
    for y in eye_top..=eye_bottom.max(eye_top) {
        let Some(row) = grid.get(y as usize) else {
            continue;
        };
        let mut left = eye_mid;
        while left > 0 && row.get((left - 1) as usize).is_some_and(|&ch| ch != '.') {
            left -= 1;
        }
        let mut right = eye_mid;
        while row.get((right + 1) as usize).is_some_and(|&ch| ch != '.') {
            right += 1;
        }
        widths.push(right - left + 1);
    }
    if widths.is_empty() {
        return 9;
    }
    let average = widths.iter().sum::<i32>() / widths.len() as i32;
    (average - 2).clamp(7, 15)
}

fn torso_layout(
    grid: &[Vec<char>],
    eye_bottom: i32,
    side: bool,
    head_center: i32,
    head_width: i32,
) -> (i32, i32, i32, i32) {
    let height = grid.len() as i32;
    let width = grid.first().map_or(0, Vec::len) as i32;
    let mut belly = Vec::new();
    let mut mouth_bottom = None;
    for (y, row) in grid.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            if ch == 'p' {
                belly.push((x as i32, y as i32));
            } else if ch == 'm' {
                mouth_bottom = Some(y as i32);
            }
        }
    }
    let face_bottom = mouth_bottom
        .map(|y| y + 1)
        .unwrap_or(eye_bottom + 1)
        .max(eye_bottom + 1);

    if belly.is_empty() {
        let torso_top = face_bottom.min((height - 4).max(0));
        let torso_bottom = (torso_top + ((height - torso_top) * 2 / 3).max(3) - 1)
            .min(height - 2)
            .max(torso_top + 2);
        let torso_center = head_center.clamp(0, width - 1);
        let core_half = (head_width * 3 / 5).max(4);
        return (torso_top, torso_bottom, torso_center, core_half);
    }

    let p_top = belly.iter().map(|&(_, y)| y).min().unwrap_or(face_bottom);
    let p_bottom = belly.iter().map(|&(_, y)| y).max().unwrap_or(face_bottom);
    let torso_top = face_bottom.max(p_top - 1).min((height - 3).max(0));
    let torso_bottom = p_bottom.max(torso_top + 2).min(height - 1);

    let (torso_center, core_half) = if side {
        let mut p_half = 1;
        for y in p_top..=p_bottom {
            let xs: Vec<i32> = belly
                .iter()
                .filter(|&&(_, py)| py == y)
                .map(|&(x, _)| x)
                .collect();
            if let (Some(min_x), Some(max_x)) = (xs.iter().min(), xs.iter().max()) {
                p_half = p_half.max((max_x - min_x + 2) / 2);
            }
        }
        (head_center.clamp(0, width - 1), (p_half + 3).max(4))
    } else {
        let min_x = belly.iter().map(|&(x, _)| x).min().unwrap_or(head_center);
        let max_x = belly.iter().map(|&(x, _)| x).max().unwrap_or(head_center);
        let center = ((min_x + max_x + 1) / 2).clamp(0, width - 1);
        let p_half = (max_x - min_x + 2) / 2;
        (center, (p_half + 1).max(4))
    };
    (torso_top, torso_bottom, torso_center, core_half)
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::collections::HashSet;

    use super::*;
    use crate::custom::ModelLibrary;
    use crate::game::wardrobe::{Finish, TrinketDesign, TrinketId, TrinketSlot, catalog};
    use crate::game::{Game, Species, SpriteSet, Stage};
    use crate::ui::sprites::sprite_for_view;
    use crate::ui::trinkets;

    const WIDE_ROWS: [&str; 20] = [
        "...o....ohhhho....o..",
        "..oaoooohhaahhooooao.",
        "..oaaaaaaaaaaaaaaaao.",
        "..oaaaaooaaaaooaaaao.",
        "..oaaaallllllbbaaaao.",
        "...olllllllllbbbbbo..",
        "..olllewwllllwwebbdo.",
        "..obbbeeebbbbeeedddo.",
        "..occcbbbbmmbbbbccco.",
        "..oobbbbbbbbbbbbbboo.",
        "oolbblllppppppbddlbbo",
        "oobbbblppppppppddbbbo",
        "oobbbpppppppppppdbbbo",
        "..oobpppppppppppddoo.",
        "....obbppppppppddo...",
        "....oobbppppppbboo...",
        "...odddddbbbbdddddo..",
        "..odddddddoodddddddo.",
        "...odddddo..odddddo..",
        "....ooooo....ooooo...",
    ];

    fn game_for(stage: Stage, set: SpriteSet, species: Species) -> Game {
        let mut game = Game::new("Mochi", 1, 1);
        game.stage = stage;
        game.species = species;
        game.set_sprite_set(set);
        game
    }

    fn builtin_sprites() -> Vec<(PetSprite, SpriteView)> {
        let models = ModelLibrary::default();
        let mut sprites = Vec::new();
        for stage in [
            Stage::Baby,
            Stage::Child,
            Stage::Teen,
            Stage::Adult,
            Stage::Elder,
        ] {
            for set in SpriteSet::ALL {
                for species in [
                    Species::None,
                    Species::Dewdrop,
                    Species::Spark,
                    Species::Pebble,
                ] {
                    let game = game_for(stage, set, species);
                    for view in [SpriteView::Front, SpriteView::SideA, SpriteView::SideB] {
                        sprites.push((sprite_for_view(&game, view, &models), view));
                    }
                }
            }
        }
        sprites
    }

    fn adult_sprite(view: SpriteView) -> PetSprite {
        let models = ModelLibrary::default();
        let game = game_for(Stage::Adult, SpriteSet::Classic, Species::Dewdrop);
        sprite_for_view(&game, view, &models)
    }

    fn wide_sprite(rows: &[&str]) -> PetSprite {
        let base = adult_sprite(SpriteView::Front);
        PetSprite {
            rows: rows
                .iter()
                .map(|row| Cow::Owned((*row).to_string()))
                .collect(),
            width: 21,
            height: rows.len() as i32,
            palette: base.palette,
        }
    }

    fn bounds(layer: &FittedLayer) -> Option<(i32, i32, i32, i32)> {
        let first = layer.cells.first()?;
        let mut bounds = (first.x, first.x, first.y, first.y);
        for cell in &layer.cells {
            bounds.0 = bounds.0.min(cell.x);
            bounds.1 = bounds.1.max(cell.x);
            bounds.2 = bounds.2.min(cell.y);
            bounds.3 = bounds.3.max(cell.y);
        }
        Some(bounds)
    }

    #[test]
    fn rig_extracts_ordered_landmarks_for_every_builtin_sprite() {
        for (sprite, view) in builtin_sprites() {
            let rig = PetRig::from_sprite(&sprite, view);
            let label = format!("{view:?} {}x{}", sprite.width, sprite.height);
            assert!(
                rig.head_width >= 7,
                "{label}: head width {}",
                rig.head_width
            );
            assert!(rig.torso_top > rig.eye_top, "{label}: torso above eyes");
            assert!(
                rig.torso_bottom >= rig.torso_top + 2,
                "{label}: torso too short"
            );
            assert!((0..rig.width).contains(&rig.torso_center), "{label}");
            assert!((0..rig.width).contains(&rig.head_center), "{label}");
            if let Some(mouth) = sprite
                .rows
                .iter()
                .enumerate()
                .filter(|(_, row)| row.contains('m'))
                .map(|(y, _)| y as i32)
                .max()
            {
                assert!(
                    rig.torso_top > mouth,
                    "{label}: garments would cover the mouth"
                );
            }
            for y in rig.torso_top..=rig.torso_bottom {
                let core = rig.span_at(y, WrapZone::Core, 0);
                let full = rig.span_at(y, WrapZone::Full, 0);
                assert!(core.width() >= 3, "{label}: core row {y} is {core:?}");
                assert!(
                    core.left >= full.left && core.right <= full.right,
                    "{label}: core {core:?} escapes full {full:?} on row {y}"
                );
                assert!(full.left >= 0 && full.right < rig.width, "{label}");
            }
        }
    }

    #[test]
    fn outfits_wrap_the_torso_and_never_cover_the_face() {
        for (sprite, view) in builtin_sprites() {
            let rig = PetRig::from_sprite(&sprite, view);
            for design in TrinketDesign::ALL {
                let Fit::Wrap(wrap) = trinkets::profile(design) else {
                    continue;
                };
                let layer = fit_trinket(&rig, TrinketId::classic(design), view);
                let (min_x, max_x, min_y, max_y) =
                    bounds(&layer).unwrap_or_else(|| panic!("{design:?} vanished on {view:?}"));
                let y0 = (rig.torso_top + wrap.top).max(0);
                let base_bottom = (rig.torso_bottom + wrap.bottom).min(rig.height - 1);
                let expected_bottom = match wrap.height {
                    WrapHeight::Span => base_bottom,
                    WrapHeight::Top(rows) => base_bottom.min(y0 + rows.max(3) - 1),
                };
                let label = format!("{design:?} on {view:?} {}x{}", sprite.width, sprite.height);
                assert!(
                    min_y >= rig.torso_top,
                    "{label}: covers the face at {min_y}"
                );
                assert_eq!(min_y, y0, "{label}: top edge");
                assert_eq!(max_y, expected_bottom, "{label}: bottom edge");

                let rows: HashSet<i32> = layer.cells.iter().map(|cell| cell.y).collect();
                for y in min_y..=max_y {
                    assert!(rows.contains(&y), "{label}: gap on row {y}");
                }
                let middle = (min_y + max_y) / 2;
                let target = rig.span_at(middle, wrap.zone, wrap.flare);
                let span = layer
                    .cells
                    .iter()
                    .filter(|cell| cell.y == middle)
                    .fold((i32::MAX, i32::MIN), |(left, right), cell| {
                        (left.min(cell.x), right.max(cell.x))
                    });
                assert!(
                    span.0 <= target.left + 1 && span.1 >= target.right - 1,
                    "{label}: middle row {middle} spans {span:?} vs target {target:?}"
                );
                assert!(min_x >= 0 && max_x < rig.width, "{label}: escapes sprite");
            }
        }
    }

    #[test]
    fn head_items_seat_on_the_head_and_follow_its_width() {
        for (sprite, view) in builtin_sprites() {
            let rig = PetRig::from_sprite(&sprite, view);
            for design in TrinketDesign::ALL {
                let Fit::Rigid(fit) = trinkets::profile(design) else {
                    continue;
                };
                if fit.anchor != Anchor::HeadTop {
                    continue;
                }
                let layer = fit_trinket(&rig, TrinketId::classic(design), view);
                let (min_x, max_x, min_y, _) =
                    bounds(&layer).unwrap_or_else(|| panic!("{design:?} vanished"));
                let label = format!("{design:?} on {view:?} {}x{}", sprite.width, sprite.height);
                assert_eq!(min_y, rig.head_top + fit.dy, "{label}: seat height");
                let expected_x = 2 * (rig.head_center + fit.dx);
                let actual_x = min_x + max_x;
                assert!(
                    (actual_x - expected_x).abs() <= 4,
                    "{label}: centre {actual_x}/2 vs {expected_x}/2"
                );
            }
        }
    }

    #[test]
    fn face_and_neck_accessories_stay_on_their_landmarks() {
        for (sprite, view) in builtin_sprites() {
            let rig = PetRig::from_sprite(&sprite, view);
            let label = format!("{view:?} {}x{}", sprite.width, sprite.height);

            let glasses = fit_trinket(&rig, TrinketId::StudyGlasses, view);
            let (gx0, gx1, gy0, gy1) = bounds(&glasses).expect("glasses");
            assert!(
                gy0 <= rig.eye_top && gy1 >= rig.eye_top,
                "{label}: glasses rows"
            );
            if view.is_side() {
                assert!(
                    gx1 - gx0 < 7,
                    "{label}: side glasses should show one lens, not front art"
                );
            } else {
                assert!(
                    ((gx0 + gx1) - 2 * rig.eye_center_x).abs() <= 2,
                    "{label}: glasses misaligned"
                );
            }

            let monocle = fit_trinket(&rig, TrinketId::CometMonocle, view);
            let (mx0, mx1, my0, my1) = bounds(&monocle).expect("monocle");
            assert!(
                my0 <= rig.eye_top && my1 >= rig.eye_top,
                "{label}: monocle rows"
            );
            if view.is_side() {
                assert!(mx1 - mx0 < 7, "{label}: side monocle");
            } else {
                let right_eye = rig.eye_right - 1;
                assert!(
                    ((mx0 + mx1) - 2 * right_eye).abs() <= 5,
                    "{label}: monocle off the right eye"
                );
            }

            for design in [
                TrinketDesign::SudsScarf,
                TrinketDesign::PearlCollar,
                TrinketDesign::BowTie,
            ] {
                let layer = fit_trinket(&rig, TrinketId::classic(design), view);
                let (nx0, nx1, ny0, _) = bounds(&layer).expect("neckwear");
                let Fit::Rigid(fit) = trinkets::profile(design) else {
                    panic!("neckwear must be rigid");
                };
                assert_eq!(ny0, rig.torso_top + fit.dy, "{label}: {design:?} neckline");
                assert!(
                    ((nx0 + nx1) - 2 * rig.torso_center).abs() <= 4,
                    "{label}: {design:?} off centre"
                );
            }
        }
    }

    #[test]
    fn wide_and_irregular_bodies_adapt_without_special_case_art() {
        let adult = adult_sprite(SpriteView::Front);
        let adult_rig = PetRig::from_sprite(&adult, SpriteView::Front);
        let adult_pajamas = fit_trinket(&adult_rig, TrinketId::CloudPajamas, SpriteView::Front);
        let (ax0, ax1, _, _) = bounds(&adult_pajamas).expect("adult pajamas");

        let wide = wide_sprite(&WIDE_ROWS);
        let wide_rig = PetRig::from_sprite(&wide, SpriteView::Front);
        let wide_pajamas = fit_trinket(&wide_rig, TrinketId::CloudPajamas, SpriteView::Front);
        let (wx0, wx1, wy0, wy1) = bounds(&wide_pajamas).expect("wide pajamas");
        assert!(
            wx1 - wx0 > ax1 - ax0,
            "wide outfit should grow with the wider torso: {} vs {}",
            wx1 - wx0,
            ax1 - ax0
        );
        assert!(wy0 >= wide_rig.torso_top);
        assert!(wy1 <= wide_rig.torso_bottom);
        assert!(wx1 < wide.width);

        let no_belly_rows: Vec<String> =
            WIDE_ROWS.iter().map(|row| row.replace('p', "b")).collect();
        let no_belly_refs: Vec<&str> = no_belly_rows.iter().map(String::as_str).collect();
        let no_belly = wide_sprite(&no_belly_refs);
        let rig = PetRig::from_sprite(&no_belly, SpriteView::Front);
        let fallback = fit_trinket(&rig, TrinketId::CloudPajamas, SpriteView::Front);
        let (fx0, fx1, fy0, fy1) = bounds(&fallback).expect("fallback pajamas");
        assert!(fy1 - fy0 >= 3, "fallback garment collapsed");
        assert!(
            fx1 - fx0 >= 11,
            "fallback garment did not follow the silhouette"
        );
        assert!(fy0 >= rig.torso_top && fy1 <= rig.torso_bottom);

        let glasses = fit_trinket(&wide_rig, TrinketId::StudyGlasses, SpriteView::Front);
        let (gx0, gx1, _, _) = bounds(&glasses).expect("wide glasses");
        assert!(((gx0 + gx1) - 2 * wide_rig.eye_center_x).abs() <= 2);
    }

    #[test]
    fn finishing_changes_colours_without_changing_the_fit() {
        let sprite = adult_sprite(SpriteView::Front);
        let rig = PetRig::from_sprite(&sprite, SpriteView::Front);
        for design in [
            TrinketDesign::CloudPajamas,
            TrinketDesign::StarCap,
            TrinketDesign::StudyGlasses,
        ] {
            let classic = fit_trinket(
                &rig,
                TrinketId::new(design, Finish::Classic),
                SpriteView::Front,
            );
            let rainbow = fit_trinket(
                &rig,
                TrinketId::new(design, Finish::Rainbow),
                SpriteView::Front,
            );
            let classic_cells: Vec<(i32, i32)> =
                classic.cells.iter().map(|cell| (cell.x, cell.y)).collect();
            let rainbow_cells: Vec<(i32, i32)> =
                rainbow.cells.iter().map(|cell| (cell.x, cell.y)).collect();
            assert_eq!(classic_cells, rainbow_cells, "{design:?}");
            assert!(
                classic
                    .cells
                    .iter()
                    .zip(&rainbow.cells)
                    .any(|(a, b)| a.color != b.color),
                "{design:?} should recolour"
            );
        }
    }

    #[test]
    fn trailing_side_layers_only_exist_in_side_view() {
        let front_sprite = adult_sprite(SpriteView::Front);
        let front_rig = PetRig::from_sprite(&front_sprite, SpriteView::Front);
        let side_sprite = adult_sprite(SpriteView::SideA);
        let side_rig = PetRig::from_sprite(&side_sprite, SpriteView::SideA);
        for design in [
            TrinketDesign::SudsScarf,
            TrinketDesign::CozyNightcap,
            TrinketDesign::StarryCape,
        ] {
            let id = TrinketId::classic(design);
            assert!(fit_trinket_back(&front_rig, id, SpriteView::Front).is_none());
            let layer = fit_trinket_back(&side_rig, id, SpriteView::SideA)
                .unwrap_or_else(|| panic!("{design:?} should trail behind the body"));
            assert!(bounds(&layer).is_some(), "{design:?} back layer vanished");
        }
        assert!(
            fit_trinket_back(
                &side_rig,
                TrinketId::classic(TrinketDesign::StarCap),
                SpriteView::SideA,
            )
            .is_none()
        );
    }

    #[test]
    fn every_trinket_has_a_fit_for_its_catalog_slot() {
        for def in catalog() {
            let Fit::Rigid(rigid) = trinkets::profile(def.id.design()) else {
                assert_eq!(def.slot, TrinketSlot::Outfit, "{}", def.name);
                continue;
            };
            let expected = if rigid.anchor == Anchor::HeadTop {
                TrinketSlot::Head
            } else {
                TrinketSlot::Accessory
            };
            assert_eq!(def.slot, expected, "{}", def.name);
        }
    }
}
