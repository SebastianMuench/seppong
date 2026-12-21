use crate::entities::Rect;
use macroquad::prelude::*;

pub const RADIUS: f32 = 10.;
pub const PINCH_TIME: f32 = 0.32;
pub const SPEED: f32 = 96.;

#[derive(Clone, Default)]
pub struct LavaLamp {
    pub blobs: Vec<Blob>,
    pub(super) remaining: f64,
    next_spawn: f64,
}

#[derive(Clone)]
pub struct Blob {
    pub pos: Vec2,
    pub age: f32,
    origin: Vec2,
}

fn source(paddle: Rect) -> Vec2 {
    vec2(paddle.x + paddle.width * 0.5, paddle.y)
}

impl LavaLamp {
    pub fn collect(&mut self, paddle: Rect) {
        if self.remaining == 0. {
            self.spawn(paddle);
            self.next_spawn = 1.;
        }
        self.remaining = self.remaining.max(10.);
    }

    fn spawn(&mut self, paddle: Rect) {
        let origin = source(paddle);
        self.blobs.push(Blob {
            origin,
            pos: origin,
            age: 0.,
        });
    }

    pub fn advance(&mut self, dt: f32, paddle: Rect, mut hit: impl FnMut(Vec2) -> bool) {
        // Split at spawn times so new blobs move only for the rest of the frame.
        let mut left = f64::from(dt);
        while left > 0. {
            let step = if self.remaining > 0. {
                left.min(self.next_spawn)
            } else {
                left
            };
            self.blobs
                .retain_mut(|blob| blob.advance(step as f32, paddle, &mut hit));
            left -= step;
            self.remaining = (self.remaining - step).max(0.);
            if self.remaining > 0. {
                self.next_spawn -= step;
                if self.next_spawn <= 0. {
                    self.spawn(paddle);
                    self.next_spawn = 1.;
                }
            }
        }
    }
}

impl Blob {
    fn advance(&mut self, dt: f32, paddle: Rect, hit: &mut impl FnMut(Vec2) -> bool) -> bool {
        if self.age < PINCH_TIME {
            self.origin = source(paddle);
        }
        // Sample long frames in small steps so the lowest brick is hit first.
        let steps = (dt * SPEED / RADIUS).ceil() as usize;
        for _ in 0..steps {
            self.age += dt / steps as f32;
            let flight = (self.age - PINCH_TIME).max(0.);
            self.pos = self.origin + vec2(8. * (flight * 3.).sin(), -SPEED * self.age);
            if self.pos.y < -RADIUS || hit(self.pos) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::Paddle;

    #[test]
    fn ten_ticks_then_flying_wax_outlives_the_lamp() {
        let mut lamp = LavaLamp::default();
        let paddle = Paddle::new().active_hitbox(false);
        lamp.collect(paddle);
        assert_eq!(lamp.blobs.len(), 1);
        lamp.advance(0.99, paddle, |_| false);
        assert_eq!(lamp.blobs.len(), 1);
        let mut impacts = 0;
        lamp.advance(9.01, paddle, |pos| {
            if pos.y < paddle.y - 150. {
                impacts += 1;
                return true;
            }
            false
        });
        assert_eq!(impacts, 9);
        assert_eq!(lamp.blobs.len(), 1);
        lamp.advance(5., paddle, |_| false);
        assert!(lamp.blobs.is_empty());
    }

    #[test]
    fn refresh_preserves_cadence_and_extends_duration() {
        let mut lamp = LavaLamp::default();
        let paddle = Paddle::new().active_hitbox(false);
        lamp.collect(paddle);
        lamp.advance(0.75, paddle, |_| false);
        lamp.collect(paddle);
        assert_eq!(lamp.blobs.len(), 1);
        lamp.advance(0.25, paddle, |_| false);
        assert_eq!(lamp.blobs.len(), 2);
        lamp.advance(9., paddle, |_| false);
        assert_eq!(lamp.blobs.last().unwrap().age, 0.);
        lamp.advance(1., paddle, |_| false);
        assert!(lamp.blobs.last().unwrap().age > 0.99);
    }

    #[test]
    fn follows_the_paddle_until_release_then_wobbles_independently() {
        let mut lamp = LavaLamp::default();
        let mut paddle = Paddle::new().active_hitbox(true);
        lamp.collect(paddle);
        paddle.x += 40.;
        lamp.advance(PINCH_TIME, paddle, |_| false);
        let launch = lamp.blobs[0].pos;
        assert_eq!(launch.x, source(paddle).x);
        paddle.x -= 100.;
        lamp.advance(0.5, paddle, |_| false);
        let pos = lamp.blobs[0].pos;
        assert!(pos.y < launch.y && pos.x > launch.x && pos.x <= launch.x + 8.);
        lamp.advance(0., paddle, |_| false);
        assert_eq!(lamp.blobs[0].pos, pos);
    }
}
