use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::*;
use crate::game::journal::Journal;
use crate::game::wardrobe::{TrinketId, TrinketSlot};
use crate::game::{DeathCause, Species, Stage};
use crate::store::{LoadOutcome, Saved, Store};
use termforge::Camera;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn temp_store() -> (TempDir, Store) {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("termagotchi-app-test-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let store = Store::new(dir.join("save.txt"));
    (TempDir(dir), store)
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn press(app: &mut App, code: KeyCode, now: u64) {
    app.handle_key(key(code), now);
}

fn press_ctrl_c(app: &mut App, now: u64) {
    app.handle_key(
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        now,
    );
}

fn type_text(app: &mut App, text: &str, now: u64) {
    for ch in text.chars() {
        press(app, KeyCode::Char(ch), now);
    }
}

fn save_pet(store: &Store, game: &Game, now: u64) -> std::io::Result<()> {
    store.save(game, &Journal::new(), now)
}

fn load(store: &Store) -> Saved {
    match store.load() {
        LoadOutcome::Loaded(saved) => saved,
        other => panic!("expected a loaded save, got {other:?}"),
    }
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

fn full_child() -> Game {
    let mut game = child_game();
    game.satiety = 100.0;
    game.happiness = 100.0;
    game.energy = 100.0;
    game.hygiene = 100.0;
    game
}

#[test]
fn first_run_asks_for_a_name_and_saves_the_new_pet() {
    let (_dir, store) = temp_store();
    let now = 1_000;
    let mut app = App::new(store.clone(), now, 7);

    assert_eq!(app.mode(), Mode::NameEntry);
    assert!(!app.has_game);
    assert_eq!(app.name_generation, 1);

    type_text(&mut app, "Mochi", now);
    press(&mut app, KeyCode::Enter, now);

    assert_eq!(app.mode(), Mode::Active);
    assert!(app.has_game);
    assert_eq!(app.game().name, "Mochi");
    assert_eq!(app.game().generation, 1);
    assert_eq!(app.game().stage, Stage::Egg);

    let saved = load(&store);
    assert_eq!(saved.saved_at, now);
    assert_eq!(&saved.game, app.game());
}

#[test]
fn name_entry_defaults_and_filters_input() {
    let (_dir, store) = temp_store();
    let mut app = App::new(store.clone(), 10, 1);
    assert_eq!(app.name_input, app.name_suggestions[0]);
    assert!(app.name_input_auto);
    type_text(&mut app, "Ab!c", 10);
    assert_eq!(
        app.name_input, "Abc",
        "typing replaces the default suggestion"
    );
    assert!(!app.name_input_auto);
    press(&mut app, KeyCode::Backspace, 10);
    assert_eq!(app.name_input, "Ab");
    press(&mut app, KeyCode::Enter, 10);
    assert_eq!(app.game().name, "Ab");

    let (_dir3, store3) = temp_store();
    let mut cleared = App::new(store3, 10, 1);
    press(&mut cleared, KeyCode::Backspace, 10);
    assert!(cleared.name_input.is_empty());
    press(&mut cleared, KeyCode::Enter, 10);
    assert_eq!(cleared.game().name, cleared.name_suggestions[0]);

    let (_dir2, store2) = temp_store();
    let mut default_app = App::new(store2.clone(), 10, 1);
    let generated = default_app.name_suggestions[0].clone();
    type_text(&mut default_app, "   ", 10);
    press(&mut default_app, KeyCode::Enter, 10);
    assert_eq!(default_app.game().name, generated);
}

#[test]
fn name_entry_limits_length() {
    let (_dir, store) = temp_store();
    let mut app = App::new(store, 10, 1);
    type_text(&mut app, "abcdefghijklmnop", 10);
    assert_eq!(app.name_input, "abcdefghijkl");
    assert_eq!(app.name_input.chars().count(), 12);
}

#[test]
fn loading_applies_time_away_and_resaves_the_clock() {
    let (_dir, store) = temp_store();
    save_pet(&store, &Game::new("Mochi", 2, 5), 100).expect("save");

    let now = 100 + 3_600;
    let app = App::new(store.clone(), now, 99);

    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().name, "Mochi");
    assert_eq!(app.game().generation, 2);
    assert_eq!(app.game().stage, Stage::Teen);
    assert!((app.game().age - 3_600.0).abs() < 0.01);
    assert!(app.game().alive);
    assert!(app.messages().iter().any(|m| m.contains("Welcome back")));

    let saved = load(&store);
    assert_eq!(saved.saved_at, now);
    assert_eq!(saved.game.name, app.game().name);
    assert_eq!(saved.game.stage, app.game().stage);
    assert!((saved.game.age - app.game().age).abs() < 0.01);
    assert!(saved.game.alive);
}

#[test]
fn loading_a_dead_pet_opens_the_legacy_screen() {
    let (_dir, store) = temp_store();
    let mut old = Game::new("Mochi", 1, 5);
    old.stage = Stage::Elder;
    old.species = Species::Spark;
    old.age = 200_000.0;
    old.alive = false;
    old.death = Some(DeathCause::OldAge);
    save_pet(&store, &old, 100).expect("save");

    let mut app = App::new(store.clone(), 100, 1);
    assert_eq!(app.mode(), Mode::Dead);

    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 2);
    type_text(&mut app, "Pip", 100);
    press(&mut app, KeyCode::Enter, 100);

    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().name, "Pip");
    assert_eq!(app.game().generation, 2);
    assert_eq!(app.game().stage, Stage::Egg);
    assert_eq!(load(&store).game.name, "Pip");
}

#[test]
fn corrupt_save_can_restore_the_backup() {
    let (_dir, store) = temp_store();
    save_pet(&store, &Game::new("First", 1, 1), 10).expect("save");
    save_pet(&store, &Game::new("Second", 2, 2), 20).expect("save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    let now = 25;
    let mut app = App::new(store.clone(), now, 1);
    assert_eq!(app.mode(), Mode::Recover);
    assert!(!app.has_game);
    assert!(app.recovery_message.contains("missing header"));
    assert_eq!(
        app.recovery_backup
            .as_ref()
            .map(|saved| saved.game.name.as_str()),
        Some("First")
    );

    press(&mut app, KeyCode::Char('b'), now);
    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().name, "First");
    assert!(app.has_game);
    assert_eq!(
        app.messages().front().map(String::as_str),
        Some("Backup restored.")
    );
    assert!(app.messages().iter().any(|m| m.contains("Welcome back")));

    let saved = load(&store);
    assert_eq!(saved.game.name, "First");
    assert_eq!(saved.saved_at, now);
}

#[test]
fn corrupt_save_can_start_a_new_generation() {
    let (_dir, store) = temp_store();
    save_pet(&store, &Game::new("First", 4, 1), 10).expect("save");
    save_pet(&store, &Game::new("Second", 5, 2), 20).expect("save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    let mut app = App::new(store.clone(), 30, 1);
    assert_eq!(app.mode(), Mode::Recover);
    press(&mut app, KeyCode::Char('n'), 30);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 5);
    assert!(!app.has_game);

    type_text(&mut app, "New", 30);
    press(&mut app, KeyCode::Enter, 30);
    assert_eq!(app.game().name, "New");
    assert_eq!(app.game().generation, 5);
    assert_eq!(load(&store).game.name, "New");
}

#[test]
fn corruption_without_backup_offers_only_a_new_pet_or_quit() {
    let (_dir, store) = temp_store();
    fs::write(store.path(), "garbage").expect("corrupt main");

    let mut app = App::new(store.clone(), 30, 1);
    assert_eq!(app.mode(), Mode::Recover);
    assert!(app.recovery_backup.is_none());
    press(&mut app, KeyCode::Char('b'), 30);
    assert_eq!(app.mode(), Mode::Recover);

    press(&mut app, KeyCode::Char('n'), 30);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 1);
    assert_eq!(fs::read_to_string(store.path()).unwrap(), "garbage");

    let mut quitting = App::new(store.clone(), 30, 1);
    press(&mut quitting, KeyCode::Char('q'), 30);
    assert!(quitting.should_quit);
    assert_eq!(fs::read_to_string(store.path()).unwrap(), "garbage");
}

#[test]
fn active_keys_drive_actions_screens_and_quit() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let now = 100;
    let mut app = App::new(store.clone(), now, 1);
    assert_eq!(app.mode(), Mode::Active);

    press(&mut app, KeyCode::Char('1'), now);
    assert!((app.game().satiety - 88.0).abs() < 0.001);
    assert!((load(&store).game.satiety - 88.0).abs() < 0.001);

    press(&mut app, KeyCode::Char('3'), now);
    assert_eq!(app.mode(), Mode::MiniGame);
    assert!(app.mini().is_some());
    press(&mut app, KeyCode::Esc, now);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini().is_none());
    assert!((app.game().energy - 86.0).abs() < 0.001);

    press(&mut app, KeyCode::Char('h'), now);
    assert_eq!(app.mode(), Mode::Help);
    press(&mut app, KeyCode::Esc, now);
    assert_eq!(app.mode(), Mode::Active);

    press(&mut app, KeyCode::Char('q'), now);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    press(&mut app, KeyCode::Char('n'), now);
    assert_eq!(app.mode(), Mode::Active);
    assert!(!app.should_quit);

    press(&mut app, KeyCode::Char('s'), now);
    assert_eq!(
        app.messages().back().map(String::as_str),
        Some("Game saved.")
    );

    press_ctrl_c(&mut app, now);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    press(&mut app, KeyCode::Char('y'), now);
    assert!(app.should_quit);
    assert!(app.exit_warning().is_none());
}

#[test]
fn finishing_the_mini_game_pays_out_and_saves() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    assert_eq!(app.mode(), Mode::MiniGame);

    for _ in 0..100 {
        if app.mode() != Mode::MiniGame {
            break;
        }
        app.tick(0.25, 100);
    }

    assert_eq!(app.mode(), Mode::MiniResult);
    assert!(app.mini().is_none());
    assert!(app.mini_result.is_some());
    assert!(app.messages().iter().any(|m| m.contains("loved the game")));
    assert!((app.game().energy - 78.0).abs() < 0.001);
    assert!((app.game().satiety - 55.0).abs() < 0.001);
    assert_eq!(app.game().age, 1_800.0);
    let saved = load(&store);
    assert_eq!(&saved.game, app.game());
    assert_eq!(saved.journal.stats.games_finished, 1);
    assert!(saved.journal.unlocked_badges() > 0);

    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini_result.is_none());
}

#[test]
fn time_away_closes_modals_and_aborts_a_mini_game() {
    let (_dir, store) = temp_store();
    save_pet(&store, &full_child(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    app.tick(0.5, 100);
    assert_eq!(app.mode(), Mode::MiniGame);

    app.tick_away(3_600.0, 3_700);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini().is_none());
    assert!(
        app.messages()
            .iter()
            .any(|m| m.contains("stopped the game"))
    );
    assert!(app.messages().iter().any(|m| m.contains("Welcome back")));
    assert_eq!(app.game().stage, Stage::Teen);
    assert!((app.game().age - 5_400.0).abs() < 0.01);
    assert_eq!(load(&store).saved_at, 3_700);
}

#[test]
fn help_does_not_pause_the_pet_and_death_still_takes_over() {
    let (_dir, store) = temp_store();
    let mut game = full_child();
    game.satiety = 0.0;
    game.health = 0.5;
    save_pet(&store, &game, 100).expect("save");

    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('h'), 100);
    assert_eq!(app.mode(), Mode::Help);
    app.tick(20.0, 100);
    assert_eq!(app.mode(), Mode::Dead);
    assert!(!app.game().alive);
    let saved = load(&store);
    assert!(!saved.game.alive);
    assert_eq!(saved.game.death, Some(DeathCause::Neglect));

    // The first key skips the star ceremony, the next starts a new generation.
    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::Dead);
    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 2);
}

#[test]
fn autosave_runs_after_thirty_seconds() {
    let (_dir, store) = temp_store();
    save_pet(&store, &full_child(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);

    app.tick(AUTOSAVE_SECS, 200);
    assert_eq!(load(&store).saved_at, 200);
}

#[test]
fn quitting_from_the_first_name_screen_never_writes_a_placeholder() {
    let (_dir, store) = temp_store();
    let mut app = App::new(store.clone(), 10, 1);
    press_ctrl_c(&mut app, 10);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    press(&mut app, KeyCode::Char('n'), 10);
    assert_eq!(app.mode(), Mode::NameEntry);

    press_ctrl_c(&mut app, 10);
    press(&mut app, KeyCode::Char('y'), 10);
    assert!(app.should_quit);
    assert!(matches!(store.load(), LoadOutcome::Missing));
}
#[test]
fn holding_a_direction_moves_the_mini_basket_until_release() {
    use crossterm::event::{KeyEventKind, KeyEventState};

    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    assert_eq!(app.mode(), Mode::MiniGame);
    let start = app.mini().expect("mini").player;

    app.handle_key(key(KeyCode::Left), 100);
    for _ in 0..8 {
        app.tick(0.05, 100);
    }
    let moved = app.mini().expect("mini").player;
    assert!(moved < start, "holding left should move continuously");

    app.handle_key(
        KeyEvent {
            code: KeyCode::Left,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Release,
            state: KeyEventState::NONE,
        },
        100,
    );
    for _ in 0..8 {
        app.tick(0.05, 100);
    }
    assert_eq!(app.mini().expect("mini").player, moved);
}
#[test]
fn stale_repeat_after_release_does_not_move_the_mini_basket() {
    use crossterm::event::{KeyEventKind, KeyEventState};

    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    let start = app.mini().expect("mini").player;
    app.handle_key(key(KeyCode::Right), 100);
    app.handle_key(
        KeyEvent {
            code: KeyCode::Right,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Release,
            state: KeyEventState::NONE,
        },
        100,
    );
    let moved = app.mini().expect("mini").player;
    app.handle_key(
        KeyEvent {
            code: KeyCode::Right,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Repeat,
            state: KeyEventState::NONE,
        },
        100,
    );
    for _ in 0..10 {
        app.tick(0.05, 100);
    }
    assert_eq!(app.mini().expect("mini").player, moved);
    assert!(moved > start);
}

fn mini_hold_position(ticks: &[f64]) -> usize {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    app.handle_key(key(KeyCode::Right), 100);
    for &dt in ticks {
        app.tick(dt, 100);
    }
    app.mini().expect("mini").player
}

#[test]
fn tapping_a_direction_moves_exactly_one_column() {
    use crossterm::event::{KeyEventKind, KeyEventState};

    for tap_secs in [0.05_f64, 0.12, 0.20] {
        let (_dir, store) = temp_store();
        save_pet(&store, &child_game(), 100).expect("save");
        let mut app = App::new(store.clone(), 100, 1);
        press(&mut app, KeyCode::Char('3'), 100);
        let start = app.mini().expect("mini").player;
        app.handle_key(key(KeyCode::Right), 100);
        for _ in 0..(tap_secs / 0.01).round() as usize {
            app.tick(0.01, 100);
        }
        app.handle_key(
            KeyEvent {
                code: KeyCode::Right,
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Release,
                state: KeyEventState::NONE,
            },
            100,
        );
        for _ in 0..20 {
            app.tick(0.01, 100);
        }
        assert_eq!(app.mini().expect("mini").player, start + 1);
    }
}

#[test]
fn equal_mini_holds_move_the_same_distance_regardless_of_tick_size() {
    let start = mini_hold_position(&[]);
    // `start` includes the press step; holding 0.42s repeats after 0.25s.
    let expected = start + 3;
    let fine = vec![0.01; 42];
    let coarse = vec![0.06; 7];
    let mixed = [
        0.02, 0.015, 0.005, 0.04, 0.03, 0.01, 0.05, 0.01, 0.02, 0.04, 0.07, 0.03, 0.05, 0.03,
    ];
    assert_eq!(mini_hold_position(&fine), expected);
    assert_eq!(mini_hold_position(&coarse), expected);
    assert_eq!(mini_hold_position(&mixed), expected);
}

#[test]
fn reversing_direction_resets_mini_hold_cadence() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    let start = app.mini().expect("mini").player;
    app.handle_key(key(KeyCode::Left), 100);
    app.tick(0.05, 100);
    app.handle_key(key(KeyCode::Right), 100);
    app.tick(0.05, 100);
    assert_eq!(app.mini().expect("mini").player, start);
}
#[test]
fn legacy_terminals_tap_and_repeat_without_coasting() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    app.set_reliable_release(false);
    press(&mut app, KeyCode::Char('3'), 100);
    let start = app.mini().expect("mini").player;
    // A fresh press moves exactly one column on a terminal without key-up.
    app.handle_key(key(KeyCode::Left), 100);
    assert_eq!(app.mini().expect("mini").player, start - 1);
    for _ in 0..8 {
        app.tick(0.05, 100);
    }
    assert_eq!(app.mini().expect("mini").player, start - 1);
    // A second tap of the same key works after the step cooldown.
    app.handle_key(key(KeyCode::Left), 100);
    assert_eq!(app.mini().expect("mini").player, start - 2);
    // Auto-repeat presses keep moving the basket while they arrive.
    for _ in 0..12 {
        app.tick(0.03, 100);
        app.handle_key(key(KeyCode::Left), 100);
    }
    let moved = app.mini().expect("mini").player;
    assert!(moved < start - 2, "holding should keep moving");
    // Once repeat events stop, no grace timer keeps the basket moving.
    for _ in 0..10 {
        app.tick(0.05, 100);
    }
    assert_eq!(app.mini().expect("mini").player, moved);
}

#[test]
fn legacy_repeat_bursts_do_not_queue_moves() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    app.set_reliable_release(false);
    press(&mut app, KeyCode::Char('3'), 100);
    let start = app.mini().expect("mini").player;
    app.handle_key(key(KeyCode::Right), 100);
    for _ in 0..5 {
        app.handle_key(key(KeyCode::Right), 100);
    }
    assert_eq!(app.mini().expect("mini").player, start + 1);
    for _ in 0..10 {
        app.tick(0.03, 100);
    }
    assert_eq!(app.mini().expect("mini").player, start + 1);
}
fn mouse(kind: crossterm::event::MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

fn click_action_slot(app: &mut App, slot: usize, width: u16, height: u16, now: u64) {
    let skin = app.frame_skin;
    let (column, row) = (0..height)
        .flat_map(|row| (0..width).map(move |column| (column, row)))
        .find(|&(column, row)| crate::ui::action_at(skin, width, height, column, row) == Some(slot))
        .expect("visible action button");
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
        ),
        width,
        height,
        now,
    );
}

#[test]
fn studio_opens_from_hearth_and_mouse_drag_orbits_the_camera() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('v'), 100);
    assert_eq!(app.mode(), Mode::Studio);

    let start_yaw = app.studio.camera.yaw;
    let start_distance = app.studio.camera.distance;
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            10,
            10,
        ),
        80,
        24,
        100,
    );
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Drag(MouseButton::Left),
            40,
            16,
        ),
        80,
        24,
        100,
    );
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Up(MouseButton::Left),
            40,
            16,
        ),
        80,
        24,
        100,
    );
    assert!(app.studio.camera.yaw < start_yaw);
    app.handle_mouse(
        mouse(crossterm::event::MouseEventKind::ScrollUp, 40, 16),
        80,
        24,
        100,
    );
    assert!(app.studio.camera.distance < start_distance);

    press(&mut app, KeyCode::Char('r'), 100);
    assert!((app.studio.camera.yaw - Camera::default().yaw).abs() < 1e-6);
    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.mode(), Mode::Active);
}

#[test]
fn clicking_hearth_action_bars_applies_care_actions() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    let before = app.game().satiety;
    click_action_slot(&mut app, 0, 80, 24, 100);
    assert!(app.game().satiety > before);
    let before_bond = app.game().bond;
    click_action_slot(&mut app, 7, 80, 24, 100);
    assert!(app.game().bond > before_bond);
}

#[test]
fn successful_care_unlocks_a_badge_once_queues_a_toast_and_saves_it() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);

    press(&mut app, KeyCode::Char('1'), 100);
    assert_eq!(app.journal.stats.meals, 1);
    assert!(app.journal.has_stamp("meals", 0));
    assert!(
        app.toasts
            .iter()
            .any(|toast| toast.title == "Badge unlocked" && toast.detail.contains("Good Appetite"))
    );
    let saved = load(&store);
    assert_eq!(saved.journal.stats.meals, 1);
    assert!(saved.journal.has_stamp("meals", 0));

    let toasts_before = app.toasts.len();
    press(&mut app, KeyCode::Char('1'), 100);
    assert_eq!(app.journal.stats.meals, 2);
    assert_eq!(app.journal.earned_tiers("meals"), 1);
    assert_eq!(app.toasts.len(), toasts_before, "no duplicate unlock toast");
}

#[test]
fn blocked_care_does_not_count_as_progress() {
    let (_dir, store) = temp_store();
    let mut full = child_game();
    full.satiety = 100.0;
    save_pet(&store, &full, 100).expect("save");
    let mut app = App::new(store, 100, 1);

    press(&mut app, KeyCode::Char('1'), 100);
    assert_eq!(app.journal.stats.meals, 0);
    assert!(app.journal.unlocked.is_empty());
    assert!(app.toasts.is_empty());
    assert!(
        app.messages()
            .back()
            .is_some_and(|m| m.contains("too full"))
    );
}

#[test]
fn toasts_expire_and_queue_the_next_unlock() {
    let (_dir, store) = temp_store();
    let mut game = child_game();
    game.satiety = 0.5;
    save_pet(&store, &game, 100).expect("save");
    let mut app = App::new(store, 100, 1);

    for _ in 0..3 {
        press(&mut app, KeyCode::Char('1'), 100);
    }
    assert_eq!(app.journal.stats.wishes_done, 1);
    assert!(
        app.toasts
            .iter()
            .any(|toast| toast.title == "Wish fulfilled" && toast.detail.contains("Share 3 meals"))
    );
    assert!(app.toasts.len() >= 2);
    let first = app.toasts.front().cloned().expect("toast");

    app.tick(TOAST_SECS + 0.01, 200);
    assert_ne!(app.toasts.front(), Some(&first));
    while !app.toasts.is_empty() {
        app.tick(TOAST_SECS + 0.01, 200);
        if !app.game.alive {
            break;
        }
    }
    assert!(app.toasts.is_empty());
}

#[test]
fn journal_navigation_and_confirm_overlay_work() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store, 100, 1);

    press(&mut app, KeyCode::Char('j'), 100);
    assert_eq!(app.mode(), Mode::Journal);
    assert_eq!(app.journal_view.tab, JournalTab::Badges);
    press(&mut app, KeyCode::Down, 100);
    assert_eq!(app.journal_view.badge, 1);
    press(&mut app, KeyCode::Up, 100);
    assert_eq!(app.journal_view.badge, 0);
    press(&mut app, KeyCode::Up, 100);
    assert_eq!(app.journal_view.badge, BADGES.len() - 1, "selection wraps");
    press(&mut app, KeyCode::Right, 100);
    assert_eq!(app.journal_view.tab, JournalTab::Guide);
    press(&mut app, KeyCode::Down, 100);
    assert_eq!(app.journal_view.guide, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Album);
    press(&mut app, KeyCode::Down, 100);
    assert_eq!(app.journal_view.album, 0, "empty album cannot scroll");
    press(&mut app, KeyCode::Char('5'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Wishes);
    press(&mut app, KeyCode::Down, 100);
    assert_eq!(app.journal_view.wish, 1);
    press(&mut app, KeyCode::Char('6'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Closet);
    press(&mut app, KeyCode::Down, 100);
    assert_eq!(
        app.journal_view.trinket,
        TrinketId::BubbleCrown.catalog_index(),
        "Closet navigation follows visible top-to-bottom rows"
    );
    press(&mut app, KeyCode::Up, 100);
    assert_eq!(app.journal_view.trinket, TrinketId::StarCap.catalog_index());
    press(&mut app, KeyCode::Right, 100);
    assert_eq!(app.journal_view.tab, JournalTab::Badges, "tabs wrap");

    press(&mut app, KeyCode::Char('q'), 100);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    assert_eq!(app.confirm_return, Mode::Journal);
    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.mode(), Mode::Journal);
    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.mode(), Mode::Active);
}

#[test]
fn journal_wasd_navigation_works() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store, 100, 1);

    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('s'), 100);
    assert_eq!(app.journal_view.badge, 1);
    press(&mut app, KeyCode::Char('w'), 100);
    assert_eq!(app.journal_view.badge, 0);
    press(&mut app, KeyCode::Char('d'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Guide);
    press(&mut app, KeyCode::Char('s'), 100);
    assert_eq!(app.journal_view.guide, 1);
    press(&mut app, KeyCode::Char('w'), 100);
    assert_eq!(app.journal_view.guide, 0);
    press(&mut app, KeyCode::Char('a'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Badges);
    press(&mut app, KeyCode::Char('D'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Guide);
    press(&mut app, KeyCode::Char('A'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Badges);
}

#[test]
fn journal_keeps_the_pet_simulating_and_death_still_takes_over() {
    let (_dir, store) = temp_store();
    save_pet(&store, &full_child(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('j'), 100);
    app.tick(30.0, 100);
    assert_eq!(app.mode(), Mode::Journal);
    assert!(app.game().age > 1_800.0);

    let (_dir2, store2) = temp_store();
    let mut weak = full_child();
    weak.satiety = 0.0;
    weak.health = 0.5;
    save_pet(&store2, &weak, 100).expect("save");
    let mut dying = App::new(store2.clone(), 100, 1);
    press(&mut dying, KeyCode::Char('j'), 100);
    dying.tick(20.0, 100);
    assert_eq!(dying.mode(), Mode::Dead);
    let saved = load(&store2);
    assert_eq!(saved.game.death, Some(DeathCause::Neglect));
    assert_eq!(saved.journal.keepsakes.len(), 1);
    assert_eq!(saved.journal.keepsakes[0].name, "Mochi");
}

#[test]
fn death_adds_a_keepsake_and_the_journal_survives_a_new_generation() {
    let (_dir, store) = temp_store();
    let mut weak = child_game();
    weak.satiety = 0.0;
    weak.health = 0.5;
    save_pet(&store, &weak, 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('4'), 100);
    assert_eq!(app.journal.stats.cleans, 1);

    app.tick(20.0, 100);
    assert_eq!(app.mode(), Mode::Dead);
    assert_eq!(app.journal.keepsakes.len(), 1);
    assert_eq!(app.journal.keepsakes[0].generation, 1);
    assert_eq!(app.journal.keepsakes[0].stage, Stage::Child);
    assert_eq!(app.journal.keepsakes[0].death, DeathCause::Neglect);

    assert!(
        app.star_ceremony.is_some(),
        "a new star ceremony follows death"
    );
    assert_eq!(app.journal.star_signs.stars_for(StarSign::Aries), 1);
    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(
        app.mode(),
        Mode::Dead,
        "the first key only skips the ceremony"
    );
    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::NameEntry);
    type_text(&mut app, "Pebble", 100);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().generation, 2);
    assert_eq!(app.game().name, "Pebble");
    assert_eq!(app.journal.stats.cleans, 1);
    assert_eq!(app.journal.keepsakes.len(), 1);
    assert!(app.journal.has_stamp("generations", 0));
    assert!(
        app.toasts
            .iter()
            .any(|toast| toast.detail.contains("Family Tree"))
    );
    let saved = load(&store);
    assert_eq!(saved.game.generation, 2);
    assert_eq!(saved.journal, app.journal);
}

#[test]
fn finished_games_show_a_result_card_with_unlock_notes_and_best_score() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    assert_eq!(app.mode(), Mode::MiniGame);
    let summary = MiniSummary {
        score: 58,
        completed: true,
        fruit: 11,
        stars: 6,
        golden: 1,
        rocks: 0,
        best_combo: 11,
    };
    app.finish_mini(summary, 100);

    assert_eq!(app.mode(), Mode::MiniResult);
    let result = app.mini_result.as_ref().expect("result card");
    assert_eq!(result.rating, 2);
    assert!(result.new_best);
    assert!(
        result
            .notes
            .iter()
            .any(|note| note.title == "Badge unlocked" && note.detail.contains("High Scorer"))
    );
    assert_eq!(saved_best(&store), 58);
    assert_eq!(app.journal.stats.best_score, 58);
    assert_eq!(app.journal.stats.clean_games, 1);

    press(&mut app, KeyCode::Char('q'), 100);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::MiniResult);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini_result.is_none());

    press(&mut app, KeyCode::Char('3'), 100);
    app.finish_mini(
        MiniSummary {
            score: 20,
            completed: true,
            fruit: 3,
            stars: 1,
            golden: 0,
            rocks: 0,
            best_combo: 4,
        },
        200,
    );
    assert!(!app.mini_result.as_ref().expect("result").new_best);
    assert_eq!(saved_best(&store), 58);
}

fn saved_best(store: &Store) -> u32 {
    load(store).journal.stats.best_score
}

#[test]
fn time_away_closes_the_journal_and_the_result_card() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('j'), 100);
    app.tick_away(3_600.0, 3_700);
    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().stage, Stage::Teen);

    let (_dir2, store2) = temp_store();
    save_pet(&store2, &full_child(), 100).expect("save");
    let mut app = App::new(store2, 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    app.finish_mini(
        MiniSummary {
            score: 20,
            completed: true,
            fruit: 2,
            stars: 2,
            golden: 0,
            rocks: 1,
            best_combo: 2,
        },
        100,
    );
    assert_eq!(app.mode(), Mode::MiniResult);
    app.tick_away(60.0, 160);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini_result.is_none());
}

#[test]
fn starting_a_new_pet_from_backup_recovery_keeps_the_journal() {
    let (_dir, store) = temp_store();
    let game = child_game();
    let mut journal = Journal::new();
    for _ in 0..3 {
        journal.record_care(Action::Clean);
    }
    journal.refresh();
    store.save(&game, &journal, 10).expect("save with journal");
    save_pet(&store, &Game::new("Next", 2, 2), 20).expect("second save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    let mut app = App::new(store.clone(), 30, 1);
    assert_eq!(app.mode(), Mode::Recover);
    press(&mut app, KeyCode::Char('n'), 30);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 2);
    type_text(&mut app, "Pip", 30);
    press(&mut app, KeyCode::Enter, 30);
    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.journal.stats.cleans, 3);
    assert!(app.journal.has_stamp("cleans", 0));
    let saved = load(&store);
    assert_eq!(saved.journal.stats.cleans, 3);
    assert_eq!(saved.game.generation, 2);
}

#[test]
fn loading_a_saved_journal_keeps_progress_without_spamming_toasts() {
    let (_dir, store) = temp_store();
    let mut journal = Journal::new();
    journal.record_care(Action::Meal);
    journal.record_care(Action::Treat);
    journal.record_play(&MiniSummary {
        score: 50,
        completed: true,
        fruit: 10,
        stars: 5,
        golden: 1,
        rocks: 1,
        best_combo: 9,
    });
    journal.reach_generation(3);
    journal.xp = 140;
    journal.refresh();
    let game = child_game();
    store.save(&game, &journal, 100).expect("save");

    let app = App::new(store, 100, 1);
    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.journal, journal);
    assert!(app.toasts.is_empty());
    assert!(app.messages().is_empty());
    assert_eq!(app.journal.stats.generations, 3);
    assert_eq!(app.journal.best_score(), 50);
}

#[test]
fn next_generation_keeps_the_journal() {
    let (_dir, store) = temp_store();
    let mut journal = Journal::new();
    journal.record_care(Action::Clean);
    journal.refresh();
    store
        .save(&child_game(), &journal, 100)
        .expect("save with journal");
    let mut app = App::new(store.clone(), 100, 1);
    app.game.age = 1_800.0;
    app.game.alive = false;
    app.game.death = Some(DeathCause::OldAge);
    app.mode = Mode::Dead;
    press(&mut app, KeyCode::Char('n'), 100);
    type_text(&mut app, "Clover", 100);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.journal.stats.cleans, 1);
    assert!(app.journal.has_stamp("cleans", 0));
    assert!(load(&store).journal.has_stamp("cleans", 0));
}

#[test]
fn style_picker_previews_cancels_commits_and_survives_reload() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    assert_eq!(app.frame_skin, SkinId::Meadow);

    press(&mut app, KeyCode::Char('t'), 100);
    assert!(app.style_picker_open());
    press(&mut app, KeyCode::Char('3'), 100);
    assert_eq!(app.frame_skin, SkinId::Sky);
    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.frame_skin, SkinId::Meadow);
    assert!(!app.style_picker_open());

    press(&mut app, KeyCode::Char('t'), 100);
    press(&mut app, KeyCode::Char('3'), 100);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.frame_skin, SkinId::Sky);
    assert!(!app.style_picker_open());
    assert_eq!(load(&store).game.name, "Mochi");

    let restored = App::new(store, 100, 1);
    assert_eq!(restored.frame_skin, SkinId::Sky);
}

#[test]
fn clicking_a_style_row_selects_and_commits_it() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('t'), 100);
    let (column, row) = (0..24)
        .flat_map(|row| (0..80).map(move |column| (column, row)))
        .find(|&(column, row)| {
            crate::ui::style_picker_skin_at(80, 24, column, row) == Some(SkinId::Frameless)
        })
        .expect("frameless row");
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
        ),
        80,
        24,
        100,
    );
    assert_eq!(app.frame_skin, SkinId::Frameless);
    assert!(!app.style_picker_open());
    assert_eq!(App::new(store, 100, 1).frame_skin, SkinId::Frameless);
}

#[test]
fn name_entry_cycles_generated_names_and_chooses_sprite_set() {
    let (_dir, store) = temp_store();
    let mut app = App::new(store.clone(), 500, 3);
    assert!(!app.name_suggestions.is_empty());
    let first = app.name_suggestions[0].clone();
    press(&mut app, KeyCode::Tab, 500);
    let second = app.name_input.clone();
    assert!(!second.is_empty());
    assert_ne!(second, first);
    press(&mut app, KeyCode::Left, 500);
    assert_eq!(app.name_set, crate::game::SpriteSet::Sprout);
    press(&mut app, KeyCode::Right, 500);
    assert_eq!(app.name_set, crate::game::SpriteSet::Classic);
    press(&mut app, KeyCode::Right, 500);
    assert_eq!(app.name_set, crate::game::SpriteSet::Floaty);
    press(&mut app, KeyCode::Enter, 500);
    assert_eq!(app.game().sprite_set(), crate::game::SpriteSet::Floaty);
    let saved = load(&store);
    assert_eq!(saved.game.sprite_set(), crate::game::SpriteSet::Floaty);
}

#[test]
fn name_entry_discovers_custom_models_and_saves_the_selection() {
    let (dir, store) = temp_store();
    fs::create_dir_all(dir.0.join("models")).expect("create models");
    fs::write(
        dir.0.join("models").join("Sample.tmesh"),
        crate::custom::sample_model_text("app"),
    )
    .expect("write model");

    let mut app = App::new(store.clone(), 500, 3);
    press(&mut app, KeyCode::Left, 500);
    assert!(app.name_custom.as_deref() == Some("Sample.tmesh"));
    assert!(app.name_model_label().contains("Sample (custom)"));
    assert!(app.name_custom_model().is_some());

    press(&mut app, KeyCode::Enter, 500);
    assert_eq!(app.game().custom_model(), Some("Sample.tmesh"));
    assert_eq!(app.game().sprite_set(), crate::game::SpriteSet::Classic);
    let saved = load(&store);
    assert_eq!(saved.game.custom_model(), Some("Sample.tmesh"));

    let resumed = App::new(store, 500, 3);
    assert_eq!(resumed.game().custom_model(), Some("Sample.tmesh"));
    assert!(resumed.models.find("Sample.tmesh").is_some());
}

#[test]
fn missing_custom_model_falls_back_to_the_saved_builtin_set() {
    let (dir, store) = temp_store();
    fs::create_dir_all(dir.0.join("models")).expect("create models");
    let path = dir.0.join("models").join("Gone.tmesh");
    fs::write(&path, crate::custom::sample_model_text("gone")).expect("write model");

    let mut app = App::new(store.clone(), 500, 3);
    press(&mut app, KeyCode::Left, 500);
    app.name_set = crate::game::SpriteSet::Ember;
    press(&mut app, KeyCode::Enter, 500);
    assert_eq!(app.game().sprite_set(), crate::game::SpriteSet::Ember);
    assert_eq!(app.game().custom_model(), Some("Gone.tmesh"));

    fs::remove_file(path).expect("remove model");
    let resumed = App::new(store, 500, 3);
    assert_eq!(resumed.game().custom_model(), None);
    assert_eq!(resumed.game().sprite_set(), crate::game::SpriteSet::Ember);
    assert!(
        resumed
            .messages()
            .back()
            .is_some_and(|message| message.contains("Gone.tmesh is unavailable"))
    );
}

#[test]
fn debug_console_switches_model_stage_and_stats() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::F(2), 100);
    assert!(app.debug.is_open());

    type_text(&mut app, "model floaty", 100);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.game().sprite_set(), crate::game::SpriteSet::Floaty);

    type_text(&mut app, "stage adult", 100);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.game().stage, Stage::Adult);
    type_text(&mut app, "species spark", 100);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.game().species, Species::Spark);

    type_text(&mut app, "satiety 33", 100);
    press(&mut app, KeyCode::Enter, 100);
    assert!((app.game().satiety - 33.0).abs() < 1e-6);
    type_text(&mut app, "fill", 100);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.game().satiety, 100.0);

    // Simulation pauses while the console is open.
    let age = app.game().age;
    app.tick(2.0, 200);
    assert_eq!(app.game().age, age);

    press(&mut app, KeyCode::F(2), 200);
    assert!(!app.debug.is_open());
    app.tick(2.0, 300);
    assert!(app.game().age > age);
}

#[test]
fn debug_console_newgen_opens_name_picking_for_the_next_generation() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::F(2), 100);

    type_text(&mut app, "newgen", 100);
    press(&mut app, KeyCode::Enter, 100);

    assert!(!app.debug.is_open());
    assert_eq!(
        app.mode(),
        Mode::Dead,
        "newgen must pass the companion away first"
    );
    assert!(!app.game().alive);
    assert_eq!(app.game().death, Some(DeathCause::OldAge));
    assert!(app.star_ceremony.is_some(), "the star ceremony plays");
    assert_eq!(app.journal.keepsakes.len(), 1);
    assert_eq!(app.journal.keepsakes[0].generation, 1);
    assert_eq!(app.journal.keepsakes[0].death, DeathCause::OldAge);
    assert_eq!(app.journal.star_signs.stars_for(StarSign::Aries), 1);
    let farewell = load(&store);
    assert!(!farewell.game.alive);
    assert_eq!(farewell.journal.keepsakes.len(), 1);
    assert_eq!(farewell.journal.star_signs.stars_for(StarSign::Aries), 1);

    press(&mut app, KeyCode::Char(' '), 101);
    assert_eq!(
        app.mode(),
        Mode::NameEntry,
        "skipping the ceremony moves on"
    );
    assert_eq!(app.name_generation, 2);
    assert!(!app.name_suggestions.is_empty());
    assert_eq!(app.game().generation, 1);

    type_text(&mut app, "Pip", 101);
    press(&mut app, KeyCode::Left, 101);
    press(&mut app, KeyCode::Enter, 101);

    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().name, "Pip");
    assert_eq!(app.game().generation, 2);
    assert_eq!(app.game().stage, Stage::Egg);
    assert_eq!(app.game().sprite_set(), crate::game::SpriteSet::Sprout);
    assert!(app.game().alive);
    assert_eq!(app.journal.stats.generations, 2);
    let saved = load(&store);
    assert_eq!(saved.game.name, "Pip");
    assert_eq!(saved.game.generation, 2);
    assert_eq!(saved.game.stage, Stage::Egg);
    assert_eq!(saved.game.sprite_set(), crate::game::SpriteSet::Sprout);
    assert_eq!(saved.journal.stats.generations, 2);
}

#[test]
fn first_unlock_awards_its_fixed_trinket_without_equipping_and_saves() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);

    press(&mut app, KeyCode::Char('1'), 100);

    assert!(app.journal.owns_trinket(TrinketId::StarCap));
    assert_eq!(app.journal.wardrobe.equipped_in(TrinketSlot::Head), None);
    assert!(
        app.toasts
            .iter()
            .any(|toast| { toast.title == "New trinket" && toast.detail.contains("Star Cap") })
    );
    let saved = load(&store);
    assert_eq!(saved.journal.wardrobe, app.journal.wardrobe);
    assert_eq!(saved.journal.owned_trinkets(), app.journal.owned_trinkets());
}

#[test]
fn closet_equips_toggle_save_and_survive_a_new_generation() {
    let (_dir, store) = temp_store();
    let mut journal = Journal::new();
    journal.record_care(crate::game::Action::Meal);
    journal.refresh();
    journal.record_care(crate::game::Action::Clean);
    journal.refresh();
    journal.record_care(crate::game::Action::Treat);
    journal.refresh();
    let outfit_item = crate::game::rewards::item_for(crate::game::rewards::RewardSource::Badge {
        badge: "cleans",
        tier: 0,
    })
    .expect("cleans reward");
    let second_head = crate::game::rewards::item_for(crate::game::rewards::RewardSource::Badge {
        badge: "treats",
        tier: 0,
    })
    .expect("treats reward");
    assert_eq!(outfit_item.def().slot, TrinketSlot::Outfit);
    assert_eq!(second_head.def().slot, TrinketSlot::Head);
    assert!(journal.toggle_trinket(TrinketId::StarCap));
    assert!(journal.toggle_trinket(outfit_item));
    store
        .save(&child_game(), &journal, 100)
        .expect("save with trinkets");
    let mut app = App::new(store.clone(), 100, 1);

    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('6'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Closet);
    assert_eq!(app.journal_view.trinket, 0);
    assert_eq!(
        app.journal.wardrobe.equipped_in(TrinketSlot::Head),
        Some(TrinketId::StarCap)
    );
    assert_eq!(
        app.journal.wardrobe.equipped_in(TrinketSlot::Outfit),
        Some(outfit_item)
    );

    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.journal.wardrobe.equipped_in(TrinketSlot::Head), None);
    assert_eq!(
        load(&store).journal.wardrobe.equipped_in(TrinketSlot::Head),
        None
    );
    press(&mut app, KeyCode::Char(' '), 100);
    assert_eq!(
        app.journal.wardrobe.equipped_in(TrinketSlot::Head),
        Some(TrinketId::StarCap)
    );

    app.journal_view.trinket = second_head.catalog_index();
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(
        app.journal.wardrobe.equipped_in(TrinketSlot::Head),
        Some(second_head)
    );
    assert_eq!(
        app.journal.wardrobe.equipped_in(TrinketSlot::Outfit),
        Some(outfit_item),
        "replacing headwear leaves the outfit alone"
    );

    // Locked items cannot be equipped.
    app.journal_view.trinket = TrinketId::BubbleCrown.catalog_index();
    press(&mut app, KeyCode::Enter, 100);
    assert!(!app.journal.owns_trinket(TrinketId::BubbleCrown));
    assert_eq!(
        app.journal.wardrobe.equipped_in(TrinketSlot::Head),
        Some(second_head)
    );

    let saved = journal_after_reload(&store);
    assert_eq!(
        saved.wardrobe.equipped_in(TrinketSlot::Head),
        Some(second_head)
    );
    assert_eq!(
        saved.wardrobe.equipped_in(TrinketSlot::Outfit),
        Some(outfit_item)
    );

    // A new generation inherits the same account-wide closet and ownership.
    let (_dir2, store2) = temp_store();
    let mut dead = child_game();
    dead.alive = false;
    dead.death = Some(DeathCause::Neglect);
    store2.save(&dead, &saved, 200).expect("dead save");
    let mut next = App::new(store2.clone(), 200, 1);
    assert_eq!(next.mode(), Mode::Dead);
    press(&mut next, KeyCode::Char('n'), 200);
    press(&mut next, KeyCode::Enter, 200);
    assert_eq!(next.mode(), Mode::Active);
    assert_eq!(next.game().generation, 2);
    assert_eq!(
        next.journal.wardrobe.equipped_in(TrinketSlot::Head),
        Some(second_head)
    );
    assert_eq!(
        next.journal.wardrobe.equipped_in(TrinketSlot::Outfit),
        Some(outfit_item)
    );
    assert_eq!(load(&store2).journal.wardrobe, next.journal.wardrobe);
}

fn journal_after_reload(store: &Store) -> Journal {
    App::new(store.clone(), 100, 1).journal
}

fn journal_click_target(
    app: &App,
    width: u16,
    height: u16,
    wanted: crate::ui::JournalClick,
) -> (u16, u16) {
    (0..height)
        .flat_map(|row| (0..width).map(move |column| (column, row)))
        .find(|&(column, row)| {
            crate::ui::journal_click_at(app, width, height, column, row) == Some(wanted)
        })
        .expect("visible journal click target")
}

fn click_journal(
    app: &mut App,
    width: u16,
    height: u16,
    wanted: crate::ui::JournalClick,
    now: u64,
) {
    let (column, row) = journal_click_target(app, width, height, wanted);
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
        ),
        width,
        height,
        now,
    );
}

#[test]
fn journal_mouse_clicks_tabs_rows_closet_items_and_scrolls() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('1'), 100);
    press(&mut app, KeyCode::Char('4'), 100);
    press(&mut app, KeyCode::Char('2'), 100);
    let look = crate::game::journal::look_index(Species::Dewdrop, 0).expect("look");
    app.journal.stats.looks_seen |= 1 << look;
    let second_head = TrinketId::BubbleCrown;
    press(&mut app, KeyCode::Char('j'), 100);
    assert_eq!(app.mode(), Mode::Journal);

    for (w, h) in [(80, 24), (100, 28), (50, 13)] {
        click_journal(
            &mut app,
            w,
            h,
            crate::ui::JournalClick::Tab(JournalTab::Guide),
            100,
        );
        assert_eq!(app.journal_view.tab, JournalTab::Guide, "{w}x{h}");
    }

    click_journal(
        &mut app,
        80,
        24,
        crate::ui::JournalClick::Tab(JournalTab::Closet),
        100,
    );
    assert_eq!(app.journal_view.tab, JournalTab::Closet);
    assert_eq!(app.journal_view.trinket, 0);

    let second = crate::ui::JournalClick::Select(second_head.catalog_index());
    click_journal(&mut app, 80, 24, second, 100);
    assert_eq!(app.journal_view.trinket, second_head.catalog_index());
    click_journal(&mut app, 80, 24, second, 100);
    assert_eq!(
        app.journal.wardrobe.equipped_in(TrinketSlot::Head),
        Some(second_head),
        "clicking the selected owned row toggles it on"
    );

    click_journal(&mut app, 80, 24, crate::ui::JournalClick::ToggleCloset, 100);
    assert_eq!(app.journal.wardrobe.equipped_in(TrinketSlot::Head), None);

    let locked = crate::ui::JournalClick::Select(TrinketId::HeartBeret.catalog_index());
    click_journal(&mut app, 80, 24, locked, 100);
    assert_eq!(
        app.journal_view.trinket,
        TrinketId::HeartBeret.catalog_index()
    );
    click_journal(&mut app, 80, 24, crate::ui::JournalClick::ToggleCloset, 100);
    assert_eq!(app.journal.wardrobe.equipped_in(TrinketSlot::Head), None);

    app.handle_mouse(
        mouse(crossterm::event::MouseEventKind::ScrollDown, 40, 12),
        80,
        24,
        100,
    );
    assert_eq!(
        app.journal_view.trinket,
        TrinketId::AppleBeret.catalog_index(),
        "wheel scroll moves to the next visible Closet row"
    );

    click_journal(
        &mut app,
        50,
        13,
        crate::ui::JournalClick::Tab(JournalTab::Wishes),
        100,
    );
    assert_eq!(app.journal_view.tab, JournalTab::Wishes);
    click_journal(&mut app, 50, 13, crate::ui::JournalClick::Step(1), 100);
    assert_eq!(app.journal_view.wish, 1);
}

#[test]
fn main_footer_and_confirm_dialog_respond_to_mouse_clicks() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    let skin = app.frame_skin;
    let (column, row) = (0..24)
        .flat_map(|row| (0..80).map(move |column| (column, row)))
        .find(|&(column, row)| crate::ui::footer_key_at(skin, 80, 24, column, row) == Some('J'))
        .expect("Journal footer hint");
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
        ),
        80,
        24,
        100,
    );
    assert_eq!(app.mode(), Mode::Journal);

    press(&mut app, KeyCode::Char('q'), 100);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    let (column, row) = (0..24)
        .flat_map(|row| (0..80).map(move |column| (column, row)))
        .find(|&(column, row)| crate::ui::confirm_choice_at(80, 24, column, row) == Some(false))
        .expect("cancel half of the confirm dialog");
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            column,
            row,
        ),
        80,
        24,
        100,
    );
    assert_eq!(app.mode(), Mode::Journal, "cancel returns to the Journal");
}

#[test]
fn farewell_lights_a_star_and_its_ceremony_finishes_on_its_own() {
    let (_dir, store) = temp_store();
    let mut weak = child_game();
    weak.satiety = 0.0;
    weak.health = 0.5;
    save_pet(&store, &weak, 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);

    app.tick(20.0, 100);
    assert_eq!(app.mode(), Mode::Dead);
    assert!(app.star_ceremony.is_some());
    assert_eq!(app.journal.star_signs.stars_for(StarSign::Aries), 1);
    let saved = load(&store);
    assert_eq!(saved.journal.star_signs.stars_for(StarSign::Aries), 1);
    assert_eq!(
        saved.journal.keepsakes[0].star.expect("star label").ordinal,
        1
    );

    app.tick(0.5, 100);
    assert!(app.star_ceremony.is_some());
    app.tick(8.0, 104);
    assert!(app.star_ceremony.is_none());
    press(&mut app, KeyCode::Char('n'), 104);
    assert_eq!(
        app.mode(),
        Mode::NameEntry,
        "no skip key is needed after the hold"
    );
}

#[test]
fn star_sign_selection_previews_and_enter_pins_the_sky() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('j'), 100);
    press(&mut app, KeyCode::Char('4'), 100);
    assert_eq!(app.journal_view.tab, JournalTab::Signs);
    assert_eq!(
        app.journal_view.sign, None,
        "an untouched tab starts scattered"
    );

    press(&mut app, KeyCode::Down, 100);
    assert_eq!(app.journal_view.sign, Some(StarSign::Aries));
    assert_eq!(
        app.journal.star_signs.active(),
        None,
        "browsing does not pin"
    );
    press(&mut app, KeyCode::Up, 100);
    assert_eq!(
        app.journal_view.sign,
        Some(StarSign::Pisces),
        "browsing wraps"
    );
    press(&mut app, KeyCode::Down, 100);
    assert_eq!(app.journal_view.sign, Some(StarSign::Aries));

    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.journal.star_signs.active(), Some(StarSign::Aries));
    assert_eq!(
        load(&store).journal.star_signs.active(),
        Some(StarSign::Aries)
    );
    assert_eq!(app.sky_constellation(), Some((StarSign::Aries, 0)));

    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.journal.star_signs.active(), None);
    assert_eq!(load(&store).journal.star_signs.active(), None);
    assert_eq!(app.sky_constellation(), None);

    press(&mut app, KeyCode::Down, 100);
    assert_eq!(app.journal_view.sign, Some(StarSign::Taurus));
    press(&mut app, KeyCode::Enter, 100);
    press(&mut app, KeyCode::Char('j'), 100);
    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.sky_constellation(), Some((StarSign::Taurus, 0)));
}

#[test]
fn debug_newgen_continues_after_the_ceremony_hold_finishes() {
    let (_dir, store) = temp_store();
    save_pet(&store, &child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::F(2), 100);
    type_text(&mut app, "newgen", 100);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.mode(), Mode::Dead);
    assert!(app.star_ceremony.is_some());

    app.tick(1.0, 101);
    assert_eq!(app.mode(), Mode::Dead, "the ceremony is still playing");
    assert!(app.star_ceremony.is_some());

    app.tick(6.0, 107);
    assert_eq!(app.mode(), Mode::Dead, "the slower hold is still playing");
    assert!(app.star_ceremony.is_some());

    app.tick(2.0, 109);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 2);
    assert_eq!(app.journal.keepsakes.len(), 1);
    assert_eq!(app.journal.star_signs.stars_for(StarSign::Aries), 1);
    let saved = load(&store);
    assert!(!saved.game.alive);
    assert_eq!(saved.journal.star_signs.stars_for(StarSign::Aries), 1);
}
