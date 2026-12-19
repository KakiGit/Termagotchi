use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::game::journal::GUIDE_LOOKS;
use crate::game::{Action, Event, Game, MiniSummary};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn temp_store() -> (TempDir, Store) {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("termagotchi-test-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let store = Store::new(dir.join("save.txt"));
    (TempDir(dir), store)
}

fn sample_game() -> Game {
    let mut game = Game::new("Mo chi-2", 3, 99);
    game.stage = Stage::Adult;
    game.species = Species::Spark;
    game.age = 20_000.0;
    game.satiety = 42.5;
    game.happiness = 51.25;
    game.energy = 63.125;
    game.hygiene = 77.5;
    game.health = 88.0;
    game.bond = 12.5;
    game.discipline = 60.0;
    game.weight = 9.75;
    game.illness = 12.0;
    game.sick = false;
    game.care_mistakes = 1;
    game.neglect_secs = 7.5;
    game.asleep = false;
    game.alive = true;
    game.death = None;
    game.cooldowns = [3.0, 0.0, 7.5, 2.0];
    game.rng.next_u64();
    game
}

fn sample_journal() -> Journal {
    let mut journal = Journal::new();
    let game = sample_game();
    journal.record_care(Action::Meal);
    journal.record_care(Action::Train);
    journal.record_play(&MiniSummary {
        score: 30,
        completed: true,
        fruit: 4,
        stars: 3,
        golden: 1,
        rocks: 0,
        best_combo: 6,
    });
    journal.record_event(&Event::Evolved(Stage::Adult), &game);
    journal.record_event(&Event::Evolved(Stage::Elder), &game);
    let mut memory = sample_game();
    memory.name = "Memory".to_string();
    memory.generation = 2;
    memory.stage = Stage::Elder;
    memory.alive = false;
    memory.death = Some(DeathCause::OldAge);
    journal.record_event(&Event::Died(DeathCause::OldAge), &memory);
    journal.reach_generation(3);
    let _ = journal.refresh();
    journal
}

fn save_pet(store: &Store, game: &Game, now: u64) -> std::io::Result<()> {
    store.save(game, &Journal::new(), now)
}

fn loaded(store: &Store) -> Saved {
    match store.load() {
        LoadOutcome::Loaded(saved) => saved,
        other => panic!("expected a loaded save, got {other:?}"),
    }
}

fn backup_text(store: &Store) -> String {
    fs::read_to_string(store.with_suffix(".bak")).expect("read backup")
}

fn reseal(body: String) -> String {
    format!("TERMAGOTCHI 3 {:016x}\n{body}", checksum(body.as_bytes()))
}

fn body_without_journal(game: &Game, saved_at: u64) -> String {
    let text = encode(game, &Journal::new(), saved_at);
    let (_, body) = text.split_once('\n').expect("header");
    body.lines()
        .filter(|line| !line.starts_with("j_"))
        .map(|line| format!("{line}\n"))
        .collect()
}

fn v2_save(game: &Game, saved_at: u64) -> String {
    let body = body_without_journal(game, saved_at);
    format!("TERMAGOTCHI 2 {:016x}\n{body}", checksum(body.as_bytes()))
}

fn legacy_v1(game: &Game, saved_at: u64) -> String {
    let legacy_body = format!("{}depot=ignored\n", body_without_journal(game, saved_at));
    format!(
        "HATCHWICK 1 {:016x}\n{legacy_body}",
        checksum(legacy_body.as_bytes())
    )
}

#[test]
fn missing_save_is_reported() {
    let (_dir, store) = temp_store();
    assert!(matches!(store.load(), LoadOutcome::Missing));
}

#[test]
fn save_round_trip_keeps_every_field() {
    let (_dir, store) = temp_store();
    let game = sample_game();
    let journal = sample_journal();
    store.save(&game, &journal, 1_234).expect("save");

    let saved = loaded(&store);
    assert_eq!(saved.saved_at, 1_234);
    assert_eq!(saved.game, game);
    assert_eq!(saved.journal, journal);
    assert_eq!(saved.journal.keepsakes.len(), 1);
    assert!(saved.journal.has_stamp("meals", 0));
    assert!(
        fs::read_to_string(store.path())
            .expect("read save")
            .starts_with("TERMAGOTCHI 3 ")
    );
}

#[test]
fn dead_pet_round_trips() {
    let (_dir, store) = temp_store();
    let mut game = sample_game();
    game.stage = Stage::Elder;
    game.age = 200_000.0;
    game.alive = false;
    game.death = Some(DeathCause::OldAge);
    save_pet(&store, &game, 50).expect("save");

    assert_eq!(loaded(&store).game, game);
}

#[test]
fn new_save_rotates_the_previous_valid_file_into_backup() {
    let (_dir, store) = temp_store();
    let first = Game::new("First", 1, 1);
    let second = Game::new("Second", 2, 2);

    save_pet(&store, &first, 10).expect("first save");
    save_pet(&store, &second, 20).expect("second save");

    let current = loaded(&store);
    assert_eq!(current.game.name, "Second");
    assert_eq!(current.saved_at, 20);
    let backup = decode(&backup_text(&store)).expect("backup decodes");
    assert_eq!(backup.game.name, "First");
    assert_eq!(backup.saved_at, 10);
}

#[test]
fn backup_restores_the_journal_with_the_pet() {
    let (_dir, store) = temp_store();
    let first = Game::new("First", 1, 1);
    let journal = sample_journal();
    store.save(&first, &journal, 10).expect("first save");
    let second = Game::new("Second", 2, 2);
    save_pet(&store, &second, 20).expect("second save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    match store.load() {
        LoadOutcome::Corrupt { backup, .. } => {
            let backup = backup.expect("backup available");
            assert_eq!(backup.game.name, "First");
            assert_eq!(backup.journal, journal);
        }
        other => panic!("expected corruption, got {other:?}"),
    }
}

#[test]
fn corrupt_main_offers_the_backup() {
    let (_dir, store) = temp_store();
    let first = Game::new("First", 1, 1);
    save_pet(&store, &first, 10).expect("save");
    save_pet(&store, &Game::new("Second", 2, 2), 20).expect("second save");
    fs::write(store.path(), "not a save file\n").expect("corrupt main");

    match store.load() {
        LoadOutcome::Corrupt { message, backup } => {
            assert!(message.contains("not a Termagotchi save"), "{message}");
            assert_eq!(backup.expect("backup available").game, first);
        }
        other => panic!("expected corruption, got {other:?}"),
    }
}

#[test]
fn corrupt_main_without_backup_is_still_reported() {
    let (_dir, store) = temp_store();
    fs::write(store.path(), "garbage").expect("write corrupt save");

    match store.load() {
        LoadOutcome::Corrupt { backup, .. } => assert!(backup.is_none()),
        other => panic!("expected corruption, got {other:?}"),
    }
}

#[test]
fn saving_over_corruption_never_replaces_a_good_backup() {
    let (_dir, store) = temp_store();
    save_pet(&store, &Game::new("First", 1, 1), 10).expect("save");
    save_pet(&store, &Game::new("Second", 2, 2), 20).expect("save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    save_pet(&store, &Game::new("Third", 3, 3), 30).expect("save");
    assert_eq!(loaded(&store).game.name, "Third");
    let backup = decode(&backup_text(&store)).expect("backup decodes");
    assert_eq!(backup.game.name, "First");
}

#[test]
fn tampering_is_caught_by_the_checksum() {
    let game = sample_game();
    let text = encode(&game, &Journal::new(), 5).replace("satiety=42.5000", "satiety=99.5000");
    let error = decode(&text).expect_err("tampered save must fail");
    assert!(error.contains("checksum mismatch"), "{error}");
}

#[test]
fn newer_versions_are_rejected_without_touching_the_file() {
    let (_dir, store) = temp_store();
    let text = encode(&Game::new("Mochi", 1, 1), &Journal::new(), 5).replacen(
        "TERMAGOTCHI 3",
        "TERMAGOTCHI 4",
        1,
    );
    fs::write(store.path(), &text).expect("write future save");

    match store.load() {
        LoadOutcome::Corrupt { message, .. } => {
            assert!(message.contains("unsupported save version"), "{message}");
            assert_eq!(fs::read_to_string(store.path()).unwrap(), text);
        }
        other => panic!("expected corruption, got {other:?}"),
    }
}

#[test]
fn unknown_fields_are_ignored() {
    let game = Game::new("Mochi", 1, 1);
    let journal = Journal::new();
    let text = encode(&game, &journal, 9);
    let (_, body) = text.split_once('\n').expect("header");
    let extended = format!("{body}future_field=42\n");
    let saved = decode(&reseal(extended)).expect("future field is ignored");
    assert_eq!(saved.game, game);
    assert_eq!(saved.journal, journal);
    assert_eq!(saved.saved_at, 9);
}

#[test]
fn missing_or_invalid_fields_are_rejected() {
    let game = Game::new("Mochi", 1, 1);
    let text = encode(&game, &Journal::new(), 9);
    let (_, body) = text.split_once('\n').expect("header");
    let without_bond: String = body
        .lines()
        .filter(|line| !line.starts_with("bond="))
        .map(|line| format!("{line}\n"))
        .collect();
    let error = decode(&reseal(without_bond)).expect_err("missing bond must fail");
    assert!(error.contains("missing field: bond"), "{error}");

    let without_journal: String = body
        .lines()
        .filter(|line| !line.starts_with("j_meals="))
        .map(|line| format!("{line}\n"))
        .collect();
    let error = decode(&reseal(without_journal)).expect_err("missing journal field must fail");
    assert!(error.contains("missing field: j_meals"), "{error}");

    let bad_journal = body.replace("j_meals=0", "j_meals=oops");
    let error = decode(&reseal(bad_journal)).expect_err("bad journal number must fail");
    assert!(error.contains("invalid integer: j_meals"), "{error}");

    let bad_name = body.replace(
        &format!("name={}", hex_encode("Mochi")),
        &format!("name={}", hex_encode("Mo\nchi")),
    );
    let error = decode(&reseal(bad_name)).expect_err("bad name must fail");
    assert!(error.contains("invalid pet name"), "{error}");
}

#[test]
fn journal_bits_are_sanitized_and_duplicate_stamps_are_collapsed() {
    let game = Game::new("Mochi", 1, 1);
    let text = encode(&game, &Journal::new(), 9);
    let (_, body) = text.split_once('\n').expect("header");
    let tampered = body
        .replace("j_species_seen=0", "j_species_seen=255")
        .replace("j_looks_seen=0", "j_looks_seen=4294967295")
        .replace(
            "j_unlocked=-",
            "j_unlocked=meals:0,meals:0,meals:9,unknown:0",
        );
    let error = decode(&reseal(tampered.clone())).expect_err("unknown badge must fail");
    assert!(error.contains("unknown badge"), "{error}");
    let neat = tampered.replace(",unknown:0", "");
    let saved = decode(&reseal(neat)).expect("known bad bits sanitize");
    assert_eq!(saved.journal.stats.species_seen, 0b111);
    assert_eq!(saved.journal.stats.looks_seen, (1 << GUIDE_LOOKS) - 1);
    assert_eq!(
        saved.journal.unlocked,
        vec![Stamp {
            badge: "meals",
            tier: 0
        }]
    );
}

#[test]
fn living_pet_with_a_death_cause_is_rejected() {
    let mut game = sample_game();
    game.alive = false;
    game.death = Some(DeathCause::Neglect);
    let text = encode(&game, &Journal::new(), 5).replace("alive=0", "alive=1");
    let (_, body) = text.split_once('\n').expect("header");
    let error = decode(&reseal(body.to_string())).expect_err("inconsistent save must fail");
    assert!(error.contains("living pet has a death cause"), "{error}");
}

#[test]
fn legacy_hatchwick_saves_load_and_drop_depot_data() {
    let (_dir, _store) = temp_store();
    let game = sample_game();
    let text = legacy_v1(&game, 777);
    let saved = decode(&text).expect("legacy save decodes");
    assert_eq!(saved.game, game);
    assert_eq!(saved.saved_at, 777);
    assert_eq!(saved.journal.stats.generations, game.generation);
    assert!(saved.journal.has_look(game.species, game.palette()));
    assert!(saved.journal.has_stamp("hatches", 0));
}

#[test]
fn v2_save_migrates_and_seeds_the_journal_from_the_current_pet() {
    let game = sample_game();
    let saved = decode(&v2_save(&game, 321)).expect("v2 save decodes");
    assert_eq!(saved.game, game);
    assert_eq!(saved.saved_at, 321);
    assert_eq!(saved.journal.stats.generations, 3);
    assert_eq!(saved.journal.stats.hatches, 1);
    assert_eq!(saved.journal.looks_found(), 1);
    assert_eq!(saved.journal.stats.meals, 0);
    assert!(saved.journal.keepsakes.is_empty());
    assert!(saved.journal.has_stamp("looks", 0));
    assert!(saved.journal.keepsakes.is_empty());
}

#[test]
fn v2_dead_pet_migrates_with_a_keepsake() {
    let mut game = sample_game();
    game.stage = Stage::Elder;
    game.alive = false;
    game.death = Some(DeathCause::OldAge);
    let saved = decode(&v2_save(&game, 20)).expect("v2 dead save decodes");
    assert_eq!(saved.journal.keepsakes.len(), 1);
    assert_eq!(saved.journal.keepsakes[0].name, game.name);
    assert_eq!(saved.journal.stats.elders_raised, 1);
}

#[test]
fn legacy_default_path_migrates_to_the_new_location() {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("termagotchi-migrate-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let legacy_path = dir.join("hatchwick").join("save.txt");
    fs::create_dir_all(legacy_path.parent().unwrap()).expect("legacy dir");
    let game = sample_game();
    fs::write(&legacy_path, legacy_v1(&game, 55)).expect("legacy save");
    let path = dir.join("termagotchi").join("save.txt");
    let store = Store {
        path: path.clone(),
        legacy_path: Some(legacy_path),
    };
    let saved = loaded(&store);
    assert_eq!(saved.game, game);
    assert!(path.exists(), "legacy save was migrated");
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .starts_with("TERMAGOTCHI 3 ")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_file_is_not_confused_with_corruption() {
    let (_dir, store) = temp_store();
    fs::write(
        store.with_suffix(".bak"),
        encode(&Game::new("Mochi", 1, 1), &Journal::new(), 1),
    )
    .expect("backup");
    assert!(matches!(store.load(), LoadOutcome::Missing));
}

#[test]
fn empty_keepsake_album_round_trips_as_a_single_dash() {
    let game = Game::new("Mochi", 1, 1);
    let text = encode(&game, &Journal::new(), 1);
    assert!(text.contains("j_keepsakes=-\n"));
    assert!(text.contains("j_unlocked=-\n"));
    let saved = decode(&text).expect("decode");
    assert!(saved.journal.keepsakes.is_empty());
}

#[test]
fn malformed_keepsake_is_rejected() {
    let game = Game::new("Mochi", 1, 1);
    let text = encode(&game, &Journal::new(), 1);
    let (_, body) = text.split_once('\n').expect("header");
    let broken = body.replace("j_keepsakes=-", "j_keepsakes=abc,1,spark,adult,0,10");
    let error = decode(&reseal(broken)).expect_err("broken keepsake must fail");
    assert!(error.contains("invalid keepsake"), "{error}");
}

#[test]
fn sprite_set_round_trips_and_old_saves_default_to_classic() {
    let mut game = Game::new("Mochi", 1, 1);
    game.set_sprite_set(crate::game::SpriteSet::Tide);
    let text = encode(&game, &Journal::new(), 5);
    let loaded = decode(&text).expect("parse");
    assert_eq!(loaded.game.sprite_set(), crate::game::SpriteSet::Tide);

    let (_, body) = text.split_once('\n').expect("header");
    let old_body: String = body
        .lines()
        .filter(|line| !line.starts_with("sprite_set="))
        .map(|line| format!("{line}\n"))
        .collect();
    let loaded_old = decode(&reseal(old_body)).expect("parse old");
    assert_eq!(
        loaded_old.game.sprite_set(),
        crate::game::SpriteSet::Classic
    );
}

#[test]
fn custom_model_round_trips_with_its_builtin_fallback() {
    let mut game = Game::new("Mochi", 1, 1);
    game.set_sprite_set(crate::game::SpriteSet::Tide);
    game.set_custom_model(Some("My Miku.tmesh".to_string()));
    let text = encode(&game, &Journal::new(), 5);
    let loaded = decode(&text).expect("parse");
    assert_eq!(loaded.game.custom_model(), Some("My Miku.tmesh"));
    assert_eq!(loaded.game.sprite_set(), crate::game::SpriteSet::Tide);

    let legacy = Game::new("Mochi", 1, 1);
    let legacy_text = encode(&legacy, &Journal::new(), 5);
    assert_eq!(
        decode(&legacy_text)
            .expect("parse legacy")
            .game
            .custom_model(),
        None
    );
}
