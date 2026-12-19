use super::minigame::{
    COLUMNS, DURATION, Item, ItemKind, RATING_ONE, RATING_THREE, RATING_TWO, ROWS,
};
use super::*;

fn game_at(stage: Stage, age: f64) -> Game {
    let mut game = Game::new("Mochi", 1, 42);
    game.stage = stage;
    game.age = age;
    game.satiety = 80.0;
    game.happiness = 80.0;
    game.energy = 80.0;
    game.hygiene = 80.0;
    game.health = 100.0;
    game
}

fn healthy_child() -> Game {
    let mut game = game_at(Stage::Child, 1_800.0);
    game.satiety = 100.0;
    game.happiness = 100.0;
    game.energy = 100.0;
    game.hygiene = 100.0;
    game
}

fn approx(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 0.01,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn egg_waits_a_minute_then_hatches() {
    let mut game = Game::new("Mochi", 1, 7);
    let early = game.advance(59.0);
    assert_eq!(game.stage, Stage::Egg);
    assert!(early.is_empty());
    assert_eq!(game.satiety, 70.0);

    let events = game.advance(1.5);
    assert_eq!(game.stage, Stage::Baby);
    assert!(events.contains(&Event::Hatched));
}

#[test]
fn awake_needs_decay_at_stage_speed() {
    let mut game = game_at(Stage::Baby, 120.0);
    game.advance(100.0);
    approx(game.satiety, 80.0 - SATIETY_DECAY * 0.8 * 100.0);
    approx(game.energy, 80.0 - ENERGY_DECAY * 0.8 * 100.0);
}

#[test]
fn sleep_restores_energy_and_wakes_on_its_own() {
    let mut game = healthy_child();
    game.energy = 80.0;
    game.asleep = true;
    let events = game.advance(30.0);
    approx(game.energy, 80.0 + ENERGY_RECOVERY * 30.0);
    assert!(game.asleep);
    assert!(!events.contains(&Event::WokeUp));

    let mut wake_events = Vec::new();
    for _ in 0..300 {
        if !game.asleep {
            break;
        }
        wake_events.extend(game.advance(1.0));
    }
    assert!(!game.asleep);
    assert_eq!(game.energy, 100.0);
    assert!(wake_events.contains(&Event::WokeUp));
}

#[test]
fn exhaustion_forces_sleep() {
    let mut game = healthy_child();
    game.energy = 0.01;
    let events = game.advance(1.0);
    assert!(game.asleep);
    assert_eq!(game.energy, 0.0);
    assert!(events.contains(&Event::FellAsleep));
}

#[test]
fn manual_wake_is_refused_when_exhausted() {
    let mut game = healthy_child();
    game.asleep = true;
    game.energy = 2.0;
    let events = game.apply(Action::Sleep);
    assert!(game.asleep);
    assert!(matches!(events.as_slice(), [Event::Message(text)] if text.contains("exhausted")));
}

#[test]
fn poor_hygiene_causes_illness_and_medicine_cures_it() {
    let mut game = healthy_child();
    game.hygiene = 10.0;
    game.satiety = 50.0;
    let events = game.advance(90.0);
    assert!(game.sick);
    assert!(events.contains(&Event::BecameIll));
    assert!(game.health < 100.0);

    let events = game.apply(Action::Medicine);
    assert!(!game.sick);
    assert_eq!(game.illness, 0.0);
    assert!(events.contains(&Event::Recovered));

    let blocked = game.apply(Action::Medicine);
    assert!(
        matches!(blocked.as_slice(), [Event::Message(text)] if text.contains("needs a moment"))
    );
}

#[test]
fn serious_illness_needs_two_doses() {
    let mut game = healthy_child();
    game.illness = 70.0;
    game.sick = true;

    let events = game.apply(Action::Medicine);
    approx(game.illness, 25.0);
    assert!(game.sick);
    assert!(events.contains(&Event::Message(
        "Mochi takes the medicine but is still unwell.".to_string()
    )));

    game.advance(20.0);
    let events = game.apply(Action::Medicine);
    assert!(!game.sick);
    assert!(events.contains(&Event::Recovered));
}

#[test]
fn neglect_adds_care_mistakes() {
    let mut game = healthy_child();
    game.satiety = 10.0;
    let events = game.advance(CARE_MISTAKE_SECS);
    assert_eq!(game.care_mistakes, 1);
    assert!(events.contains(&Event::CareMistake));

    game.advance(CARE_MISTAKE_SECS);
    assert_eq!(game.care_mistakes, 2);
}

#[test]
fn starvation_can_kill_while_playing() {
    let mut game = healthy_child();
    game.satiety = 0.0;
    game.health = 1.0;
    let events = game.advance(40.0);
    assert!(!game.alive);
    assert_eq!(game.death, Some(DeathCause::Neglect));
    assert!(events.contains(&Event::Died(DeathCause::Neglect)));
}

#[test]
fn old_age_ends_a_healthy_life() {
    let mut game = healthy_child();
    game.stage = Stage::Elder;
    game.age = LIFESPAN - 2.0;
    let events = game.advance(3.0);
    assert!(!game.alive);
    assert_eq!(game.death, Some(DeathCause::OldAge));
    assert!(events.contains(&Event::Died(DeathCause::OldAge)));
}

#[test]
fn adulthood_form_depends_on_training_and_care() {
    let mut spark = healthy_child();
    spark.age = TEEN_END - 1.0;
    spark.discipline = 60.0;
    spark.care_mistakes = 9;
    let events = spark.advance(2.0);
    assert_eq!(spark.stage, Stage::Adult);
    assert_eq!(spark.species, Species::Spark);
    assert!(events.contains(&Event::Evolved(Stage::Adult)));

    let mut dewdrop = healthy_child();
    dewdrop.age = TEEN_END - 1.0;
    dewdrop.care_mistakes = 2;
    dewdrop.advance(2.0);
    assert_eq!(dewdrop.species, Species::Dewdrop);

    let mut pebble = healthy_child();
    pebble.age = TEEN_END - 1.0;
    pebble.care_mistakes = 3;
    pebble.advance(2.0);
    assert_eq!(pebble.species, Species::Pebble);
}

#[test]
fn time_away_decays_needs_at_half_speed() {
    let mut game = healthy_child();
    game.health = 80.0;
    let before_age = game.age;
    game.advance_offline(100.0);
    approx(game.satiety, 100.0 - SATIETY_DECAY * OFFLINE_RATE * 100.0);
    approx(game.age, before_age + 100.0);
    approx(game.health, 80.0 + HEALTH_RECOVERY * OFFLINE_RATE * 100.0);
}

#[test]
fn time_away_freezes_needs_after_eight_hours_but_keeps_aging() {
    let mut short = healthy_child();
    short.advance_offline(OFFLINE_LIMIT);
    assert!(short.alive);
    assert_eq!(short.care_mistakes, 0);
    assert!(short.health >= OFFLINE_HEALTH_FLOOR);
    assert!(short.sick);
    assert!(short.satiety < 1.0);

    let mut long = healthy_child();
    long.advance_offline(OFFLINE_LIMIT + 7_200.0);
    approx(long.satiety, short.satiety);
    approx(long.hygiene, short.hygiene);
    approx(long.happiness, short.happiness);
    approx(long.age, short.age + 7_200.0);
    assert!(long.alive);
    assert_eq!(long.care_mistakes, 0);
}

#[test]
fn time_away_can_still_end_in_old_age() {
    let mut game = healthy_child();
    game.stage = Stage::Elder;
    game.age = LIFESPAN - 100.0;
    let events = game.advance_offline(200.0);
    assert!(!game.alive);
    assert_eq!(game.death, Some(DeathCause::OldAge));
    assert_eq!(game.age, LIFESPAN);
    assert!(events.contains(&Event::Died(DeathCause::OldAge)));
}

#[test]
fn a_clock_jump_of_years_finishes_quickly_at_old_age() {
    let mut game = Game::new("Mochi", 1, 42);
    let events = game.advance_offline(10.0 * 365.0 * 86_400.0);
    assert!(!game.alive);
    assert_eq!(game.death, Some(DeathCause::OldAge));
    assert_eq!(game.stage, Stage::Elder);
    assert_eq!(game.age, LIFESPAN);
    assert_ne!(game.species, Species::None);
    assert!(events.contains(&Event::Died(DeathCause::OldAge)));
    assert!(events.contains(&Event::Hatched));
    assert!(events.contains(&Event::Evolved(Stage::Adult)));
}

#[test]
fn actions_are_blocked_for_eggs_and_sleepers() {
    let mut egg = Game::new("Mochi", 1, 1);
    let events = egg.apply(Action::Meal);
    assert!(matches!(events.as_slice(), [Event::Message(text)] if text.contains("still an egg")));

    let mut sleeper = healthy_child();
    sleeper.asleep = true;
    sleeper.satiety = 40.0;
    let events = sleeper.apply(Action::Meal);
    assert!(matches!(events.as_slice(), [Event::Message(text)] if text.contains("asleep")));
    approx(sleeper.satiety, 40.0);
}

#[test]
fn petting_has_a_cooldown() {
    let mut game = healthy_child();
    game.happiness = 50.0;
    game.apply(Action::Pet);
    approx(game.bond, 7.0);
    approx(game.happiness, 51.5);

    let events = game.apply(Action::Pet);
    assert!(matches!(events.as_slice(), [Event::Message(text)] if text.contains("needs a moment")));
    approx(game.bond, 7.0);

    game.advance(PET_COOLDOWN);
    game.apply(Action::Pet);
    approx(game.bond, 9.0);
}

#[test]
fn training_requires_energy_and_maturity() {
    let mut baby = game_at(Stage::Baby, 100.0);
    let events = baby.apply(Action::Train);
    assert!(matches!(events.as_slice(), [Event::Message(text)] if text.contains("too young")));

    let mut tired = healthy_child();
    tired.energy = 10.0;
    let events = tired.apply(Action::Train);
    assert!(matches!(events.as_slice(), [Event::Message(text)] if text.contains("too tired")));

    let discipline = healthy_child().discipline;
    let mut trainee = healthy_child();
    trainee.apply(Action::Train);
    approx(trainee.discipline, discipline + TRAIN_DISCIPLINE);
}

#[test]
fn mini_game_requires_a_ready_pet() {
    let mut game = Game::new("Mochi", 1, 1);
    assert!(game.can_play().is_err());

    game.stage = Stage::Child;
    game.age = CHILD_END;
    game.energy = 100.0;
    assert!(game.can_play().is_ok());

    game.sick = true;
    assert!(game.can_play().is_err());
    game.sick = false;

    game.energy = 5.0;
    assert!(game.can_play().is_err());
    game.energy = 100.0;

    game.satiety = 5.0;
    assert!(game.can_play().is_err());
    game.satiety = 100.0;

    game.asleep = true;
    assert!(game.can_play().is_err());
}

#[test]
fn playing_costs_energy_and_rewards_happiness() {
    let mut game = healthy_child();
    game.weight = 10.0;
    let before_discipline = game.discipline;

    game.finish_play(20, true);
    approx(game.energy, 100.0 - PLAY_ENERGY_COST);
    approx(game.satiety, 100.0 - PLAY_SATIETY_COST);
    approx(game.happiness, 100.0);
    approx(game.bond, 5.0 + PLAY_BOND);
    approx(
        game.weight,
        10.0 - PLAY_WEIGHT_BASE - 20.0 * PLAY_WEIGHT_PER_POINT,
    );
    approx(game.discipline, before_discipline + PLAY_DISCIPLINE);

    let mut aborted = healthy_child();
    aborted.finish_play(5, false);
    approx(aborted.energy, 100.0 - PLAY_ABORT_ENERGY_COST);
}

#[test]
fn sanitize_clamps_values_and_repairs_consistency() {
    let mut game = Game::new("Mochi", 0, 1);
    game.age = 120.0;
    game.satiety = 500.0;
    game.happiness = -20.0;
    game.species = Species::Spark;
    game.cooldowns = [500.0, -3.0, 0.0, 0.0];
    game.generation = 0;
    game.sanitize();

    assert_eq!(game.stage, Stage::Baby);
    assert_eq!(game.species, Species::None);
    assert_eq!(game.satiety, 100.0);
    assert_eq!(game.happiness, 0.0);
    assert_eq!(game.cooldowns, [120.0, 0.0, 0.0, 0.0]);
    assert_eq!(game.generation, 1);
}

#[test]
fn durations_are_human_readable() {
    assert_eq!(format_age(59.0), "59s");
    assert_eq!(format_age(90.0), "1m");
    assert_eq!(format_age(3_700.0), "1h 01m");
    assert_eq!(format_age(90_000.0), "1d 01h");
    assert_eq!(format_span(42), "42s");
    assert_eq!(format_span(125), "2m");
    assert_eq!(format_span(7_500), "2h 05m");
}

#[test]
fn mini_game_spawns_and_moves_items() {
    let mut game = MiniGame::new();
    let mut rng = Rng::from_seed(3);
    let result = game.tick(0.1, &mut rng);
    assert!(result.is_none());
    assert_eq!(game.items.len(), 1);
    approx(game.items[0].y, 0.32);
    assert!(game.time_left() < DURATION);
}

#[test]
fn catching_items_changes_the_score() {
    let mut rng = Rng::from_seed(3);
    let mut game = MiniGame::new();
    game.items.push(Item {
        col: game.player,
        y: ROWS - 0.01,
        kind: ItemKind::Fruit,
    });
    game.tick(0.05, &mut rng);
    assert_eq!(game.score, ItemKind::Fruit.value());
    assert!(game.items.is_empty());

    game.player = 0;
    game.score = 5;
    game.items.push(Item {
        col: 0,
        y: ROWS - 0.01,
        kind: ItemKind::Rock,
    });
    game.tick(0.05, &mut rng);
    assert_eq!(game.score, 2);
    assert_eq!(game.last_catch, Some(ItemKind::Rock));

    game.score = 0;
    game.items.push(Item {
        col: 0,
        y: ROWS - 0.01,
        kind: ItemKind::Rock,
    });
    game.tick(0.05, &mut rng);
    assert_eq!(game.score, 0);
}

#[test]
fn the_basket_moves_one_column_per_direction_step() {
    let mut game = MiniGame::new();
    let start = game.player;
    game.move_left();
    assert_eq!(game.player, start - 1);
    game.move_right();
    game.move_right();
    assert_eq!(game.player, start + 1);
}

#[test]
fn missed_items_are_removed_without_reward() {
    let mut rng = Rng::from_seed(3);
    let mut game = MiniGame::new();
    game.items.push(Item {
        col: (game.player + 1) % COLUMNS,
        y: ROWS - 0.01,
        kind: ItemKind::Star,
    });
    game.tick(0.05, &mut rng);
    assert_eq!(game.score, 0);
    assert!(game.items.is_empty());
}

#[test]
fn player_stays_on_the_board() {
    let mut game = MiniGame::new();
    for _ in 0..20 {
        game.move_left();
    }
    assert_eq!(game.player, 0);
    for _ in 0..20 {
        game.move_right();
    }
    assert_eq!(game.player, COLUMNS - 1);
}

#[test]
fn mini_game_finishes_after_its_duration() {
    let mut rng = Rng::from_seed(3);
    let mut game = MiniGame::new();
    let mut summary = None;
    for _ in 0..300 {
        summary = game.tick(0.1, &mut rng);
        if summary.is_some() {
            break;
        }
    }
    let summary = summary.expect("the game should end");
    assert!(summary.completed);
    assert_eq!(game.time_left(), 0.0);
}

#[test]
fn aborting_keeps_the_current_score() {
    let mut game = MiniGame::new();
    game.score = 9;
    let summary = game.abort();
    assert_eq!(summary.score, 9);
    assert!(!summary.completed);
}

#[test]
fn combo_builds_bonus_points_and_a_rock_resets_it() {
    let mut rng = Rng::from_seed(3);
    let mut game = MiniGame::new();
    let catches = [
        ItemKind::Fruit,
        ItemKind::Fruit,
        ItemKind::Fruit,
        ItemKind::Fruit,
        ItemKind::Star,
        ItemKind::Fruit,
        ItemKind::Rock,
        ItemKind::Golden,
    ];
    for (index, kind) in catches.into_iter().enumerate() {
        game.items.push(Item {
            col: game.player,
            y: ROWS - 0.01,
            kind,
        });
        game.tick(0.05, &mut rng);
        if index == 5 {
            assert_eq!(game.score, 16);
            assert_eq!(game.combo, 6);
            assert_eq!(game.best_combo, 6);
        }
    }
    assert_eq!(game.score, 21);
    assert_eq!(game.combo, 1);
    assert_eq!(game.best_combo, 6);
    assert_eq!(game.fruit, 5);
    assert_eq!(game.stars, 1);
    assert_eq!(game.golden, 1);
    assert_eq!(game.rocks, 1);
}

#[test]
fn golden_stars_are_worth_eight_points() {
    assert_eq!(ItemKind::Golden.value(), 8);
    assert_eq!(ItemKind::Fruit.value(), 2);
    assert_eq!(ItemKind::Star.value(), 4);
    assert_eq!(ItemKind::Rock.value(), -3);
    assert!(ItemKind::Golden.is_catchable());
    assert!(!ItemKind::Rock.is_catchable());
}

#[test]
fn star_ratings_follow_score_thresholds_and_need_a_finished_round() {
    assert_eq!(rating_for(RATING_ONE - 1), 0);
    assert_eq!(rating_for(RATING_ONE), 1);
    assert_eq!(rating_for(RATING_TWO), 2);
    assert_eq!(rating_for(RATING_THREE), 3);
    assert_eq!(star_bar(0), "☆☆☆");
    assert_eq!(star_bar(2), "★★☆");
    assert_eq!(star_bar(3), "★★★");

    let mut game = MiniGame::new();
    game.score = RATING_THREE;
    let mut summary = game.abort();
    assert_eq!(summary.rating(), 0, "aborted rounds earn no stars");
    summary.completed = true;
    assert_eq!(summary.rating(), 3);
}

#[test]
fn a_finished_summary_keeps_its_counts() {
    let mut rng = Rng::from_seed(11);
    let mut game = MiniGame::new();
    let summary = loop {
        if let Some(summary) = game.tick(0.25, &mut rng) {
            break summary;
        }
    };
    assert!(summary.completed);
    assert_eq!(summary.rating(), rating_for(summary.score));
    assert_eq!(summary.score, game.score);
    assert_eq!(summary.fruit, game.fruit);
    assert_eq!(summary.stars, game.stars);
    assert_eq!(summary.golden, game.golden);
    assert_eq!(summary.rocks, game.rocks);
    assert_eq!(summary.best_combo, game.best_combo);
    assert!(summary.best_combo <= summary.fruit + summary.stars + summary.golden);
}

#[test]
fn star_rating_adds_happiness_above_the_base_play_cap() {
    let mut game = healthy_child();
    game.happiness = 0.0;
    game.finish_play(RATING_THREE, true);
    approx(game.happiness, PLAY_HAPPINESS_CAP + 3.0 * PLAY_STAR_BONUS);

    let mut no_stars = healthy_child();
    no_stars.happiness = 0.0;
    no_stars.finish_play(RATING_ONE - 1, true);
    approx(
        no_stars.happiness,
        PLAY_HAPPINESS_BASE + f64::from(RATING_ONE - 1) * PLAY_HAPPINESS_PER_POINT,
    );
}
