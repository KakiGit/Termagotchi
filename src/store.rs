use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::game::journal::{
    Journal, JournalStats, Keepsake, Stamp, WISH_SLOTS, Wish, WishKind, find_badge,
};
use crate::game::star_signs::{KeepsakeStar, STAR_SIGN_COUNT, StarSign, StarSigns};
use crate::game::wardrobe::{TrinketId, TrinketSlot, Wardrobe, find_trinket};
use crate::game::{
    CD_MEDICINE, CD_PET, CD_TRAIN, CD_TREAT, COOLDOWN_SLOTS, DeathCause, Game, Species, SpriteSet,
    Stage,
};
use crate::rng::Rng;

const MAGIC: &str = "TERMAGOTCHI";
const VERSION: &str = "5";

#[derive(Debug)]
pub struct Saved {
    pub game: Game,
    pub journal: Journal,
    pub saved_at: u64,
}

#[derive(Debug)]
pub enum LoadOutcome {
    Missing,
    Loaded(Saved),
    Corrupt {
        message: String,
        backup: Option<Saved>,
    },
}

enum ReadError {
    Missing,
    Invalid(String),
}

#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn from_env() -> Self {
        if let Some(path) = env::var_os("TERMAGOTCHI_SAVE").filter(|v| !v.is_empty()) {
            return Self::new(path);
        }
        let data_home = data_home();
        Self::new(data_home.join("termagotchi").join("save.txt"))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Community models live in a `models/` folder beside the save file.
    pub fn models_dir(&self) -> PathBuf {
        self.path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .join("models")
    }

    pub fn load(&self) -> LoadOutcome {
        match read_saved(&self.path) {
            Ok(saved) => LoadOutcome::Loaded(saved),
            Err(ReadError::Missing) => LoadOutcome::Missing,
            Err(ReadError::Invalid(message)) => LoadOutcome::Corrupt {
                message,
                backup: read_saved(&with_suffix(&self.path, ".bak")).ok(),
            },
        }
    }

    pub fn save(&self, game: &Game, journal: &Journal, saved_at: u64) -> io::Result<()> {
        if let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }

        let temp = with_suffix(&self.path, ".tmp");
        let backup = with_suffix(&self.path, ".bak");
        write_synced(&temp, encode(game, journal, saved_at).as_bytes())?;
        self.rotate_backup(&backup)?;
        replace_file(&temp, &self.path)
    }

    #[cfg(test)]
    fn with_suffix(&self, suffix: &str) -> PathBuf {
        with_suffix(&self.path, suffix)
    }

    fn rotate_backup(&self, backup: &Path) -> io::Result<()> {
        let Ok(existing) = fs::read_to_string(&self.path) else {
            return Ok(());
        };
        if decode(&existing).is_err() {
            return Ok(());
        }
        fs::copy(&self.path, backup)?;
        Ok(())
    }
}

fn data_home() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|home| PathBuf::from(home).join(".local").join("share"))
        })
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn default_path() -> PathBuf {
    Store::from_env().path
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

fn read_saved(path: &Path) -> Result<Saved, ReadError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Err(ReadError::Missing),
        Err(error) => return Err(ReadError::Invalid(format!("cannot read file: {error}"))),
    };
    decode(&text).map_err(ReadError::Invalid)
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(windows))]
fn replace_file(temp: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(temp, destination)
}

#[cfg(windows)]
fn replace_file(temp: &Path, destination: &Path) -> io::Result<()> {
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(temp, destination)
}

fn encode(game: &Game, journal: &Journal, saved_at: u64) -> String {
    let mut body = String::new();
    add(&mut body, "saved_at", saved_at);
    add(&mut body, "name", hex_encode(&game.name));
    add(&mut body, "stage", game.stage.token());
    add(&mut body, "species", game.species.token());
    add(&mut body, "sprite_set", game.sprite_set.token());
    if let Some(model) = game.custom_model() {
        add(&mut body, "custom_model", hex_encode(model));
    }
    add(&mut body, "age", float(game.age));
    add(&mut body, "generation", game.generation);
    add(&mut body, "satiety", float(game.satiety));
    add(&mut body, "happiness", float(game.happiness));
    add(&mut body, "energy", float(game.energy));
    add(&mut body, "hygiene", float(game.hygiene));
    add(&mut body, "health", float(game.health));
    add(&mut body, "bond", float(game.bond));
    add(&mut body, "discipline", float(game.discipline));
    add(&mut body, "weight", float(game.weight));
    add(&mut body, "illness", float(game.illness));
    add(&mut body, "sick", u8::from(game.sick));
    add(&mut body, "care_mistakes", game.care_mistakes);
    add(&mut body, "neglect_secs", float(game.neglect_secs));
    add(&mut body, "asleep", u8::from(game.asleep));
    add(&mut body, "alive", u8::from(game.alive));
    add(
        &mut body,
        "death",
        game.death.map_or("none", DeathCause::token),
    );
    add(&mut body, "cd_treat", float(game.cooldowns[CD_TREAT]));
    add(&mut body, "cd_medicine", float(game.cooldowns[CD_MEDICINE]));
    add(&mut body, "cd_train", float(game.cooldowns[CD_TRAIN]));
    add(&mut body, "cd_pet", float(game.cooldowns[CD_PET]));
    add(&mut body, "rng_state", game.rng.state);
    add(&mut body, "hatch_seed", game.hatch_seed);
    encode_journal(&mut body, journal);

    let sum = checksum(body.as_bytes());
    format!("{MAGIC} {VERSION} {sum:016x}\n{body}")
}

fn encode_journal(body: &mut String, journal: &Journal) {
    add(body, "j_xp", journal.xp);
    add(body, "j_wish_cursor", journal.wish_cursor);
    for (slot, wish) in journal.wishes.iter().enumerate() {
        add(body, &format!("j_wish_{slot}_kind"), wish.kind.token());
        add(body, &format!("j_wish_{slot}_base"), wish.baseline);
    }
    let stats = &journal.stats;
    add(body, "j_meals", stats.meals);
    add(body, "j_treats", stats.treats);
    add(body, "j_cleans", stats.cleans);
    add(body, "j_training", stats.training);
    add(body, "j_pats", stats.pats);
    add(body, "j_recoveries", stats.recoveries);
    add(body, "j_games_finished", stats.games_finished);
    add(body, "j_fruit_caught", stats.fruit_caught);
    add(body, "j_stars_caught", stats.stars_caught);
    add(body, "j_golden_caught", stats.golden_caught);
    add(body, "j_best_combo", stats.best_combo);
    add(body, "j_best_score", stats.best_score);
    add(body, "j_clean_games", stats.clean_games);
    add(body, "j_hatches", stats.hatches);
    add(body, "j_perfect_adults", stats.perfect_adults);
    add(body, "j_generations", stats.generations);
    add(body, "j_elders_raised", stats.elders_raised);
    add(body, "j_species_seen", stats.species_seen);
    add(body, "j_looks_seen", stats.looks_seen);
    add(body, "j_wishes_done", stats.wishes_done);
    add(body, "j_unlocked", encode_stamps(&journal.unlocked));
    add(body, "j_keepsakes", encode_keepsakes(&journal.keepsakes));
    add(
        body,
        "j_keepsake_stars",
        encode_keepsake_stars(&journal.keepsakes),
    );
    encode_star_signs(body, &journal.star_signs);
    add(
        body,
        "j_trinkets_seen",
        encode_trinkets(&journal.wardrobe.seen),
    );
    for slot in TrinketSlot::ALL {
        let token = journal
            .wardrobe
            .equipped_in(slot)
            .map_or("-", |id| id.token());
        add(body, &format!("j_trinket_{}", slot.token()), token);
    }
}

fn encode_trinkets(trinkets: &[TrinketId]) -> String {
    if trinkets.is_empty() {
        return "-".to_string();
    }
    trinkets
        .iter()
        .map(|id| id.token())
        .collect::<Vec<_>>()
        .join(",")
}

fn encode_stamps(stamps: &[Stamp]) -> String {
    if stamps.is_empty() {
        return "-".to_string();
    }
    stamps
        .iter()
        .map(|stamp| format!("{}:{}", stamp.badge, stamp.tier))
        .collect::<Vec<_>>()
        .join(",")
}

fn encode_keepsakes(keepsakes: &[Keepsake]) -> String {
    if keepsakes.is_empty() {
        return "-".to_string();
    }
    keepsakes
        .iter()
        .map(|kept| {
            format!(
                "{},{},{},{},{},{},{}",
                hex_encode(&kept.name),
                kept.generation,
                kept.species.token(),
                kept.stage.token(),
                kept.palette,
                kept.age_secs,
                kept.death.token()
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// Star labels live in their own optional field so the original keepsake
/// record keeps its seven-column shape for older v5 readers.
fn encode_keepsake_stars(keepsakes: &[Keepsake]) -> String {
    if keepsakes.is_empty() {
        return "-".to_string();
    }
    keepsakes
        .iter()
        .map(|kept| {
            kept.star.map_or_else(
                || "-".to_string(),
                |star| {
                    format!(
                        "{},{},{}",
                        star.sign.def().token,
                        star.ordinal,
                        if star.principal { 1 } else { 0 }
                    )
                },
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn encode_star_signs(body: &mut String, signs: &StarSigns) {
    let lit = signs
        .lit()
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    add(body, "j_star_lit", lit);
    add(
        body,
        "j_star_active",
        signs.active().map_or("-", |sign| sign.def().token),
    );
    add(body, "j_star_generation", signs.last_generation());
}

fn decode(text: &str) -> Result<Saved, String> {
    let (header, body) = text
        .split_once('\n')
        .ok_or_else(|| "missing header".to_string())?;
    verify_header(header, body)?;
    let fields = parse_fields(body)?;
    build_saved(&fields)
}

fn verify_header(header: &str, body: &str) -> Result<u32, String> {
    let mut parts = header.split_whitespace();
    let magic = parts
        .next()
        .ok_or_else(|| "not a Termagotchi save".to_string())?;
    let version = parts
        .next()
        .ok_or_else(|| "not a Termagotchi save".to_string())?;
    if version != VERSION {
        if matches!(magic, MAGIC | "HATCHWICK") {
            return Err(
                "This save is not compatible with this version. Please start a new save."
                    .to_string(),
            );
        }
        return Err("not a Termagotchi save".to_string());
    }
    let sum_text = parts.next().ok_or_else(|| "missing checksum".to_string())?;
    if parts.next().is_some() {
        return Err("malformed header".to_string());
    }
    let expected = u64::from_str_radix(sum_text, 16).map_err(|_| "invalid checksum".to_string())?;
    if checksum(body.as_bytes()) != expected {
        return Err("checksum mismatch".to_string());
    }
    Ok(5)
}

fn parse_fields(body: &str) -> Result<HashMap<&str, &str>, String> {
    let mut fields = HashMap::new();
    for line in body.lines().filter(|line| !line.is_empty()) {
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| "malformed field".to_string())?;
        if key.is_empty() {
            return Err("empty field name".to_string());
        }
        if fields.insert(key, value).is_some() {
            return Err(format!("duplicate field: {key}"));
        }
    }
    Ok(fields)
}

fn build_saved(fields: &HashMap<&str, &str>) -> Result<Saved, String> {
    macro_rules! get {
        ($key:literal) => {
            fields
                .get($key)
                .copied()
                .ok_or_else(|| format!("missing field: {}", $key))?
        };
    }

    let name = decode_hex(get!("name"))?;
    if !valid_name(&name) {
        return Err("invalid pet name".to_string());
    }
    let stage = Stage::from_token(get!("stage")).ok_or_else(|| "invalid stage".to_string())?;
    let species =
        Species::from_token(get!("species")).ok_or_else(|| "invalid species".to_string())?;
    let alive = parse_bool(get!("alive"), "alive")?;
    let death = parse_death(get!("death"))?;
    match (alive, death) {
        (true, Some(_)) => return Err("living pet has a death cause".to_string()),
        (false, None) => return Err("dead pet has no death cause".to_string()),
        _ => {}
    }

    let mut cooldowns = [0.0; COOLDOWN_SLOTS];
    cooldowns[CD_TREAT] = parse_f64(get!("cd_treat"), "cd_treat")?;
    cooldowns[CD_MEDICINE] = parse_f64(get!("cd_medicine"), "cd_medicine")?;
    cooldowns[CD_TRAIN] = parse_f64(get!("cd_train"), "cd_train")?;
    cooldowns[CD_PET] = parse_f64(get!("cd_pet"), "cd_pet")?;

    let rng_state = parse_u64(get!("rng_state"), "rng_state")?;
    let hatch_seed = parse_u64(get!("hatch_seed"), "hatch_seed")?;

    let mut game = Game {
        name,
        stage,
        species,
        age: parse_f64(get!("age"), "age")?,
        generation: parse_u32(get!("generation"), "generation")?,
        satiety: parse_f64(get!("satiety"), "satiety")?,
        happiness: parse_f64(get!("happiness"), "happiness")?,
        energy: parse_f64(get!("energy"), "energy")?,
        hygiene: parse_f64(get!("hygiene"), "hygiene")?,
        health: parse_f64(get!("health"), "health")?,
        bond: parse_f64(get!("bond"), "bond")?,
        discipline: parse_f64(get!("discipline"), "discipline")?,
        weight: parse_f64(get!("weight"), "weight")?,
        illness: parse_f64(get!("illness"), "illness")?,
        sick: parse_bool(get!("sick"), "sick")?,
        care_mistakes: parse_u32(get!("care_mistakes"), "care_mistakes")?,
        neglect_secs: parse_f64(get!("neglect_secs"), "neglect_secs")?,
        asleep: parse_bool(get!("asleep"), "asleep")?,
        alive,
        death,
        cooldowns,
        rng: Rng::from_state(rng_state),
        hatch_seed,
        palette: 0,
        sprite_set: fields
            .get("sprite_set")
            .and_then(|value| SpriteSet::from_token(value))
            .unwrap_or(SpriteSet::Classic),
        custom_model: fields
            .get("custom_model")
            .map(|value| decode_hex(value))
            .transpose()?
            .filter(|value| !value.is_empty()),
    };
    game.sanitize();
    Ok(Saved {
        game,
        journal: parse_journal(fields)?,
        saved_at: parse_u64(get!("saved_at"), "saved_at")?,
    })
}

fn need<'a>(fields: &HashMap<&'a str, &'a str>, key: &str) -> Result<&'a str, String> {
    fields
        .get(key)
        .copied()
        .ok_or_else(|| format!("missing field: {key}"))
}

fn parse_journal(fields: &HashMap<&str, &str>) -> Result<Journal, String> {
    let mut keepsakes = parse_keepsakes(need(fields, "j_keepsakes")?)?;
    if let Some(text) = fields.get("j_keepsake_stars") {
        let stars = parse_keepsake_stars(text)?;
        if stars.len() != keepsakes.len() {
            return Err("keepsake star labels do not match keepsakes".to_string());
        }
        for (kept, star) in keepsakes.iter_mut().zip(stars) {
            kept.star = star;
        }
    }
    let stats = JournalStats {
        meals: parse_u32(need(fields, "j_meals")?, "j_meals")?,
        treats: parse_u32(need(fields, "j_treats")?, "j_treats")?,
        cleans: parse_u32(need(fields, "j_cleans")?, "j_cleans")?,
        training: parse_u32(need(fields, "j_training")?, "j_training")?,
        pats: parse_u32(need(fields, "j_pats")?, "j_pats")?,
        recoveries: parse_u32(need(fields, "j_recoveries")?, "j_recoveries")?,
        games_finished: parse_u32(need(fields, "j_games_finished")?, "j_games_finished")?,
        fruit_caught: parse_u32(need(fields, "j_fruit_caught")?, "j_fruit_caught")?,
        stars_caught: parse_u32(need(fields, "j_stars_caught")?, "j_stars_caught")?,
        golden_caught: parse_u32(need(fields, "j_golden_caught")?, "j_golden_caught")?,
        best_combo: parse_u32(need(fields, "j_best_combo")?, "j_best_combo")?,
        best_score: parse_u32(need(fields, "j_best_score")?, "j_best_score")?,
        clean_games: parse_u32(need(fields, "j_clean_games")?, "j_clean_games")?,
        hatches: parse_u32(need(fields, "j_hatches")?, "j_hatches")?,
        perfect_adults: parse_u32(need(fields, "j_perfect_adults")?, "j_perfect_adults")?,
        generations: parse_u32(need(fields, "j_generations")?, "j_generations")?,
        elders_raised: parse_u32(need(fields, "j_elders_raised")?, "j_elders_raised")?,
        species_seen: parse_u8(need(fields, "j_species_seen")?, "j_species_seen")?,
        looks_seen: parse_u32(need(fields, "j_looks_seen")?, "j_looks_seen")?,
        wishes_done: parse_u32(need(fields, "j_wishes_done")?, "j_wishes_done")?,
    };

    let mut wishes = [Wish {
        kind: WishKind::CatchStars,
        baseline: 0,
    }; WISH_SLOTS];
    for (slot, wish) in wishes.iter_mut().enumerate() {
        let kind_key = format!("j_wish_{slot}_kind");
        let base_key = format!("j_wish_{slot}_base");
        let kind = WishKind::from_token(need(fields, &kind_key)?)
            .ok_or_else(|| format!("invalid wish kind: {kind_key}"))?;
        wish.kind = kind;
        wish.baseline = parse_u32(need(fields, &base_key)?, &base_key)?;
    }

    let mut journal = Journal {
        stats,
        unlocked: parse_stamps(need(fields, "j_unlocked")?)?,
        keepsakes,
        star_signs: parse_star_signs(fields)?,
        wardrobe: parse_wardrobe(fields)?,
        xp: parse_u64(need(fields, "j_xp")?, "j_xp")?,
        wishes,
        wish_cursor: parse_u32(need(fields, "j_wish_cursor")?, "j_wish_cursor")? as usize,
        last_level: 1,
        pending_rewards: Vec::new(),
    };
    journal.sanitize();
    Ok(journal)
}

fn parse_star_signs(fields: &HashMap<&str, &str>) -> Result<StarSigns, String> {
    // These keys were added after save format v5 shipped. A save without them
    // simply starts its star collection with the next farewell.
    let Some(lit_text) = fields.get("j_star_lit") else {
        return Ok(StarSigns::new());
    };
    let counts: Vec<&str> = lit_text.split(',').collect();
    if counts.len() != STAR_SIGN_COUNT {
        return Err("invalid star sign progress".to_string());
    }
    let mut lit = [0; STAR_SIGN_COUNT];
    for (count, text) in lit.iter_mut().zip(counts) {
        *count = parse_u32(text, "j_star_lit")?;
    }
    let active = match fields.get("j_star_active").copied().unwrap_or("-") {
        "-" => None,
        token => Some(StarSign::from_token(token).ok_or_else(|| "invalid star sign".to_string())?),
    };
    let generation = fields
        .get("j_star_generation")
        .map_or(Ok(0), |text| parse_u32(text, "j_star_generation"))?;
    Ok(StarSigns::from_saved(lit, active, generation))
}

fn parse_wardrobe(fields: &HashMap<&str, &str>) -> Result<Wardrobe, String> {
    let seen = parse_trinket_list(need(fields, "j_trinkets_seen")?);
    let mut equipped = [None; TrinketSlot::ALL.len()];
    for slot in TrinketSlot::ALL {
        let key = format!("j_trinket_{}", slot.token());
        let value = need(fields, &key)?;
        if let Some(def) = find_trinket(value) {
            equipped[slot.index()] = Some(def.id);
        }
    }
    Ok(Wardrobe { seen, equipped })
}

fn parse_trinket_list(text: &str) -> Vec<TrinketId> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .filter_map(|token| find_trinket(token).map(|def| def.id))
        .collect()
}

fn parse_stamps(text: &str) -> Result<Vec<Stamp>, String> {
    if text == "-" {
        return Ok(Vec::new());
    }
    text.split(',')
        .map(|entry| {
            let (id, tier) = entry
                .split_once(':')
                .ok_or_else(|| "invalid badge stamp".to_string())?;
            let def = find_badge(id).ok_or_else(|| format!("unknown badge: {id}"))?;
            let tier: u8 = tier.parse().map_err(|_| "invalid badge tier".to_string())?;
            Ok(Stamp {
                badge: def.id,
                tier,
            })
        })
        .collect()
}

fn parse_keepsakes(text: &str) -> Result<Vec<Keepsake>, String> {
    if text == "-" {
        return Ok(Vec::new());
    }
    text.split(';')
        .map(|entry| {
            let parts: Vec<&str> = entry.split(',').collect();
            if parts.len() != 7 {
                return Err("invalid keepsake".to_string());
            }
            let name = decode_hex(parts[0])?;
            if !valid_name(&name) {
                return Err("invalid keepsake name".to_string());
            }
            let generation = parse_u32(parts[1], "keepsake generation")?;
            let species = Species::from_token(parts[2])
                .ok_or_else(|| "invalid keepsake species".to_string())?;
            let stage =
                Stage::from_token(parts[3]).ok_or_else(|| "invalid keepsake stage".to_string())?;
            let palette = parse_u8(parts[4], "keepsake palette")?;
            let age_secs = parse_u64(parts[5], "keepsake age")?;
            let death = DeathCause::from_token(parts[6])
                .ok_or_else(|| "invalid keepsake cause".to_string())?;
            Ok(Keepsake {
                name,
                generation,
                species,
                stage,
                palette,
                age_secs,
                death,
                star: None,
            })
        })
        .collect()
}

fn parse_keepsake_stars(text: &str) -> Result<Vec<Option<KeepsakeStar>>, String> {
    if text == "-" {
        return Ok(Vec::new());
    }
    text.split(';')
        .map(|entry| {
            if entry == "-" {
                return Ok(None);
            }
            let parts: Vec<&str> = entry.split(',').collect();
            if parts.len() != 3 {
                return Err("invalid keepsake star".to_string());
            }
            let sign = StarSign::from_token(parts[0])
                .ok_or_else(|| "invalid keepsake star".to_string())?;
            let ordinal = parse_u32(parts[1], "keepsake star")?;
            let principal = match parts[2] {
                "0" => false,
                "1" => true,
                _ => return Err("invalid keepsake star".to_string()),
            };
            Ok(Some(KeepsakeStar {
                sign,
                ordinal,
                principal,
            }))
        })
        .collect()
}

fn parse_bool(text: &str, key: &str) -> Result<bool, String> {
    match text {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(format!("invalid boolean: {key}")),
    }
}

fn parse_death(text: &str) -> Result<Option<DeathCause>, String> {
    if text == "none" {
        return Ok(None);
    }
    DeathCause::from_token(text)
        .map(Some)
        .ok_or_else(|| "invalid death cause".to_string())
}

fn parse_f64(text: &str, key: &str) -> Result<f64, String> {
    let value: f64 = text.parse().map_err(|_| format!("invalid number: {key}"))?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(format!("non-finite number: {key}"))
    }
}

fn parse_u8(text: &str, key: &str) -> Result<u8, String> {
    text.parse().map_err(|_| format!("invalid integer: {key}"))
}

fn parse_u32(text: &str, key: &str) -> Result<u32, String> {
    text.parse().map_err(|_| format!("invalid integer: {key}"))
}

fn parse_u64(text: &str, key: &str) -> Result<u64, String> {
    text.parse().map_err(|_| format!("invalid integer: {key}"))
}

fn add(body: &mut String, key: &str, value: impl std::fmt::Display) {
    let _ = writeln!(body, "{key}={value}");
}

fn float(value: f64) -> String {
    format!("{value:.4}")
}

fn valid_name(name: &str) -> bool {
    let count = name.chars().count();
    (1..=12).contains(&count)
        && !name.trim().is_empty()
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '_')
}

fn hex_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for byte in text.as_bytes() {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn decode_hex(text: &str) -> Result<String, String> {
    if !text.len().is_multiple_of(2) {
        return Err("invalid name encoding".to_string());
    }
    let mut bytes = Vec::with_capacity(text.len() / 2);
    for pair in text.as_bytes().as_chunks::<2>().0 {
        let pair = std::str::from_utf8(pair).map_err(|_| "invalid name encoding".to_string())?;
        let byte = u8::from_str_radix(pair, 16).map_err(|_| "invalid name encoding".to_string())?;
        bytes.push(byte);
    }
    String::from_utf8(bytes).map_err(|_| "name is not valid text".to_string())
}

fn checksum(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests;
