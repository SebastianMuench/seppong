use crate::{
    assets::GameTextures,
    audio::Audio,
    draw::{
        self, draw_game, draw_item_overview, draw_menu, draw_pause, draw_settings, set_game_camera,
    },
    input::PlayerControls,
    levels::Grid,
    menu::{PauseAction, ResultAction, UiState},
    minigames::{Minigame, seppong::Phase},
    screens::{self, Action},
    settings::GameSettings,
    state::GameState::{self, Menu},
    world::{RoundOutcome, STEP, World},
};
use macroquad::{
    camera::set_default_camera,
    input::{KeyCode, MouseButton, is_key_pressed, is_mouse_button_pressed, mouse_position},
    math::Vec2,
    time::get_frame_time,
};

#[cfg(feature = "preview")]
mod preview;

pub struct Game {
    #[cfg(feature = "preview")]
    preview: preview::Preview,
    audio: Audio,
    pub world: World,
    pub effects: draw::particles::Effects,
    pub textures: GameTextures,
    pub state: GameState,
    pub ui: UiState,
    pub settings: GameSettings,
    controls: PlayerControls,
    pointer_controls: bool,
}

impl Game {
    pub fn new(textures: GameTextures) -> Self {
        let settings = GameSettings::default();

        Game {
            #[cfg(feature = "preview")]
            preview: Default::default(),
            audio: Audio::new(&settings),
            world: World::new(0, Grid::Standard, &settings),
            effects: Default::default(),
            textures,
            state: Menu,
            ui: UiState::default(),
            settings,
            controls: PlayerControls::default(),
            pointer_controls: false,
        }
    }

    fn start_level(&mut self, level: usize) {
        self.controls = PlayerControls::default();
        let mobile = crate::touch_layout();
        let grid =
            if mobile && macroquad::window::screen_width() < macroquad::window::screen_height() {
                Grid::Portrait
            } else if mobile {
                Grid::Landscape
            } else {
                Grid::Standard
            };
        let mut aldi = crate::aldi::CussengAldi::default();
        let mut forge = Default::default();
        let extra_lives = if matches!(self.state, GameState::LevelCleared)
            && level == self.world.entities.level + 1
        {
            forge = self.world.entities.heroes.forge;
            aldi = self.world.entities.heroes.aldi.next_level();
            self.world.entities.extra_lives
        } else {
            0
        };
        self.world = World::new(level, grid, &self.settings);
        self.world.entities.extra_lives = extra_lives;
        self.world.entities.heroes.forge = forge;
        self.world.entities.heroes.aldi = aldi;
        if aldi.owned[crate::aldi::SWEATER] {
            self.world.entities.player.add_sweater();
        }
        self.effects.reset();
        self.ui.result = ResultAction::Play;
        self.state = GameState::Playing;
    }

    pub fn update(&mut self) {
        self.ui.gallery.layout = draw::layout();
        #[cfg(feature = "preview")]
        if self.update_preview() {
            return;
        }
        // Macroquad also emits mouse presses for short touches that end within one frame.
        let press =
            is_mouse_button_pressed(MouseButton::Left).then(|| Vec2::from(mouse_position()));
        self.pointer_controls |= press.is_some();

        if matches!(self.state, GameState::LevelCleared | GameState::GameWon) {
            self.effects.advance(get_frame_time());
        }
        match self.state {
            GameState::Minigame(mut session) => {
                self.world.entities.events.clear();
                let result = session.advance(self, press, get_frame_time());
                let outcome = self.world.resolve_minigame(session, result);
                self.apply_outcome(outcome);
            }
            GameState::Playing => {
                if let Some(t) = self.world.entities.heroes.aldi.summon {
                    let elapsed = t + get_frame_time();
                    self.world.entities.heroes.aldi.summon =
                        (elapsed < crate::aldi::DURATION).then_some(elapsed);
                } else if is_key_pressed(KeyCode::P)
                    || is_key_pressed(KeyCode::Escape)
                    || press.is_some_and(|p| draw::pause_button().contains(p))
                {
                    self.state = GameState::Pause(PauseAction::Resume);
                    self.controls = PlayerControls::default();
                } else {
                    self.controls.capture(press.is_some());
                    let aspect = draw::board_aspect();
                    for _ in 0..self
                        .world
                        .timers
                        .ticks_due(get_frame_time(), self.settings.speed)
                    {
                        self.effects.advance(STEP);
                        let outcome =
                            self.world
                                .tick(self.controls.next_tick(), aspect, &self.settings);
                        self.apply_outcome(outcome);
                        if self.world.entities.heroes.aldi.summon.is_some()
                            || !matches!(self.state, GameState::Playing)
                        {
                            break;
                        }
                    }
                }
            }
            state => {
                let action = screens::update(
                    state,
                    &mut self.ui,
                    &mut self.settings,
                    self.world.entities.level,
                    press,
                );
                self.apply_action(action);
            }
        }
        self.audio
            .update(self.state, self.world.entities.level, &self.settings);
        if matches!(self.state, GameState::Playing)
            && let Some(t) = self.world.entities.heroes.aldi.summon
        {
            self.audio.summon(t);
        }
    }

    fn apply_action(&mut self, action: Action) {
        match action {
            Action::Stay => {}
            Action::Show(state) => self.state = state,
            Action::StartLevel(level) => self.start_level(level),
            Action::Fullscreen(on) => macroquad::window::set_fullscreen(on),
            Action::RefreshDrops => self.world.entities.recalculate_power_ups(
                self.settings.item_frequency.drop_chance(),
                &self.settings.enabled_items,
            ),
            #[cfg(not(target_arch = "wasm32"))]
            Action::Exit => std::process::exit(0),
        }
    }

    pub fn draw(&self) {
        let lang = self.settings.language;
        match self.state {
            GameState::Minigame(session) => session.draw(self),
            GameState::Menu => {
                draw_menu(self.ui.main_menu.selected_option(), &self.textures, lang);
            }
            GameState::ItemOverview => {
                draw_item_overview(&self.ui.gallery, &self.textures, &self.settings);
            }
            GameState::Settings => {
                draw_settings(
                    &self.ui.settings_menu,
                    &self.settings,
                    &self.textures.speed_icons,
                );
            }
            GameState::Playing => {
                self.draw_playing();
                draw::draw_countdown(self.world.timers.resume_fraction());
                if self.pointer_controls || self.world.automatic() {
                    set_default_camera();
                    draw::draw_pause_button();
                }
            }
            GameState::Pause(selected) => {
                self.draw_playing();
                draw::set_ui_camera();
                draw_pause(self.world.entities.level + 1, selected, lang);
            }
            GameState::GameOver | GameState::GameWon => {
                draw::result::draw_result(
                    &self.world.entities,
                    matches!(self.state, GameState::GameWon),
                    self.ui.result,
                    lang,
                );
                if matches!(self.state, GameState::GameWon) {
                    set_game_camera();
                    self.effects.draw(true);
                }
            }
            GameState::LevelCleared => {
                self.draw_playing();
                draw::set_ui_camera();
                draw::draw_level_cleared(self.world.entities.level + 1, lang);
            }
        }
    }

    fn apply_outcome(&mut self, outcome: RoundOutcome) {
        // The small board shares collision sounds but has its own coordinates.
        let mini_board = matches!(self.state, GameState::Minigame(Minigame::Seppong(c)) if c.phase == Phase::Play);
        for &event in &self.world.entities.events {
            self.audio.on_event(event, self.settings.effects_volume);
            if !mini_board {
                self.effects.on_event(event);
            }
        }
        self.state = match outcome {
            RoundOutcome::Playing => GameState::Playing,
            RoundOutcome::Minigame(session) => {
                self.controls = PlayerControls::default();
                GameState::Minigame(session)
            }
            RoundOutcome::LevelCleared => GameState::LevelCleared,
            RoundOutcome::GameOver => GameState::GameOver,
            RoundOutcome::GameWon => GameState::GameWon,
        };
    }

    pub fn draw_playing(&self) {
        self.textures.rooms.draw(
            self.world.entities.level,
            self.world.timers.now as f32,
            self.world.active.sauna.heat,
        );
        set_game_camera();
        if matches!(self.state, GameState::Playing) {
            draw::camera_offset(crate::aldi_draw::shake(self.world.entities.heroes.aldi));
        }
        draw::background::shade();
        draw_game(self);
        let show_aldi = matches!(self.state, GameState::Playing)
            && self
                .settings
                .enabled_items
                .contains(&crate::entities::PowerUp::CussengAldi);
        let aldi = self.world.entities.heroes.aldi;
        if show_aldi {
            draw::camera_offset(crate::aldi_draw::shake(aldi));
            crate::aldi_draw::draw(aldi, draw::board_aspect());
        }
        draw::light_switch::dim(self);
        draw::hud(
            self.settings.language,
            self.world.entities.level + 1,
            self.world
                .entities
                .blocks
                .iter()
                .flatten()
                .filter(|b| b.hits_left > 0)
                .count(),
            &self.world.active.sauna,
            &self.world.entities.heroes,
        );
        draw::extra_lives(self.world.entities.extra_lives);
        if show_aldi && aldi.summon.is_none() {
            draw::aldi_tracker(aldi);
        }
    }
}
