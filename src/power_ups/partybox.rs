use super::BallModifier;
use crate::{WORLD_H, WORLD_W, entities::Ball};
use macroquad::math::{Vec2, vec2};

pub const SPEAKERS: [Vec2; 2] = [
    vec2(24., WORLD_H * 0.69),
    vec2(WORLD_W - 24., WORLD_H * 0.69),
];
pub const INTERVAL: f32 = 1.1;
const PULSES: usize = 8;
const TRAVEL: f32 = 2.2;
const SPEED: f32 = WORLD_W * 1.2 / TRAVEL;
pub const WAVE_WIDTH: f32 = 3.;
pub const SLOW_TIME: f32 = 0.65;
pub const SLOW_FACTOR: f32 = 0.55;

#[derive(Clone, Default)]
pub struct PartyBox {
    pub elapsed: f32,
    extra: usize,
}

impl PartyBox {
    pub fn restart(&mut self, forged: bool) {
        let remaining = self
            .extra
            .saturating_sub((self.elapsed / INTERVAL) as usize);
        self.extra = if forged { 4 } else { remaining };
        self.elapsed = 0.;
    }

    // The pickup event launches wave zero.
    pub fn next_wave(&self, step: f32) -> Option<usize> {
        (1..PULSES + self.extra).find(|&i| {
            let at = i as f32 * INTERVAL;
            self.elapsed < at && self.elapsed + step >= at
        })
    }

    // Use the same origin and radius for drawing and hit detection.
    pub fn waves(&self) -> impl Iterator<Item = (Vec2, f32)> {
        (0..PULSES + self.extra).filter_map(|i| {
            let age = self.elapsed - i as f32 * INTERVAL;
            (0.0..TRAVEL)
                .contains(&age)
                .then(|| (SPEAKERS[i % 2], age * SPEED))
        })
    }
}

impl BallModifier for PartyBox {
    fn advance(&mut self, dt: f32, balls: &mut [Ball]) {
        self.elapsed += dt;
        for (center, radius) in self.waves() {
            for ball in balls.iter_mut().filter(|b| !b.is_held()) {
                // Check the crossing between frames, including a fast-moving ball.
                let previous =
                    vec2(ball.prev_x, ball.prev_y).distance(center) - (radius - dt * SPEED);
                let current = vec2(ball.x, ball.y).distance(center) - radius;
                let margin = ball.radius + WAVE_WIDTH / 2.;
                if previous.min(current) <= margin && previous.max(current) >= -margin {
                    ball.slow_remaining = SLOW_TIME;
                }
            }
        }
    }

    fn finished(&self) -> bool {
        self.elapsed >= (PULSES + self.extra - 1) as f32 * INTERVAL + TRAVEL
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::Paddle;

    fn ball_at(x: f32) -> Ball {
        Ball {
            x,
            prev_x: x,
            y: SPEAKERS[0].y,
            prev_y: SPEAKERS[0].y,
            ..Ball::new()
        }
    }

    #[test]
    fn only_crossed_free_balls_slow_even_when_a_frame_skips_the_ring() {
        let mut effect = PartyBox {
            extra: 0,
            elapsed: 0.3,
        };
        let mut balls = [
            ball_at(120.),
            ball_at(140.),
            ball_at(220.),
            ball_at(45.),
            ball_at(120.),
        ];
        balls[1].slow_remaining = 0.3;
        balls[4].hold_on_paddle(Paddle::new().hitbox());
        effect.advance(0.2, &mut balls);
        assert_eq!(
            balls.map(|b| b.slow_remaining),
            [SLOW_TIME, SLOW_TIME, 0., 0., 0.]
        );
    }

    #[test]
    fn a_fast_ball_can_cross_a_wave_from_behind() {
        let mut balls = [ball_at(190.)];
        balls[0].prev_x = 135.;
        PartyBox {
            extra: 0,
            elapsed: 0.5,
        }
        .advance(0.01, &mut balls);
        assert_eq!(balls[0].slow_remaining, SLOW_TIME);
    }

    #[test]
    fn pulses_alternate_and_stop_after_the_last_ring() {
        let mut effect = PartyBox::default();
        for index in 0..PULSES {
            effect.elapsed = index as f32 * INTERVAL;
            assert_eq!(effect.waves().last(), Some((SPEAKERS[index % 2], 0.)));
            assert!(!effect.finished());
        }
        effect.advance(TRAVEL + 0.01, &mut []);
        assert!(effect.finished());
        assert_eq!(effect.waves().count(), 0);
    }
}
