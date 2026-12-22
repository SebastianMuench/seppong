//! Opt-in visual fixtures. See docs/preview.md.
use super::{Game, GameState, KeyCode, STEP, draw, is_key_pressed};
use crate::{
    WORLD_H, WORLD_W,
    entities::FallingPowerUp,
    power_ups::{POWER_UP_CATALOG, PowerUp, forge},
    settings::{GameSettings, Language},
    world::World,
};

#[derive(Default)]
pub(super) struct Preview {
    started: bool,
    frozen: bool,
}

#[derive(Default)]
struct Scene {
    language: Option<Language>,
    gallery: Option<PowerUp>,
    charges: Option<u32>,
    effects: Vec<Pickup>,
    drops: Vec<Pickup>,
    ticks: Option<u16>,
}

use forge::Pickup;

fn item(name: &str) -> Option<PowerUp> {
    POWER_UP_CATALOG
        .iter()
        .map(|entry| entry.power_up)
        .find(|kind| format!("{kind:?}").eq_ignore_ascii_case(name))
}

impl Pickup {
    fn parse(value: &str) -> Option<Self> {
        let forged = value.starts_with('+');
        let kind = item(value.strip_prefix('+').unwrap_or(value))?;
        if forged {
            Self::forged(kind)
        } else {
            Some(Self::normal(kind))
        }
    }

    fn at(self, x: f32, y: f32) -> FallingPowerUp {
        let (width, height) = self.kind().info().size;
        FallingPowerUp {
            pickup: self,
            piece: None,
            age: 0.,
            width,
            height,
            x: x - width / 2.,
            y: y - height / 2.,
            velocity_y: WORLD_H * 0.002,
        }
    }
}

impl Scene {
    fn parse(spec: &str) -> Result<Self, &str> {
        let mut scene = Self::default();
        for token in spec.split_whitespace() {
            let (key, value) = token.split_once('=').ok_or(token)?;
            match key {
                "lang" => {
                    scene.language = Some(match value {
                        "de" => Language::German,
                        "en" => Language::English,
                        _ => return Err(token),
                    })
                }
                "gallery" => scene.gallery = Some(item(value).ok_or(token)?),
                "charges" => scene.charges = Some(value.parse().map_err(|_| token)?),
                "ticks" => scene.ticks = Some(value.parse().map_err(|_| token)?),
                "drop" => scene.drops.push(Pickup::parse(value).ok_or(token)?),
                "effect" => {
                    let pickup = Pickup::parse(value).ok_or(token)?;
                    if pickup.kind() == PowerUp::CussengAldi {
                        return Err(token);
                    }
                    scene.effects.push(pickup);
                }
                _ => return Err(token),
            }
        }
        if scene.gallery.is_some()
            && (scene.charges.is_some() || !scene.drops.is_empty() || !scene.effects.is_empty())
        {
            return Err("gallery requires a separate scene");
        }
        Ok(scene)
    }

    fn populate(&self, world: &mut World, settings: &GameSettings) -> GameState {
        let entities = &mut world.entities;
        entities.heroes.forge.charges = self.charges.unwrap_or_default();
        // Collect on the real paddle before laying out the remaining drops.
        let paddle = entities.player.active_hitbox(false);
        for pickup in &self.effects {
            entities
                .falling_power_ups
                .push(pickup.at(paddle.x + paddle.width / 2., paddle.y));
        }
        let session = world.active.collect(entities, settings, world.timers.now);
        for (index, pickup) in self.drops.iter().enumerate() {
            let x = WORLD_W * (index + 1) as f32 / (self.drops.len() + 1) as f32;
            entities.falling_power_ups.push(pickup.at(x, WORLD_H * 0.6));
            if pickup.kind() == PowerUp::CussengAldi {
                entities
                    .heroes
                    .aldi
                    .resolve(&mut entities.falling_power_ups);
            }
        }
        session.map_or(GameState::Playing, GameState::Minigame)
    }
}

impl Game {
    fn load_preview(&mut self, scene: Scene) {
        if let Some(lang) = scene.language {
            self.settings.language = lang;
        }
        self.preview.frozen = scene.ticks.is_some();
        if let Some(kind) = scene.gallery {
            self.ui.gallery.selected_index = kind as usize;
            self.ui.gallery.preview_time = scene.ticks.map(|n| n as f32 * STEP);
            self.state = GameState::ItemOverview;
            return;
        }
        macroquad::rand::srand(42);
        self.state = GameState::Menu;
        self.start_level(0);
        self.state = scene.populate(&mut self.world, &self.settings);
        for _ in 0..scene.ticks.unwrap_or_default() {
            if !matches!(self.state, GameState::Playing) {
                break;
            }
            self.preview_tick();
        }
    }

    fn preview_tick(&mut self) {
        self.effects.advance(STEP);
        let outcome = self
            .world
            .tick(Default::default(), draw::board_aspect(), &self.settings);
        self.apply_outcome(outcome);
    }

    pub(super) fn update_preview(&mut self) -> bool {
        if !self.preview.started || is_key_pressed(KeyCode::R) {
            self.preview.started = true;
            let spec = option_env!("SEPPONG_PREVIEW")
                .unwrap_or("drop=Forge drop=+PartyBox charges=5 ticks=0");
            self.load_preview(
                Scene::parse(spec)
                    .unwrap_or_else(|bad| panic!("Invalid SEPPONG_PREVIEW option: {bad}")),
            );
            macroquad::prelude::info!("Seppong preview ready");
            return true;
        }
        if is_key_pressed(KeyCode::L) {
            self.settings.language = match self.settings.language {
                Language::German => Language::English,
                Language::English => Language::German,
            };
        }
        if matches!(self.state, GameState::Playing) && is_key_pressed(KeyCode::G) {
            self.state = GameState::ItemOverview;
            self.ui.gallery.preview_time = None;
            return true;
        }
        let step = is_key_pressed(KeyCode::N);
        let toggle = is_key_pressed(KeyCode::F);
        if matches!(self.state, GameState::ItemOverview) {
            let activate = is_key_pressed(KeyCode::A);
            if activate || is_key_pressed(KeyCode::D) {
                let kind = self.ui.gallery.selected_item().power_up;
                let pickup = if macroquad::input::is_key_down(KeyCode::LeftShift)
                    || macroquad::input::is_key_down(KeyCode::RightShift)
                {
                    Pickup::forged(kind).unwrap_or_else(|| Pickup::normal(kind))
                } else {
                    Pickup::normal(kind)
                };
                let mut scene = Scene {
                    ticks: Some(0),
                    ..Default::default()
                };
                if activate && kind != PowerUp::CussengAldi {
                    scene.effects.push(pickup);
                } else {
                    scene.drops.push(pickup);
                }
                self.load_preview(scene);
                return true;
            }
            let time = &mut self.ui.gallery.preview_time;
            if toggle {
                *time = if time.is_some() {
                    None
                } else {
                    Some(macroquad::time::get_time() as f32)
                };
            }
            if step {
                *time.get_or_insert_with(|| macroquad::time::get_time() as f32) += STEP;
            }
            return false;
        }
        if !matches!(self.state, GameState::Playing) {
            self.preview.frozen = false;
            return false;
        }
        if toggle {
            self.preview.frozen = !self.preview.frozen;
        }
        if step {
            self.preview.frozen = true;
            self.preview_tick();
        }
        self.preview.frozen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_separates_collected_and_falling_items() {
        let scene =
            Scene::parse("charges=8 effect=Forge effect=+Sauna drop=+PartyBox drop=Forge ticks=0")
                .unwrap();
        let settings = GameSettings::default();
        let mut world = World::new(0, crate::levels::Grid::Standard, &settings);
        assert!(matches!(
            scene.populate(&mut world, &settings),
            GameState::Playing
        ));
        assert_eq!(world.entities.heroes.forge.charges, 13);
        assert_eq!(world.active.sauna.remaining, 22.5);
        let drops = &world.entities.falling_power_ups;
        assert_eq!(drops.len(), 2);
        assert!(drops[0].pickup.is_forged() && !drops[1].pickup.is_forged());
        assert!(drops[0].x < drops[1].x);
        assert_eq!(scene.ticks, Some(0));
    }

    #[test]
    fn forged_previews_match_charged_brick_drops() {
        for entry in POWER_UP_CATALOG {
            let kind = entry.power_up;
            let mut forge = forge::Forge { charges: 1 };
            let preview = Pickup::parse(&format!("+{kind:?}"));
            let drop = forge.spend(kind);
            assert_eq!(preview, drop.is_forged().then_some(drop));
            assert_eq!(forge.charges, u32::from(preview.is_none()));
        }
    }

    #[test]
    fn gallery_and_invalid_options() {
        let scene = Scene::parse("lang=en gallery=lightswitch ticks=10").unwrap();
        assert_eq!(scene.gallery, Some(PowerUp::LightSwitch));
        assert!(matches!(scene.language, Some(Language::English)));
        for bad in [
            "drop=+Forge",
            "effect=Unknown",
            "gallery=Pool drop=Pool",
            "ticks=-1",
            "lang=fr",
        ] {
            assert!(Scene::parse(bad).is_err());
        }
    }
}
