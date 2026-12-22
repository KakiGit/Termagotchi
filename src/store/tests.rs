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
    let owned = journal.owned_trinkets();
    journal.mark_trinket_seen(owned[0]);
    let second_head = owned.iter().copied().find(|id| {
        id.def().slot == crate::game::wardrobe::TrinketSlot::Head
            && !journal.wardrobe.is_equipped(*id)
    });
    if let Some(id) = second_head {
        journal.toggle_trinket(id);
    }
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
    format!("TERMAGOTCHI 5 {:016x}\n{body}", checksum(body.as_bytes()))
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
            .starts_with("TERMAGOTCHI 5 ")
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
fn incompatible_save_versions_prompt_for_a_new_save_without_touching_the_file() {
    let (_dir, store) = temp_store();
    let base = encode(&Game::new("Mochi", 1, 1), &Journal::new(), 5);
    for header in ["TERMAGOTCHI 4", "TERMAGOTCHI 6", "HATCHWICK 1"] {
        let text = base.replacen("TERMAGOTCHI 5", header, 1);
        fs::write(store.path(), &text).expect("write incompatible save");
        match store.load() {
            LoadOutcome::Corrupt { message, .. } => {
                assert!(message.contains("Please start a new save"), "{message}");
                assert_eq!(fs::read_to_string(store.path()).unwrap(), text);
            }
            other => panic!("expected corruption, got {other:?}"),
        }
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
fn invalid_equipment_is_cleared_and_unknown_trinkets_are_ignored() {
    let game = sample_game();
    let journal = sample_journal();
    let text = encode(&game, &journal, 12);
    let (_, body) = text.split_once('\n').expect("header");
    let head = journal
        .wardrobe
        .equipped_in(crate::game::wardrobe::TrinketSlot::Head)
        .expect("sample wears a hat");
    let outfit = crate::game::wardrobe::TrinketId::BerryBib;
    let swapped = body.replace(
        &format!("j_trinket_head={}", head.token()),
        &format!("j_trinket_head={}", outfit.token()),
    );
    let saved = decode(&reseal(swapped)).expect("mismatched equipment is sanitized");
    assert_eq!(saved.journal.wardrobe.equipped[0], None);

    let empty = encode(&game, &Journal::new(), 1);
    let (_, body) = empty.split_once('\n').expect("header");
    let unknown = body
        .replace("j_trinkets_seen=-", "j_trinkets_seen=not_a_trinket")
        .replace("j_trinket_head=-", "j_trinket_head=not_a_trinket");
    let saved = decode(&reseal(unknown)).expect("unknown trinkets are ignored");
    assert!(saved.journal.wardrobe.seen.is_empty());
    assert_eq!(saved.journal.wardrobe.equipped, [None, None, None]);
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

#[test]
fn star_sign_progress_pin_and_keepsake_placement_round_trip() {
    use crate::game::star_signs::StarSign;

    let mut journal = Journal::new();
    for generation in 1..=4 {
        let mut memory = Game::new(&format!("Pal{generation}"), generation, generation as u64);
        memory.alive = false;
        memory.death = Some(crate::game::DeathCause::OldAge);
        journal.record_event(&Event::Died(crate::game::DeathCause::OldAge), &memory);
    }
    assert_eq!(
        journal.star_signs.toggle_pin(StarSign::Aries),
        Some(StarSign::Aries)
    );
    let game = Game::new("Mochi", 5, 1);
    let text = encode(&game, &journal, 55);
    let saved = decode(&text).expect("decode");
    assert_eq!(saved.journal.star_signs, journal.star_signs);
    assert_eq!(saved.journal.star_signs.active(), Some(StarSign::Aries));
    assert_eq!(saved.journal.star_signs.stars_for(StarSign::Aries), 4);
    let kept = saved.journal.keepsakes.first().expect("keepsake");
    assert_eq!(kept.star.expect("star label").ordinal, 4);
}

#[test]
fn saves_without_star_keys_load_an_empty_collection() {
    let mut journal = Journal::new();
    let mut memory = Game::new("Pal", 1, 1);
    memory.alive = false;
    memory.death = Some(crate::game::DeathCause::OldAge);
    journal.record_event(&Event::Died(crate::game::DeathCause::OldAge), &memory);
    let game = Game::new("Mochi", 2, 1);
    let text = encode(&game, &journal, 55);
    let (_, body) = text.split_once('\n').expect("header");

    // Turn the save into the original v5 shape: no star keys at all.
    let mut old_body = String::new();
    for line in body.lines() {
        if line.starts_with("j_star_") || line.starts_with("j_keepsake_stars=") {
            continue;
        }
        old_body.push_str(line);
        old_body.push('\n');
    }
    let saved = decode(&reseal(old_body)).expect("old save still loads");
    assert_eq!(saved.journal.star_signs.total_stars(), 0);
    assert_eq!(saved.journal.star_signs.active(), None);
    assert_eq!(saved.journal.keepsakes.len(), 1);
    assert!(saved.journal.keepsakes[0].star.is_none());
}

#[test]
fn malformed_star_progress_is_rejected() {
    let game = Game::new("Mochi", 1, 1);
    let text = encode(&game, &Journal::new(), 55);
    let (_, body) = text.split_once('\n').expect("header");
    let broken = body.replace("j_star_lit=0,0,0,0,0,0,0,0,0,0,0,0", "j_star_lit=1,2,3");
    assert!(decode(&reseal(broken)).is_err());
    let broken = body.replace("j_star_active=-", "j_star_active=ophiuchus");
    assert!(decode(&reseal(broken)).is_err());
}
