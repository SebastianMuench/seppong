pub mod door;
pub mod expedition;
pub mod light_switch;
pub mod pirates;
pub mod seppong;

use crate::{draw, game::Game, power_ups::heroes::Hero};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChallengeOutcome {
    Running,
    Won,
    Lost,
}

/// A challenge may grant several rewards before it finishes.
pub enum Reward {
    FreeHit,
    Hero(Hero),
    Wish(usize),
    Kraken { row: usize, columns: usize },
    Backpack,
}

#[derive(Clone, Copy)]
pub enum Minigame {
    Seppong(seppong::Challenge),
    Pirates(pirates::Challenge),
    Expedition(expedition::Challenge),
    Door(door::Challenge),
    LightSwitch(light_switch::Challenge),
}

impl Minigame {
    pub fn pirates() -> Self {
        Self::Pirates(pirates::Challenge::new(rand::gen_range(0, 2)))
    }

    pub fn advance(&mut self, game: &mut Game, press: Option<Vec2>, dt: f32) -> ChallengeOutcome {
        match self {
            Self::LightSwitch(c) => {
                let pending = c.result.is_none();
                let answer = if pending {
                    draw::light_switch::input(c, press)
                } else {
                    None
                };
                let outcome = c.advance(answer, dt);
                if pending && c.result == Some(ChallengeOutcome::Lost) {
                    game.world
                        .entities
                        .events
                        .push(crate::events::GameEvent::Breaker);
                }
                outcome
            }
            Self::Door(c) => c.advance(&mut game.world, draw::door::input(press), dt),
            Self::Seppong(c) => {
                if c.phase == seppong::Phase::Reward {
                    game.effects.advance(dt);
                }
                c.advance(
                    &mut game.world,
                    draw::seppong::input(),
                    dt,
                    game.settings.speed,
                )
            }
            Self::Expedition(c) => {
                let input = draw::expedition::input(c, game, press);
                c.advance(&mut game.world, &game.settings.enabled_items, input, dt)
            }
            Self::Pirates(challenge) => {
                if matches!(challenge.phase, pirates::Phase::Kraken { .. }) {
                    game.effects.advance(dt);
                }
                challenge.advance(&mut game.world, draw::pirates::input(press), dt)
            }
        }
    }

    pub fn draw(self, game: &Game) {
        match self {
            Self::Door(c) => draw::door::draw(game, c),
            Self::LightSwitch(c) => draw::light_switch::draw(game, c),
            Self::Seppong(c) => draw::seppong::draw(game, c),
            Self::Expedition(c) => draw::expedition::draw(game, c),
            Self::Pirates(challenge) => draw::pirates::draw(game, challenge),
        }
    }
}
