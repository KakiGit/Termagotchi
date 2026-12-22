//! Interactive debug console for development builds.
//!
//! Enabled automatically in debug builds (`cfg(debug_assertions)`) or in any
//! build when `TERMAGOTCHI_DEBUG=1` is set. Press `F2` from the main screen to
//! open it. Commands can switch the sprite family, life stage/species, adjust
//! or fill the pet's stats, and start the next generation. Tab completes
//! commands and argument values.

use std::collections::VecDeque;

use crossterm::event::{KeyCode, KeyEvent};

use crate::game::balance::{ADULT_END, BABY_END, CHILD_END, HATCH_AGE, TEEN_END};
use crate::game::{Game, Species, SpriteSet, Stage};

const MAX_LOG: usize = 10;
const MAX_INPUT: usize = 80;

const MODEL_ARGS: &[&str] = &[
    "classic", "floaty", "ember", "tide", "sprout", "next", "prev",
];
const STAGE_ARGS: &[&str] = &[
    "egg", "baby", "child", "teen", "adult", "elder", "next", "prev",
];
const SPECIES_ARGS: &[&str] = &["none", "dewdrop", "spark", "pebble"];
const TOGGLE_ARGS: &[&str] = &["on", "off"];
const STAT_NAMES: &[&str] = &[
    "satiety",
    "happiness",
    "energy",
    "hygiene",
    "health",
    "bond",
    "discipline",
    "weight",
    "illness",
];
const SET_KEYS: &[&str] = &[
    "model",
    "family",
    "stage",
    "species",
    "sick",
    "asleep",
    "satiety",
    "happiness",
    "energy",
    "hygiene",
    "health",
    "bond",
    "discipline",
    "weight",
    "illness",
];

struct CommandSpec {
    name: &'static str,
    args: &'static [&'static str],
}

const COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        name: "help",
        args: &[],
    },
    CommandSpec {
        name: "model",
        args: MODEL_ARGS,
    },
    CommandSpec {
        name: "family",
        args: MODEL_ARGS,
    },
    CommandSpec {
        name: "stage",
        args: STAGE_ARGS,
    },
    CommandSpec {
        name: "species",
        args: SPECIES_ARGS,
    },
    CommandSpec {
        name: "sick",
        args: TOGGLE_ARGS,
    },
    CommandSpec {
        name: "asleep",
        args: TOGGLE_ARGS,
    },
    CommandSpec {
        name: "fill",
        args: &[],
    },
    CommandSpec {
        name: "age",
        args: &[],
    },
    CommandSpec {
        name: "status",
        args: &[],
    },
    CommandSpec {
        name: "set",
        args: SET_KEYS,
    },
    CommandSpec {
        name: "newgen",
        args: &[],
    },
];

/// An app-level side effect requested by a console command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DebugAction {
    NewGeneration,
}

#[derive(Debug, Default)]
pub struct DebugConsole {
    open: bool,
    input: String,
    log: VecDeque<String>,
}

pub fn enabled() -> bool {
    cfg!(debug_assertions)
        || std::env::var_os("TERMAGOTCHI_DEBUG").is_some_and(|value| !value.is_empty())
}

impl DebugConsole {
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn input(&self) -> &str {
        &self.input
    }

    pub(crate) fn recent_log(&self, count: usize) -> impl Iterator<Item = &str> {
        let skip = self.log.len().saturating_sub(count);
        self.log.iter().skip(skip).map(String::as_str)
    }

    pub(crate) fn open(&mut self) {
        self.open = true;
        self.input.clear();
        if self.log.is_empty() {
            self.push("Debug console ready. Type help.");
        }
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.input.clear();
    }

    fn push(&mut self, message: impl Into<String>) {
        self.log.push_back(message.into());
        while self.log.len() > MAX_LOG {
            self.log.pop_front();
        }
    }

    /// Handle a key while the console is open.
    pub(crate) fn handle_key(&mut self, key: KeyEvent, game: &mut Game) -> Option<DebugAction> {
        match key.code {
            KeyCode::F(2) | KeyCode::Esc => {
                self.close();
                None
            }
            KeyCode::Tab => {
                self.complete();
                None
            }
            KeyCode::Enter => {
                let line = self.input.trim().to_string();
                self.input.clear();
                if line.is_empty() {
                    return None;
                }
                let reply = execute(&line, game);
                self.push(format!("> {line}"));
                self.push(reply);
                debug_action(&line)
            }
            KeyCode::Backspace => {
                self.input.pop();
                None
            }
            KeyCode::Char(ch)
                if (ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '_' | '-' | '.'))
                    && self.input.chars().count() < MAX_INPUT =>
            {
                self.input.push(ch.to_ascii_lowercase());
                None
            }
            _ => None,
        }
    }

    fn complete(&mut self) {
        let token_start = self.input.rfind(' ').map_or(0, |index| index + 1);
        let prefix = self.input[token_start..].to_string();
        let before = &self.input[..token_start];
        let mut words = before.split_whitespace();
        let first = words.next();
        let second = words.next();
        let third = words.next();

        let candidates: Vec<&str> = match (first, second, third) {
            (None, _, _) => COMMANDS
                .iter()
                .map(|command| command.name)
                .chain(STAT_NAMES.iter().copied())
                .collect(),
            (Some(name), None, _) => command_args(name, None).to_vec(),
            (Some("set"), Some(key), None) => command_args("set", Some(key)).to_vec(),
            _ => Vec::new(),
        };
        let matches: Vec<&str> = candidates
            .into_iter()
            .filter(|candidate| candidate.starts_with(&prefix))
            .collect();
        let Some(&first_match) = matches.first() else {
            self.push(format!("no completion for '{prefix}'"));
            return;
        };

        let completing_command = first.is_none();
        if matches.len() == 1 {
            self.input.truncate(token_start);
            self.input.push_str(first_match);
            if completing_command && !command_args(first_match, None).is_empty() {
                self.input.push(' ');
            }
            return;
        }

        let common = common_prefix(&matches);
        if common.len() > prefix.len() {
            self.input.truncate(token_start);
            self.input.push_str(common);
        } else {
            self.push(format!("matches: {}", matches.join(" ")));
        }
    }
}

fn command_args(name: &str, key: Option<&str>) -> &'static [&'static str] {
    match (name, key) {
        ("set", Some(key)) => match key {
            "model" | "family" => MODEL_ARGS,
            "stage" => STAGE_ARGS,
            "species" => SPECIES_ARGS,
            "sick" | "asleep" => TOGGLE_ARGS,
            _ => &[],
        },
        ("set", None) => SET_KEYS,
        _ => COMMANDS
            .iter()
            .find(|command| command.name == name)
            .map_or(&[], |command| command.args),
    }
}

fn common_prefix<'a>(words: &'a [&'a str]) -> &'a str {
    let Some(first) = words.first() else {
        return "";
    };
    let mut end = first.len();
    for word in &words[1..] {
        end = end.min(word.len());
        while first.as_bytes()[..end] != word.as_bytes()[..end] {
            end -= 1;
        }
    }
    &first[..end]
}

fn debug_action(line: &str) -> Option<DebugAction> {
    match line.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["newgen" | "nextgen" | "generation"] => Some(DebugAction::NewGeneration),
        _ => None,
    }
}

/// Compact live status line for the console overlay.
pub(crate) fn status_line(game: &Game) -> String {
    format!(
        "{}/{} {} sat{:.0} hap{:.0} eng{:.0} hyg{:.0} hp{:.0} bnd{:.0} dis{:.0} wt{:.1} ill{:.0}",
        game.sprite_set().label(),
        game.stage.label(),
        game.species.label(),
        game.satiety,
        game.happiness,
        game.energy,
        game.hygiene,
        game.health,
        game.bond,
        game.discipline,
        game.weight,
        game.illness,
    )
}

const HELP: &str = "model <classic|floaty|ember|tide|sprout|next|prev>\n\
stage <egg|baby|child|teen|adult|elder|next|prev>\n\
species <none|dewdrop|spark|pebble>  sick/asleep <on|off>\n\
stats: satiety(sat) happiness(hap) energy(eng) hygiene(hyg)\n\
       health(hp) bond(bnd) discipline(dis) weight(wt) illness(ill)\n\
use: <stat> <value>, fill, age <seconds>, status, set <key> <value>\n\
newgen passes this companion away and starts the next generation; tab completes commands and values";

pub(crate) fn execute(line: &str, game: &mut Game) -> String {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() {
        [] => String::new(),
        ["help"] => HELP.to_string(),
        ["model" | "family", rest @ ..] => set_model(game, rest),
        ["stage", rest @ ..] => set_stage(game, rest),
        ["species", rest @ ..] => set_species(game, rest),
        ["fill"] => {
            game.satiety = 100.0;
            game.happiness = 100.0;
            game.energy = 100.0;
            game.hygiene = 100.0;
            game.health = 100.0;
            game.bond = 100.0;
            game.discipline = 100.0;
            game.illness = 0.0;
            game.sick = false;
            game.weight = 6.0;
            game.sanitize();
            "stats filled to 100 (weight 6.0)".to_string()
        }
        ["sick" | "asleep", rest @ ..] => set_toggle(parts[0], rest, game),
        ["set", key, rest @ ..] => match *key {
            "model" | "family" => set_model(game, rest),
            "stage" => set_stage(game, rest),
            "species" => set_species(game, rest),
            "sick" | "asleep" => set_toggle(key, rest, game),
            stat => match normalize_stat(stat) {
                Some(stat) => set_stat(stat, rest, game),
                None => format!("unknown stat '{stat}' - try help"),
            },
        },
        ["age", rest @ ..] => set_age(game, rest),
        ["status"] => status_line(game),
        ["newgen" | "nextgen" | "generation"] => format!(
            "farewell to {} (generation {}); generation {} comes after the ceremony",
            game.name,
            game.generation,
            game.generation.saturating_add(1)
        ),
        [stat, rest @ ..] if normalize_stat(stat).is_some() => {
            set_stat(normalize_stat(stat).unwrap_or(stat), rest, game)
        }
        [other, ..] => format!("unknown command '{other}' - try help"),
    }
}

fn set_model(game: &mut Game, args: &[&str]) -> String {
    let arg = args.first().copied().unwrap_or("");
    let set = match arg {
        "next" => game.sprite_set().step(1),
        "prev" | "back" => game.sprite_set().step(-1),
        "" => {
            return format!(
                "model = {} ({})",
                game.sprite_set().label(),
                game.sprite_set().token()
            );
        }
        _ => match SpriteSet::from_token(arg) {
            Some(set) => set,
            None => return "model must be classic, floaty, ember, tide or sprout".to_string(),
        },
    };
    game.set_sprite_set(set);
    game.set_custom_model(None);
    format!("model = {} ({})", set.label(), set.token())
}

fn set_stage(game: &mut Game, args: &[&str]) -> String {
    const ORDER: [Stage; 6] = [
        Stage::Egg,
        Stage::Baby,
        Stage::Child,
        Stage::Teen,
        Stage::Adult,
        Stage::Elder,
    ];
    let arg = args.first().copied().unwrap_or("");
    let stage = match arg {
        "next" | "prev" => {
            let current = ORDER
                .iter()
                .position(|&stage| stage == game.stage)
                .unwrap_or(0) as i32;
            let delta = if arg == "next" { 1 } else { -1 };
            ORDER[(current + delta).rem_euclid(ORDER.len() as i32) as usize]
        }
        _ => match Stage::from_token(arg) {
            Some(stage) => stage,
            None => return "stage must be egg, baby, child, teen, adult or elder".to_string(),
        },
    };
    let age = match stage {
        Stage::Egg => HATCH_AGE * 0.5,
        Stage::Baby => HATCH_AGE + 1.0,
        Stage::Child => BABY_END + 1.0,
        Stage::Teen => CHILD_END + 1.0,
        Stage::Adult => TEEN_END + 1.0,
        Stage::Elder => ADULT_END + 1.0,
    };
    game.age = age;
    game.alive = true;
    game.death = None;
    game.sanitize();
    format!("stage = {} (age {:.0}s)", game.stage.label(), game.age)
}

fn set_species(game: &mut Game, args: &[&str]) -> String {
    let arg = args.first().copied().unwrap_or("");
    let species = match arg {
        "none" | "clear" => Species::None,
        "dewdrop" => Species::Dewdrop,
        "spark" => Species::Spark,
        "pebble" => Species::Pebble,
        _ => return "species must be none, dewdrop, spark or pebble".to_string(),
    };
    if matches!(game.stage, Stage::Adult | Stage::Elder) && species != Species::None {
        game.species = species;
    }
    game.sanitize();
    format!("species = {}", game.species.label())
}

fn set_toggle(key: &str, args: &[&str], game: &mut Game) -> String {
    let value = match args.first().copied().unwrap_or("") {
        "on" | "true" | "1" | "" => true,
        "off" | "false" | "0" => false,
        _ => return format!("usage: {key} <on|off>"),
    };
    match key {
        "sick" => game.sick = value,
        "asleep" => game.asleep = value,
        _ => {}
    }
    format!("{key} = {value}")
}

fn normalize_stat(name: &str) -> Option<&'static str> {
    match name {
        "satiety" | "sat" => Some("satiety"),
        "happiness" | "hap" => Some("happiness"),
        "energy" | "eng" => Some("energy"),
        "hygiene" | "hyg" => Some("hygiene"),
        "health" | "hp" => Some("health"),
        "bond" | "bnd" => Some("bond"),
        "discipline" | "dis" => Some("discipline"),
        "weight" | "wt" => Some("weight"),
        "illness" | "ill" => Some("illness"),
        _ => None,
    }
}

fn set_stat(name: &str, args: &[&str], game: &mut Game) -> String {
    if let Some(raw) = args.first() {
        let Ok(value) = raw.parse::<f64>() else {
            return format!("{name}: invalid number '{raw}'");
        };
        if !value.is_finite() {
            return format!("{name}: number must be finite");
        }
        match name {
            "satiety" => game.satiety = value,
            "happiness" => game.happiness = value,
            "energy" => game.energy = value,
            "hygiene" => game.hygiene = value,
            "health" => game.health = value,
            "bond" => game.bond = value,
            "discipline" => game.discipline = value,
            "weight" => game.weight = value,
            "illness" => game.illness = value,
            _ => return format!("unknown stat '{name}'"),
        }
        game.sanitize();
    }
    let value = match name {
        "satiety" => game.satiety,
        "happiness" => game.happiness,
        "energy" => game.energy,
        "hygiene" => game.hygiene,
        "health" => game.health,
        "bond" => game.bond,
        "discipline" => game.discipline,
        "weight" => game.weight,
        "illness" => game.illness,
        _ => return format!("unknown stat '{name}'"),
    };
    format!("{name} = {value:.1}")
}

fn set_age(game: &mut Game, args: &[&str]) -> String {
    let Some(raw) = args.first() else {
        return format!("age = {:.0}s", game.age);
    };
    let Ok(age) = raw.parse::<f64>() else {
        return format!("age: invalid number '{raw}'");
    };
    if !age.is_finite() {
        return "age: number must be finite".to_string();
    }
    game.age = age;
    game.sanitize();
    format!("age = {:.0}s ({})", game.age, game.stage.label())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::SpriteSet;
    use crossterm::event::KeyModifiers;

    fn game() -> Game {
        let mut game = Game::new("Mochi", 1, 1);
        game.stage = Stage::Child;
        game.age = CHILD_END + 10.0;
        game.sanitize();
        game
    }

    #[test]
    fn commands_switch_model_stage_species_and_stats() {
        let mut game = game();
        assert!(execute("model floaty", &mut game).contains("Floaty"));
        assert_eq!(game.sprite_set(), SpriteSet::Floaty);
        assert!(execute("model next", &mut game).contains("Ember"));
        assert_eq!(game.sprite_set(), SpriteSet::Ember);

        execute("stage adult", &mut game);
        assert_eq!(game.stage, Stage::Adult);
        execute("species spark", &mut game);
        assert_eq!(game.species, Species::Spark);
        assert!(execute("satiety 42", &mut game).contains("42.0"));
        assert!((game.satiety - 42.0).abs() < f64::EPSILON);

        execute("fill", &mut game);
        assert_eq!(game.satiety, 100.0);
        assert_eq!(game.illness, 0.0);
        assert!(execute("stage elder", &mut game).contains("Elder"));
        assert_eq!(game.stage, Stage::Elder);
        execute("stage egg", &mut game);
        assert_eq!(game.stage, Stage::Egg);
        assert!(execute("asleep on", &mut game).contains("true"));
        assert!(game.asleep);
        assert!(execute("eng 13", &mut game).contains("13.0"));
        assert!((game.energy - 13.0).abs() < f64::EPSILON);
        assert!(execute("hp 77", &mut game).contains("77.0"));
        assert!((game.health - 77.0).abs() < f64::EPSILON);
        let help = execute("help", &mut game);
        assert!(help.contains("energy(eng)") && help.contains("illness(ill)"));
        assert!(help.contains("newgen"));
        assert!(execute("unknown", &mut game).contains("unknown command"));
        let reply = execute("newgen", &mut game);
        assert!(reply.contains("farewell to"), "{reply}");
        assert!(reply.contains("generation 2"), "{reply}");
        assert!(
            game.alive,
            "App performs the farewell after the console closes"
        );
    }

    #[test]
    fn tab_completes_commands_and_values() {
        let mut game = game();
        let mut console = DebugConsole::default();
        console.open();
        let tab = KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE);

        let cases = [
            ("newg", "newgen"),
            ("mod", "model "),
            ("model flo", "model floaty"),
            ("set st", "set stage"),
            ("set stage ad", "set stage adult"),
            ("sick of", "sick off"),
        ];
        for (input, expected) in cases {
            console.input = input.to_string();
            console.handle_key(tab, &mut game);
            assert_eq!(console.input(), expected, "completing {input:?}");
        }

        console.input = "stage ".to_string();
        console.handle_key(tab, &mut game);
        assert_eq!(console.input(), "stage ");
        assert!(console.recent_log(10).any(|line| line.contains("matches:")));
    }

    #[test]
    fn newgen_requests_a_new_generation() {
        let mut game = game();
        let mut console = DebugConsole::default();
        console.open();
        console.input = "newgen".to_string();
        let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(
            console.handle_key(enter, &mut game),
            Some(DebugAction::NewGeneration)
        );
    }
}
