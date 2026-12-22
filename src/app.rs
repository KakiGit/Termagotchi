use std::collections::VecDeque;
use std::path::Path;
use std::time::Duration;

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::clock::Delta;
use crate::custom::{CustomModel, ModelLibrary};
use crate::debug_console::{self, DebugAction, DebugConsole};
use crate::game::journal::{BADGES, GUIDE_LOOKS, Journal, JournalEvent, WISH_SLOTS, find_badge};
use crate::game::star_signs::{StarPlacement, StarSign};
use crate::game::wardrobe::{TRINKET_COUNT, TrinketId, catalog, step_grouped_trinket};
use crate::game::{
    Action, Event, Game, MiniGame, MiniSummary, SpriteSet, Stage, format_span, star_bar,
};
use crate::names;
use crate::prefs::UiPrefs;
use crate::store::{LoadOutcome, Saved, Store};
use crate::studio::StudioState;
use crate::ui::{self, Canvas, SkinId};
use crate::walk::{PetWalk, WalkFrame};
use termforge::{DirectionInput, EngineGraphics, ShellGame};

pub(crate) const LOG_LIMIT: usize = 3;
const AUTOSAVE_SECS: f64 = 30.0;
const MESSAGE_FRESH_SECS: f64 = 3.5;
const TOAST_SECS: f64 = 3.0;
const MAX_NAME_LEN: usize = 12;
const DEFAULT_NAME: &str = "Mochi";
const MINI_HOLD_STEP: f64 = 0.075;
const MINI_HOLD_DELAY: f64 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    NameEntry,
    Active,
    Help,
    ConfirmQuit,
    MiniGame,
    MiniResult,
    Recover,
    Dead,
    Studio,
    Journal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalTab {
    Badges,
    Guide,
    Album,
    Signs,
    Wishes,
    Closet,
}

impl JournalTab {
    pub const ORDER: [Self; 6] = [
        Self::Badges,
        Self::Guide,
        Self::Album,
        Self::Signs,
        Self::Wishes,
        Self::Closet,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Badges => "Badges",
            Self::Guide => "Guide",
            Self::Album => "Album",
            Self::Signs => "Signs",
            Self::Wishes => "Wishes",
            Self::Closet => "Closet",
        }
    }

    fn step(self, delta: i32) -> Self {
        let Some(index) = Self::ORDER.iter().position(|&tab| tab == self) else {
            return Self::Badges;
        };
        Self::ORDER[(index as i32 + delta).rem_euclid(Self::ORDER.len() as i32) as usize]
    }
}

#[derive(Debug, Clone)]
pub struct JournalView {
    pub tab: JournalTab,
    pub badge: usize,
    pub guide: usize,
    pub album: usize,
    pub sign: Option<StarSign>,
    pub wish: usize,
    pub trinket: usize,
}

impl Default for JournalView {
    fn default() -> Self {
        Self {
            tab: JournalTab::Badges,
            badge: 0,
            guide: 0,
            album: 0,
            sign: None,
            wish: 0,
            trinket: 0,
        }
    }
}

/// Transient presentation state for a newly earned star. The collection has
/// already been updated and saved when this is created.
#[derive(Debug, Clone)]
pub(crate) struct StarCeremony {
    pub placement: StarPlacement,
    pub pet_name: String,
    pub age: f64,
    pub duration: f64,
    pub calm: bool,
}

impl StarCeremony {
    fn new(placement: StarPlacement, pet_name: String, calm: bool) -> Self {
        Self {
            placement,
            pet_name,
            age: 0.0,
            duration: ui::star_ceremony_duration(calm),
            calm,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub icon: &'static str,
    pub title: String,
    pub detail: String,
}

impl Toast {
    pub fn line(&self) -> String {
        format!("{} {} · {}", self.icon, self.title, self.detail)
    }
}

#[derive(Debug, Clone, Copy)]
struct StylePicker {
    original: SkinId,
}

pub(crate) struct ResultView {
    pub summary: MiniSummary,
    pub rating: u32,
    pub new_best: bool,
    pub notes: Vec<Toast>,
    pub field: MiniGame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EffectKind {
    Meal,
    Treat,
    Clean,
    Medicine,
    Train,
    Pet,
    Play,
    Hatch,
    Evolve,
}

impl EffectKind {
    fn from_action(action: Action) -> Option<Self> {
        match action {
            Action::Meal => Some(Self::Meal),
            Action::Treat => Some(Self::Treat),
            Action::Clean => Some(Self::Clean),
            Action::Medicine => Some(Self::Medicine),
            Action::Train => Some(Self::Train),
            Action::Pet => Some(Self::Pet),
            Action::Sleep => None,
        }
    }

    fn duration(self) -> f64 {
        match self {
            Self::Meal => 1.3,
            Self::Treat => 1.5,
            Self::Clean => 1.8,
            Self::Medicine => 1.4,
            Self::Train => 1.4,
            Self::Pet => 1.6,
            Self::Play => 1.8,
            Self::Hatch => 2.4,
            Self::Evolve => 2.6,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Effect {
    pub kind: EffectKind,
    pub age: f64,
    pub duration: f64,
}

impl Effect {
    fn new(kind: EffectKind) -> Self {
        Self {
            kind,
            age: 0.0,
            duration: kind.duration(),
        }
    }
}

pub struct App {
    pub(crate) game: Game,
    pub(crate) mode: Mode,
    pub(crate) confirm_return: Mode,
    pub(crate) mini: Option<MiniGame>,
    pub(crate) name_input: String,
    /// True while `name_input` still holds an untouched suggestion; the first
    /// typed character replaces it instead of appending.
    name_input_auto: bool,
    pub(crate) name_generation: u32,
    pub(crate) name_set: SpriteSet,
    pub(crate) name_custom: Option<String>,
    pub(crate) models: ModelLibrary,
    pub(crate) name_suggestions: Vec<String>,
    pub(crate) name_suggestion_index: usize,
    pub(crate) debug: DebugConsole,
    pub(crate) recovery_backup: Option<Saved>,
    pub(crate) recovery_message: String,
    pub(crate) messages: VecDeque<String>,
    pub(crate) has_game: bool,
    pub(crate) should_quit: bool,
    pub(crate) exit_warning: Option<String>,
    pub(crate) anim_time: f64,
    pub(crate) wander_time: f64,
    walk: PetWalk,
    pub(crate) night: f64,
    pub(crate) effect: Option<Effect>,
    pub(crate) star_ceremony: Option<StarCeremony>,
    /// Set by the debug `newgen` command: finish the farewell ceremony, then
    /// continue straight to name entry for the next generation.
    debug_newgen: bool,
    pub(crate) studio: StudioState,
    pub(crate) journal: Journal,
    pub(crate) journal_view: JournalView,
    pub(crate) frame_skin: SkinId,
    /// Clean still capture mode used for README character portraits: hides
    /// the speech bubble and keeps the pet centered and front-facing.
    pub(crate) capture_mode: bool,
    style_picker: Option<StylePicker>,
    pub(crate) toasts: VecDeque<Toast>,
    pub(crate) toast_age: f64,
    pub(crate) mini_result: Option<ResultView>,
    reliable_release: bool,
    holds: DirectionInput,
    mini_step_timer: f64,
    message_age: f64,
    autosave: f64,
    store: Store,
}

impl App {
    pub fn new(store: Store, now: u64, seed: u64) -> Self {
        let prefs = UiPrefs::load(store.path());
        let game = Game::new(DEFAULT_NAME, 1, seed);
        let mut app = Self {
            walk: PetWalk::new(game.hatch_seed),
            game,
            mode: Mode::NameEntry,
            confirm_return: Mode::Active,
            mini: None,
            name_input: String::new(),
            name_input_auto: false,
            name_generation: 1,
            name_set: SpriteSet::Classic,
            name_custom: None,
            models: ModelLibrary::default(),
            name_suggestions: Vec::new(),
            name_suggestion_index: 0,
            debug: DebugConsole::default(),
            recovery_backup: None,
            recovery_message: String::new(),
            messages: VecDeque::new(),
            has_game: false,
            should_quit: false,
            exit_warning: None,
            anim_time: 0.0,
            wander_time: 0.0,
            night: 0.0,
            effect: None,
            star_ceremony: None,
            debug_newgen: false,
            studio: StudioState::new(),
            journal: Journal::new(),
            journal_view: JournalView::default(),
            frame_skin: prefs.frame_skin,
            capture_mode: false,
            style_picker: None,
            toasts: VecDeque::new(),
            toast_age: 0.0,
            mini_result: None,
            reliable_release: true,
            holds: DirectionInput::new(),
            mini_step_timer: 0.0,
            message_age: 0.0,
            autosave: 0.0,
            store,
        };

        match app.store.load() {
            LoadOutcome::Missing => app.begin_name_entry(1, now),
            LoadOutcome::Loaded(saved) => app.resume(saved, now, None),
            LoadOutcome::Corrupt { message, backup } => {
                app.mode = Mode::Recover;
                app.confirm_return = Mode::Recover;
                app.recovery_message = message;
                app.recovery_backup = backup;
            }
        }
        app
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub(crate) fn walk_frame(&self) -> WalkFrame {
        self.walk.frame()
    }

    /// Put the pet back in the middle and restart its meander for the
    /// current game. Used when a generation starts or capture tools reset time.
    pub(crate) fn reset_walk(&mut self) {
        self.walk = PetWalk::new(self.game.hatch_seed);
    }

    pub fn mini(&self) -> Option<&MiniGame> {
        self.mini.as_ref()
    }

    /// Tell the app whether the terminal reports key-release events.
    pub fn set_reliable_release(&mut self, reliable: bool) {
        self.reliable_release = reliable;
    }

    pub fn messages(&self) -> &VecDeque<String> {
        &self.messages
    }

    pub(crate) fn frame_skin(&self) -> SkinId {
        self.frame_skin
    }

    pub(crate) fn style_picker_open(&self) -> bool {
        self.style_picker.is_some()
    }

    /// The newest message while it is fresh enough to show as a toast.
    pub(crate) fn recent_message(&self) -> Option<&str> {
        if self.message_age < MESSAGE_FRESH_SECS {
            self.messages.back().map(String::as_str)
        } else {
            None
        }
    }

    pub fn store_path(&self) -> &Path {
        self.store.path()
    }

    pub fn exit_warning(&self) -> Option<&str> {
        self.exit_warning.as_deref()
    }

    /// Normal frame tick. Simulation advances only while a living pet is being
    /// watched (or while a reference screen is open); mini-game time is separate.
    pub fn tick(&mut self, dt: f64, now: u64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.anim_time += dt;
        self.message_age += dt;
        if self.debug.is_open() {
            return;
        }
        self.advance_effect(dt);
        self.advance_star_ceremony(dt);
        self.continue_debug_newgen(now);
        self.advance_wander(dt);
        self.advance_toast(dt);
        self.update_night(dt);
        if self.mode == Mode::MiniGame {
            self.tick_mini(dt, now);
            return;
        }
        if !self.simulating() {
            return;
        }

        let events = self.game.advance(dt);
        self.record_events(events);
        if self.mode == Mode::Dead || !self.game.alive {
            self.autosave = 0.0;
            self.save_now(now);
            return;
        }

        self.autosave += dt;
        if self.autosave >= AUTOSAVE_SECS {
            self.autosave = 0.0;
            self.save_now(now);
        }
    }

    /// A gap large enough to be a suspend or clock jump goes through the same
    /// capped offline policy as loading a save between sessions.
    pub fn tick_away(&mut self, seconds: f64, now: u64) {
        if !seconds.is_finite() || seconds <= 0.0 || !self.has_game {
            return;
        }
        if self.mode == Mode::MiniGame {
            self.abort_mini(now);
        }
        let had_result = self.mini_result.take().is_some();
        if matches!(self.mode, Mode::Studio | Mode::Journal)
            || (had_result && self.mode == Mode::MiniResult)
        {
            self.holds.clear();
            self.mode = Mode::Active;
        }
        if !matches!(self.mode, Mode::Active | Mode::Help | Mode::ConfirmQuit) {
            return;
        }
        if !self.game.alive {
            self.mode = Mode::Dead;
            return;
        }

        self.mode = Mode::Active;
        let events = self.game.advance_offline(seconds);
        self.record_events(events);
        self.log(format!(
            "Welcome back! You were away for {}.",
            format_span(seconds as u64)
        ));
        self.night = self.night_target();
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn advance_effect(&mut self, dt: f64) {
        if let Some(effect) = self.effect.as_mut() {
            effect.age += dt;
            if effect.age >= effect.duration {
                self.effect = None;
            }
        }
    }

    fn advance_star_ceremony(&mut self, dt: f64) {
        let Some(ceremony) = self.star_ceremony.as_mut() else {
            return;
        };
        ceremony.age += dt;
        if ceremony.age >= ceremony.duration {
            self.star_ceremony = None;
        }
    }

    fn finish_star_ceremony(&mut self) {
        self.star_ceremony = None;
    }

    fn start_debug_farewell(&mut self, now: u64) {
        if !self.game.alive {
            let generation = self.game.generation.saturating_add(1);
            self.begin_name_entry(generation, now);
            return;
        }
        self.debug_newgen = true;
        let events = self.game.debug_pass_away();
        self.record_events(events);
        self.autosave = 0.0;
        self.save_now(now);
        self.continue_debug_newgen(now);
    }

    /// Debug `newgen` still opens name picking, but only after the companion
    /// has properly passed away and its star ceremony has finished.
    fn continue_debug_newgen(&mut self, now: u64) {
        if !self.debug_newgen || self.star_ceremony.is_some() || self.game.alive {
            return;
        }
        if self.mode != Mode::Dead {
            return;
        }
        self.debug_newgen = false;
        let generation = self.game.generation.saturating_add(1);
        self.begin_name_entry(generation, now);
    }

    /// The constellation currently pinned to the meadow's night sky.
    pub(crate) fn sky_constellation(&self) -> Option<(StarSign, u32)> {
        self.journal
            .star_signs
            .active()
            .map(|sign| (sign, self.journal.star_signs.stars_for(sign)))
    }

    fn advance_wander(&mut self, dt: f64) {
        let wandering = self.simulating()
            && self.game.stage != Stage::Egg
            && !self.game.asleep
            && self.effect.is_none();
        if wandering {
            self.wander_time += dt;
            self.walk.advance(dt);
        }
    }

    fn advance_toast(&mut self, dt: f64) {
        if self.mode != Mode::Active || self.toasts.is_empty() {
            return;
        }
        self.toast_age += dt;
        if self.toast_age >= TOAST_SECS {
            self.toasts.pop_front();
            self.toast_age = 0.0;
        }
    }

    fn night_target(&self) -> f64 {
        f64::from(self.has_game && self.game.alive && self.game.asleep)
    }

    fn update_night(&mut self, dt: f64) {
        let target = self.night_target();
        let step = dt / 0.7;
        if self.night < target {
            self.night = (self.night + step).min(target);
        } else {
            self.night = (self.night - step).max(target);
        }
    }

    fn simulating(&self) -> bool {
        self.has_game
            && self.game.alive
            && matches!(
                self.mode,
                Mode::Active | Mode::Help | Mode::ConfirmQuit | Mode::Journal
            )
    }

    fn tick_mini(&mut self, dt: f64, now: u64) {
        if self.reliable_release {
            self.advance_mini_hold(dt);
        } else {
            self.mini_step_timer = (self.mini_step_timer - dt).max(0.0);
        }
        let Some(mini) = self.mini.as_mut() else {
            self.mode = Mode::Active;
            return;
        };
        let outcome = mini.tick(dt, &mut self.game.rng);
        if let Some(summary) = outcome {
            self.finish_mini(summary, now);
        }
    }

    fn advance_mini_hold(&mut self, dt: f64) {
        let (dx, _) = self.holds.axes(dt, true, false);
        if dx == 0.0 {
            self.mini_step_timer = 0.0;
            return;
        }
        let direction = if dx < 0.0 { -1 } else { 1 };
        self.mini_step_timer -= dt;
        while self.mini_step_timer <= 0.0 {
            self.step_mini(direction);
            self.mini_step_timer += MINI_HOLD_STEP;
        }
    }

    fn step_mini(&mut self, direction: i32) {
        let Some(mini) = self.mini.as_mut() else {
            return;
        };
        if direction < 0 {
            mini.move_left();
        } else {
            mini.move_right();
        }
    }

    fn finish_mini(&mut self, summary: MiniSummary, now: u64) {
        let field = self.mini.take();
        self.holds.clear();
        self.mode = if self.game.alive {
            Mode::Active
        } else {
            Mode::Dead
        };
        if !self.game.alive {
            return;
        }
        let previous_best = self.journal.best_score();
        let events = self.game.finish_play(summary.score, summary.completed);
        self.record_events(events);
        self.journal.record_play(&summary);
        let progress = self.journal.refresh();
        let notes = self.progress_toasts(progress);
        if summary.completed {
            if let Some(field) = field {
                let score = u32::try_from(summary.score.max(0)).unwrap_or(u32::MAX);
                self.effect = Some(Effect::new(EffectKind::Play));
                self.mini_result = Some(ResultView {
                    summary,
                    rating: summary.rating(),
                    new_best: score > previous_best,
                    notes,
                    field,
                });
                self.mode = Mode::MiniResult;
            }
        } else {
            self.queue_progress(notes);
        }
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn abort_mini(&mut self, now: u64) {
        if let Some(mini) = self.mini.as_ref() {
            let summary = mini.abort();
            self.finish_mini(summary, now);
        } else {
            self.mode = Mode::Active;
        }
    }

    fn close_result(&mut self) {
        self.mini_result = None;
        if self.mode == Mode::MiniResult {
            self.mode = if self.game.alive {
                Mode::Active
            } else {
                Mode::Dead
            };
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent, now: u64) {
        if key.kind == KeyEventKind::Release {
            self.holds.release(&key.code);
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if matches!(key.code, KeyCode::Char('c' | 'C')) {
                self.interrupt(now);
            }
            return;
        }
        if key.modifiers.contains(KeyModifiers::ALT) {
            return;
        }
        let repeated = key.kind == KeyEventKind::Repeat;
        // Release-reporting terminals already track the held press; a repeat
        // arriving after release must not resurrect the hold.
        let fresh_press = if self.reliable_release && repeated {
            false
        } else {
            self.holds
                .press(&key.code, repeated, !self.reliable_release)
        };

        if self.debug.is_open() {
            let action = self.debug.handle_key(key, &mut self.game);
            if action == Some(DebugAction::NewGeneration) {
                self.debug.close();
                self.start_debug_farewell(now);
            }
            return;
        }
        if !repeated
            && debug_console::enabled()
            && self.mode == Mode::Active
            && key.code == KeyCode::F(2)
        {
            self.debug.open();
            return;
        }
        if self.star_ceremony.is_some() && !repeated {
            self.finish_star_ceremony();
            self.continue_debug_newgen(now);
            return;
        }
        match self.mode {
            Mode::NameEntry => self.key_name(key, now),
            Mode::Active => {
                if !repeated {
                    self.key_active(key, now);
                }
            }
            Mode::Help => self.key_help(key),
            Mode::ConfirmQuit => self.key_confirm(key, now),
            Mode::MiniGame => self.key_mini(key, fresh_press, now),
            Mode::MiniResult => self.key_result(key),
            Mode::Recover => self.key_recover(key, now),
            Mode::Dead => self.key_dead(key, now),
            Mode::Studio => self.key_studio(key),
            Mode::Journal => self.key_journal(key, now),
        }
    }

    /// Trinkets the current companion is wearing in the meadow.
    pub(crate) fn worn_trinkets(&self) -> [Option<TrinketId>; 3] {
        self.journal.wardrobe.equipped
    }

    /// Try on the highlighted Closet item in its slot, keeping all others.
    pub(crate) fn closet_preview_trinkets(&self) -> [Option<TrinketId>; 3] {
        let mut worn = self.journal.wardrobe.equipped;
        if let Some(def) = catalog().get(self.journal_view.trinket) {
            worn[def.slot.index()] = Some(def.id);
        }
        worn
    }

    /// Handle mouse clicks, drags and wheel events.
    ///
    /// In the main screen the action rows are clickable; in the 3D Studio a
    /// left-button drag orbits the camera and the wheel zooms.
    pub fn handle_mouse(&mut self, mouse: MouseEvent, width: u16, height: u16, now: u64) {
        if self.star_ceremony.is_some()
            && matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left))
        {
            self.finish_star_ceremony();
            self.continue_debug_newgen(now);
            return;
        }
        match self.mode {
            Mode::Studio => {
                self.studio.handle_mouse(mouse);
            }
            Mode::Active => {
                if matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) {
                    if self.style_picker.is_some() {
                        if let Some(skin) =
                            ui::style_picker_skin_at(width, height, mouse.column, mouse.row)
                        {
                            self.frame_skin = skin;
                            self.commit_style();
                        }
                    } else if let Some(key) =
                        ui::footer_key_at(self.frame_skin, width, height, mouse.column, mouse.row)
                    {
                        self.active_char(key.to_ascii_lowercase(), now);
                    } else {
                        self.click_action(mouse.column, mouse.row, width, height, now);
                    }
                }
            }
            Mode::ConfirmQuit => {
                if matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left))
                    && let Some(confirmed) =
                        ui::confirm_choice_at(width, height, mouse.column, mouse.row)
                {
                    if confirmed {
                        self.confirm_quit(now);
                    } else {
                        self.cancel_confirm();
                    }
                }
            }
            Mode::MiniResult => {
                if matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) {
                    self.close_result();
                }
            }
            Mode::Journal => self.click_journal(mouse, width, height, now),
            _ => {}
        }
    }

    fn click_journal(&mut self, mouse: MouseEvent, width: u16, height: u16, now: u64) {
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let Some(action) =
                    ui::journal_click_at(self, width, height, mouse.column, mouse.row)
                else {
                    return;
                };
                match action {
                    ui::JournalClick::Tab(tab) => self.switch_journal_tab(tab, now),
                    ui::JournalClick::Step(delta) => self.move_journal_selection(delta, now),
                    ui::JournalClick::ToggleCloset => self.toggle_closet_trinket(now),
                    ui::JournalClick::ToggleSign => self.toggle_sign_pin(now),
                    ui::JournalClick::Select(index) => match self.journal_view.tab {
                        JournalTab::Badges => {
                            self.journal_view.badge = index.min(BADGES.len() - 1);
                        }
                        JournalTab::Guide => {
                            self.journal_view.guide = index.min(GUIDE_LOOKS - 1);
                        }
                        JournalTab::Album => {
                            self.journal_view.album =
                                index.min(self.journal.keepsakes.len().saturating_sub(1));
                        }
                        JournalTab::Signs => {
                            self.journal_view.sign = StarSign::from_index(index);
                        }
                        JournalTab::Wishes => {
                            self.journal_view.wish = index.min(WISH_SLOTS - 1);
                        }
                        JournalTab::Closet => {
                            if self.journal_view.trinket == index {
                                self.toggle_closet_trinket(now);
                            } else {
                                self.journal_view.trinket = index.min(TRINKET_COUNT - 1);
                                self.mark_closet_selection_seen(now);
                            }
                        }
                    },
                }
            }
            MouseEventKind::ScrollUp => self.move_journal_selection(-1, now),
            MouseEventKind::ScrollDown => self.move_journal_selection(1, now),
            _ => {}
        }
    }

    fn click_action(&mut self, column: u16, row: u16, width: u16, height: u16, now: u64) {
        let Some(index) = ui::action_at(self.frame_skin, width, height, column, row) else {
            return;
        };
        match index {
            0 => self.care(Action::Meal, now),
            1 => self.care(Action::Treat, now),
            2 => self.start_mini(),
            3 => self.care(Action::Clean, now),
            4 => self.care(Action::Sleep, now),
            5 => self.care(Action::Medicine, now),
            6 => self.care(Action::Train, now),
            _ => self.care(Action::Pet, now),
        }
    }

    fn key_studio(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('v' | 'V') | KeyCode::Enter => {
                self.studio.reset_camera();
                self.mode = Mode::Active;
            }
            KeyCode::Char('r' | 'R') => self.studio.reset_camera(),
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            KeyCode::Left | KeyCode::Char('a' | 'A') => self.studio.orbit_step(-0.18, 0.0),
            KeyCode::Right | KeyCode::Char('d' | 'D') => self.studio.orbit_step(0.18, 0.0),
            KeyCode::Up | KeyCode::Char('w' | 'W') => self.studio.orbit_step(0.0, -0.1),
            KeyCode::Down | KeyCode::Char('s' | 'S') => self.studio.orbit_step(0.0, 0.1),
            KeyCode::Char('+' | '=') => self.studio.zoom(1.0),
            KeyCode::Char('-' | '_') => self.studio.zoom(-1.0),
            _ => {}
        }
    }

    fn interrupt(&mut self, now: u64) {
        match self.mode {
            Mode::ConfirmQuit => self.confirm_quit(now),
            Mode::Recover => self.should_quit = true,
            Mode::MiniGame => {
                self.abort_mini(now);
                self.open_confirm();
            }
            _ => self.open_confirm(),
        }
    }

    fn key_name(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Tab => self.cycle_name_suggestion(),
            KeyCode::Left | KeyCode::Char('[') => self.step_name_model(-1),
            KeyCode::Right | KeyCode::Char(']') => self.step_name_model(1),
            KeyCode::Char(ch) if name_char(ch) => {
                if self.name_input_auto {
                    self.name_input.clear();
                    self.name_input_auto = false;
                }
                if self.name_input.chars().count() < MAX_NAME_LEN {
                    self.name_input.push(ch);
                }
            }
            KeyCode::Backspace => {
                if self.name_input_auto {
                    self.name_input.clear();
                    self.name_input_auto = false;
                } else {
                    self.name_input.pop();
                }
            }
            KeyCode::Enter => self.submit_name(now),
            KeyCode::Esc if self.has_game => self.mode = Mode::Dead,
            _ => {}
        }
    }

    fn cycle_name_suggestion(&mut self) {
        if self.name_suggestions.is_empty() {
            return;
        }
        self.name_suggestion_index = (self.name_suggestion_index + 1) % self.name_suggestions.len();
        self.name_input = self.name_suggestions[self.name_suggestion_index].clone();
        self.name_input_auto = true;
    }

    fn step_name_model(&mut self, delta: i32) {
        const BUILTINS: usize = SpriteSet::ALL.len();
        let total = BUILTINS + self.models.models().len();
        if total == 0 {
            return;
        }
        let index = if let Some(custom) = &self.name_custom {
            self.models
                .models()
                .iter()
                .position(|model| model.id() == custom)
                .map_or(0, |position| BUILTINS + position)
        } else {
            SpriteSet::ALL
                .iter()
                .position(|set| *set == self.name_set)
                .unwrap_or(0)
        };
        let next = (index as i32 + delta).rem_euclid(total as i32) as usize;
        if next < BUILTINS {
            self.name_set = SpriteSet::ALL[next];
            self.name_custom = None;
        } else {
            let id = self.models.models()[next - BUILTINS].id().to_string();
            self.name_custom = Some(id);
        }
    }

    /// Label for the model currently highlighted on the new-generation page.
    pub(crate) fn name_model_label(&self) -> String {
        let custom = self
            .name_custom
            .as_deref()
            .and_then(|id| self.models.find(id))
            .map(|model| format!("{} (custom)", model.display_name()));
        custom.unwrap_or_else(|| self.name_set.label().to_string())
    }

    pub(crate) fn name_custom_model(&self) -> Option<&CustomModel> {
        self.name_custom
            .as_deref()
            .and_then(|id| self.models.find(id))
    }

    fn key_active(&mut self, key: KeyEvent, now: u64) {
        if self.style_picker.is_some() {
            self.key_style_picker(key);
            return;
        }
        if let KeyCode::Char(ch) = key.code {
            self.active_char(ch.to_ascii_lowercase(), now);
        }
    }

    fn key_style_picker(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Left | KeyCode::Up | KeyCode::Char('a' | 'A' | 'w' | 'W') => {
                self.frame_skin = self.frame_skin.step(-1);
            }
            KeyCode::Right
            | KeyCode::Down
            | KeyCode::Tab
            | KeyCode::Char('d' | 'D' | 's' | 'S') => {
                self.frame_skin = self.frame_skin.step(1);
            }
            KeyCode::Enter => self.commit_style(),
            KeyCode::Esc => {
                if let Some(picker) = self.style_picker.take() {
                    self.frame_skin = picker.original;
                }
            }
            KeyCode::Char(ch @ '1'..='6') => {
                let index = ch as usize - '1' as usize;
                self.frame_skin = SkinId::ALL[index];
            }
            _ => {}
        }
    }

    fn open_style_picker(&mut self) {
        self.holds.clear();
        self.style_picker = Some(StylePicker {
            original: self.frame_skin,
        });
    }

    fn commit_style(&mut self) {
        let prefs = UiPrefs {
            frame_skin: self.frame_skin,
        };
        if let Err(error) = prefs.save(self.store.path()) {
            self.log(format!("Could not save style preference: {error}"));
        }
        self.style_picker = None;
    }

    fn active_char(&mut self, ch: char, now: u64) {
        match ch {
            '1' => self.care(Action::Meal, now),
            '2' => self.care(Action::Treat, now),
            '3' => self.start_mini(),
            '4' => self.care(Action::Clean, now),
            '5' => self.care(Action::Sleep, now),
            '6' => self.care(Action::Medicine, now),
            '7' => self.care(Action::Train, now),
            '8' => self.care(Action::Pet, now),
            'v' => self.open_studio(),
            'j' => self.open_journal(),
            't' => self.open_style_picker(),
            'h' | '?' => self.mode = Mode::Help,
            's' => self.manual_save(now),
            'q' => self.open_confirm(),
            _ => {}
        }
    }

    fn open_studio(&mut self) {
        self.holds.clear();
        self.studio.reset_camera();
        self.mode = Mode::Studio;
    }

    fn open_journal(&mut self) {
        self.holds.clear();
        self.mode = Mode::Journal;
    }

    fn key_journal(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('j' | 'J') => self.mode = Mode::Active,
            KeyCode::Left | KeyCode::Char('a' | 'A') => {
                self.switch_journal_tab(self.journal_view.tab.step(-1), now);
            }
            KeyCode::Right | KeyCode::Tab | KeyCode::Char('d' | 'D') => {
                self.switch_journal_tab(self.journal_view.tab.step(1), now);
            }
            KeyCode::BackTab => self.switch_journal_tab(self.journal_view.tab.step(-1), now),
            KeyCode::Up | KeyCode::Char('w' | 'W') => self.move_journal_selection(-1, now),
            KeyCode::Down | KeyCode::Char('s' | 'S') => self.move_journal_selection(1, now),
            KeyCode::Char('1') => self.switch_journal_tab(JournalTab::Badges, now),
            KeyCode::Char('2') => self.switch_journal_tab(JournalTab::Guide, now),
            KeyCode::Char('3') => self.switch_journal_tab(JournalTab::Album, now),
            KeyCode::Char('4') => self.switch_journal_tab(JournalTab::Signs, now),
            KeyCode::Char('5') => self.switch_journal_tab(JournalTab::Wishes, now),
            KeyCode::Char('6') => self.switch_journal_tab(JournalTab::Closet, now),
            KeyCode::Enter | KeyCode::Char(' ')
                if key.kind != KeyEventKind::Repeat
                    && matches!(
                        self.journal_view.tab,
                        JournalTab::Closet | JournalTab::Signs
                    ) =>
            {
                if self.journal_view.tab == JournalTab::Closet {
                    self.toggle_closet_trinket(now);
                } else {
                    self.toggle_sign_pin(now);
                }
            }
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            _ => {}
        }
    }

    fn toggle_sign_pin(&mut self, now: u64) {
        let Some(sign) = self.journal_view.sign else {
            return;
        };
        self.journal.star_signs.toggle_pin(sign);
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn toggle_closet_trinket(&mut self, now: u64) {
        let Some(def) = catalog().get(self.journal_view.trinket) else {
            return;
        };
        if self.journal.toggle_trinket(def.id) {
            self.autosave = 0.0;
            self.save_now(now);
        }
    }

    fn switch_journal_tab(&mut self, tab: JournalTab, now: u64) {
        self.journal_view.tab = tab;
        if tab == JournalTab::Album {
            self.journal_view.album = self
                .journal_view
                .album
                .min(self.journal.keepsakes.len().saturating_sub(1));
        }
        if tab == JournalTab::Signs && self.journal_view.sign.is_none() {
            self.journal_view.sign = self.journal.star_signs.active();
        }
        if tab == JournalTab::Closet {
            self.journal_view.trinket = self
                .journal_view
                .trinket
                .min(TRINKET_COUNT.saturating_sub(1));
            self.mark_closet_selection_seen(now);
        }
    }

    fn move_journal_selection(&mut self, delta: i32, now: u64) {
        let count = match self.journal_view.tab {
            JournalTab::Badges => BADGES.len(),
            JournalTab::Guide => GUIDE_LOOKS,
            JournalTab::Album => self.journal.keepsakes.len(),
            JournalTab::Signs => crate::game::star_signs::STAR_SIGN_COUNT,
            JournalTab::Wishes => WISH_SLOTS,
            JournalTab::Closet => TRINKET_COUNT,
        };
        if count == 0 {
            return;
        }
        let step =
            |index: usize| -> usize { (index as i32 + delta).rem_euclid(count as i32) as usize };
        match self.journal_view.tab {
            JournalTab::Badges => self.journal_view.badge = step(self.journal_view.badge),
            JournalTab::Guide => self.journal_view.guide = step(self.journal_view.guide),
            JournalTab::Album => self.journal_view.album = step(self.journal_view.album),
            JournalTab::Signs => {
                let next = match self.journal_view.sign {
                    Some(sign) => step(sign.index()),
                    None if delta < 0 => count - 1,
                    None => 0,
                };
                self.journal_view.sign = StarSign::from_index(next);
            }
            JournalTab::Wishes => self.journal_view.wish = step(self.journal_view.wish),
            JournalTab::Closet => {
                let current = catalog()[self.journal_view.trinket.min(TRINKET_COUNT - 1)].id;
                self.journal_view.trinket = step_grouped_trinket(current, delta).catalog_index();
                self.mark_closet_selection_seen(now);
            }
        }
    }

    /// Visit the highlighted Closet item and persist its cleared new-item dot.
    fn mark_closet_selection_seen(&mut self, now: u64) {
        let Some(def) = catalog().get(self.journal_view.trinket) else {
            return;
        };
        if self.journal.mark_trinket_seen(def.id) {
            self.autosave = 0.0;
            self.save_now(now);
        }
    }

    fn key_result(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Esc => self.close_result(),
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            _ => {}
        }
    }

    fn care(&mut self, action: Action, now: u64) {
        let snapshot = |game: &Game| {
            (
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
        };
        let before = snapshot(&self.game);
        let events = self.game.apply(action);
        let changed = snapshot(&self.game) != before;
        if changed {
            self.journal.record_care(action);
            if let Some(kind) = EffectKind::from_action(action) {
                self.effect = Some(Effect::new(kind));
            }
        }
        self.record_events(events);
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn start_mini(&mut self) {
        match self.game.can_play() {
            Ok(()) => {
                self.mini = Some(MiniGame::new());
                self.holds.clear();
                self.mini_step_timer = 0.0;
                self.mode = Mode::MiniGame;
            }
            Err(reason) => self.log(reason),
        }
    }

    fn manual_save(&mut self, now: u64) {
        if self.save_now(now) {
            self.log("Game saved.");
        }
    }

    fn key_help(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('h' | 'H' | '?') | KeyCode::Esc | KeyCode::Enter => {
                self.mode = Mode::Active;
            }
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            _ => {}
        }
    }

    fn key_confirm(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char('y' | 'Y') | KeyCode::Enter => self.confirm_quit(now),
            KeyCode::Char('n' | 'N' | 'q' | 'Q') | KeyCode::Esc => self.cancel_confirm(),
            _ => {}
        }
    }

    fn key_mini(&mut self, key: KeyEvent, fresh_press: bool, now: u64) {
        if key.code == KeyCode::Esc {
            self.abort_mini(now);
            return;
        }
        let Some(direction) = mini_direction(key.code) else {
            return;
        };
        if self.reliable_release {
            if fresh_press {
                // One tap moves one column; auto-repeat only after a real hold.
                self.step_mini(direction);
                self.mini_step_timer = MINI_HOLD_DELAY;
            }
        } else if self.mini_step_timer <= 0.0 {
            // Legacy terminals report repeats as presses without key-up.
            // Step on those events instead of coasting on a timed hold.
            self.step_mini(direction);
            self.mini_step_timer = MINI_HOLD_STEP;
        }
    }

    fn key_recover(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char('b' | 'B') => {
                if let Some(saved) = self.recovery_backup.take() {
                    self.recovery_message.clear();
                    self.resume(saved, now, Some("Backup restored."));
                }
            }
            KeyCode::Char('n' | 'N') => {
                let backup = self.recovery_backup.take();
                let generation = backup
                    .as_ref()
                    .map_or(1, |saved| saved.game.generation.saturating_add(1));
                if let Some(saved) = backup {
                    self.journal = saved.journal;
                }
                self.has_game = false;
                self.begin_name_entry(generation, now);
            }
            KeyCode::Char('q' | 'Q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    fn key_dead(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char('n' | 'N') | KeyCode::Enter => {
                let generation = self.game.generation.saturating_add(1);
                self.begin_name_entry(generation, now);
            }
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            _ => {}
        }
    }

    fn open_confirm(&mut self) {
        self.confirm_return = self.mode;
        self.mode = Mode::ConfirmQuit;
    }

    fn cancel_confirm(&mut self) {
        let target = self.confirm_return;
        let died_in_background = self.has_game
            && !self.game.alive
            && matches!(target, Mode::Active | Mode::Help | Mode::Journal);
        self.mode = if died_in_background {
            Mode::Dead
        } else {
            target
        };
    }

    fn confirm_quit(&mut self, now: u64) {
        if self.has_game
            && let Err(error) = self.store.save(&self.game, &self.journal, now)
        {
            self.exit_warning = Some(format!("Could not save before quitting: {error}"));
        }
        self.should_quit = true;
    }

    fn begin_name_entry(&mut self, generation: u32, now: u64) {
        self.mode = Mode::NameEntry;
        self.name_generation = generation.max(1);
        self.name_input.clear();
        let seed = now.rotate_left(17)
            ^ u64::from(self.name_generation).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.name_suggestions = names::suggestions(seed, 3);
        self.name_suggestion_index = 0;
        self.name_input = self
            .name_suggestions
            .first()
            .cloned()
            .unwrap_or_else(|| DEFAULT_NAME.to_string());
        self.name_input_auto = true;
        self.name_set = SpriteSet::Classic;
        self.name_custom = None;
        self.models = ModelLibrary::load(&self.store.models_dir());
        self.anim_time = 0.0;
        self.wander_time = 0.0;
        self.reset_walk();
        self.style_picker = None;
        self.mini = None;
        self.mini_result = None;
        self.star_ceremony = None;
        self.debug_newgen = false;
        self.holds.clear();
        self.effect = None;
        self.toasts.clear();
        self.toast_age = 0.0;
        self.night = 0.0;
    }

    fn submit_name(&mut self, now: u64) {
        let trimmed = self.name_input.trim();
        let fallback = self
            .name_suggestions
            .first()
            .map(String::as_str)
            .unwrap_or(DEFAULT_NAME);
        let name = if trimmed.is_empty() {
            fallback.to_string()
        } else {
            trimmed.to_string()
        };
        let generation = self.name_generation.max(1);
        let seed = now.rotate_left(21) ^ u64::from(generation).wrapping_mul(0x9E37_79B9_7F4A_7C15);

        let mut game = Game::new(&name, generation, seed);
        game.set_sprite_set(self.name_set);
        game.set_custom_model(self.name_custom.clone());
        self.game = game;
        self.has_game = true;
        self.mini = None;
        self.mini_result = None;
        self.holds.clear();
        self.mode = Mode::Active;
        self.autosave = 0.0;
        self.effect = None;
        self.night = 0.0;
        self.anim_time = 0.0;
        self.wander_time = 0.0;
        self.reset_walk();
        self.recovery_backup = None;
        self.recovery_message.clear();
        self.messages.clear();
        self.toasts.clear();
        self.toast_age = 0.0;
        self.journal.reach_generation(generation);
        self.log(format!(
            "A new egg appeared! Keep {name} warm for a minute."
        ));
        let progress = self.journal.refresh();
        let notes = self.progress_toasts(progress);
        self.queue_progress(notes);
        self.save_now(now);
    }

    fn resume(&mut self, saved: Saved, now: u64, prefix: Option<&str>) {
        let Saved {
            mut game,
            journal,
            saved_at,
        } = saved;
        let mut missing_model = None;
        if let Some(id) = game.custom_model().map(str::to_owned) {
            self.models = ModelLibrary::load(&self.store.models_dir());
            if self.models.find(&id).is_none() {
                game.set_custom_model(None);
                missing_model = Some(id);
            }
        }
        let away = now.saturating_sub(saved_at);
        let events = if away > 0 {
            game.advance_offline(away as f64)
        } else {
            Vec::new()
        };

        self.game = game;
        self.journal = journal;
        self.has_game = true;
        self.reset_walk();
        self.mini = None;
        self.mini_result = None;
        self.holds.clear();
        self.autosave = 0.0;
        self.effect = None;
        self.night = self.night_target();
        self.messages.clear();
        self.toasts.clear();
        self.toast_age = 0.0;
        self.mode = if self.game.alive {
            Mode::Active
        } else {
            Mode::Dead
        };
        self.confirm_return = self.mode;

        if let Some(prefix) = prefix {
            self.log(prefix);
        }
        self.record_events(events);
        if away > 0 {
            self.log(format!(
                "Welcome back! You were away for {}.",
                format_span(away)
            ));
        }
        if let Some(id) = missing_model {
            self.log(format!(
                "Custom model {id} is unavailable; using {}.",
                self.game.sprite_set().label()
            ));
        }

        if away > 0 || prefix.is_some() {
            self.save_now(now);
        }
    }

    fn record_events(&mut self, events: Vec<Event>) {
        if events.is_empty() {
            return;
        }
        let name = self.game.name.clone();
        let mut died = false;
        let mut star_placement = None;
        for event in events {
            let celebration = match &event {
                Event::Hatched => Some(EffectKind::Hatch),
                Event::Evolved(_) => Some(EffectKind::Evolve),
                _ => None,
            };
            self.log(event.describe(&name));
            if let Some(placement) = self.journal.record_event(&event, &self.game) {
                star_placement = Some(placement);
            }
            if let Some(kind) = celebration {
                self.effect = Some(Effect::new(kind));
            }
            if matches!(event, Event::Died(_)) {
                died = true;
                self.mini = None;
                self.mini_result = None;
                self.effect = None;
                self.mode = Mode::Dead;
            }
        }
        let progress = self.journal.refresh();
        if died {
            self.toasts.clear();
            self.toast_age = 0.0;
            self.star_ceremony = star_placement
                .map(|placement| StarCeremony::new(placement, name.clone(), ui::reduced_motion()));
        } else {
            let notes = self.progress_toasts(progress);
            self.queue_progress(notes);
        }
    }

    fn progress_toasts(&self, events: Vec<JournalEvent>) -> Vec<Toast> {
        events
            .into_iter()
            .map(|event| match event {
                JournalEvent::BadgeUnlocked { badge, tier } => {
                    let def = find_badge(badge).expect("known badge");
                    let stars = star_bar(u32::from(tier) + 1);
                    Toast {
                        icon: def.icon,
                        title: "Badge unlocked".to_string(),
                        detail: format!("{} {}", def.name, stars),
                    }
                }
                JournalEvent::WishCompleted { kind, xp } => Toast {
                    icon: "✧",
                    title: "Wish fulfilled".to_string(),
                    detail: format!("{} · +{} XP", kind.def().title, xp),
                },
                JournalEvent::TrinketUnlocked { id, source } => {
                    let def = id.def();
                    Toast {
                        icon: def.emblem,
                        title: "New trinket".to_string(),
                        detail: format!("{} · {}", def.name, source.label()),
                    }
                }
                JournalEvent::LevelUp { level } => Toast {
                    icon: "✦",
                    title: format!("Hearth Level {level}"),
                    detail: self.journal.hearth().title.to_string(),
                },
            })
            .collect()
    }

    fn queue_progress(&mut self, toasts: Vec<Toast>) {
        self.toasts.extend(toasts);
    }

    fn log(&mut self, text: impl Into<String>) {
        while self.messages.len() >= LOG_LIMIT {
            self.messages.pop_front();
        }
        self.messages.push_back(text.into());
        self.message_age = 0.0;
    }

    fn save_now(&mut self, now: u64) -> bool {
        if !self.has_game {
            return true;
        }
        match self.store.save(&self.game, &self.journal, now) {
            Ok(()) => true,
            Err(error) => {
                self.log(format!("Save failed: {error}"));
                false
            }
        }
    }
}

fn mini_direction(code: KeyCode) -> Option<i32> {
    match code {
        KeyCode::Left | KeyCode::Char('a' | 'A') => Some(-1),
        KeyCode::Right | KeyCode::Char('d' | 'D') => Some(1),
        _ => None,
    }
}

impl ShellGame for App {
    fn on_ready(&mut self, keyboard_enhanced: bool) {
        self.set_reliable_release(keyboard_enhanced);
    }

    fn update(&mut self, delta: Delta, now: u64) {
        match delta {
            Delta::Active(elapsed) => self.tick(elapsed.as_secs_f64(), now),
            Delta::Away(elapsed) => self.tick_away(elapsed.as_secs_f64(), now),
        }
    }

    fn handle_key(&mut self, key: KeyEvent, now: u64) {
        App::handle_key(self, key, now);
    }

    fn handle_mouse(&mut self, mouse: MouseEvent, width: u16, height: u16, now: u64) {
        App::handle_mouse(self, mouse, width, height, now);
    }

    fn draw(&mut self, canvas: &mut Canvas, graphics: &mut EngineGraphics) {
        ui::render_into(self, canvas, graphics);
    }

    fn should_quit(&self) -> bool {
        self.should_quit
    }

    fn poll_interval(&self) -> Duration {
        if matches!(self.mode, Mode::MiniGame | Mode::Studio) {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(50)
        }
    }
}

fn name_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '_'
}

#[cfg(test)]
mod tests;
