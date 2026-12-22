use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::*;
use crate::app::App;
use crate::game::rewards::{RewardSource, item_for, source_for};
use crate::game::wardrobe::{
    Finish, TRINKET_COUNT, TrinketDesign, TrinketId, TrinketSlot, catalog,
};
use crate::game::{DeathCause, Game, Species, SpriteSet, Stage};
use crate::store::Store;
use crate::walk::{Facing, WalkFrame};
use termforge::{EngineGraphics, PixelMode};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn temp_store() -> (TempDir, Store) {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("termagotchi-ui-test-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let store = Store::new(dir.join("save.txt"));
    (TempDir(dir), store)
}

fn press(app: &mut App, code: KeyCode, now: u64) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE), now);
}

fn screen_text(canvas: &Canvas) -> String {
    let mut out = String::new();
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            out.push(canvas.get(x, y).map_or(' ', |cell| cell.ch));
        }
        out.push('\n');
    }
    out
}

fn pixel_cell_count(canvas: &Canvas) -> usize {
    const GLYPHS: &str = "▘▝▀▖▌▞▛▗▚▐▜▄▙▟█";
    canvas
        .cells()
        .iter()
        .filter(|cell| {
            GLYPHS.contains(cell.ch)
                && (matches!(cell.bg, crossterm::style::Color::Rgb { .. })
                    || matches!(cell.fg, crossterm::style::Color::Rgb { .. }))
        })
        .count()
}

fn child_game() -> Game {
    let mut game = Game::new("Mochi", 1, 9);
    game.stage = Stage::Child;
    game.age = 1_800.0;
    game.satiety = 60.0;
    game.happiness = 70.0;
    game.energy = 90.0;
    game.hygiene = 80.0;
    game.health = 100.0;
    game.weight = 8.0;
    game
}

fn save_pet(store: &Store, game: &Game, now: u64) -> std::io::Result<()> {
    store.save(game, &crate::game::Journal::new(), now)
}

fn loaded_app(store: &Store, game: &Game, now: u64) -> App {
    save_pet(store, game, now).expect("save");
    App::new(store.clone(), now, 1)
}

#[test]
fn name_screen_shows_the_prompt_and_default_generation() {
    let (_dir, store) = temp_store();
    let app = App::new(store, 100, 1);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);

    assert_eq!(canvas.cells().len(), 80 * 24);
    assert!(text.contains("TERMAGOTCHI"));
    assert!(text.contains("Name your pet (Enter for "));
    assert!(text.contains(&format!("{}_", app.name_suggestions[0])));
    assert!(text.contains("Generation 1 - your first egg."));
    assert!(text.contains("Model:"));
    assert!(text.contains("Ideas:"));
}

#[test]
fn selecting_a_custom_model_shows_a_warning_in_both_layouts() {
    let (dir, store) = temp_store();
    fs::create_dir_all(dir.0.join("models")).expect("create models");
    fs::write(
        dir.0.join("models").join("Sample.tmesh"),
        crate::custom::sample_model_text("ui"),
    )
    .expect("write model");
    let mut app = App::new(store, 100, 1);
    press(&mut app, KeyCode::Left, 100);

    let full = screen_text(&render(&app, 80, 24));
    assert!(full.contains("Model: ‹ Sample (custom) ›"), "{full}");
    assert!(full.contains("Warning: custom model may cause visual or gameplay issues."));

    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("Model: ‹ Sample"), "{compact}");
    assert!(
        compact.contains("Warning: custom model may cause issues."),
        "{compact}"
    );
}

#[test]
fn main_screen_shows_pixel_scene_symbol_bars_and_controls() {
    let (_dir, store) = temp_store();
    let app = loaded_app(&store, &child_game(), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);

    assert!(text.contains("✦ Mochi · Child"));
    assert!(text.contains("● ● ● ○ ○ ○"));
    assert!(text.contains("Gen 1"));
    assert!(text.contains("TERMAGOTCHI"));
    assert!(text.contains("Meal"));
    assert!(text.contains("Pet"));
    assert!(text.contains("Help"));
    assert!(text.contains("Journal"));
    assert!(text.contains("Studio"));
    assert!(text.contains("Quit"));
    assert!(text.contains("Hi! I'm glad you're here!"));

    // The main screen is a half-block pixel-art scene, not a numeric dashboard.
    let pixel_cells = pixel_cell_count(&canvas);
    assert!(pixel_cells > 1_000, "expected a full pixel scene");
    assert!(!text.contains("Satiety"));
    assert!(!text.contains("Discipline"));
    assert!(!text.contains("Weight"));
    assert!(!text.contains("RECENT"));
}

#[test]
fn night_scene_is_darker_than_day_scene() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    let day = render(&app, 80, 24);
    app.night = 1.0;
    let night = render(&app, 80, 24);
    let brightness = |canvas: &Canvas| {
        let mut total = 0.0_f64;
        let mut count = 0.0_f64;
        for cell in canvas.cells() {
            if let crossterm::style::Color::Rgb { r, g, b } = cell.bg {
                total += f64::from(r) + f64::from(g) + f64::from(b);
                count += 1.0;
            }
        }
        total / count.max(1.0)
    };
    assert!(brightness(&night) < brightness(&day));
}

#[test]
fn help_screen_lists_care_life_and_saving_rules() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('h'), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);

    assert!(text.contains("HOW TO PLAY"));
    assert!(text.contains("FIELD NOTES"));
    assert!(text.contains("CARE"));
    assert!(text.contains("LIFE"));
    assert!(text.contains("SAVES"));
    assert!(text.contains("Autosave on every action."));
    assert!(text.contains("S save · Q quit · Esc back"));
    assert!(text.contains("No streaks to lose. Wishes wait for you."));
    assert!(text.contains("Close"));
}

#[test]
fn help_screen_fits_the_minimum_terminal() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('h'), 100);
    let text = screen_text(&render(&app, MIN_WIDTH as u16, MIN_HEIGHT as u16));

    assert!(text.contains("CARE"));
    assert!(text.contains("LIFE"));
    assert!(text.contains("S save"));
    assert!(text.contains("Close"));
    assert!(!text.contains("Terminal too small"));
}

#[test]
fn confirm_dialog_draws_over_the_current_screen() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('q'), 100);
    let text = screen_text(&render(&app, 80, 24));

    assert!(text.contains("Quit Termagotchi?"));
    assert!(text.contains("Your progress will be saved."));
    assert!(text.contains("[Y] Save and quit"));
    assert!(text.contains("Meal"));
}

#[test]
fn mini_game_screen_shows_pixel_field_hud_and_help() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('3'), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);

    assert!(text.contains("CATCH THE STARS"));
    assert!(text.contains("Score 0"));
    assert!(text.contains("Time 18.0s"));
    assert!(text.contains("Move"));
    assert!(text.contains("Stop"));
    assert!(text.contains("Fruit +2"));
    assert!(text.contains("Star +4"));
    assert!(text.contains("Gold +8"));
    assert!(text.contains("Rock -3"));
    let pixel_cells = pixel_cell_count(&canvas);
    assert!(pixel_cells > 1_200, "expected a pixel mini-game scene");
}

#[test]
fn dead_screen_shows_a_life_summary_and_next_generation() {
    let (_dir, store) = temp_store();
    let mut old = Game::new("Mochi", 3, 9);
    old.stage = Stage::Elder;
    old.species = Species::Spark;
    old.age = 200_000.0;
    old.alive = false;
    old.death = Some(DeathCause::OldAge);
    old.care_mistakes = 4;
    let app = loaded_app(&store, &old, 100);
    let text = screen_text(&render(&app, 80, 24));

    assert!(text.contains("Remembering Mochi"));
    assert!(text.contains("Cause: Old age"));
    assert!(text.contains("Care mistakes: 4"));
    assert!(text.contains("[N] Hatch generation 4"));
}

#[test]
fn recover_screen_offers_a_backup_when_one_exists() {
    let (_dir, store) = temp_store();
    save_pet(&store, &Game::new("First", 1, 1), 10).expect("save");
    save_pet(&store, &Game::new("Second", 2, 2), 20).expect("save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    let app = App::new(store, 30, 1);
    let text = screen_text(&render(&app, 80, 24));

    assert!(text.contains("The save file could not be read."));
    assert!(text.contains("A valid backup from the previous save is available."));
    assert!(text.contains("[B] Restore backup"));
    assert!(text.contains("[N] Start a new pet"));
}

#[test]
fn recover_screen_without_backup_does_not_offer_restore() {
    let (_dir, store) = temp_store();
    fs::write(store.path(), "garbage").expect("corrupt main");

    let app = App::new(store, 30, 1);
    let text = screen_text(&render(&app, 80, 24));

    assert!(text.contains("No valid backup is available."));
    assert!(!text.contains("[B] Restore backup"));
    assert!(text.contains("[N] Start a new pet"));
}

#[test]
fn compact_main_layout_puts_four_actions_on_top_and_bottom() {
    let (_dir, store) = temp_store();
    let app = loaded_app(&store, &child_game(), 100);
    let canvas = render(&app, MIN_WIDTH as u16, MIN_HEIGHT as u16);
    let text = screen_text(&canvas);
    let lines: Vec<&str> = text.lines().collect();

    assert_eq!(canvas.cells().len(), 50 * 13);
    assert!(!text.contains("Terminal too small"));
    let top = lines[0];
    assert!(top.contains("Meal"));
    assert!(top.contains("Treat"));
    assert!(top.contains("Play"));
    assert!(top.contains("Clean"));
    assert!(!top.contains("Sleep"));
    let bottom = lines[12];
    assert!(bottom.contains("Sleep"));
    assert!(bottom.contains("Med"));
    assert!(bottom.contains("Train"));
    assert!(bottom.contains("Pet"));
    assert!(!bottom.contains("Meal"));
    assert!(text.contains("✦"));
    assert!(text.contains("Mochi"));
    let pixel_cells = pixel_cell_count(&canvas);
    assert!(pixel_cells > 450, "expected the compact pixel scene");
}

#[test]
fn compact_screens_all_render_at_the_minimum_size() {
    let (_dir, store) = temp_store();

    let name_app = App::new(store.clone(), 100, 1);
    let name = screen_text(&render(&name_app, 50, 13));
    assert!(name.contains("TERMAGOTCHI"));
    assert!(name.contains("Name your pet (Enter for "));
    assert!(name.contains("Model:"));
    assert!(!name.contains("Terminal too small"));

    let mut active = loaded_app(&store, &child_game(), 100);
    press(&mut active, KeyCode::Char('h'), 100);
    let help = screen_text(&render(&active, 50, 13));
    assert!(help.contains("CARE"));
    assert!(help.contains("LIFE"));
    assert!(help.contains("Spark · Dewdrop · Pebble · S save"));
    assert!(help.contains("Close"));
    press(&mut active, KeyCode::Esc, 100);

    press(&mut active, KeyCode::Char('3'), 100);
    let mini = screen_text(&render(&active, 50, 13));
    assert!(mini.contains("STARS"));
    assert!(mini.contains("0 pts"));
    assert!(mini.contains("●+2"));
    assert!(mini.contains("✧+8"));
    assert!(mini.contains("A/D Move"));
    press(&mut active, KeyCode::Esc, 100);

    let mut old = Game::new("Mochi", 3, 9);
    old.stage = Stage::Elder;
    old.species = Species::Spark;
    old.age = 200_000.0;
    old.alive = false;
    old.death = Some(DeathCause::OldAge);
    old.care_mistakes = 4;
    let dead_app = loaded_app(&store, &old, 100);
    let dead = screen_text(&render(&dead_app, 50, 13));
    assert!(dead.contains("Remembering Mochi"));
    assert!(dead.contains("Care mistakes: 4"));
    assert!(dead.contains("[N] Hatch generation 4"));
}

#[test]
fn compact_status_bar_temporarily_shows_the_latest_message() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('1'), 100);
    let message = app.messages().back().cloned().expect("action message");
    let with_toast = screen_text(&render(&app, 50, 13));
    assert!(with_toast.contains("Badge unlocked"));
    app.toasts.clear();
    let text = screen_text(&render(&app, 50, 13));
    assert!(text.contains(&message));
}

#[test]
fn tiny_terminals_get_a_resize_message_instead_of_broken_layout() {
    let (_dir, store) = temp_store();
    let app = loaded_app(&store, &child_game(), 100);
    let canvas = render(&app, 40, 10);
    let text = screen_text(&canvas);

    assert_eq!(canvas.cells().len(), 40 * 10);
    assert!(text.contains("Terminal too small"));
    assert!(text.contains("Need at least 50 x 13 cells."));
    assert!(!text.contains("Satiety"));
}
#[test]
fn studio_screen_shows_3d_view_and_mouse_controls() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('v'), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);
    assert!(text.contains("TERMAGOTCHI · 3D STUDIO"));
    assert!(text.contains("Rotate"));
    assert!(text.contains("Zoom"));
    assert!(text.contains("[V] Back"));
    let painted = canvas
        .cells()
        .iter()
        .filter(|cell| cell.ch != ' ' && matches!(cell.bg, crossterm::style::Color::Rgb { .. }))
        .count();
    assert!(painted > 1_200, "expected the full 3D viewport");

    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("3D STUDIO"));
    assert!(!compact.contains("Terminal too small"));
}

#[test]
fn resolution_switch_applies_to_every_2d_scene_and_the_3d_studio() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);

    let hd = render_with_mode(&app, 80, 24, termforge::PixelMode::Quadrant);
    let half = render_with_mode(&app, 80, 24, termforge::PixelMode::HalfBlock);
    let quadrant_only = |canvas: &Canvas| {
        canvas
            .cells()
            .iter()
            .filter(|cell| "▘▝▖▗▚▞▛▜▙▟▌▐▄█".contains(cell.ch))
            .count()
    };
    let half_blocks = |canvas: &Canvas| {
        canvas
            .cells()
            .iter()
            .filter(|cell| cell.ch == '▀' && matches!(cell.bg, crossterm::style::Color::Rgb { .. }))
            .count()
    };
    assert!(
        quadrant_only(&hd) > 30,
        "HD main scene should use quadrants"
    );
    assert!(
        half_blocks(&half) > 1_000,
        "half-block main scene should render"
    );

    press(&mut app, KeyCode::Char('v'), 100);
    assert_eq!(app.mode(), Mode::Studio);
    let hd_studio = render_with_mode(&app, 80, 24, termforge::PixelMode::Quadrant);
    let half_studio = render_with_mode(&app, 80, 24, termforge::PixelMode::HalfBlock);
    assert!(
        quadrant_only(&hd_studio) > 80,
        "HD Studio should use quadrants"
    );
    assert!(
        half_blocks(&half_studio) > 1_200,
        "half-block Studio should render"
    );
}

#[test]
fn journal_screen_shows_badges_progress_and_tabs() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.journal.record_care(crate::game::Action::Meal);
    app.journal.refresh();
    app.toasts.clear();

    press(&mut app, KeyCode::Char('j'), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);
    assert!(text.contains("POCKET JOURNAL"));
    assert!(text.contains("Hearth Lv"));
    assert!(text.contains("Badges"));
    assert!(text.contains("Guide"));
    assert!(text.contains("Album"));
    assert!(text.contains("Good Appetite"));
    assert!(text.contains("CARE"));
    assert!(text.contains("Share a meal with your"));
    assert!(text.contains("companion."));
    assert!(text.contains("Next ★ at 25"));
    assert!(text.contains("Next reward: ♪ Gilded Party Vest"));
    assert!(text.contains("CARE · 1 OF 3 EARNED"));
    assert!(text.contains("Select"));
    assert!(text.contains("Close"));

    press(&mut app, KeyCode::Char('2'), 100);
    let guide = screen_text(&render(&app, 80, 24));
    assert!(guide.contains("FIELD GUIDE"));
    assert!(guide.contains("Classic Dewdrop"));
    assert!(guide.contains("Not yet discovered"));
    assert!(guide.contains("0/18 found"));

    press(&mut app, KeyCode::Char('3'), 100);
    let album = screen_text(&render(&app, 80, 24));
    assert!(album.contains("KEEPSAKE ALBUM"));
    assert!(album.contains("No keepsakes yet"));
    assert!(album.contains("A little light stays with you."));

    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.mode(), Mode::Active);
}

#[test]
fn journal_shows_a_discovered_look_and_a_remembered_companion() {
    use crate::game::journal::look_index;
    use crate::game::{Action, Event, Journal};

    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    let mut journal = Journal::new();
    let mut adult = child_game();
    adult.stage = Stage::Adult;
    adult.species = Species::Spark;
    adult.age = 20_000.0;
    adult.palette = 3;
    journal.record_event(&Event::Evolved(Stage::Adult), &adult);
    journal.record_event(&Event::Evolved(Stage::Elder), &adult);
    let mut old = Game::new("Pebble", 2, 9);
    old.stage = Stage::Elder;
    old.species = Species::Dewdrop;
    old.palette = 2;
    old.alive = false;
    old.death = Some(DeathCause::OldAge);
    old.age = 172_800.0;
    journal.record_event(&Event::Died(DeathCause::OldAge), &old);
    for _ in 0..3 {
        journal.record_care(Action::Clean);
    }
    journal.refresh();
    app.journal = journal;
    app.toasts.clear();
    app.messages.clear();

    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('2'), 100);
    app.journal_view.guide = look_index(Species::Spark, 3).expect("look");
    let guide = screen_text(&render(&app, 80, 24));
    assert!(guide.contains("Lilac Spark"));
    assert!(guide.contains("Discovered"));
    assert!(guide.contains("A lovely look for your album."));
    assert!(guide.contains("1/18 found"));
    assert!(guide.contains("FIELD GUIDE · LOOK 10 OF 18"));

    press(&mut app, KeyCode::Char('3'), 100);
    let album = screen_text(&render(&app, 80, 24));
    assert!(album.contains("KEEPSAKE ALBUM · 1 OF 1"));
    assert!(album.contains("Pebble"));
    assert!(album.contains("Gen 2 · Mint Dewdrop"));
    assert!(album.contains("Lived 2d 00h and reached the"));
    assert!(album.contains("Elder stage."));
    assert!(album.contains("Cause: Old age"));
    assert!(album.contains("REMEMBERED"));
    assert!(album.contains("G2"));
}

#[test]
fn journal_fits_the_compact_terminal_for_every_tab() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('j'), 100);
    for (key, expected) in [
        ('1', "Share a meal with your"),
        ('2', "Locked"),
        ('3', "No keepsakes yet"),
        ('4', "choose a star sign"),
        ('5', "Catch 5 stars"),
        ('6', "Closet"),
    ] {
        press(&mut app, KeyCode::Char(key), 100);
        let text = screen_text(&render(&app, 50, 13));
        assert!(text.contains("JOURNAL"));
        assert!(text.contains("Hearth Lv"));
        assert!(text.contains(expected), "{text}");
        assert!(text.contains("Select"));
        assert!(text.contains("Close"));
        assert!(!text.contains("Terminal too small"));
    }
}

#[test]
fn journal_wishes_show_progress_rewards_and_gentle_copy() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.journal.record_care(crate::game::Action::Meal);
    app.journal.record_care(crate::game::Action::Meal);
    app.journal.refresh();
    app.toasts.clear();

    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('5'), 100);
    press(&mut app, KeyCode::Down, 100);
    let text = screen_text(&render(&app, 80, 24));
    assert!(text.contains("LITTLE WISHES"));
    assert!(text.contains("Share 3 meals"));
    assert!(text.contains("2/3"));
    assert!(text.contains("Share 3 meals with your"));
    assert!(text.contains("companion."));
    assert!(text.contains("+15 XP when complete"));
    let wish_one = reward_label(RewardSource::WishStage { threshold: 1 });
    assert!(text.contains(&format!("Wish 1 reward: {wish_one}")));
    assert!(text.contains("No timers, no streaks."));
    assert!(text.contains("wait for you."));
    assert!(text.contains("Wish 2 of 3"));
    assert!(text.contains("Wishes"));
    assert!(text.contains("1-6"));

    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("Catch 5 stars"));
    assert!(compact.contains("Share 3 meals"));
    assert!(compact.contains("2/3"));
    assert!(compact.contains("No timers. Wishes wait for you."));
    assert!(compact.contains("+15 XP"));
    assert!(compact.contains(&format!("Wish 1 reward: {wish_one}")));
    assert!(!compact.contains("Terminal too small"));

    app.journal.stats.wishes_done = 5;
    let at_five = screen_text(&render(&app, 80, 24));
    let wish_fifteen = reward_label(RewardSource::WishStage { threshold: 15 });
    assert!(at_five.contains(&format!("Wish 15 reward: {wish_fifteen}")));
    app.journal.stats.wishes_done = 100;
    let done = screen_text(&render(&app, 80, 24));
    assert!(!done.contains("Wish 15 reward:"), "{done}");
    assert!(!done.contains("Next reward:"), "{done}");
}

#[test]
fn journal_closet_shows_collection_preview_and_equips() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.journal.record_care(crate::game::Action::Meal);
    app.journal.refresh();
    assert!(app.journal.toggle_trinket(TrinketId::StarCap));
    app.toasts.clear();

    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('6'), 100);
    let full = render(&app, 80, 24);
    let text = screen_text(&full);
    assert!(text.contains("POCKET JOURNAL"), "{text}");
    assert!(text.contains("Closet"), "{text}");
    assert!(
        text.contains(&format!("TRINKET CLOSET · 1/{TRINKET_COUNT}")),
        "{text}"
    );
    assert!(text.contains("HEADWEAR"), "{text}");
    assert!(text.contains("Gilded Star Cap"), "{text}");
    assert!(text.contains("Star Cap"), "{text}");
    assert!(
        text.contains("HEAD · Worn now · Enter / click to take off")
            || text.contains("Head · Worn now · Enter / click to take off"),
        "{text}"
    );
    assert!(text.contains("A night-blue cap stitched"), "{text}");
    assert!(
        pixel_cell_count(&full) > 200,
        "the closet preview should draw a pixel-art companion"
    );

    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.journal.wardrobe.equipped_in(TrinketSlot::Head), None);
    let taken_off = screen_text(&render(&app, 80, 24));
    assert!(
        taken_off.contains("Head · Owned · Enter / click to wear"),
        "{taken_off}"
    );

    app.journal_view.trinket = TrinketId::BerryBib.catalog_index();
    let locked = screen_text(&render(&app, 80, 24));
    assert!(locked.contains("OUTFITS"), "{locked}");
    assert!(locked.contains("Berry Bib"), "{locked}");
    assert!(locked.contains("Outfit · Locked"), "{locked}");
    assert!(!locked.contains("milestone"), "{locked}");
    let requirement = source_for(TrinketId::BerryBib)
        .expect("Berry Bib source")
        .requirement();
    let requirement_start: String = requirement.chars().take(14).collect();
    assert!(locked.contains(&requirement_start), "{locked}");
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.journal.wardrobe.equipped_in(TrinketSlot::Outfit), None);

    app.journal_view.trinket = 2;
    let accessories = screen_text(&render(&app, 80, 24));
    assert!(accessories.contains("ACCESSORIES"), "{accessories}");
    assert!(accessories.contains("Winner's Rosette"), "{accessories}");
    assert!(accessories.contains("Accessory · Locked"), "{accessories}");
    assert!(!accessories.contains("milestone"), "{accessories}");

    app.journal_view.trinket = 0;
    press(&mut app, KeyCode::Char('6'), 100);
    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("JOURNAL"), "{compact}");
    assert!(compact.contains("Closet"), "{compact}");
    assert!(
        compact.contains(&format!("TRINKET CLOSET · 1/{TRINKET_COUNT}")),
        "{compact}"
    );
    assert!(compact.contains("Star Cap"), "{compact}");
    assert!(compact.contains("OWNED"), "{compact}");
    assert!(
        compact.contains(&format!("1/{TRINKET_COUNT} owned")),
        "{compact}"
    );
    assert!(
        compact.contains("Select") && compact.contains("Close"),
        "{compact}"
    );
    assert!(compact.contains("1-6"), "{compact}");
    assert!(!compact.contains("Terminal too small"), "{compact}");
}

fn reward_label(source: RewardSource) -> String {
    let def = item_for(source).expect("mapped reward").def();
    format!("{} {}", def.emblem, def.name)
}

fn red_dot_count(canvas: &Canvas) -> usize {
    canvas
        .cells()
        .iter()
        .filter(|cell| {
            cell.ch == '●'
                && cell.fg
                    == crossterm::style::Color::Rgb {
                        r: 0xFF,
                        g: 0x4D,
                        b: 0x5E,
                    }
        })
        .count()
}

#[test]
fn unseen_trinkets_show_red_dots_until_highlighted() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.journal.record_care(crate::game::Action::Meal);
    app.journal.refresh();
    // Classic Dewdrop maps to the classic Bubble Crown, right below Star Cap.
    let look = crate::game::journal::look_index(Species::Dewdrop, 0).expect("look");
    app.journal.stats.looks_seen |= 1 << look;
    assert_eq!(
        source_for(TrinketId::BubbleCrown),
        Some(RewardSource::Look {
            species: Species::Dewdrop,
            palette: 0
        })
    );
    app.toasts.clear();

    press(&mut app, KeyCode::Char('j'), 100);
    assert_eq!(
        red_dot_count(&render(&app, 80, 24)),
        1,
        "the Closet tab hints at unseen items before it is opened"
    );

    press(&mut app, KeyCode::Char('6'), 100);
    assert!(!app.journal.is_trinket_unseen(TrinketId::StarCap));
    assert!(app.journal.is_trinket_unseen(TrinketId::BubbleCrown));
    let closet = render(&app, 80, 24);
    assert_eq!(
        red_dot_count(&closet),
        2,
        "the Closet tab and untouched Bubble Crown row keep dots"
    );
    assert!(screen_text(&closet).contains("Bubble Crown"));
    assert_eq!(
        red_dot_count(&render(&app, 50, 13)),
        1,
        "compact layout still hints through the Closet tab"
    );

    press(&mut app, KeyCode::Down, 100);
    assert_eq!(
        app.journal_view.trinket,
        TrinketId::BubbleCrown.catalog_index()
    );
    assert!(!app.journal.has_unseen_trinkets());
    assert_eq!(red_dot_count(&render(&app, 80, 24)), 0);
    assert_eq!(red_dot_count(&render(&app, 50, 13)), 0);

    let crate::store::LoadOutcome::Loaded(saved) = store.load() else {
        panic!("saved closet should reload");
    };
    assert!(saved.journal.unseen_trinkets().is_empty());
    assert_eq!(saved.journal.owned_count(), 2);
}

#[test]
fn every_trinket_overlay_renders_on_every_growth_stage_and_family() {
    let models = crate::custom::ModelLibrary::default();
    let preview = |game: &Game, worn: &[Option<TrinketId>; 3]| {
        let mut canvas = Canvas::new(27, 12);
        scene::draw_pet_preview(&mut canvas, 0, 0, 27, 12, game, &models, worn);
        canvas
    };
    for stage in [
        Stage::Baby,
        Stage::Child,
        Stage::Teen,
        Stage::Adult,
        Stage::Elder,
    ] {
        for set in SpriteSet::ALL {
            let mut game = child_game();
            game.stage = stage;
            game.species = Species::Dewdrop;
            game.set_sprite_set(set);
            let bare = preview(&game, &[None, None, None]);
            for def in catalog() {
                let mut worn = [None, None, None];
                worn[def.slot.index()] = Some(def.id);
                let dressed = preview(&game, &worn);
                assert_ne!(
                    bare.cells(),
                    dressed.cells(),
                    "{} should be visible on {stage:?} {set:?}",
                    def.name
                );
            }
        }
    }

    let mut egg = child_game();
    egg.stage = Stage::Egg;
    let hat = [Some(TrinketId::StarCap), None, None];
    assert_eq!(
        preview(&egg, &[None, None, None]).cells(),
        preview(&egg, &hat).cells(),
        "eggs do not wear trinkets"
    );
}

#[test]
fn task_pages_preview_fixed_task_rewards_regardless_of_other_completions() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.journal.record_care(crate::game::Action::Meal);
    app.journal.refresh();
    app.toasts.clear();

    let next_tier = RewardSource::Badge {
        badge: "meals",
        tier: 1,
    };
    let next_tier_label = reward_label(next_tier);
    let look = RewardSource::Look {
        species: Species::Dewdrop,
        palette: 0,
    };
    let look_label = reward_label(look);
    assert_eq!(item_for(next_tier).unwrap().def().name, "Gilded Party Vest");

    press(&mut app, KeyCode::Char('j'), 100);
    let badge = screen_text(&render(&app, 80, 24));
    assert!(badge.contains("CARE · 1 OF 3 EARNED"), "{badge}");
    assert!(
        badge.contains(&format!("Next reward: {next_tier_label}")),
        "{badge}"
    );
    assert!(badge.contains("Next ★ at 25"), "{badge}");

    press(&mut app, KeyCode::Char('2'), 100);
    let guide = screen_text(&render(&app, 80, 24));
    assert!(guide.contains("Not yet discovered"), "{guide}");
    assert!(
        guide.contains(&format!("Next reward: {look_label}")),
        "{guide}"
    );

    // Completing an unrelated badge does not shift either preview.
    app.journal.stats.cleans = 1;
    app.journal.refresh();
    press(&mut app, KeyCode::Char('1'), 100);
    let badge_after = screen_text(&render(&app, 80, 24));
    assert!(
        badge_after.contains(&format!("Next reward: {next_tier_label}")),
        "{badge_after}"
    );
    press(&mut app, KeyCode::Char('2'), 100);
    let guide_after = screen_text(&render(&app, 80, 24));
    assert!(
        guide_after.contains(&format!("Next reward: {look_label}")),
        "{guide_after}"
    );
}

#[test]
fn reward_thumbnails_render_every_design_and_finish() {
    let thumbnail = |id: TrinketId| {
        let mut canvas = Canvas::new(25, 5);
        canvas.fill_rect(0, 0, 25, 5, ' ', theme::INK, theme::PAPER);
        super::journal::draw_reward_thumbnail(&mut canvas, 12, 1, id);
        canvas
    };
    for design in TrinketDesign::ALL {
        let classic = thumbnail(TrinketId::classic(design));
        assert!(
            pixel_cell_count(&classic) >= 8,
            "{design:?} thumbnail should draw visible pixels"
        );
        for finish in Finish::ALL.into_iter().skip(1) {
            let variant = thumbnail(TrinketId::new(design, finish));
            assert_ne!(
                classic.cells(),
                variant.cells(),
                "{design:?} {finish:?} should look different from classic"
            );
        }
    }
}

#[test]
fn task_reward_previews_show_the_item_above_the_reward_text() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.journal.record_care(crate::game::Action::Meal);
    app.journal.refresh();
    app.toasts.clear();
    press(&mut app, KeyCode::Char('j'), 100);

    let badge_reward = reward_label(RewardSource::Badge {
        badge: "meals",
        tier: 1,
    });
    let look_reward = reward_label(RewardSource::Look {
        species: Species::Dewdrop,
        palette: 0,
    });
    let wish_reward = reward_label(RewardSource::WishStage { threshold: 1 });

    for (w, h) in [(80, 24), (100, 28), (72, 20)] {
        let canvas = render(&app, w, h);
        let text = screen_text(&canvas);
        assert!(
            text.contains(&format!("Next reward: {badge_reward}")),
            "{w}x{h}\n{text}"
        );
        assert!(text.contains("Next ★ at 25"), "{w}x{h}\n{text}");
        assert!(
            pixel_cell_count(&canvas) > 20,
            "{w}x{h} should draw the reward item preview"
        );
        assert!(!text.contains("Terminal too small"), "{w}x{h}");
    }
    let standard = screen_text(&render(&app, 80, 24));
    assert!(
        standard.contains("A full tummy makes a happy"),
        "{standard}"
    );
    assert!(standard.contains("meadow."), "{standard}");

    press(&mut app, KeyCode::Char('2'), 100);
    let guide = render(&app, 80, 24);
    let guide_text = screen_text(&guide);
    assert!(
        guide_text.contains(&format!("Next reward: {look_reward}")),
        "{guide_text}"
    );
    assert!(pixel_cell_count(&guide) > 20);
    let tight_guide = screen_text(&render(&app, 72, 20));
    assert!(tight_guide.contains("? Classic Dewdrop"), "{tight_guide}");
    assert!(
        tight_guide.contains(&format!("Next reward: {look_reward}")),
        "{tight_guide}"
    );

    press(&mut app, KeyCode::Char('5'), 100);
    let wish = render(&app, 80, 24);
    let wish_text = screen_text(&wish);
    assert!(
        wish_text.contains(&format!("Wish 1 reward: {wish_reward}")),
        "{wish_text}"
    );
    assert!(pixel_cell_count(&wish) > 20);
    let tight_wish = render(&app, 72, 20);
    assert!(pixel_cell_count(&tight_wish) > 20);
    let tight_wish_text = screen_text(&tight_wish);
    assert!(
        tight_wish_text.contains("Wish 1 reward:"),
        "{tight_wish_text}"
    );

    let compact = screen_text(&render(&app, 50, 13));
    assert!(
        compact.contains(&format!("Wish 1 reward: {wish_reward}")),
        "{compact}"
    );
    assert!(!compact.contains("Terminal too small"), "{compact}");
}

#[test]
fn task_detail_pages_preview_only_when_a_task_can_advance() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.journal.record_care(crate::game::Action::Meal);
    app.journal.refresh();
    app.toasts.clear();
    let badge_reward = reward_label(RewardSource::Badge {
        badge: "meals",
        tier: 1,
    });
    let look_reward = reward_label(RewardSource::Look {
        species: Species::Dewdrop,
        palette: 0,
    });
    let wish_reward = reward_label(RewardSource::WishStage { threshold: 1 });

    press(&mut app, KeyCode::Char('j'), 100);
    let badge = screen_text(&render(&app, 80, 24));
    assert!(
        badge.contains(&format!("Next reward: {badge_reward}")),
        "{badge}"
    );
    assert!(badge.contains("Next ★ at 25"), "{badge}");

    let badge_compact = screen_text(&render(&app, 50, 13));
    assert!(
        badge_compact.contains(&format!("Next reward: {badge_reward}")),
        "{badge_compact}"
    );

    press(&mut app, KeyCode::Char('2'), 100);
    let guide = screen_text(&render(&app, 80, 24));
    assert!(
        guide.contains(&format!("Next reward: {look_reward}")),
        "{guide}"
    );
    assert!(guide.contains("Not yet discovered"), "{guide}");

    press(&mut app, KeyCode::Char('5'), 100);
    let wish = screen_text(&render(&app, 80, 24));
    assert!(
        wish.contains(&format!("Wish 1 reward: {wish_reward}")),
        "{wish}"
    );
    app.journal.stats.wishes_done = 100;
    let no_wish_rewards = screen_text(&render(&app, 80, 24));
    assert!(
        !no_wish_rewards.contains("Wish 1 reward:"),
        "{no_wish_rewards}"
    );
    assert!(
        !no_wish_rewards.contains("trinkets collected"),
        "{no_wish_rewards}"
    );

    app.journal.stats.meals = 100;
    app.journal.refresh();
    press(&mut app, KeyCode::Char('1'), 100);
    let complete = screen_text(&render(&app, 80, 24));
    assert!(complete.contains("ALL TIERS EARNED"), "{complete}");
    assert!(!complete.contains("Next reward:"), "{complete}");
}

#[test]
fn journal_highlight_follows_the_selected_row() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('5'), 100);
    press(&mut app, KeyCode::Down, 100);
    let text = screen_text(&render(&app, 80, 24));
    let cursor_line: String = text
        .lines()
        .skip(5)
        .map(|line| line.chars().collect::<Vec<_>>())
        .find(|chars| chars.get(4) == Some(&'✦'))
        .expect("selected row cursor")
        .iter()
        .take(34)
        .collect();
    assert!(cursor_line.contains("Share 3 meals"), "{cursor_line}");
}

#[test]
fn active_toast_shows_a_badge_unlock_without_blocking_care() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('1'), 100);
    let text = screen_text(&render(&app, 80, 24));
    assert!(text.contains("Badge unlocked · Good Appetite ★☆☆"));
    assert!(text.contains("Journal"));
    assert!(text.contains("Meal"));
    assert!(text.contains("Sleep"));

    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("Badge unlocked"));
    assert!(compact.contains("Good Appetite"));
    assert!(compact.contains("Meal"));
    assert!(compact.contains("Pet"));
    assert!(!compact.contains("Terminal too small"));
}

#[test]
fn mini_hud_adds_combo_rating_best_and_golden_legend() {
    use crate::game::MiniSummary;
    use crate::game::journal::Journal;

    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    let mut journal = Journal::new();
    journal.record_play(&MiniSummary {
        score: 58,
        completed: true,
        fruit: 11,
        stars: 6,
        golden: 1,
        rocks: 2,
        best_combo: 11,
    });
    journal.refresh();
    app.journal = journal;
    press(&mut app, KeyCode::Char('3'), 100);
    let mini = app.mini.as_mut().expect("mini");
    mini.score = 52;
    mini.combo = 6;
    mini.best_combo = 9;

    let text = screen_text(&render(&app, 80, 24));
    assert!(text.contains("CATCH THE STARS"));
    assert!(text.contains("x6"));
    assert!(text.contains("★★☆"));
    assert!(text.contains("Best 58"));
    assert!(text.contains("Score 52"));
    assert!(text.contains("Gold +8"));
    assert!(text.contains("Star +4"));
    assert!(text.contains("Move"));
    assert!(text.contains("Stop"));

    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("STARS"));
    assert!(compact.contains("x6"));
    assert!(compact.contains("Best 58"));
    assert!(compact.contains("✧+8"));
    assert!(compact.contains("A/D Move"));
    assert!(!compact.contains("Terminal too small"));
}

#[test]
fn result_card_shows_score_stars_notes_and_keeps_working_when_compact() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('3'), 100);
    for _ in 0..100 {
        if app.mode() != Mode::MiniGame {
            break;
        }
        app.tick(0.25, 100);
    }
    assert_eq!(app.mode(), Mode::MiniResult);

    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);
    assert!(text.contains("TIME'S UP"));
    assert!(text.contains("points"));
    assert!(text.contains("Fruit "));
    assert!(text.contains("Personal best"));
    assert!(text.contains("Badge unlocked"));
    assert!(
        text.contains("Wish fulfilled") || text.contains("more in the Journal"),
        "{text}"
    );
    assert!(text.contains("Continue"));
    assert!(text.contains("Quit"));
    assert!(
        pixel_cell_count(&canvas) > 100,
        "result keeps the night meadow behind it"
    );

    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("TIME'S UP"));
    assert!(compact.contains("points"));
    assert!(compact.contains("Continue"));
    assert!(compact.contains("Best "));
    assert!(!compact.contains("Terminal too small"));

    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini_result.is_none());
}

#[test]
fn confirm_dialog_draws_over_the_journal() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('q'), 100);
    let text = screen_text(&render(&app, 80, 24));
    assert!(text.contains("Quit Termagotchi?"));
    assert!(text.contains("POCKET JOURNAL"));
    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::Journal);
}

#[test]
fn result_card_summarizes_extra_notes_instead_of_overflowing() {
    use crate::app::{ResultView, Toast};
    use crate::game::MiniSummary;

    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.mode = Mode::MiniResult;
    app.mini_result = Some(ResultView {
        summary: MiniSummary {
            score: 86,
            completed: true,
            fruit: 14,
            stars: 9,
            golden: 2,
            rocks: 0,
            best_combo: 21,
        },
        rating: 3,
        new_best: true,
        notes: (0..5)
            .map(|index| Toast {
                icon: "★",
                title: format!("Badge unlocked {index}"),
                detail: "Test note ★☆☆".to_string(),
            })
            .collect(),
        field: MiniGame::new(),
    });

    let full = screen_text(&render(&app, 80, 24));
    assert!(full.contains("TIME'S UP"));
    assert!(full.contains("★ ★ ★"));
    assert!(full.contains("NEW BEST"));
    assert!(full.contains("+2 more in the Journal"));
    assert!(!full.contains("Terminal too small"));

    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("TIME'S UP"));
    assert!(compact.contains("+3 more in the Journal"));
    assert!(!compact.contains("Terminal too small"));

    let narrow_full = screen_text(&render(&app, 72, 20));
    assert!(narrow_full.contains("TIME'S UP"));
    assert!(narrow_full.contains("more in the Journal"));
    assert!(!narrow_full.contains("Terminal too small"));
}

#[test]
fn journal_renders_at_the_full_layout_threshold() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('j'), 100);
    for key in ['1', '2', '3', '4', '5'] {
        press(&mut app, KeyCode::Char(key), 100);
        let text = screen_text(&render(&app, 72, 20));
        assert!(text.contains("POCKET JOURNAL"), "{text}");
        assert!(text.contains("Badges"), "{text}");
        assert!(text.contains("Jump"), "{text}");
        assert!(text.contains("Close"), "{text}");
        assert!(!text.contains("Terminal too small"));
    }
}

#[test]
fn meadow_shell_is_the_default_and_blends_the_actions_into_the_frame() {
    let (_dir, store) = temp_store();
    let app = loaded_app(&store, &child_game(), 100);
    let text = screen_text(&render(&app, 80, 24));

    assert_eq!(app.frame_skin(), SkinId::Meadow);
    assert!(text.contains("TERMAGOTCHI"), "{text}");
    assert!(text.contains("✦ Mochi · Child"));
    assert!(text.contains("▗1"), "{text}");
    assert!(text.contains("Meal"));
    assert!(text.contains("Pet"));
    assert!(text.contains("Style"));
    assert!(text.contains("♥") && text.contains("★"));
}

#[test]
fn style_picker_previews_sky_and_can_be_cancelled_or_kept() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);

    press(&mut app, KeyCode::Char('t'), 100);
    let picker = screen_text(&render(&app, 80, 24));
    assert!(picker.contains("SHELL STYLE"));
    assert!(picker.contains("Berry Pop"));
    assert!(picker.contains("Sky Scout"));
    assert!(picker.contains("Frameless"));
    assert!(picker.contains("Enter Keep"));

    press(&mut app, KeyCode::Char('3'), 100);
    assert_eq!(app.frame_skin(), SkinId::Sky);
    let preview = screen_text(&render(&app, 80, 24));
    assert!(preview.contains("SHELL STYLE"));
    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.frame_skin(), SkinId::Meadow);

    press(&mut app, KeyCode::Char('t'), 100);
    press(&mut app, KeyCode::Char('3'), 100);
    press(&mut app, KeyCode::Enter, 100);
    let sky = screen_text(&render(&app, 80, 24));
    assert!(sky.contains("▗1"));
    assert!(!sky.contains("SHELL STYLE"));
    assert_eq!(App::new(store, 100, 1).frame_skin(), SkinId::Sky);
}

#[test]
fn frameless_style_restores_the_clean_action_rails() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('t'), 100);
    press(&mut app, KeyCode::Char('6'), 100);
    press(&mut app, KeyCode::Enter, 100);
    let text = screen_text(&render(&app, 80, 24));
    assert_eq!(app.frame_skin(), SkinId::Frameless);
    assert!(!text.contains("╭─1"), "{text}");
    assert!(text.contains("▲ Meal"));
    assert!(text.contains("Help"));
    assert!(text.contains("Journal"));
    assert!(pixel_cell_count(&render(&app, 80, 24)) > 1_200);
}

#[test]
fn journal_gets_shell_chrome_on_large_terminals_and_themed_pages_below_that() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('t'), 100);
    press(&mut app, KeyCode::Char('3'), 100);
    press(&mut app, KeyCode::Enter, 100);
    press(&mut app, KeyCode::Char('j'), 100);

    let medium = screen_text(&render(&app, 80, 24));
    assert!(medium.contains("POCKET JOURNAL"));
    assert!(medium.contains("Badges"));
    assert!(!medium.contains("Sky Scout"), "{medium}");

    let large = screen_text(&render(&app, 100, 28));
    assert!(large.contains("Sky Scout"), "{large}");
    assert_eq!(large.matches("POCKET JOURNAL").count(), 1, "{large}");
    assert!(!large.contains("Pocket Journal"), "{large}");
    assert!(
        large.contains("Select") && large.contains("Close"),
        "{large}"
    );
    for key in ['1', '2', '3', '4', '5'] {
        press(&mut app, KeyCode::Char(key), 100);
        let text = screen_text(&render(&app, 100, 28));
        assert_eq!(text.matches("POCKET JOURNAL").count(), 1, "{text}");
        assert!(text.contains("Close"), "{text}");
    }
}

#[test]
fn compact_terminals_stay_unframed_and_the_picker_still_fits() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("Meal"));
    assert!(compact.contains("Sleep"));
    assert!(!compact.contains("SHELL STYLE"));

    press(&mut app, KeyCode::Char('t'), 100);
    let picker = screen_text(&render(&app, 50, 13));
    assert!(picker.contains("SHELL STYLE"));
    assert!(picker.contains("Berry Pop"));
    assert!(picker.contains("Meadow Mint"));
    assert!(picker.contains("Honey Sun"));
    assert!(picker.contains("Twilight Plum"));
    assert!(picker.contains("Frameless"));
}

#[test]
fn frameless_action_numbers_use_clean_light_keycaps() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.frame_skin = SkinId::Frameless;
    let canvas = render(&app, 80, 24);
    let mut number_cells = 0;
    for x in 0..80 {
        let cell = canvas.get(x, 0).expect("top rail cell");
        if ('1'..='4').contains(&cell.ch) {
            number_cells += 1;
            assert_eq!(
                cell.bg,
                crossterm::style::Color::Rgb {
                    r: 0xFF,
                    g: 0xF7,
                    b: 0xE8
                },
                "number badge should be the light keycap"
            );
        }
    }
    assert_eq!(number_cells, 4);
}

#[test]
fn every_skin_renders_main_and_every_journal_tab_across_layout_tiers() {
    let (_dir, store) = temp_store();
    for skin in SkinId::ALL {
        for (width, height) in [(50, 13), (64, 18), (72, 20), (80, 24), (100, 28), (120, 36)] {
            let mut app = loaded_app(&store, &child_game(), 100);
            app.frame_skin = skin;
            let main = screen_text(&render(&app, width, height));
            assert!(
                !main.contains("Terminal too small"),
                "{skin:?} {width}x{height}"
            );
            assert!(main.contains("Meal"), "{skin:?} {width}x{height}");

            press(&mut app, KeyCode::Char('j'), 100);
            for key in ['1', '2', '3', '4', '5'] {
                press(&mut app, KeyCode::Char(key), 100);
                let text = screen_text(&render(&app, width, height));
                assert!(
                    !text.contains("Terminal too small"),
                    "{skin:?} {width}x{height}"
                );
                assert!(text.contains("Close"), "{skin:?} {width}x{height}\n{text}");
            }
        }
    }
}

#[test]
fn shell_panels_have_patterned_fabric_and_multicolour_pixel_stickers() {
    let (_dir, store) = temp_store();
    for skin in [
        SkinId::Berry,
        SkinId::Sky,
        SkinId::Meadow,
        SkinId::Honey,
        SkinId::Twilight,
    ] {
        let mut app = loaded_app(&store, &child_game(), 100);
        app.frame_skin = skin;
        let canvas = render(&app, 80, 24);
        let mut colors = std::collections::HashSet::new();
        for y in 3..22 {
            for x in 1..7 {
                if let Some(crossterm::style::Color::Rgb { r, g, b }) =
                    canvas.get(x, y).map(|cell| cell.bg)
                {
                    colors.insert((r, g, b));
                }
            }
        }
        assert!(
            colors.len() >= 8,
            "{skin:?} panel should contain patterned fabric and pixel-art colours, got {}",
            colors.len()
        );
        let text = screen_text(&canvas);
        assert!(text.contains("TERMAGOTCHI"), "{skin:?}");
        assert!(text.contains("Meal") && text.contains("Pet"), "{skin:?}");
    }
}

#[test]
fn pet_walks_sideways_and_bubble_follows_it() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.wander_time = 0.0;
    let first = render(&app, 80, 24);
    let start = app.walk_frame();
    app.tick(1.4, 1_400);
    let strolling = app.walk_frame();
    assert!(
        strolling.walking,
        "pet should be strolling after its first rest"
    );
    assert!(strolling.x != start.x || strolling.depth != start.depth);
    let later = render(&app, 80, 24);
    assert_ne!(
        first.cells(),
        later.cells(),
        "pet should move across the meadow"
    );
    let text = screen_text(&later);
    assert!(text.contains("Hi! I'm glad you're here!"));

    // Same save, seed and ticks replay the same stroll.
    let mut repeat = loaded_app(&store, &child_game(), 100);
    repeat.wander_time = 0.0;
    let repeat_first = render(&repeat, 80, 24);
    assert_eq!(first.cells(), repeat_first.cells());
    repeat.tick(1.4, 1_400);
    assert_eq!(repeat.walk_frame(), app.walk_frame());
    assert_eq!(render(&repeat, 80, 24).cells(), later.cells());

    // Sleeping settles into the front-facing zzz pose.
    app.game.asleep = true;
    let sleeping = render(&app, 80, 24);
    assert!(screen_text(&sleeping).contains("Zzz... sweet dreams..."));
}

fn render_walk_frame(frame: WalkFrame) -> Canvas {
    let game = child_game();
    let mut canvas = Canvas::new(80, 24);
    let mut graphics = EngineGraphics::headless(PixelMode::Quadrant);
    scene::draw_scene(
        &mut canvas,
        &mut graphics,
        1,
        21,
        &game,
        &crate::custom::ModelLibrary::default(),
        &[None; 3],
        0.0,
        0.0,
        frame,
        0.0,
        None,
        None,
        None,
        true,
        false,
    );
    canvas
}

fn outline_bbox(canvas: &Canvas) -> Option<(i32, i32, i32, i32)> {
    let outline = |color: crossterm::style::Color| {
        matches!(
            color,
            crossterm::style::Color::Rgb {
                r: 0x5B,
                g: 0x46,
                b: 0x66
            }
        )
    };
    let mut bounds: Option<(i32, i32, i32, i32)> = None;
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            let Some(cell) = canvas.get(x, y) else {
                continue;
            };
            if !outline(cell.fg) && !outline(cell.bg) {
                continue;
            }
            bounds = Some(match bounds {
                None => (x, y, x, y),
                Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
            });
        }
    }
    bounds
}

#[test]
fn foreground_pets_render_larger_and_lower_without_leaving_the_meadow() {
    let far = render_walk_frame(WalkFrame {
        x: 0.5,
        depth: 0.0,
        facing: Facing::Front,
        walking: false,
        pause_t: 0.0,
    });
    let near = render_walk_frame(WalkFrame {
        x: 0.5,
        depth: 1.0,
        facing: Facing::Front,
        walking: false,
        pause_t: 0.0,
    });
    let (fx0, fy0, fx1, fy1) = outline_bbox(&far).expect("far pet outline");
    let (nx0, ny0, nx1, ny1) = outline_bbox(&near).expect("near pet outline");
    assert!(
        nx1 - nx0 > fx1 - fx0,
        "near width {nx1}-{nx0} should exceed far width {fx1}-{fx0}"
    );
    assert!(
        ny1 - ny0 > fy1 - fy0,
        "near height {ny1}-{ny0} should exceed far height {fy1}-{fy0}"
    );
    assert!(ny1 > fy1, "near feet should sit closer to the viewer");
    assert!(
        ny0 <= fy0 + 1,
        "growing toward the viewer should not float upward"
    );

    // Even pressed against either side, the bigger foreground pose stays in
    // the meadow with the original margin intact.
    for (x, edge) in [(0.0, false), (1.0, true)] {
        let at_edge = render_walk_frame(WalkFrame {
            x,
            depth: 1.0,
            facing: Facing::Front,
            walking: false,
            pause_t: 0.0,
        });
        let (left, _, right, _) = outline_bbox(&at_edge).expect("edge pet outline");
        if edge {
            assert!(right <= 80 - 1 - 3, "right edge clipped: {right}");
        } else {
            assert!(left >= 3, "left edge clipped: {left}");
        }
    }
}

#[test]
fn fresh_action_message_takes_over_the_single_chat_bubble() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.frame_skin = SkinId::Meadow;
    let before = screen_text(&render(&app, 100, 24));
    assert!(before.contains("Hi! I'm glad you're here!"));
    press(&mut app, KeyCode::Char('1'), 100);
    let message = app.messages().back().cloned().expect("action message");
    let after = screen_text(&render(&app, 100, 24));
    assert!(after.contains(&message));
    assert!(!after.contains("Hi! I'm glad you're here!"));
}

#[test]
fn wander_clock_advances_only_while_the_pet_can_stroll() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.tick(1.3, 150);
    assert!(app.wander_time > 0.0);
    let before_sleep = app.wander_time;
    let walk_before_sleep = app.walk_frame();
    assert!(walk_before_sleep.walking);
    app.game.asleep = true;
    app.tick(0.5, 200);
    assert_eq!(app.wander_time, before_sleep);
    assert_eq!(app.walk_frame(), walk_before_sleep);
    app.game.asleep = false;
    app.game.stage = Stage::Egg;
    app.tick(0.5, 250);
    assert_eq!(app.wander_time, before_sleep);
    assert_eq!(app.walk_frame(), walk_before_sleep);
}

#[test]
fn name_screen_previews_the_selected_sprite_set() {
    let (_dir, store) = temp_store();
    let mut app = App::new(store, 100, 1);
    let classic = render(&app, 80, 24);
    app.name_set = crate::game::SpriteSet::Floaty;
    let floaty = render(&app, 80, 24);
    assert_ne!(classic.cells(), floaty.cells());
    assert!(screen_text(&floaty).contains("Model: ‹ Floaty ›"));
    assert!(screen_text(&floaty).contains("Hovers without legs"));
    // Compact layout also fits the set selector and idea line.
    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("Model: ‹ Floaty ›"));
    assert!(compact.contains("Ideas:"));
}

#[test]
fn debug_console_overlay_renders_and_fits_compact_screen() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.debug.open();
    let text = screen_text(&render(&app, 80, 24));
    assert!(text.contains("DEBUG CONSOLE"));
    assert!(text.contains("help"));
    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("DEBUG CONSOLE"));

    for ch in "help".chars() {
        app.handle_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE), 100);
    }
    app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), 100);
    let wide = screen_text(&render(&app, 120, 32));
    assert!(wide.contains("illness(ill)"));
    assert!(wide.contains("sick/asleep"));
    assert!(wide.contains("newgen"));
}

#[test]
fn star_signs_tab_previews_pins_and_starts_with_scattered_stars() {
    use crate::app::Mode;
    use crate::game::star_signs::StarSign;

    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('4'), 100);
    let scattered = render(&app, 100, 30);
    let text = screen_text(&scattered);
    assert!(text.contains("Star Signs"), "{text}");
    assert!(text.contains("TWELVE SIGNS"), "{text}");
    assert!(text.contains("No star sign selected"), "{text}");
    assert!(text.contains("Enter"), "{text}");
    assert!(text.contains("Pin sky"), "{text}");
    assert!(
        text.contains("Closet"),
        "all six tabs fit beside the title: {text}"
    );
    assert!(pixel_cell_count(&scattered) > 100);

    press(&mut app, KeyCode::Down, 100);
    let aries = render(&app, 100, 30);
    let text = screen_text(&aries);
    assert!(text.contains("Aries"), "{text}");
    assert!(text.contains("Waiting for its first star."), "{text}");
    assert!(text.contains("0 of 5 stars lit"), "{text}");
    assert!(text.contains("Enter pins it to your night sky"), "{text}");
    assert!(!text.contains("IN YOUR SKY"), "{text}");

    press(&mut app, KeyCode::Enter, 100);
    let pinned = screen_text(&render(&app, 100, 30));
    assert!(pinned.contains("IN YOUR SKY"), "{pinned}");
    assert!(
        pinned.contains("In your night sky · Enter unpins"),
        "{pinned}"
    );
    assert_eq!(app.journal.star_signs.active(), Some(StarSign::Aries));
    assert_eq!(
        crate::ui::journal_click_at(&app, 100, 30, 75, 14),
        Some(super::JournalClick::ToggleSign),
        "the sky window toggles the pinned sign"
    );

    app.journal.star_signs.award(1);
    let one = screen_text(&render(&app, 100, 30));
    assert!(one.contains("1 of 5 stars lit"), "{one}");
    assert!(one.contains("4 more stars to complete it."), "{one}");
    let aries_row = one
        .lines()
        .find(|line| line.contains("1/5"))
        .expect("progress row");
    assert!(
        aries_row.contains("Aries") && aries_row.contains('★'),
        "{aries_row}"
    );
    assert!(
        !aries_row.contains("1/★"),
        "the pinned marker must not cover progress: {aries_row}"
    );

    // Compact: one sign at a time, still pinnable and still six readable tabs.
    press(&mut app, KeyCode::Char('j'), 100);
    assert_eq!(app.mode(), Mode::Active);
    press(&mut app, KeyCode::Char('j'), 100);
    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("JOURNAL"), "{compact}");
    assert!(compact.contains("Signs"), "{compact}");
    assert!(compact.contains("Closet"), "{compact}");
    assert!(
        compact.contains("IN SKY") || compact.contains("Enter unpins"),
        "{compact}"
    );
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.journal.star_signs.active(), None);
    assert!(screen_text(&render(&app, 50, 13)).contains("Enter pins"));
    assert_eq!(
        crate::ui::journal_click_at(&app, 50, 13, 25, 7),
        Some(super::JournalClick::ToggleSign)
    );
}

#[test]
fn a_pinned_sign_replaces_the_meadow_stars_at_night_only() {
    use crate::app::Mode;
    use crate::game::star_signs::StarSign;

    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    app.game.asleep = true;
    app.night = 1.0;
    app.anim_time = 10.0;
    app.capture_mode = true;
    app.mode = Mode::Active;
    app.toasts.clear();
    app.messages.clear();
    let scattered = render(&app, 100, 30);

    for generation in 1..=3 {
        app.journal.star_signs.award(generation);
    }
    app.journal.star_signs.toggle_pin(StarSign::Aries);
    let pinned = render(&app, 100, 30);
    let differing_sky_cells = (0..30)
        .filter(|&y| (3..14).contains(&y))
        .flat_map(|y| (25..65).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let a = scattered.get(x, y).expect("cell").ch;
            let b = pinned.get(x, y).expect("cell").ch;
            a != b
        })
        .count();
    assert!(
        differing_sky_cells > 10,
        "the pinned constellation should be drawn in the open sky"
    );

    app.night = 0.0;
    let day_unpinned = {
        app.journal.star_signs.toggle_pin(StarSign::Aries);
        render(&app, 100, 30)
    };
    app.journal.star_signs.toggle_pin(StarSign::Aries);
    let day_pinned = render(&app, 100, 30);
    assert_eq!(
        day_unpinned
            .cells()
            .iter()
            .map(|c| c.ch)
            .collect::<String>(),
        day_pinned.cells().iter().map(|c| c.ch).collect::<String>(),
        "a constellation must not linger in the daytime sky"
    );
}

#[test]
fn farewell_ceremony_leads_into_the_remembering_screen() {
    use crate::app::Mode;

    let (_dir, store) = temp_store();
    let mut weak = child_game();
    weak.satiety = 0.0;
    weak.health = 0.5;
    save_pet(&store, &weak, 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    app.tick(20.0, 100);
    assert_eq!(app.mode(), Mode::Dead);
    assert!(app.star_ceremony.is_some());

    let ceremony = render(&app, 100, 28);
    let text = screen_text(&ceremony);
    assert!(text.contains("STAR SIGNS"), "{text}");
    assert!(text.contains("Mochi · Aries"), "{text}");
    assert!(text.contains("A quiet farewell in the meadow"), "{text}");
    assert!(pixel_cell_count(&ceremony) > 200);

    app.tick(1.0, 101);
    let shining = screen_text(&render(&app, 100, 28));
    assert!(shining.contains("Mochi is shining"), "{shining}");
    assert!(shining.contains("any key to skip"), "{shining}");

    app.tick(1.5, 102);
    let breaking = screen_text(&render(&app, 100, 28));
    assert!(breaking.contains("Breaking into light"), "{breaking}");

    app.tick(1.8, 103);
    let flying = screen_text(&render(&app, 100, 28));
    assert!(flying.contains("Flying to Aries"), "{flying}");

    app.tick(1.8, 104);
    let landing = screen_text(&render(&app, 100, 28));
    assert!(landing.contains("A new star in Aries"), "{landing}");

    press(&mut app, KeyCode::Char(' '), 103);
    assert!(app.star_ceremony.is_none());
    let summary = screen_text(&render(&app, 100, 28));
    assert!(summary.contains("Remembering Mochi"), "{summary}");
    assert!(summary.contains("[N] Hatch generation 2"), "{summary}");
}
