//! Deterministic demo capture for the README GIF.
//!
//! This module is compiled only with the `demo-recorder` feature. It drives the
//! real [`App`] with scripted keys and a fixed 25 fps clock, renders the real
//! [`ui::render`] frame at 100x21 cells, and writes the cell stream plus a small
//! timeline manifest. The shared `termrec` package and the storyboard in
//! `tools/record-gif/build_gif.py` turn that into the GIF. The normal game
//! binary never includes any of this.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write as _};
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use crossterm::style::Color;

use crate::app::{App, Mode};
use crate::game::balance::{ADULT_END, BABY_END, CHILD_END, HATCH_AGE, TEEN_END};
use crate::game::{ItemKind, MINI_ROWS, Species, SpriteSet, Stage};
use crate::rng::Rng;
use crate::store::Store;
use crate::ui::{self, SkinId};

pub const FPS: u32 = 25;
pub const COLS: u16 = 100;
/// At 28 rows the full handheld shell comes alive with generous sky and
/// meadow room around the screen, matching the shell showcase capture grid.
pub const ROWS: u16 = 28;
/// Frames each outfit stays on screen in the cold-open lookbook hook.
const HOOK_BEAT_FRAMES: usize = 13;
pub const CELL_W: u32 = 10;
pub const CELL_H: u32 = 20;

const START_NOW: u64 = 1_750_000_000;
const MINI_SEED: u64 = 1;
const MINI_REMAINING: f64 = 4.55;
const MINI_FALL_SPEED: f64 = 3.2;
const MINI_BASKET_SPEED: f64 = 24.0;

struct Mark {
    name: String,
    frame: usize,
}

struct Recorder {
    app: App,
    frame: usize,
    out: BufWriter<File>,
    marks: Vec<Mark>,
    fps: u32,
    cols: u16,
    rows: u16,
    /// Hide transient badge-unlock toasts in the lifecycle tour so they never
    /// collide with the storyboard ribbons or speech bubble. The mini-game
    /// result card still lists the badges earned in the round.
    quiet_toasts: bool,
}

impl Recorder {
    fn scaffold(
        output_dir: &Path,
        cols: u16,
        rows: u16,
        fps: u32,
        save_name: &str,
    ) -> io::Result<Self> {
        fs::create_dir_all(output_dir)?;
        let save = output_dir.join(save_name);
        for path in [
            save.clone(),
            with_suffix(&save, ".bak"),
            with_suffix(&save, ".tmp"),
            with_suffix(&save, ".ui"),
        ] {
            let _ = fs::remove_file(path);
        }
        let app = App::new(Store::new(save), START_NOW, 1);
        let out = BufWriter::new(File::create(output_dir.join("frames.bin"))?);
        Ok(Self {
            app,
            frame: 0,
            out,
            marks: Vec::new(),
            fps,
            cols,
            rows,
            quiet_toasts: false,
        })
    }

    fn new(output_dir: &Path) -> io::Result<Self> {
        let mut r = Self::scaffold(output_dir, COLS, ROWS, FPS, "recording-save.txt")?;
        r.quiet_toasts = true;
        // The lifecycle tour wears the default Meadow Mint shell so the
        // opening fit swaps can change both the sprite family and the frame.
        r.app.frame_skin = SkinId::Meadow;
        // Get to the real Active screen through the real name-entry flow.
        for ch in "Mochi".chars() {
            r.press_char(ch);
        }
        r.press(KeyCode::Enter);

        // Cold open: a happy Child strolling through the meadow while the
        // lookbook hook swaps sprite family and shell frame in place.
        let g = &mut r.app.game;
        g.stage = Stage::Child;
        g.species = Species::None;
        g.age = 20.0 * 60.0;
        g.set_sprite_set(SpriteSet::Classic);
        g.satiety = 74.0;
        g.happiness = 86.0;
        g.energy = 90.0;
        g.hygiene = 84.0;
        g.health = 100.0;
        g.bond = 42.0;
        g.discipline = 0.0;
        g.weight = 6.0;
        g.illness = 0.0;
        g.sick = false;
        g.asleep = false;
        g.alive = true;
        g.death = None;
        g.care_mistakes = 0;
        g.neglect_secs = 0.0;
        g.cooldowns = [0.0; 4];
        g.rng = Rng::from_seed(MINI_SEED);
        r.app.messages.clear();
        r.app.toasts.clear();
        r.app.effect = None;
        Ok(r)
    }

    /// Reset the real game to the start of the egg lifecycle after the hook.
    fn reset_to_egg(&mut self) {
        self.app.game.set_sprite_set(SpriteSet::Classic);
        self.app.frame_skin = SkinId::Meadow;
        let g = &mut self.app.game;
        // Hold the cracked egg long enough for the title and EGG ribbons to
        // hand over before it hatches.
        g.stage = Stage::Egg;
        g.species = Species::None;
        g.age = HATCH_AGE - 2.40;
        g.satiety = 62.0;
        g.happiness = 72.0;
        g.energy = 88.0;
        g.hygiene = 52.0;
        g.health = 100.0;
        g.bond = 28.0;
        g.discipline = 0.0;
        g.weight = 6.0;
        g.illness = 0.0;
        g.sick = false;
        g.asleep = false;
        g.alive = true;
        g.death = None;
        g.care_mistakes = 0;
        g.neglect_secs = 0.0;
        g.cooldowns = [0.0; 4];
        g.rng = Rng::from_seed(MINI_SEED);
        self.app.messages.clear();
        self.app.toasts.clear();
        self.app.effect = None;
        self.app.mini = None;
        self.app.anim_time = 0.0;
        self.app.wander_time = 0.0;
        self.app.reset_walk();
    }

    /// Swap both the sprite family and handheld shell frame in one beat.
    fn outfit(&mut self, sprite_set: SpriteSet, skin: SkinId) {
        self.app.game.set_sprite_set(sprite_set);
        self.app.frame_skin = skin;
    }

    fn now(&self) -> u64 {
        START_NOW + (self.frame as f64 / f64::from(self.fps)) as u64
    }

    fn mark(&mut self, name: impl Into<String>) {
        self.marks.push(Mark {
            name: name.into(),
            frame: self.frame,
        });
    }

    fn press(&mut self, code: KeyCode) {
        self.app
            .handle_key(KeyEvent::new(code, KeyModifiers::NONE), self.now());
    }

    fn press_char(&mut self, ch: char) {
        self.press(KeyCode::Char(ch));
    }

    /// Press and release a key within the same frame. Mini-game steering is
    /// scripted as one crisp column per frame; holding the key would trigger
    /// the live glide timer as well and make the recorded basket stutter.
    fn tap(&mut self, code: KeyCode) {
        let now = self.now();
        self.app
            .handle_key(KeyEvent::new(code, KeyModifiers::NONE), now);
        self.app.handle_key(
            KeyEvent {
                code,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Release,
                state: KeyEventState::NONE,
            },
            now,
        );
    }

    fn reset_cooldowns(&mut self) {
        self.app.game.cooldowns = [0.0; 4];
    }

    fn frame_count(&self, seconds: f64) -> usize {
        (seconds * f64::from(self.fps)).round() as usize
    }

    /// Step one rendered frame. `key` is handled before the simulation tick,
    /// mirroring the terminal loop (input, tick, draw).
    fn step(&mut self, key: Option<KeyCode>) -> io::Result<()> {
        if let Some(code) = key {
            self.press(code);
        }
        let dt = 1.0 / f64::from(self.fps);
        let now = self.now();
        self.app.tick(dt, now);
        if self.quiet_toasts {
            self.app.toasts.clear();
            self.app.toast_age = 0.0;
        }
        self.write_frame()?;
        self.frame += 1;
        Ok(())
    }

    fn run(&mut self, frames: usize) -> io::Result<()> {
        for _ in 0..frames {
            self.step(None)?;
        }
        Ok(())
    }

    fn run_seconds(&mut self, seconds: f64) -> io::Result<()> {
        self.run(self.frame_count(seconds))
    }

    fn run_until_stage(&mut self, target: Stage, limit: usize) -> io::Result<()> {
        for _ in 0..limit {
            self.step(None)?;
            if self.app.game.stage == target {
                return Ok(());
            }
        }
        Err(io::Error::other(format!(
            "demo never reached stage {} (stuck at {})",
            target.label(),
            self.app.game.stage.label()
        )))
    }

    fn write_frame(&mut self) -> io::Result<()> {
        let canvas = ui::render_with_mode(
            &self.app,
            self.cols,
            self.rows,
            termforge::PixelMode::HalfBlock,
        );
        for cell in canvas.cells() {
            self.out.write_all(&(cell.ch as u32).to_le_bytes())?;
            self.out.write_all(&rgb(cell.fg).to_le_bytes())?;
            self.out.write_all(&rgb(cell.bg).to_le_bytes())?;
            self.out.write_all(&[u8::from(cell.bold)])?;
        }
        Ok(())
    }

    fn write_manifest(&self, output_dir: &Path) -> io::Result<()> {
        let mut text = String::new();
        text.push_str("{\n");
        text.push_str(&format!("  \"fps\": {},\n", self.fps));
        text.push_str(&format!("  \"cols\": {},\n", self.cols));
        text.push_str(&format!("  \"rows\": {},\n", self.rows));
        text.push_str(&format!("  \"cell_w\": {CELL_W},\n"));
        text.push_str(&format!("  \"cell_h\": {CELL_H},\n"));
        text.push_str(&format!("  \"frames\": {},\n", self.frame));
        text.push_str(&format!(
            "  \"width\": {},\n",
            u32::from(self.cols) * CELL_W
        ));
        text.push_str(&format!(
            "  \"height\": {},\n",
            u32::from(self.rows) * CELL_H
        ));
        text.push_str("  \"marks\": [\n");
        for (index, mark) in self.marks.iter().enumerate() {
            let comma = if index + 1 == self.marks.len() {
                ""
            } else {
                ","
            };
            text.push_str(&format!(
                "    {{\"name\": \"{}\", \"frame\": {}, \"time\": {:.3}}}{comma}\n",
                mark.name,
                mark.frame,
                mark.frame as f64 / f64::from(self.fps)
            ));
        }
        text.push_str("  ]\n}\n");
        fs::write(output_dir.join("manifest.json"), text)
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Map every cell color the UI emits to 0xRRGGBB. The UI only paints RGB or
/// Reset; the basic ANSI arms keep this total if that ever changes.
fn rgb(color: Color) -> u32 {
    match color {
        Color::Rgb { r, g, b } => (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b),
        Color::Reset => 0,
        Color::Black => 0x000000,
        Color::DarkGrey => 0x555555,
        Color::Red => 0xAA0000,
        Color::DarkRed => 0x550000,
        Color::Green => 0x00AA00,
        Color::DarkGreen => 0x005500,
        Color::Yellow => 0xFFFF55,
        Color::DarkYellow => 0xAA5500,
        Color::Blue => 0x0000AA,
        Color::DarkBlue => 0x000055,
        Color::Magenta => 0xAA00AA,
        Color::DarkMagenta => 0x550055,
        Color::Cyan => 0x00AAAA,
        Color::DarkCyan => 0x005555,
        Color::White => 0xFFFFFF,
        Color::Grey => 0xAAAAAA,
        _ => 0,
    }
}

/// A little autopilot: chase the nearest catchable fruit or star, one column
/// per frame (the basket's top glide speed).
fn autopilot(app: &App) -> Option<KeyCode> {
    let mini = app.mini()?;
    let mut target: Option<(usize, f64)> = None;
    for item in &mini.items {
        if item.kind == ItemKind::Rock {
            continue;
        }
        let time_to_catch = ((MINI_ROWS - item.y).max(0.0) / MINI_FALL_SPEED).max(0.0);
        let distance = (item.col as f64 - mini.player as f64).abs();
        // Leave a tiny margin for the discrete key presses and glide.
        if distance > time_to_catch * MINI_BASKET_SPEED + 0.55 {
            continue;
        }
        if target.is_none_or(|(_, best_y)| item.y > best_y) {
            target = Some((item.col, item.y));
        }
    }
    let (col, _) = target?;
    match col.cmp(&mini.player) {
        std::cmp::Ordering::Less => Some(KeyCode::Char('a')),
        std::cmp::Ordering::Greater => Some(KeyCode::Char('d')),
        std::cmp::Ordering::Equal => None,
    }
}

/// Capture the complete README demo into `output_dir`.
///
/// Writes `frames.bin` (13 bytes per cell, row-major, 100x21 cells per frame)
/// and `manifest.json` (frame count, cell metrics, and named beat markers).
pub fn capture(output_dir: &Path) -> io::Result<()> {
    let mut r = Recorder::new(output_dir)?;

    // ── Cold-open lookbook hook: same stroll, a new fit every beat ──────────
    r.mark("start");
    r.mark("look_classic");
    r.run(HOOK_BEAT_FRAMES)?;
    for (mark, sprite_set, skin) in [
        ("look_ember", SpriteSet::Ember, SkinId::Honey),
        ("look_tide", SpriteSet::Tide, SkinId::Sky),
        ("look_sprout", SpriteSet::Sprout, SkinId::Berry),
        ("look_floaty", SpriteSet::Floaty, SkinId::Twilight),
    ] {
        r.outfit(sprite_set, skin);
        r.mark(mark);
        r.run(HOOK_BEAT_FRAMES)?;
    }

    // ── Title + Egg: cut to the real lifecycle from a cracked egg ───────────
    r.mark("title");
    r.reset_to_egg();
    r.run_until_stage(Stage::Baby, 120)?;
    r.mark("hatch");
    r.run_seconds(1.30)?;

    // ── Baby: meal crumbs, then hearts ──────────────────────────────────────
    r.mark("feed");
    r.press_char('1');
    r.run_seconds(1.20)?;
    r.reset_cooldowns();
    r.mark("cuddle");
    r.press_char('8');
    r.run_seconds(1.25)?;

    // ── Child: evolve, confetti, bubble bath ────────────────────────────────
    {
        let g = &mut r.app.game;
        g.age = BABY_END - 0.30;
        g.bond = 48.0;
    }
    r.run_until_stage(Stage::Child, 40)?;
    r.mark("child");
    r.run_seconds(1.20)?;
    r.mark("clean");
    r.press_char('4');
    r.run_seconds(1.55)?;

    // ── Teen: evolve, then a short, winning round of Catch the Stars ────────
    {
        let g = &mut r.app.game;
        g.age = CHILD_END - 0.30;
        g.bond = 68.0;
    }
    r.run_until_stage(Stage::Teen, 40)?;
    r.mark("teen");
    r.run_seconds(1.20)?;

    {
        let g = &mut r.app.game;
        g.rng = Rng::from_seed(MINI_SEED);
        g.energy = 85.0;
        g.satiety = 60.0;
        g.happiness = 78.0;
    }
    r.press_char('3');
    if let Some(mini) = r.app.mini.as_mut() {
        mini.seek_to_remaining(MINI_REMAINING);
    }
    r.mark("play");
    let mut mini_frames = 0;
    while r.app.mode == Mode::MiniGame && mini_frames < 200 {
        if let Some(key) = autopilot(&r.app) {
            r.tap(key);
        }
        r.step(None)?;
        mini_frames += 1;
    }
    if r.app.mode == Mode::MiniGame {
        return Err(io::Error::other("mini-game did not finish"));
    }
    let final_message = r.app.messages().back().cloned().unwrap_or_default();
    println!("mini-game: {mini_frames} frames, final message: {final_message}");
    r.mark("play_done");
    if r.app.mode == Mode::MiniResult {
        r.run_seconds(1.05)?;
        r.press(KeyCode::Enter);
    }
    r.run_seconds(0.40)?;

    // ── Adult: Spark, then flash through Dewdrop and Pebble ─────────────────
    {
        let g = &mut r.app.game;
        g.age = TEEN_END - 0.30;
        g.discipline = 62.0;
        g.bond = 88.0;
        g.species = Species::None;
    }
    r.run_until_stage(Stage::Adult, 40)?;
    r.mark("adult");
    r.run_seconds(1.05)?;

    r.reset_cooldowns();
    r.app.game.satiety = 50.0;
    r.app.game.happiness = 78.0;
    r.press_char('2');
    r.mark("form_spark");
    r.run_seconds(1.05)?;

    r.app.game.species = Species::Dewdrop;
    r.reset_cooldowns();
    r.app.game.satiety = 45.0;
    r.app.game.happiness = 80.0;
    r.press_char('2');
    r.mark("form_dewdrop");
    r.run_seconds(1.05)?;

    r.app.game.species = Species::Pebble;
    r.reset_cooldowns();
    r.app.game.happiness = 80.0;
    r.press_char('8');
    r.mark("form_pebble");
    r.run_seconds(1.05)?;

    // ── Elder: evolve, crown, one gentle pat ────────────────────────────────
    {
        let g = &mut r.app.game;
        g.species = Species::Dewdrop;
        g.bond = 100.0;
        g.happiness = 82.0;
        g.age = ADULT_END - 0.30;
    }
    r.run_until_stage(Stage::Elder, 40)?;
    r.mark("elder");
    r.run_seconds(1.10)?;
    r.reset_cooldowns();
    r.app.game.happiness = 90.0;
    r.mark("pat");
    r.press_char('8');
    r.run_seconds(1.30)?;
    r.run(6)?; // let the last hearts fade

    // ── Night: tuck in under the stars, then wake for morning ───────────────
    r.app.game.energy = 55.0;
    r.press_char('5');
    r.mark("night");
    r.run(68)?;
    r.press_char('5');
    r.mark("sunrise");
    r.run(24)?;

    // ── Outro: idle meadow behind the end card ──────────────────────────────
    r.mark("outro");
    r.run(62)?;
    r.mark("end");

    r.out.flush()?;
    r.write_manifest(output_dir)?;
    println!(
        "captured {} frames ({:.2}s) at {} fps -> {}",
        r.frame,
        r.frame as f64 / f64::from(r.fps),
        r.fps,
        output_dir.display()
    );
    Ok(())
}

fn cast_age(stage: Stage) -> f64 {
    match stage {
        Stage::Egg => HATCH_AGE - 20.0,
        Stage::Baby => HATCH_AGE + 120.0,
        Stage::Child => BABY_END + 1_200.0,
        Stage::Teen => CHILD_END + 3_600.0,
        Stage::Adult => TEEN_END + 20_000.0,
        Stage::Elder => ADULT_END + 1_800.0,
    }
}

/// Deterministic still frames for the five companion portraits: every sprite
/// family in its matching shell across all six life stages, with the speech
/// bubble hidden and the pet centered front-facing.
pub fn capture_cast(output_dir: &Path) -> io::Result<()> {
    let mut r = Recorder::scaffold(output_dir, COLS, ROWS, FPS, "cast-save.txt")?;
    r.press(KeyCode::Enter);
    r.app.capture_mode = true;
    r.app.anim_time = 0.0;
    r.app.wander_time = 0.0;
    r.app.reset_walk();
    r.app.night = 0.0;

    let cast = [
        (
            "Clover",
            "clover",
            SpriteSet::Classic,
            SkinId::Meadow,
            Species::Dewdrop,
        ),
        (
            "Cinder",
            "cinder",
            SpriteSet::Ember,
            SkinId::Honey,
            Species::Spark,
        ),
        (
            "Coral",
            "coral",
            SpriteSet::Tide,
            SkinId::Sky,
            Species::Pebble,
        ),
        (
            "Fern",
            "fern",
            SpriteSet::Sprout,
            SkinId::Berry,
            Species::Dewdrop,
        ),
        (
            "Wisp",
            "wisp",
            SpriteSet::Floaty,
            SkinId::Twilight,
            Species::Dewdrop,
        ),
    ];
    let stages = [
        ("egg", Stage::Egg),
        ("baby", Stage::Baby),
        ("child", Stage::Child),
        ("teen", Stage::Teen),
        ("adult", Stage::Adult),
        ("elder", Stage::Elder),
    ];
    for (name, prefix, set, skin, species) in cast {
        r.outfit(set, skin);
        r.app.game.name = name.to_string();
        r.app.game.generation = 1;
        for (stage_label, stage) in stages {
            {
                let g = &mut r.app.game;
                g.stage = stage;
                g.species = species;
                g.age = cast_age(stage);
                g.satiety = 86.0;
                g.happiness = 92.0;
                g.energy = 90.0;
                g.hygiene = 88.0;
                g.health = 100.0;
                g.bond = 100.0;
                g.discipline = 60.0;
                g.weight = 6.0;
                g.illness = 0.0;
                g.sick = false;
                g.asleep = false;
                g.alive = true;
                g.death = None;
                g.care_mistakes = 0;
                g.neglect_secs = 0.0;
                g.cooldowns = [0.0; 4];
                g.rng = Rng::from_seed(MINI_SEED);
            }
            r.app.messages.clear();
            r.app.toasts.clear();
            r.app.effect = None;
            r.mark(format!("{prefix}_{stage_label}"));
            r.write_frame()?;
            r.frame += 1;
        }
    }

    r.out.flush()?;
    r.write_manifest(output_dir)?;
    println!(
        "captured {} cast frames at {} × {} cells -> {}",
        r.frame,
        r.cols,
        r.rows,
        output_dir.display()
    );
    Ok(())
}
