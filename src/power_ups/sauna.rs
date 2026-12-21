use crate::{WORLD_H, entities::Ball, world::GameEntities};
use macroquad::prelude::*;

pub const DURATION: f64 = 15.;
pub const RADIUS: f32 = 8.;

#[derive(Clone, Default)]
pub struct Sauna {
    pub remaining: f64,
    pub duration: f64,
    pub drops: Vec<Vec2>,
    pub caught: u8,
    pub splash: f32,
    pub heat: f32,
    until_drop: f64,
}

impl Sauna {
    pub fn active(&self) -> bool {
        self.remaining > 0.
    }

    pub fn activate(&mut self) {
        if !self.active() {
            self.until_drop = 0.5;
        }
        self.duration = DURATION;
        self.remaining = DURATION;
    }

    pub fn advance(&mut self, entities: &mut GameEntities, dt: f32, fountain: bool) {
        self.splash = (self.splash - dt).max(0.);
        if self.active() {
            self.heat = (self.heat + dt * 2.).min(1.);
            self.until_drop -= self.remaining.min(dt as f64);
            self.remaining = (self.remaining - dt as f64).max(0.);
            if self.until_drop <= 0. {
                self.until_drop += 1.;
                self.release_drop(entities);
            }
        } else {
            self.heat = (self.heat - dt).max(0.);
        }

        let paddle = entities.player.active_hitbox(fountain);
        self.drops.retain_mut(|drop| {
            drop.y += 165. * dt;
            if drop.y + RADIUS >= paddle.y
                && drop.y - RADIUS <= paddle.y + paddle.height
                && drop.x + RADIUS >= paddle.x
                && drop.x - RADIUS <= paddle.x + paddle.width
            {
                self.caught += 1;
                if self.caught == 3 {
                    self.caught = 0;
                    self.splash = 0.5;
                    let mut ball = Ball::new();
                    ball.x = paddle.x + paddle.width / 2.;
                    ball.y = paddle.y - ball.radius - 1.;
                    ball.prev_x = ball.x;
                    ball.prev_y = ball.y;
                    ball.velocity_y = -ball.velocity_y.abs();
                    entities.balls.push(ball);
                }
                return false;
            }
            drop.y - RADIUS <= WORLD_H
        });
        if !self.active() && self.drops.is_empty() {
            self.caught = 0;
        }
    }

    fn release_drop(&mut self, entities: &GameEntities) {
        let mut live = entities
            .blocks
            .iter()
            .enumerate()
            .flat_map(|(row, blocks)| {
                blocks
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| b.hits_left > 0)
                    .map(move |(col, _)| (col, row))
            });
        let count = live.clone().count();
        if count > 0 {
            let (col, row) = live.nth(rand::gen_range(0, count)).unwrap();
            let brick = entities.blocks[row][col].rect(entities.grid, col, row);
            self.drops
                .push(vec2(brick.x + brick.width / 2., brick.y + brick.height));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::STEP;

    #[test]
    fn refresh_preserves_progress_and_every_third_catch_launches_from_bottle() {
        for fountain in [false, true] {
            let mut entities = GameEntities::new(0, 0, &[]);
            let paddle = entities.player.active_hitbox(fountain);
            let mut sauna = Sauna::default();
            sauna.activate();
            for n in 1..=6 {
                sauna.drops.push(vec2(paddle.x, paddle.y - RADIUS));
                sauna.advance(&mut entities, STEP, fountain);
                assert_eq!(entities.balls.len(), 1 + n / 3);
                assert_eq!(sauna.caught as usize, n % 3);
                if n == 2 {
                    sauna.drops.push(vec2(0., WORLD_H + RADIUS));
                    let next = sauna.until_drop;
                    sauna.activate();
                    assert_eq!(sauna.remaining, DURATION);
                    assert_eq!(sauna.until_drop, next);
                    sauna.advance(&mut entities, STEP, fountain);
                    assert!(sauna.drops.is_empty());
                    assert_eq!(sauna.caught, 2);
                }
            }
            assert!(sauna.splash > 0.);
            let ball = &entities.balls[2];
            assert_eq!(ball.x, paddle.x + paddle.width / 2.);
            assert!(ball.y + ball.radius < paddle.y && ball.velocity_y < 0.);
            assert_eq!((ball.prev_x, ball.prev_y), (ball.x, ball.y));
        }
    }

    #[test]
    fn only_surviving_bricks_drip_and_last_drop_can_score_after_expiry() {
        let mut entities = GameEntities::new(0, 0, &[]);
        for b in entities.blocks.iter_mut().flatten() {
            b.hits_left = 0;
        }
        let mut sauna = Sauna::default();
        sauna.activate();
        sauna.release_drop(&entities);
        assert!(sauna.drops.is_empty());
        entities.blocks[2][4].hits_left = 1;
        let brick = entities.grid.block_rect(4, 2);
        let mut emitted = 0;
        for _ in 0..1350 {
            sauna.advance(&mut entities, STEP, false);
            if let Some(drop) = sauna.drops.pop() {
                assert_eq!(drop.x, brick.x + brick.width / 2.);
                emitted += 1;
            }
        }
        assert_eq!(emitted, 15);
        assert!(!sauna.active());
        let paddle = entities.player.hitbox();
        sauna.caught = 2;
        sauna.drops.push(vec2(paddle.x, paddle.y - RADIUS - 3.));
        sauna.advance(&mut entities, STEP, false);
        assert_eq!(sauna.caught, 2);
        sauna.advance(&mut entities, STEP, false);
        assert_eq!(entities.balls.len(), 2);
        for _ in 0..180 {
            sauna.advance(&mut entities, STEP, false);
            assert!(sauna.drops.is_empty());
        }
        assert_eq!(sauna.heat, 0.);
        assert_eq!(sauna.splash, 0.);
    }
}
