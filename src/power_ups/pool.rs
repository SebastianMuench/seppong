use super::BallModifier;
use crate::{WORLD_H, entities::Ball};

const RISE: f32 = 1.;
const DRAIN: f32 = 2.;
const DURATION: f32 = 8.;
const DEPTH: f32 = WORLD_H * 0.24;

#[derive(Clone, Default)]
pub struct Pool {
    pub elapsed: f32,
    extra: f32,
    pub splashes: Vec<(f32, f32)>,
}

impl Pool {
    pub fn refresh_for(&mut self, scale: f32) {
        let remaining = DURATION + self.extra - self.elapsed;
        self.refresh();
        self.extra = (DURATION * scale).max(remaining + self.elapsed) - DURATION;
    }

    fn fill(&self) -> f32 {
        (self.elapsed / RISE)
            .min((DURATION + self.extra - self.elapsed) / DRAIN)
            .clamp(0., 1.)
    }

    pub fn surface(&self) -> f32 {
        WORLD_H - DEPTH * self.fill()
    }
}

impl BallModifier for Pool {
    fn refresh(&mut self) {
        // Resume filling from the current depth, even during drainage.
        self.elapsed = self.fill() * RISE;
    }

    fn finished(&self) -> bool {
        self.elapsed >= DURATION + self.extra
    }

    fn advance(&mut self, dt: f32, balls: &mut [Ball]) {
        self.elapsed += dt;
        self.splashes.retain_mut(|(_, age)| {
            *age += dt;
            *age < 0.35
        });
        if self.finished() {
            return;
        }

        let surface = self.surface();
        for ball in balls {
            if ball.is_held() || ball.y + ball.radius < surface {
                continue;
            }
            // The rising surface can overtake an upward-moving ball.
            ball.y = surface - ball.radius;
            if ball.velocity_y > 0. {
                ball.velocity_y = -ball.velocity_y;
                self.splashes.push((ball.x, 0.));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::Paddle;

    #[test]
    fn rises_holds_drains_and_refreshes_without_jumping() {
        let mut pool = Pool::default();
        assert_eq!(pool.surface(), WORLD_H);
        pool.advance(1., &mut []);
        assert_eq!(pool.surface(), WORLD_H - DEPTH);
        pool.advance(5., &mut []);
        assert_eq!(pool.surface(), WORLD_H - DEPTH);
        pool.advance(1., &mut []);
        let halfway = WORLD_H - DEPTH / 2.;
        assert_eq!(pool.surface(), halfway);
        pool.refresh();
        assert_eq!(pool.surface(), halfway);
        pool.advance(0.5, &mut []);
        assert_eq!(pool.surface(), WORLD_H - DEPTH);
        pool.advance(7., &mut []);
        assert!(pool.finished());
        assert_eq!(pool.surface(), WORLD_H);
    }

    #[test]
    fn catches_fast_balls_and_leaves_held_balls_alone() {
        let mut pool = Pool::default();
        let mut balls = [Ball::new(), Ball::new(), Ball::new()];
        balls[0].y = WORLD_H + 12.;
        balls[0].velocity_y = 150.;
        balls[1].y = WORLD_H - 20.;
        balls[1].velocity_y = -1.;
        balls[2].hold_on_paddle(Paddle::new().hitbox());
        let held_y = balls[2].y;
        pool.advance(1., &mut balls);
        assert_eq!(balls[0].velocity_y, -150.);
        assert_eq!(balls[1].velocity_y, -1.);
        for ball in &balls[..2] {
            assert_eq!(ball.y + ball.radius, pool.surface());
        }
        assert_eq!(balls[2].y, held_y);
        assert_eq!(pool.splashes.len(), 1);
    }
}
