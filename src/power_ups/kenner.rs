use crate::{
    PADDLE_MOVE_DELTA, WORLD_H, WORLD_W,
    entities::{Ball, FallingPowerUp, Paddle},
};

#[derive(Clone, Default)]
pub struct Kenner {
    pub elapsed: f32,
    pub extra: f32,
}

impl Kenner {
    pub fn duration(&self) -> f32 {
        6. + self.extra
    }

    pub fn advance(&mut self, dt: f32) -> bool {
        self.elapsed += dt;
        self.elapsed >= self.duration()
    }
}

pub fn steer(player: &mut Paddle, balls: &[Ball], items: &[FallingPowerUp], fountain: bool) {
    let hitbox = player.active_hitbox(fountain);
    let center = hitbox.x + hitbox.width / 2.;
    // Bottom protection lets Kenner chase the first reachable pickup.
    let pickup = items
        .iter()
        .filter_map(|item| {
            let ticks = ((hitbox.y + hitbox.height - item.y) / item.velocity_y).floor();
            let target = item.x + item.width / 2.;
            let gap = (target - center).abs() - (hitbox.width + item.width) / 2.;
            (ticks >= 1. && gap <= ticks * PADDLE_MOVE_DELTA).then_some((ticks, target))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let next = pickup.or_else(|| {
        balls
            .iter()
            .filter(|b| {
                !b.is_held() && b.velocity_y > 0. && b.y - b.radius <= hitbox.y + hitbox.height
            })
            .map(|b| {
                let frames = (hitbox.y - b.radius - b.y).max(0.) / b.velocity_y;
                // Fold the projected path back into the board at each side wall.
                let span = WORLD_W - 2. * b.radius;
                let x = (b.x - b.radius + frames * b.velocity_x).rem_euclid(2. * span);
                let target = b.radius + span - (span - x).abs();
                (frames, target)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    });
    let previous = player.x;
    if let Some((_, target)) = next {
        let delta = target - center;
        player.x += delta.clamp(-PADDLE_MOVE_DELTA, PADDLE_MOVE_DELTA);
    }
    player.clamp_side_boundary_inside_world(fountain);
    player.velocity_x = player.x - previous;
}

pub fn bounce_at_bottom(balls: &mut [Ball]) {
    for ball in balls {
        if !ball.is_held() && ball.y + ball.radius >= WORLD_H {
            ball.y = WORLD_H - ball.radius;
            ball.velocity_y = -ball.velocity_y.abs();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predicts_earliest_arrival_including_side_bounce() {
        let mut player = Paddle::new();
        let top = player.hitbox().y;
        let slow = Ball {
            x: 60.,
            y: top - 15.,
            velocity_x: 0.,
            velocity_y: 0.1,
            ..Ball::new()
        };
        let fast = Ball {
            x: 490.,
            y: top - 45.,
            velocity_x: 6.,
            velocity_y: 2.,
            ..Ball::new()
        };
        for _ in 0..30 {
            steer(&mut player, &[slow, fast], &[], false);
        }
        let rect = player.hitbox();
        assert!((rect.x + rect.width / 2. - 380.).abs() < 0.001);
        steer(&mut player, &[], &[], false);
        assert_eq!(player.velocity_x, 0.);
    }

    #[test]
    fn aims_at_upright_bottle_and_respects_boundary() {
        let mut player = Paddle::new();
        let ball = Ball {
            x: 5.,
            y: player.active_hitbox(true).y - 10.,
            velocity_x: 0.,
            velocity_y: 1.,
            ..Ball::new()
        };
        for _ in 0..80 {
            steer(&mut player, &[ball], &[], true);
        }
        assert!(player.active_hitbox(true).x.abs() < 0.001);
    }

    #[test]
    fn saves_simultaneous_misses_even_during_clear_second() {
        let mut effect = Kenner::default();
        assert!(!effect.advance(5.5));
        let mut balls = [Ball::new(), Ball::new()];
        balls[0].y = WORLD_H + 20.;
        balls[1].y = WORLD_H - balls[1].radius;
        bounce_at_bottom(&mut balls);
        for b in balls {
            assert!(b.velocity_y < 0.);
            assert_eq!(b.y + b.radius, WORLD_H);
        }
        assert!(effect.advance(0.5));
    }
}
