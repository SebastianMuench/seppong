use crate::{events::GameEvent, system::destroy_block, world::GameEntities};

pub const DURATION: f32 = 12.;
pub const FALL: f32 = 0.9;
const INTERVAL: f32 = 2.;
const FIRST_SHOT: f32 = 0.8;
const FLIGHT: f32 = 0.25;
const PULL: f32 = 0.45;

#[derive(Clone, Default)]
pub struct SpiderPig {
    pub age: f32,
    pub(super) extra: f32,
    target: Option<(usize, usize)>,
}

pub enum Web {
    Shooting(f32),
    Pulling(f32),
}

impl SpiderPig {
    pub fn duration(&self) -> f32 {
        DURATION + self.extra
    }

    // Each cycle fires once, even if another effect takes the target mid-flight.
    pub fn advance(&mut self, entities: &mut GameEntities, dt: f32) -> bool {
        let previous = self.age;
        self.age += dt;
        if self.age >= self.duration() {
            self.target = None;
            return self.age >= self.duration() + FALL;
        }
        let phase = self.phase();
        if phase < 0. {
            return false;
        }
        let fired_at = self.age - phase;
        if previous < fired_at {
            let mut bricks = entities
                .blocks
                .iter()
                .enumerate()
                .flat_map(|(row, blocks)| {
                    blocks
                        .iter()
                        .enumerate()
                        .filter_map(move |(col, block)| (block.hits_left > 0).then_some((row, col)))
                });
            let count = bricks.clone().count();
            if count > 0 {
                self.target = bricks.nth(macroquad::rand::gen_range(0, count));
                entities.events.push(GameEvent::WebShot);
            }
        }
        if let Some((row, col)) = self.target {
            if phase >= FLIGHT + PULL {
                self.target = None;
            } else if previous < fired_at + FLIGHT {
                if entities.blocks[row][col].hits_left == 0 {
                    self.target = None;
                } else if phase >= FLIGHT {
                    entities.events.push(GameEvent::WebAttached);
                    destroy_block(entities, row, col);
                }
            }
        }
        false
    }

    fn phase(&self) -> f32 {
        (self.age - FIRST_SHOT) % INTERVAL
    }

    pub fn web(&self) -> Option<(usize, usize, Web)> {
        let (row, col) = self.target?;
        let phase = self.phase();
        let web = if phase < FLIGHT {
            Web::Shooting(phase / FLIGHT)
        } else {
            Web::Pulling((phase - FLIGHT) / PULL)
        };
        Some((row, col, web))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        levels::{Grid, LEVEL_COUNT},
        power_ups::PowerUp,
        settings::GameSettings,
        world::{RoundOutcome, STEP, World},
    };

    #[test]
    fn six_webs_then_a_harmless_fall_at_both_speeds() {
        for dt in [STEP, STEP * crate::power_ups::partybox::SLOW_FACTOR] {
            let mut entities = GameEntities::new(0, 0, &[]);
            let mut pig = SpiderPig::default();
            let count = |e: &GameEntities| {
                e.blocks
                    .iter()
                    .flatten()
                    .filter(|b| b.hits_left > 0)
                    .count()
            };
            let start = count(&entities);
            while pig.age < DURATION {
                assert!(!pig.advance(&mut entities, dt));
            }
            assert_eq!(count(&entities), start - 6);
            assert_eq!(
                entities
                    .events
                    .iter()
                    .filter(|e| matches!(e, GameEvent::WebShot))
                    .count(),
                6
            );
            assert_eq!(
                entities
                    .events
                    .iter()
                    .filter(|e| matches!(e, GameEvent::WebAttached))
                    .count(),
                6
            );
            assert!(pig.web().is_none());
            assert!(pig.advance(&mut entities, FALL + dt));
            assert_eq!(count(&entities), start - 6);
        }
    }

    #[test]
    fn a_ball_can_take_the_target_without_duplicate_drops() {
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut pig = SpiderPig::default();
        pig.advance(&mut entities, FIRST_SHOT);
        let (row, col, _) = pig.web().unwrap();
        entities.blocks[row][col].power_up = Some(PowerUp::ExtraBall);
        destroy_block(&mut entities, row, col);
        pig.advance(&mut entities, FLIGHT);
        assert!(pig.web().is_none());
        assert_eq!(entities.falling_power_ups.len(), 1);
        assert!(
            !entities
                .events
                .iter()
                .any(|e| matches!(e, GameEvent::WebAttached))
        );
    }

    #[test]
    fn web_clears_the_last_reinforced_brick_and_releases_its_drop() {
        let settings = GameSettings::default();
        for level in [0, LEVEL_COUNT - 1] {
            let mut world = World::new(level, Grid::Portrait, &settings);
            for block in world.entities.blocks.iter_mut().flatten() {
                block.hits_left = 0;
            }
            let brick = &mut world.entities.blocks[2][1];
            brick.hits_left = 3;
            brick.power_up = Some(PowerUp::PinkDonut);
            world.active.spider_pig = Some(Default::default());
            let result = (0..110)
                .map(|_| world.tick(Default::default(), 1., &settings))
                .find(|outcome| !matches!(outcome, RoundOutcome::Playing));
            if level == 0 {
                assert!(matches!(result, Some(RoundOutcome::LevelCleared)));
            } else {
                assert!(matches!(result, Some(RoundOutcome::GameWon)));
            }
            assert_eq!(world.entities.falling_power_ups.len(), 1);
            assert_eq!(world.entities.blocks[2][1].hits_left, 0);
        }
    }
}
