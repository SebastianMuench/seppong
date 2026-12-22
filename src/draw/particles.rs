use super::arcade::{ARCADE_GOLD, CORAL};
use crate::{
    WORLD_H, WORLD_W,
    entities::{BlockCoordinates, FallingPowerUp},
    events::{GameEvent, Wall},
    world::STEP,
};
use macroquad::prelude::*;
use std::collections::VecDeque;

const LIMIT: usize = 384;
const FIRE: [Color; 3] = [RED, ORANGE, GOLD];
const PARTY: [Color; 5] = [ARCADE_GOLD, CORAL, SKYBLUE, WHITE, LIME];

#[derive(Clone, Copy)]
enum Shape {
    Pixel,
    Ember,
    Ring,
    Flash(Vec2),
    Edge(Wall),
    Confetti,
}

#[derive(Clone)]
struct Particle {
    shape: Shape,
    pos: Vec2,
    velocity: Vec2,
    gravity: f32,
    color: Color,
    size: f32,
    age: f32,
    life: f32,
}
#[derive(Clone, Default)]
pub struct Effects {
    pub time: f32,
    particles: VecDeque<Particle>,
    last_break: Option<Vec2>,
}
impl Effects {
    pub fn reset(&mut self) {
        self.time = 0.;
        self.particles.clear();
        self.last_break = None;
    }

    fn emit(
        &mut self,
        shape: Shape,
        pos: Vec2,
        color: Color,
        size: f32,
        life: f32,
    ) -> &mut Particle {
        if self.particles.len() == LIMIT {
            self.particles.pop_front();
        }
        self.particles.push_back(Particle {
            shape,
            pos,
            color,
            size,
            life,
            age: 0.,
            velocity: Vec2::ZERO,
            gravity: 0.,
        });
        self.particles.back_mut().unwrap()
    }
    pub fn advance(&mut self, dt: f32) {
        self.time += dt;
        self.particles.retain_mut(|p| {
            p.age += dt;
            p.velocity.y += p.gravity * dt;
            p.pos += p.velocity * dt;
            p.age < p.life
        });
    }
    // Golden-angle spacing avoids consuming the random stream used for drops.
    fn burst(&mut self, pos: Vec2, shape: Shape, palette: &[Color], count: usize, speed: f32) {
        for i in 0..count {
            let direction = Vec2::from_angle(i as f32 * 2.4 + self.time * 4.);
            let scale = 0.45 + (i * 7 % 13) as f32 / 20.;
            let p = self.emit(
                shape,
                pos,
                palette[i % palette.len()],
                2. + (i % 3) as f32,
                0.22 + scale * 0.28,
            );
            p.velocity = (direction * scale - vec2(0., 0.42)) * speed;
            p.gravity = 320.;
            if matches!(shape, Shape::Confetti) {
                p.velocity.y += 95.;
                p.life += 0.65;
                p.gravity = 225.;
            }
        }
    }
    pub fn on_event(&mut self, event: GameEvent) {
        match event {
            GameEvent::BallMoved { from, fire } => self.trail(from, fire),
            GameEvent::WallHit(wall) => self.wall(wall),
            GameEvent::PaddleHit(pos) => self.paddle(pos),
            GameEvent::LavaSplash(pos) => self.lava_splash(pos),
            GameEvent::Forged => {}
            GameEvent::PowerUpCollected { position, .. } => self.pickup(position),
            GameEvent::BrickDamaged { rect, hits_before } => {
                self.hit(rect, hits_before, false, false)
            }
            GameEvent::BrickDestroyed {
                rect,
                hits_before,
                piercing,
            } => self.hit(rect, hits_before, true, piercing),
            GameEvent::LevelCleared => self.celebrate(),
            GameEvent::BulbShattered(pos) => {
                self.burst(pos, Shape::Pixel, &[GOLD, WHITE, ARCADE_GOLD], 16, 104.)
            }
            GameEvent::Breaker
            | GameEvent::ToastClink
            | GameEvent::BassWave(_)
            | GameEvent::WebShot
            | GameEvent::WebAttached
            | GameEvent::DoorPunch { .. }
            | GameEvent::BallLost
            | GameEvent::MinigameWon
            | GameEvent::MinigameLost => {}
        }
    }

    fn trail(&mut self, pos: Vec2, fire: bool) {
        if fire {
            let p = self.emit(Shape::Ember, pos, ORANGE, 6., (STEP * 22.).min(0.25));
            p.velocity = vec2((pos.y * 0.8).sin() * 32., -30.);
        } else {
            self.emit(Shape::Pixel, pos, ARCADE_GOLD, 4., (STEP * 15.).min(0.20));
        }
    }
    fn wall(&mut self, wall: Wall) {
        self.emit(Shape::Edge(wall), Vec2::ZERO, GOLD, 3., 0.17);
    }
    fn paddle(&mut self, pos: Vec2) {
        self.burst(pos, Shape::Pixel, &[WHITE, ARCADE_GOLD, WHITE], 17, 115.);
    }
    fn lava_splash(&mut self, pos: Vec2) {
        self.burst(pos, Shape::Pixel, &super::lava_lamp::SPLASH, 12, 88.);
    }
    fn pickup(&mut self, pos: Vec2) {
        self.emit(Shape::Ring, pos, GOLD, 42., 0.36);
        self.burst(pos, Shape::Pixel, &PARTY, 23, 145.);
    }
    fn hit(&mut self, r: BlockCoordinates, hits: u8, broken: bool, fire: bool) {
        let size = vec2(r.width, r.height);
        let pos = vec2(r.x, r.y) + size * 0.5;
        self.emit(Shape::Flash(size), pos, WHITE, 0., 0.11);
        let tint = match hits {
            3 => GOLD,
            2 => SKYBLUE,
            _ => LIGHTGRAY,
        };
        self.burst(
            pos,
            Shape::Pixel,
            &[tint, WHITE, ARCADE_GOLD],
            if broken { 13 } else { 5 },
            95.,
        );
        if fire {
            self.burst(pos, Shape::Ember, &FIRE, 14, 145.);
        }
        if broken {
            self.last_break = Some(pos);
        }
    }
    fn celebrate(&mut self) {
        if let Some(pos) = self.last_break.take() {
            self.burst(pos, Shape::Confetti, &PARTY, 80, 205.);
            self.burst(pos, Shape::Ember, &[GOLD, WHITE], 20, 130.);
        }
    }
    pub fn draw(&self, confetti_only: bool) {
        for p in &self.particles {
            if confetti_only && !matches!(p.shape, Shape::Confetti) {
                continue;
            }
            let fade = 1. - p.age / p.life;
            let c = Color { a: fade, ..p.color };
            let Vec2 { x, y } = p.pos.round();
            let s = (p.size * fade.sqrt()).ceil();
            match p.shape {
                Shape::Edge(w) => {
                    let (x, width, height) = match w {
                        Wall::Left => (0., s, WORLD_H),
                        Wall::Right => (WORLD_W - s, s, WORLD_H),
                        Wall::Top => (0., WORLD_W, s),
                    };
                    draw_rectangle(x, 0., width, height, c);
                }
                Shape::Flash(d) => {
                    draw_rectangle(x - d.x / 2. + 2., y - d.y / 2. + 2., d.x - 4., d.y - 4., c)
                }
                Shape::Ring => draw_circle_lines(x, y, 6. + p.size * (1. - fade), 2., c),
                Shape::Confetti => draw_rectangle(x, y, s, s * 1.7, c),
                Shape::Pixel | Shape::Ember => {
                    if matches!(p.shape, Shape::Ember) {
                        draw_circle(
                            x,
                            y,
                            s * 2.,
                            Color {
                                a: fade * 0.22,
                                ..ORANGE
                            },
                        );
                    }
                    draw_rectangle(x - s / 2., y - s / 2., s, s, c);
                }
            }
        }
    }
    pub fn glow(&self, item: &FallingPowerUp) {
        let center = vec2(item.x + item.width / 2., item.y + item.height / 2.);
        let t = self.time * 3. + item.x;
        let tier = item.pickup.kind().info().tier;
        let color = tier.color();
        let strength = tier.intensity();
        let radius = item.width.max(item.height) * (0.46 + 0.19 * strength);
        let opacity = (0.04 + 0.12 * strength) * (1. + 0.15 * t.sin());
        for scale in [0.8, 1., 1.2, 1.4] {
            draw_circle(
                center.x,
                center.y,
                radius * scale,
                Color {
                    a: opacity * (1.8 - scale),
                    ..color
                },
            );
        }
        for phase in [t, t + std::f32::consts::PI] {
            let p = center + Vec2::from_angle(phase) * radius;
            let c = Color {
                a: (0.2 + 0.8 * strength) * (phase * 2.).sin().abs(),
                ..color
            };
            draw_rectangle(p.x - 3., p.y - 1., 7., 2., c);
            draw_rectangle(p.x - 1., p.y - 3., 2., 7., c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_bursts_are_bounded_and_expire() {
        let mut fx = Effects::default();
        for _ in 0..50 {
            fx.pickup(Vec2::ZERO);
            fx.paddle(Vec2::ZERO);
        }
        assert_eq!(fx.particles.len(), LIMIT);
        fx.wall(Wall::Top);
        assert!(matches!(
            fx.particles.back().unwrap().shape,
            Shape::Edge(Wall::Top)
        ));
        fx.advance(0.18);
        assert!(!fx.particles.is_empty());
        assert!(
            fx.particles
                .iter()
                .all(|p| !matches!(p.shape, Shape::Edge(_)))
        );
        fx.advance(1.);
        assert!(fx.particles.is_empty());
    }
    #[test]
    fn only_breaks_can_trigger_a_single_final_burst() {
        let mut fx = Effects::default();
        let brick = BlockCoordinates {
            x: 0.,
            y: 0.,
            width: 50.,
            height: 25.,
        };
        fx.on_event(GameEvent::BrickDamaged {
            rect: brick,
            hits_before: 2,
        });
        fx.on_event(GameEvent::LevelCleared);
        fx.advance(0.6);
        assert!(fx.particles.is_empty());
        fx.on_event(GameEvent::BrickDestroyed {
            rect: brick,
            hits_before: 3,
            piercing: true,
        });
        fx.on_event(GameEvent::LevelCleared);
        fx.advance(0.6);
        assert_eq!(fx.particles.len(), 80);
        fx.on_event(GameEvent::LevelCleared);
        fx.advance(0.6);
        assert!(fx.particles.is_empty());
    }
    #[test]
    fn next_level_starts_without_particles() {
        let mut fx = Effects::default();
        fx.on_event(GameEvent::PaddleHit(Vec2::ZERO));
        fx.advance(0.1);
        assert!(!fx.particles.is_empty());
        fx.reset();
        assert!(fx.particles.is_empty());
        assert_eq!(fx.time, 0.);
    }
}
