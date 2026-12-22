pub(crate) mod balance;
pub mod journal;
mod minigame;
pub mod rewards;
pub mod star_signs;
pub mod wardrobe;

pub use journal::{Journal, JournalEvent, JournalStats};
pub use minigame::{
    COLUMNS as MINI_COLUMNS, DURATION as MINI_DURATION, ItemKind, MiniGame, MiniSummary,
    ROWS as MINI_ROWS, rating_for, star_bar,
};

use crate::rng::Rng;
use balance::*;

/// Hatch seed salt for the cosmetic six-tone pet palette.
const LOOK_SALT: u64 = 0xC0FF_EE12_3456_789A;

pub(crate) const CD_TREAT: usize = 0;
pub(crate) const CD_MEDICINE: usize = 1;
pub(crate) const CD_TRAIN: usize = 2;
pub(crate) const CD_PET: usize = 3;
pub(crate) const COOLDOWN_SLOTS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Egg,
    Baby,
    Child,
    Teen,
    Adult,
    Elder,
}

impl Stage {
    pub fn label(self) -> &'static str {
        match self {
            Self::Egg => "Egg",
            Self::Baby => "Baby",
            Self::Child => "Child",
            Self::Teen => "Teen",
            Self::Adult => "Adult",
            Self::Elder => "Elder",
        }
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::Egg => "egg",
            Self::Baby => "baby",
            Self::Child => "child",
            Self::Teen => "teen",
            Self::Adult => "adult",
            Self::Elder => "elder",
        }
    }

    pub fn from_token(text: &str) -> Option<Self> {
        match text {
            "egg" => Some(Self::Egg),
            "baby" => Some(Self::Baby),
            "child" => Some(Self::Child),
            "teen" => Some(Self::Teen),
            "adult" => Some(Self::Adult),
            "elder" => Some(Self::Elder),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Species {
    None,
    Dewdrop,
    Spark,
    Pebble,
}

impl Species {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "-",
            Self::Dewdrop => "Dewdrop",
            Self::Spark => "Spark",
            Self::Pebble => "Pebble",
        }
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Dewdrop => "dewdrop",
            Self::Spark => "spark",
            Self::Pebble => "pebble",
        }
    }

    pub fn from_token(text: &str) -> Option<Self> {
        match text {
            "none" => Some(Self::None),
            "dewdrop" => Some(Self::Dewdrop),
            "spark" => Some(Self::Spark),
            "pebble" => Some(Self::Pebble),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteSet {
    Classic,
    Floaty,
    Ember,
    Tide,
    Sprout,
}

impl SpriteSet {
    pub const ALL: [Self; 5] = [
        Self::Classic,
        Self::Floaty,
        Self::Ember,
        Self::Tide,
        Self::Sprout,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Floaty => "Floaty",
            Self::Ember => "Ember",
            Self::Tide => "Tide",
            Self::Sprout => "Sprout",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Self::Classic => "Round legged chibi with a soft meadow look",
            Self::Floaty => "Hovers without legs, trailing a dreamy little wisp",
            Self::Ember => "Fox-like fire friend with a flame tuft and tail",
            Self::Tide => "Seafoam scamp with fin ears and a wave tail",
            Self::Sprout => "Leaf-eared garden buddy with a leafy tail",
        }
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Floaty => "floaty",
            Self::Ember => "ember",
            Self::Tide => "tide",
            Self::Sprout => "sprout",
        }
    }

    pub fn from_token(text: &str) -> Option<Self> {
        match text {
            "classic" => Some(Self::Classic),
            "floaty" => Some(Self::Floaty),
            "ember" => Some(Self::Ember),
            "tide" => Some(Self::Tide),
            "sprout" => Some(Self::Sprout),
            _ => None,
        }
    }

    pub fn step(self, delta: i32) -> Self {
        let count = Self::ALL.len() as i32;
        let index = Self::ALL.iter().position(|&set| set == self).unwrap_or(0) as i32;
        Self::ALL[(index + delta).rem_euclid(count) as usize]
    }

    pub fn floats(self) -> bool {
        self == Self::Floaty
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathCause {
    Neglect,
    OldAge,
}

impl DeathCause {
    pub fn token(self) -> &'static str {
        match self {
            Self::Neglect => "neglect",
            Self::OldAge => "old_age",
        }
    }

    pub fn from_token(text: &str) -> Option<Self> {
        match text {
            "neglect" => Some(Self::Neglect),
            "old_age" => Some(Self::OldAge),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Neglect => "Neglect",
            Self::OldAge => "Old age",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Meal,
    Treat,
    Clean,
    Sleep,
    Medicine,
    Train,
    Pet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Message(String),
    Hatched,
    Evolved(Stage),
    BecameIll,
    Recovered,
    FellAsleep,
    WokeUp,
    CareMistake,
    Died(DeathCause),
}

impl Event {
    pub fn describe(&self, name: &str) -> String {
        match self {
            Self::Message(text) => text.clone(),
            Self::Hatched => format!("{name} hatched from the egg!"),
            Self::Evolved(stage) => format!("{name} reached the {} stage!", stage.label()),
            Self::BecameIll => format!("{name} is sick. Try [6] Medicine."),
            Self::Recovered => format!("{name} is feeling well again."),
            Self::FellAsleep => format!("{name} fell asleep."),
            Self::WokeUp => format!("{name} woke up."),
            Self::CareMistake => format!("Care mistake: {name} needed attention."),
            Self::Died(DeathCause::Neglect) => format!("{name} passed away from neglect."),
            Self::Died(DeathCause::OldAge) => format!("{name} passed away peacefully of old age."),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    pub(crate) name: String,
    pub(crate) stage: Stage,
    pub(crate) species: Species,
    pub(crate) age: f64,
    pub(crate) generation: u32,
    pub(crate) satiety: f64,
    pub(crate) happiness: f64,
    pub(crate) energy: f64,
    pub(crate) hygiene: f64,
    pub(crate) health: f64,
    pub(crate) bond: f64,
    pub(crate) discipline: f64,
    pub(crate) weight: f64,
    pub(crate) illness: f64,
    pub(crate) sick: bool,
    pub(crate) care_mistakes: u32,
    pub(crate) neglect_secs: f64,
    pub(crate) asleep: bool,
    pub(crate) alive: bool,
    pub(crate) death: Option<DeathCause>,
    pub(crate) cooldowns: [f64; COOLDOWN_SLOTS],
    pub(crate) rng: Rng,
    pub(crate) hatch_seed: u64,
    /// Cosmetic palette index (0..6) derived from the hatch seed.
    pub(crate) palette: u8,
    /// Chosen sprite family for this generation, also the fallback look.
    pub(crate) sprite_set: SpriteSet,
    /// Installed community model file selected for this generation.
    pub(crate) custom_model: Option<String>,
}

impl Game {
    pub fn new(name: &str, generation: u32, seed: u64) -> Self {
        let hatch_seed = seed ^ 0x4857_4943_4B57_0001;
        Self {
            name: name.to_string(),
            stage: Stage::Egg,
            species: Species::None,
            age: 0.0,
            generation: generation.max(1),
            satiety: 70.0,
            happiness: 75.0,
            energy: 85.0,
            hygiene: 85.0,
            health: 100.0,
            bond: 5.0,
            discipline: 0.0,
            weight: 5.0,
            illness: 0.0,
            sick: false,
            care_mistakes: 0,
            neglect_secs: 0.0,
            asleep: false,
            alive: true,
            death: None,
            cooldowns: [0.0; COOLDOWN_SLOTS],
            rng: Rng::from_seed(seed),
            hatch_seed,
            palette: palette_for(hatch_seed),
            sprite_set: SpriteSet::Classic,
            custom_model: None,
        }
    }

    /// Cosmetic palette index (0..6) used to tint the pet sprite.
    pub fn palette(&self) -> u8 {
        self.palette
    }

    pub fn sprite_set(&self) -> SpriteSet {
        self.sprite_set
    }

    pub(crate) fn set_sprite_set(&mut self, sprite_set: SpriteSet) {
        self.sprite_set = sprite_set;
    }

    pub fn custom_model(&self) -> Option<&str> {
        self.custom_model.as_deref()
    }

    pub(crate) fn set_custom_model(&mut self, custom_model: Option<String>) {
        self.custom_model = custom_model;
    }

    pub fn mood(&self) -> &'static str {
        if !self.alive {
            return "Gone";
        }
        if self.stage == Stage::Egg {
            return "Hatching";
        }
        if self.asleep {
            return "Sleeping";
        }
        if self.sick {
            return "Sick";
        }
        if self.satiety < 20.0 {
            return "Hungry";
        }
        if self.energy < 20.0 {
            return "Tired";
        }
        if self.hygiene < 20.0 {
            return "Dirty";
        }
        if self.happiness < 25.0 {
            return "Lonely";
        }
        if self.happiness >= 70.0 && self.satiety >= 50.0 {
            return "Happy";
        }
        "Content"
    }

    pub fn status_label(&self) -> &'static str {
        if !self.alive {
            return "Gone";
        }
        if self.stage == Stage::Egg {
            return "Warm and safe";
        }
        if self.asleep {
            return "Asleep";
        }
        if self.sick {
            return "Awake, sick";
        }
        "Awake, well"
    }

    /// Advance real play time. Large intervals are split so rules stay stable.
    pub fn advance(&mut self, seconds: f64) -> Vec<Event> {
        let mut events = Vec::new();
        let mut remaining = seconds.max(0.0);
        while remaining > 0.0 && self.alive {
            let dt = remaining.min(MAX_STEP);
            self.step(dt, dt, false, &mut events);
            remaining -= dt;
        }
        events
    }

    /// Offline policy: needs run for at most eight hours at half speed, while
    /// age always advances. Neglect cannot kill, but old age still can.
    ///
    /// The loop simulates at most four hours of needs. The remaining age is
    /// jumped in one step, so a clock jump of years cannot stall startup.
    pub fn advance_offline(&mut self, seconds: f64) -> Vec<Event> {
        let mut events = Vec::new();
        let real = seconds.max(0.0);
        if real <= 0.0 || !self.alive {
            return events;
        }

        let decay_real = real.min(OFFLINE_LIMIT);
        let mut needs_left = decay_real * OFFLINE_RATE;
        while needs_left > 0.0 && self.alive {
            let needs_dt = needs_left.min(MAX_STEP);
            let age_dt = needs_dt / OFFLINE_RATE;
            self.step(age_dt, needs_dt, true, &mut events);
            needs_left -= needs_dt;
        }
        if self.alive && real > decay_real {
            self.advance_age_only(real - decay_real, &mut events);
        }
        events
    }

    fn advance_age_only(&mut self, seconds: f64, events: &mut Vec<Event>) {
        if seconds <= 0.0 || !self.alive {
            return;
        }
        let new_age = self.age + seconds;
        let end = new_age.min(LIFESPAN);
        let gates = [
            (HATCH_AGE, Stage::Baby),
            (BABY_END, Stage::Child),
            (CHILD_END, Stage::Teen),
            (TEEN_END, Stage::Adult),
            (ADULT_END, Stage::Elder),
        ];
        for (threshold, stage) in gates {
            if self.age >= threshold || end < threshold {
                continue;
            }
            self.stage = stage;
            if stage == Stage::Adult && self.species == Species::None {
                self.species = self.choose_species();
            }
            events.push(if stage == Stage::Baby {
                Event::Hatched
            } else {
                Event::Evolved(stage)
            });
        }

        if new_age >= LIFESPAN {
            self.age = LIFESPAN;
            self.stage = Stage::Elder;
            if self.species == Species::None {
                self.species = self.choose_species();
            }
            self.die(DeathCause::OldAge, events);
        } else {
            self.age = new_age;
        }
    }

    fn step(&mut self, age_dt: f64, needs_dt: f64, away: bool, events: &mut Vec<Event>) {
        let old_stage = self.stage;
        self.age += age_dt;
        let new_stage = stage_for_age(self.age);
        if new_stage != old_stage {
            self.enter_stage(old_stage, new_stage, events);
        }
        if self.stage != Stage::Egg && needs_dt > 0.0 {
            self.update_needs(needs_dt, away, events);
        }
        if !self.alive {
            return;
        }
        if self.age >= LIFESPAN {
            self.age = LIFESPAN;
            self.die(DeathCause::OldAge, events);
        } else if !away && self.health <= 0.0 {
            self.die(DeathCause::Neglect, events);
        }
    }

    fn enter_stage(&mut self, old: Stage, new: Stage, events: &mut Vec<Event>) {
        self.stage = new;
        if matches!(new, Stage::Adult | Stage::Elder) && self.species == Species::None {
            self.species = self.choose_species();
        }
        if old == Stage::Egg {
            events.push(Event::Hatched);
        } else {
            events.push(Event::Evolved(new));
        }
    }

    fn update_needs(&mut self, dt: f64, away: bool, events: &mut Vec<Event>) {
        for cooldown in &mut self.cooldowns {
            *cooldown = (*cooldown - dt).max(0.0);
        }

        let pace = stage_metabolism(self.stage);
        let satiety_factor = if self.asleep {
            SLEEP_SATIETY_FACTOR
        } else {
            1.0
        };
        let happiness_factor = if self.asleep {
            SLEEP_HAPPINESS_FACTOR
        } else {
            1.0
        };
        let hygiene_factor = if self.asleep {
            SLEEP_HYGIENE_FACTOR
        } else {
            1.0
        };
        self.satiety -= SATIETY_DECAY * pace * satiety_factor * dt;
        self.happiness -= HAPPINESS_DECAY * pace * happiness_factor * dt;
        self.hygiene -= HYGIENE_DECAY * pace * hygiene_factor * dt;
        self.update_energy(pace, dt, events);
        self.clamp_needs();

        self.update_illness(dt, events);
        self.update_health(dt, away);
        self.weight = self.weight.clamp(WEIGHT_MIN, WEIGHT_MAX);
        if !away {
            self.update_care_mistakes(dt, events);
        }
    }

    fn update_energy(&mut self, pace: f64, dt: f64, events: &mut Vec<Event>) {
        if self.asleep {
            self.energy += ENERGY_RECOVERY * dt;
            if self.energy >= 100.0 {
                self.asleep = false;
                events.push(Event::WokeUp);
            }
            return;
        }
        self.energy -= ENERGY_DECAY * pace * dt;
        if self.energy <= 0.0 {
            self.energy = 0.0;
            self.asleep = true;
            events.push(Event::FellAsleep);
        }
    }

    fn update_illness(&mut self, dt: f64, events: &mut Vec<Event>) {
        let risky = self.hygiene < 20.0 || self.satiety < 15.0;
        if risky {
            self.illness += ILLNESS_RISE * dt;
        } else {
            self.illness -= ILLNESS_FALL * dt;
        }
        self.illness = self.illness.clamp(0.0, 100.0);

        if !self.sick && self.illness >= SICK_AT {
            self.sick = true;
            events.push(Event::BecameIll);
        } else if self.sick && self.illness <= WELL_AT {
            self.sick = false;
            events.push(Event::Recovered);
        }
    }

    fn update_health(&mut self, dt: f64, away: bool) {
        if self.sick {
            self.health -= SICK_HEALTH_DRAIN * dt;
        }
        if self.satiety <= 0.0 {
            self.health -= STARVING_HEALTH_DRAIN * dt;
        }
        if self.hygiene <= 0.0 {
            self.health -= DIRTY_HEALTH_DRAIN * dt;
        }
        let can_recover = !self.sick
            && self.satiety >= 35.0
            && self.happiness >= 25.0
            && self.hygiene >= 30.0
            && self.weight <= HEALTHY_WEIGHT;
        if can_recover {
            self.health += HEALTH_RECOVERY * dt;
        }
        self.health = self.health.clamp(0.0, 100.0);
        if away {
            self.health = self.health.max(OFFLINE_HEALTH_FLOOR);
        }
    }

    fn update_care_mistakes(&mut self, dt: f64, events: &mut Vec<Event>) {
        let critical =
            self.satiety < 15.0 || self.happiness < 15.0 || self.hygiene < 15.0 || self.sick;
        if !critical {
            self.neglect_secs = 0.0;
            return;
        }
        self.neglect_secs += dt;
        while self.neglect_secs >= CARE_MISTAKE_SECS {
            self.neglect_secs -= CARE_MISTAKE_SECS;
            self.care_mistakes += 1;
            events.push(Event::CareMistake);
        }
    }

    fn clamp_needs(&mut self) {
        self.satiety = self.satiety.clamp(0.0, 100.0);
        self.happiness = self.happiness.clamp(0.0, 100.0);
        self.energy = self.energy.clamp(0.0, 100.0);
        self.hygiene = self.hygiene.clamp(0.0, 100.0);
    }

    /// Debug shortcut: pass the current companion away through the ordinary
    /// death state so keepsakes, stars, and the farewell ceremony all run.
    pub(crate) fn debug_pass_away(&mut self) -> Vec<Event> {
        if !self.alive {
            return Vec::new();
        }
        let mut events = Vec::new();
        self.die(DeathCause::OldAge, &mut events);
        events
    }

    fn die(&mut self, cause: DeathCause, events: &mut Vec<Event>) {
        self.alive = false;
        self.asleep = false;
        self.death = Some(cause);
        events.push(Event::Died(cause));
    }

    fn choose_species(&self) -> Species {
        if self.discipline >= SPARK_DISCIPLINE {
            Species::Spark
        } else if self.care_mistakes <= CLEAN_PAST_MAX_MISTAKES {
            Species::Dewdrop
        } else {
            Species::Pebble
        }
    }

    pub fn apply(&mut self, action: Action) -> Vec<Event> {
        if !self.alive {
            return self.say(format!("{} is gone.", self.name));
        }
        if self.stage == Stage::Egg {
            return self.say(format!("{} is still an egg. Keep it warm!", self.name));
        }
        match action {
            Action::Meal => self.feed_meal(),
            Action::Treat => self.give_treat(),
            Action::Clean => self.clean(),
            Action::Sleep => self.toggle_sleep(),
            Action::Medicine => self.give_medicine(),
            Action::Train => self.train(),
            Action::Pet => self.pet(),
        }
    }

    pub fn can_play(&self) -> Result<(), String> {
        if !self.alive {
            return Err(format!("{} is gone.", self.name));
        }
        if self.stage == Stage::Egg {
            return Err(format!("{} is still an egg.", self.name));
        }
        if self.asleep {
            return Err(format!("{} is asleep. Wake up first.", self.name));
        }
        if self.energy < 20.0 {
            return Err(format!("{} is too tired to play.", self.name));
        }
        if self.sick {
            return Err(format!("{} is too ill to play.", self.name));
        }
        if self.satiety < 15.0 {
            return Err(format!("{} is too hungry to play.", self.name));
        }
        Ok(())
    }

    pub fn finish_play(&mut self, score: i32, completed: bool) -> Vec<Event> {
        if !self.alive {
            return Vec::new();
        }
        let points = score.max(0) as f64;
        if completed {
            self.energy = (self.energy - PLAY_ENERGY_COST).max(0.0);
            self.satiety = (self.satiety - PLAY_SATIETY_COST).max(0.0);
            let stars = rating_for(score);
            let joy = (PLAY_HAPPINESS_BASE + points * PLAY_HAPPINESS_PER_POINT)
                .min(PLAY_HAPPINESS_CAP)
                + f64::from(stars) * PLAY_STAR_BONUS;
            self.happiness = (self.happiness + joy).min(100.0);
            self.bond = (self.bond + PLAY_BOND).min(100.0);
            self.discipline = (self.discipline + PLAY_DISCIPLINE).min(100.0);
            self.weight =
                (self.weight - PLAY_WEIGHT_BASE - points * PLAY_WEIGHT_PER_POINT).max(WEIGHT_MIN);
            self.say(format!(
                "{} loved the game! Score {} {}. Happiness is up, energy is down.",
                self.name,
                points as i32,
                star_bar(stars)
            ))
        } else {
            self.energy = (self.energy - PLAY_ABORT_ENERGY_COST).max(0.0);
            self.happiness = (self.happiness + (points * 0.2).min(6.0)).min(100.0);
            self.bond = (self.bond + 0.5).min(100.0);
            self.say(format!(
                "{} stopped the game early. Score {}.",
                self.name, points as i32
            ))
        }
    }

    fn feed_meal(&mut self) -> Vec<Event> {
        if let Some(blocked) = self.awake_block() {
            return vec![blocked];
        }
        if self.satiety >= 95.0 {
            return self.say(format!("{} is too full for a meal.", self.name));
        }
        self.satiety = (self.satiety + MEAL_SATIETY).min(100.0);
        self.happiness = (self.happiness + 2.0).min(100.0);
        self.bond = (self.bond + 0.5).min(100.0);
        self.weight = (self.weight + MEAL_WEIGHT).min(WEIGHT_MAX);
        self.say(format!("{} munches a meal.", self.name))
    }

    fn give_treat(&mut self) -> Vec<Event> {
        if let Some(blocked) = self.awake_block() {
            return vec![blocked];
        }
        if let Some(blocked) = self.cooldown_block(CD_TREAT) {
            return vec![blocked];
        }
        if self.satiety >= 92.0 {
            return self.say(format!("{} is too full for a treat.", self.name));
        }
        if self.happiness >= 96.0 {
            return self.say(format!("{} happily turns down a treat.", self.name));
        }
        self.satiety = (self.satiety + TREAT_SATIETY).min(100.0);
        self.happiness = (self.happiness + TREAT_HAPPINESS).min(100.0);
        self.health = (self.health - TREAT_HEALTH_COST).max(5.0);
        self.weight = (self.weight + TREAT_WEIGHT).min(WEIGHT_MAX);
        self.cooldowns[CD_TREAT] = TREAT_COOLDOWN;
        self.say(format!("{} enjoys a sweet treat.", self.name))
    }

    fn clean(&mut self) -> Vec<Event> {
        if let Some(blocked) = self.awake_block() {
            return vec![blocked];
        }
        if self.hygiene >= 95.0 {
            return self.say(format!("{} is already spotless.", self.name));
        }
        self.hygiene = (self.hygiene + CLEAN_HYGIENE).min(100.0);
        self.bond = (self.bond + 0.5).min(100.0);
        self.say(format!("{} is fresh and clean.", self.name))
    }

    fn toggle_sleep(&mut self) -> Vec<Event> {
        if self.asleep {
            if self.energy < 5.0 {
                return self.say(format!("{} is too exhausted to wake up yet.", self.name));
            }
            self.asleep = false;
            return vec![Event::WokeUp];
        }
        if self.energy >= 95.0 {
            return self.say(format!("{} is not sleepy.", self.name));
        }
        self.asleep = true;
        vec![Event::FellAsleep]
    }

    fn give_medicine(&mut self) -> Vec<Event> {
        if let Some(blocked) = self.awake_block() {
            return vec![blocked];
        }
        if let Some(blocked) = self.cooldown_block(CD_MEDICINE) {
            return vec![blocked];
        }
        if self.illness < 5.0 {
            return self.say(format!("{} does not need medicine.", self.name));
        }
        self.illness = (self.illness - MEDICINE_RELIEF).max(0.0);
        self.health = (self.health + MEDICINE_HEALTH).min(100.0);
        self.happiness = (self.happiness - MEDICINE_HAPPINESS_COST).max(0.0);
        self.cooldowns[CD_MEDICINE] = MEDICINE_COOLDOWN;
        let mut events = Vec::new();
        if self.sick && self.illness <= MEDICINE_WELL_AT {
            self.sick = false;
            events.push(Event::Recovered);
        }
        let text = if self.sick {
            format!("{} takes the medicine but is still unwell.", self.name)
        } else {
            format!("{} feels better after the medicine.", self.name)
        };
        events.push(Event::Message(text));
        events
    }

    fn train(&mut self) -> Vec<Event> {
        if let Some(blocked) = self.awake_block() {
            return vec![blocked];
        }
        if let Some(blocked) = self.cooldown_block(CD_TRAIN) {
            return vec![blocked];
        }
        if self.stage < Stage::Child {
            return self.say(format!("{} is too young for training.", self.name));
        }
        if self.sick {
            return self.say(format!("{} is too ill to train.", self.name));
        }
        if self.energy < 20.0 {
            return self.say(format!("{} is too tired to train.", self.name));
        }
        if self.discipline >= 99.5 {
            return self.say(format!("{} is already perfectly focused.", self.name));
        }
        self.discipline = (self.discipline + TRAIN_DISCIPLINE).min(100.0);
        self.energy = (self.energy - TRAIN_ENERGY_COST).max(0.0);
        self.happiness = (self.happiness - TRAIN_HAPPINESS_COST).max(0.0);
        self.bond = (self.bond + TRAIN_BOND).min(100.0);
        self.weight = (self.weight - TRAIN_WEIGHT).max(WEIGHT_MIN);
        self.cooldowns[CD_TRAIN] = TRAIN_COOLDOWN;
        self.say(format!("{} practices with great focus.", self.name))
    }

    fn pet(&mut self) -> Vec<Event> {
        if let Some(blocked) = self.awake_block() {
            return vec![blocked];
        }
        if let Some(blocked) = self.cooldown_block(CD_PET) {
            return vec![blocked];
        }
        if self.bond >= 99.5 && self.happiness >= 98.0 {
            return self.say(format!("{} is already beaming with joy.", self.name));
        }
        self.bond = (self.bond + PET_BOND).min(100.0);
        self.happiness = (self.happiness + PET_HAPPINESS).min(100.0);
        self.cooldowns[CD_PET] = PET_COOLDOWN;
        self.say(format!("{} leans into the gentle pat.", self.name))
    }

    fn awake_block(&self) -> Option<Event> {
        self.asleep
            .then(|| Event::Message(format!("{} is asleep. Press [5] to wake up.", self.name)))
    }

    fn cooldown_block(&self, slot: usize) -> Option<Event> {
        let left = self.cooldowns[slot];
        if left <= 0.0 {
            return None;
        }
        Some(Event::Message(format!(
            "{} needs a moment ({}s).",
            self.name,
            left.ceil() as u64
        )))
    }

    fn say(&self, text: String) -> Vec<Event> {
        vec![Event::Message(text)]
    }

    /// Clamp values loaded from disk so a hand-edited save cannot break the game.
    pub fn sanitize(&mut self) {
        const MAX_AGE: f64 = 100.0 * 365.0 * 86_400.0;
        self.age = self.age.clamp(0.0, MAX_AGE);
        self.generation = self.generation.max(1);
        self.satiety = self.satiety.clamp(0.0, 100.0);
        self.happiness = self.happiness.clamp(0.0, 100.0);
        self.energy = self.energy.clamp(0.0, 100.0);
        self.hygiene = self.hygiene.clamp(0.0, 100.0);
        self.health = self.health.clamp(0.0, 100.0);
        self.bond = self.bond.clamp(0.0, 100.0);
        self.discipline = self.discipline.clamp(0.0, 100.0);
        self.illness = self.illness.clamp(0.0, 100.0);
        self.weight = self.weight.clamp(WEIGHT_MIN, WEIGHT_MAX);
        self.neglect_secs = self.neglect_secs.clamp(0.0, CARE_MISTAKE_SECS);
        for cooldown in &mut self.cooldowns {
            *cooldown = cooldown.clamp(0.0, 120.0);
        }
        if self.alive {
            self.stage = stage_for_age(self.age);
        } else {
            self.asleep = false;
            if self.death.is_none() {
                self.death = Some(DeathCause::Neglect);
            }
        }
        if self.stage < Stage::Adult {
            self.species = Species::None;
        } else if self.species == Species::None {
            self.species = self.choose_species();
        }
        self.palette = palette_for(self.hatch_seed);
    }
}

fn palette_for(hatch_seed: u64) -> u8 {
    Rng::from_seed(hatch_seed ^ LOOK_SALT).range(6) as u8
}

fn stage_for_age(age: f64) -> Stage {
    if age < HATCH_AGE {
        Stage::Egg
    } else if age < BABY_END {
        Stage::Baby
    } else if age < CHILD_END {
        Stage::Child
    } else if age < TEEN_END {
        Stage::Teen
    } else if age < ADULT_END {
        Stage::Adult
    } else {
        Stage::Elder
    }
}

fn stage_metabolism(stage: Stage) -> f64 {
    match stage {
        Stage::Egg => 0.0,
        Stage::Baby => 0.8,
        Stage::Child => 1.0,
        Stage::Teen => 1.15,
        Stage::Adult => 1.0,
        Stage::Elder => 0.85,
    }
}

pub fn format_age(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let days = total / 86_400;
    let hours = (total % 86_400) / 3_600;
    let minutes = (total % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours:02}h")
    } else if hours > 0 {
        format!("{hours}h {minutes:02}m")
    } else if minutes > 0 {
        format!("{minutes}m")
    } else {
        format!("{total}s")
    }
}

pub fn format_span(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3_600 {
        format!("{}m", seconds / 60)
    } else {
        format!("{}h {:02}m", seconds / 3_600, (seconds % 3_600) / 60)
    }
}

#[cfg(test)]
mod tests;
