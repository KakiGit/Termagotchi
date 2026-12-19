use crate::rng::Rng;

pub const DURATION: f64 = 18.0;
pub const COLUMNS: usize = 9;
pub const ROWS: f64 = 4.0;

const FALL_SPEED: f64 = 3.2;
const SPAWN_INTERVAL: f64 = 0.55;
const FINAL_RAMP_SECS: f64 = 6.0;
const FINAL_SPAWN_INTERVAL: f64 = 0.44;
const MAX_TICK: f64 = 0.25;
const CATCH_RADIUS: f64 = 0.6;
const CATCH_FLASH_SECS: f64 = 0.45;
const COMBO_STEP: u32 = 5;
const MAX_COMBO_BONUS: u32 = 2;

/// Score needed for one, two, and three stars in a finished round.
pub const RATING_ONE: i32 = 18;
pub const RATING_TWO: i32 = 45;
pub const RATING_THREE: i32 = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Fruit,
    Star,
    Golden,
    Rock,
}

impl ItemKind {
    pub fn glyph(self) -> char {
        match self {
            Self::Fruit => 'o',
            Self::Star => '*',
            Self::Golden => '+',
            Self::Rock => '#',
        }
    }

    pub fn value(self) -> i32 {
        match self {
            Self::Fruit => 2,
            Self::Star => 4,
            Self::Golden => 8,
            Self::Rock => -3,
        }
    }

    pub fn is_catchable(self) -> bool {
        self != Self::Rock
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub col: usize,
    pub y: f64,
    pub kind: ItemKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MiniSummary {
    pub score: i32,
    pub completed: bool,
    pub fruit: u32,
    pub stars: u32,
    pub golden: u32,
    pub rocks: u32,
    pub best_combo: u32,
}

impl MiniSummary {
    pub fn rating(&self) -> u32 {
        if self.completed {
            rating_for(self.score)
        } else {
            0
        }
    }
}

/// Star rating for a score. Aborted rounds use `MiniSummary::rating` instead.
pub fn rating_for(score: i32) -> u32 {
    if score >= RATING_THREE {
        3
    } else if score >= RATING_TWO {
        2
    } else if score >= RATING_ONE {
        1
    } else {
        0
    }
}

pub fn star_bar(rating: u32) -> String {
    (0..3)
        .map(|star| if star < rating { '★' } else { '☆' })
        .collect()
}

#[derive(Debug, Clone)]
pub struct MiniGame {
    pub player: usize,
    pub items: Vec<Item>,
    pub score: i32,
    pub combo: u32,
    pub best_combo: u32,
    pub fruit: u32,
    pub stars: u32,
    pub golden: u32,
    pub rocks: u32,
    pub last_catch: Option<ItemKind>,
    pub catch_age: f64,
    elapsed: f64,
    spawn_timer: f64,
}

impl MiniGame {
    pub fn new() -> Self {
        let player = COLUMNS / 2;
        Self {
            player,
            items: Vec::new(),
            score: 0,
            combo: 0,
            best_combo: 0,
            fruit: 0,
            stars: 0,
            golden: 0,
            rocks: 0,
            last_catch: None,
            catch_age: 0.0,
            elapsed: 0.0,
            spawn_timer: 0.1,
        }
    }

    pub fn time_left(&self) -> f64 {
        (DURATION - self.elapsed).max(0.0)
    }

    pub fn current_rating(&self) -> u32 {
        rating_for(self.score)
    }

    /// Recording aid: start a capture with only `remaining` seconds left so a
    /// short GIF can show the finishing stretch of a full 18-second round.
    #[cfg(feature = "demo-recorder")]
    pub(crate) fn seek_to_remaining(&mut self, remaining: f64) {
        self.elapsed = (DURATION - remaining).clamp(0.0, DURATION);
        self.spawn_timer = 0.02;
    }

    pub fn move_left(&mut self) {
        self.player = self.player.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        self.player = (self.player + 1).min(COLUMNS - 1);
    }

    pub fn abort(&self) -> MiniSummary {
        self.summary(false)
    }

    pub fn tick(&mut self, dt: f64, rng: &mut Rng) -> Option<MiniSummary> {
        let dt = dt.clamp(0.0, MAX_TICK);
        self.elapsed += dt;
        self.age_catch_flash(dt);
        self.spawn_timer -= dt;
        self.spawn_due_items(rng);
        self.fall(dt);

        if self.elapsed >= DURATION {
            self.elapsed = DURATION;
            return Some(self.summary(true));
        }
        None
    }

    fn summary(&self, completed: bool) -> MiniSummary {
        MiniSummary {
            score: self.score,
            completed,
            fruit: self.fruit,
            stars: self.stars,
            golden: self.golden,
            rocks: self.rocks,
            best_combo: self.best_combo,
        }
    }

    fn age_catch_flash(&mut self, dt: f64) {
        if self.last_catch.is_none() {
            return;
        }
        self.catch_age += dt;
        if self.catch_age >= CATCH_FLASH_SECS {
            self.last_catch = None;
            self.catch_age = 0.0;
        }
    }

    fn spawn_due_items(&mut self, rng: &mut Rng) {
        while self.spawn_timer <= 0.0 {
            self.items.push(Self::random_item(rng));
            self.spawn_timer += self.spawn_interval();
        }
    }

    fn spawn_interval(&self) -> f64 {
        let ramp_start = DURATION - FINAL_RAMP_SECS;
        if self.elapsed <= ramp_start {
            return SPAWN_INTERVAL;
        }
        let ramp = ((self.elapsed - ramp_start) / FINAL_RAMP_SECS).clamp(0.0, 1.0);
        SPAWN_INTERVAL + (FINAL_SPAWN_INTERVAL - SPAWN_INTERVAL) * ramp
    }

    fn random_item(rng: &mut Rng) -> Item {
        let roll = rng.range(100);
        let kind = match roll {
            0..48 => ItemKind::Fruit,
            48..74 => ItemKind::Star,
            74..80 => ItemKind::Golden,
            _ => ItemKind::Rock,
        };
        Item {
            col: rng.range(COLUMNS as u64) as usize,
            y: 0.0,
            kind,
        }
    }

    fn fall(&mut self, dt: f64) {
        let mut still_falling = Vec::with_capacity(self.items.len());
        let mut caught = Vec::new();
        for mut item in self.items.drain(..) {
            item.y += FALL_SPEED * dt;
            if item.y < ROWS {
                still_falling.push(item);
            } else if (item.col as f64 - self.player as f64).abs() <= CATCH_RADIUS {
                caught.push(item.kind);
            }
        }
        self.items = still_falling;
        for kind in caught {
            self.resolve_catch(kind);
        }
    }

    fn resolve_catch(&mut self, kind: ItemKind) {
        if kind == ItemKind::Rock {
            self.score = (self.score + kind.value()).max(0);
            self.combo = 0;
            self.rocks += 1;
        } else {
            self.combo += 1;
            self.best_combo = self.best_combo.max(self.combo);
            self.score += kind.value() + combo_bonus(self.combo);
            match kind {
                ItemKind::Fruit => self.fruit += 1,
                ItemKind::Star => self.stars += 1,
                ItemKind::Golden => self.golden += 1,
                ItemKind::Rock => {}
            }
        }
        self.last_catch = Some(kind);
        self.catch_age = 0.0;
    }
}

fn combo_bonus(combo: u32) -> i32 {
    (combo / COMBO_STEP).min(MAX_COMBO_BONUS) as i32
}

impl Default for MiniGame {
    fn default() -> Self {
        Self::new()
    }
}
