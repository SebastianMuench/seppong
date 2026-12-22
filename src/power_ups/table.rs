use crate::{
    WORLD_H, WORLD_W,
    entities::{Ball, FallingPowerUp, PowerUp},
    events::GameEvent,
    world::GameEntities,
};
use macroquad::prelude::*;

const SLOTS: usize = 5;
const SLIDE: f32 = 0.4;
pub(super) const DURATION: f32 = 20.;
pub const SHATTER: f32 = 0.42;

#[derive(Clone)]
pub struct Table {
    pub slots: [Option<PowerUp>; SLOTS],
    pub age: f32,
    pub(super) duration: f32,
    pub shake: f32,
    pub broken: Option<f32>,
    pub cracks: usize,
}

impl Table {
    pub fn new(enabled: &[PowerUp]) -> Option<Self> {
        let mut pool = Vec::new();
        for &item in enabled {
            if item.info().table_eligible && !pool.contains(&item) {
                pool.push(item);
            }
        }
        if pool.is_empty() {
            return None;
        }
        let mut slots = [None; SLOTS];
        let count = pool.len().min(SLOTS);
        for i in 0..count {
            let index = rand::gen_range(0, pool.len());
            slots[(2 * i + 1) * SLOTS / (2 * count)] = Some(pool.swap_remove(index));
        }
        Some(Self {
            slots,
            age: 0.,
            duration: DURATION,
            shake: 0.,
            broken: None,
            cracks: 0,
        })
    }

    pub fn bounds(&self) -> Rect {
        let width = WORLD_W * 0.44;
        let slide = (self.age.min(self.duration - self.age) / SLIDE).clamp(0., 1.);
        let x = (WORLD_W - width) / 2. - (WORLD_W + width) / 2. * (1. - slide).powi(2);
        Rect::new(x, WORLD_H * 0.63, width, WORLD_H * 0.09)
    }

    pub fn slot_x(&self, i: usize) -> f32 {
        let rect = self.bounds();
        rect.x + (i as f32 + 0.5) * rect.w / SLOTS as f32
    }

    pub fn advance(&mut self, entities: &mut GameEntities, dt: f32) -> bool {
        if let Some(elapsed) = &mut self.broken {
            *elapsed += dt;
            return *elapsed >= SHATTER;
        }
        self.age += dt;
        self.shake = (self.shake - dt).max(0.);
        // Keep the sliding animation from sweeping balls out of the arena.
        if self.age < SLIDE || self.age >= self.duration - SLIDE {
            return self.age >= self.duration;
        }
        for ball in &mut entities.balls {
            if !bounce(ball, self.bounds()) {
                continue;
            }
            let (index, power_up) = self
                .slots
                .iter()
                .enumerate()
                .filter_map(|(i, slot)| slot.map(|item| (i, item)))
                .min_by(|(a, _), (b, _)| {
                    let distance = |i| (ball.x - self.slot_x(i)).abs();
                    distance(*a).total_cmp(&distance(*b))
                })
                .expect("an intact table has at least one reward");
            self.slots[index] = None;
            self.shake = 0.16;
            self.cracks += 1;
            entities.events.push(GameEvent::ToastClink);
            let (width, height) = power_up.info().size;
            entities.falling_power_ups.push(FallingPowerUp {
                age: 0.,
                piece: None,
                x: self.slot_x(index) - width / 2.,
                y: self.bounds().y,
                width,
                height,
                pickup: super::forge::Pickup::normal(power_up),
                velocity_y: WORLD_H * 0.002,
            });
            entities
                .heroes
                .aldi
                .resolve(&mut entities.falling_power_ups);
            if self.slots.iter().all(Option::is_none) {
                self.broken = Some(0.);
                break;
            }
        }
        false
    }
}

fn bounce(ball: &mut Ball, rect: Rect) -> bool {
    if ball.is_held() {
        return false;
    }
    let center = vec2(ball.x, ball.y);
    let nearest = center.clamp(rect.point(), rect.point() + rect.size());
    let delta = center - nearest;
    if delta.length_squared() > ball.radius * ball.radius || delta == Vec2::ZERO {
        return false;
    }
    let normal = delta.normalize();
    let velocity = vec2(ball.velocity_x, ball.velocity_y);
    let approach = velocity.dot(normal);
    if approach >= 0. {
        return false;
    }
    let position = nearest + normal * ball.radius;
    let reflected = velocity - 2. * approach * normal;
    (ball.x, ball.y) = (position.x, position.y);
    (ball.velocity_x, ball.velocity_y) = (reflected.x, reflected.y);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use PowerUp::*;

    #[test]
    fn table_only_offers_distinct_enabled_items() {
        assert!(Table::new(&[Pool, Sauna, Fliesentisch]).is_none());
        assert_eq!(PowerUp::choose(&[Fliesentisch]), None);
        assert_eq!(PowerUp::choose(&[Fliesentisch, Sauna]), Some(Sauna));
        let small = Table::new(&[Pool, PinkDonut, PinkDonut, ExtraBall]).unwrap();
        assert_eq!(small.slots.iter().flatten().count(), 2);
        assert!(small.slots.contains(&Some(PinkDonut)));
        assert!(small.slots.contains(&Some(ExtraBall)));
        let table = Table::new(&[
            PinkDonut,
            ExtraBall,
            StickyPaddle,
            PartyBox,
            EspressoMartini,
            LavaLamp,
        ])
        .unwrap();
        for (i, slot) in table.slots.iter().enumerate() {
            assert!(slot.is_some() && !table.slots[..i].contains(slot));
        }
    }

    #[test]
    fn hits_release_nearest_item_once_and_final_hit_shatters() {
        let mut entities = GameEntities::new(0, 0, &[]);
        entities.heroes.forge.collect();
        let mut table = Table::new(&[StickyPaddle, PinkDonut]).unwrap();
        table.duration = 30.;
        table.advance(&mut entities, SLIDE);
        let mut ball = Ball::new();
        ball.x = table.slot_x(1);
        ball.y = table.bounds().y - ball.radius + 1.;
        ball.velocity_y = 1.;
        entities.balls = vec![ball];
        let first = table.slots[1].unwrap();
        assert!(!table.advance(&mut entities, SLIDE / 2.));
        assert_eq!(entities.falling_power_ups[0].pickup.kind(), first);
        assert_eq!(entities.balls[0].velocity_y, -1.);
        table.advance(&mut entities, 0.01);
        assert_eq!(entities.falling_power_ups.len(), 1);
        entities.balls = vec![ball, ball];
        table.advance(&mut entities, 0.01);
        assert_eq!(entities.falling_power_ups.len(), 2);
        assert!(
            entities
                .falling_power_ups
                .iter()
                .all(|drop| !drop.pickup.is_forged())
        );
        assert_eq!(entities.heroes.forge.charges, 5);
        assert!(table.advance(&mut entities, SHATTER));
    }

    #[test]
    fn timeout_does_not_drop_unclaimed_items() {
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut table = Table::new(&[ExtraBall]).unwrap();
        assert!(table.advance(&mut entities, DURATION));
        assert!(entities.falling_power_ups.is_empty());
    }
}
