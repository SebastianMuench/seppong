use super::fire_ball::ignite;
use crate::{
    BLOCKS_W,
    entities::{Ball, PowerUp},
    system::destroy_block,
    world::GameEntities,
};
use macroquad::rand;

// Order matches the portrait atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hero {
    Lara,
    Gertrude,
    Scrooge,
    Mary,
    Amelia,
    Nathan,
}

fn regular(items: &[PowerUp]) -> Vec<PowerUp> {
    items
        .iter()
        .copied()
        .filter(|p| {
            !matches!(
                p,
                PowerUp::ElDorado | PowerUp::VerraeterAnBord | PowerUp::Seppong | PowerUp::Door
            )
        })
        .collect()
}

impl Hero {
    pub fn offer(items: &[PowerUp]) -> [Self; 3] {
        let mut pool = vec![
            Self::Lara,
            Self::Gertrude,
            Self::Mary,
            Self::Amelia,
            Self::Nathan,
        ];
        if !regular(items).is_empty() {
            pool.push(Self::Scrooge);
        }
        std::array::from_fn(|_| pool.swap_remove(rand::gen_range(0, pool.len())))
    }

    pub fn apply(self, e: &mut GameEntities, now: f64) {
        match self {
            Self::Lara => {
                e.heroes.magnet = 10.;
                launch(&mut e.balls);
            }
            Self::Gertrude => e.heroes.pierce = e.heroes.pierce.saturating_add(6),
            Self::Scrooge => e.heroes.gold = e.heroes.gold.saturating_add(6),
            Self::Mary => {
                for _ in 0..6 {
                    let Some(i) =
                        targets(e).max_by_key(|&i| e.blocks[i / BLOCKS_W][i % BLOCKS_W].hits_left)
                    else {
                        break;
                    };
                    destroy_block(e, i / BLOCKS_W, i % BLOCKS_W);
                }
            }
            Self::Amelia => {
                e.balls.extend((0..3).map(|_| Ball::new()));
                ignite(&mut e.balls, now + 3.);
                e.heroes.auto = 3.;
                release(&mut e.balls);
            }
            Self::Nathan => e.heroes.wishes = 3,
        }
    }
}

fn release(balls: &mut [Ball]) {
    for b in balls {
        if let Some((x, y)) = b.release_from_paddle() {
            b.velocity_x = x;
            b.velocity_y = -y.abs();
        }
    }
}

fn launch(balls: &mut [Ball]) {
    release(balls);
    for b in balls {
        b.velocity_y = -b.velocity_y.abs();
    }
}

pub fn targets(e: &GameEntities) -> impl Iterator<Item = usize> + '_ {
    e.blocks
        .iter()
        .flatten()
        .enumerate()
        .filter(|(_, b)| b.hits_left > 0)
        .map(|(i, _)| i)
}

#[derive(Clone, Default)]
pub struct HeroEffects {
    pub forge: super::forge::Forge,
    pub aldi: crate::aldi::CussengAldi,
    pub magnet: f32,
    pub auto: f32,
    pub pierce: u8,
    pub gold: u8,
    pub wishes: u8,
    items: Vec<PowerUp>,
}

impl HeroEffects {
    pub fn new(items: &[PowerUp]) -> Self {
        Self {
            items: regular(items),
            ..Default::default()
        }
    }
    pub fn drop_for(&mut self, original: Option<PowerUp>) -> Option<PowerUp> {
        if self.gold > 0
            && let Some(item) = PowerUp::choose(&self.items)
        {
            self.gold -= 1;
            return Some(item);
        }
        original
    }
    pub fn spend_pierce(&mut self) -> bool {
        if self.pierce == 0 {
            return false;
        }
        self.pierce -= 1;
        true
    }
}

impl GameEntities {
    pub fn advance_heroes(&mut self, dt: f32, fountain: bool) {
        self.heroes.auto = (self.heroes.auto - dt).max(0.);
        if self.heroes.magnet > 0. {
            let paddle = self.player.active_hitbox(fountain);
            let step = dt.min(self.heroes.magnet) * 350.;
            self.heroes.magnet = (self.heroes.magnet - dt).max(0.);
            for item in &mut self.falling_power_ups {
                let dx = paddle.x + paddle.width / 2. - item.x - item.width / 2.;
                item.x += dx.clamp(-step, step);
            }
        }
    }
    pub fn wish(&mut self, i: usize) {
        if self.heroes.wishes > 0 && targets(self).any(|t| t == i) {
            destroy_block(self, i / BLOCKS_W, i % BLOCKS_W);
            self.heroes.wishes -= 1;
            if targets(self).next().is_none() {
                self.heroes.wishes = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::BallEffect;
    use crate::{entities::FallingPowerUp, system::handle_block_collision};

    #[test]
    fn offers_are_distinct_and_require_regular_items_for_gold() {
        for _ in 0..64 {
            let [a, b, c] = Hero::offer(&[
                PowerUp::ElDorado,
                PowerUp::VerraeterAnBord,
                PowerUp::Seppong,
            ]);
            assert!(a != b && a != c && b != c);
            assert!(![a, b, c].contains(&Hero::Scrooge));
        }
    }

    #[test]
    fn telekinesis_releases_sticky_multiball_and_stops_pulling_after_ten_seconds() {
        let mut e = GameEntities::new(0, 0, &[]);
        e.balls.push(Ball::new());
        e.balls[0].hold_on_paddle(e.player.hitbox());
        e.falling_power_ups.push(FallingPowerUp {
            age: 0.,
            piece: None,
            x: 0.,
            y: 100.,
            width: 40.,
            height: 35.,
            velocity_y: 1.,
            pickup: crate::power_ups::forge::Pickup::normal(PowerUp::ExtraBall),
        });
        Hero::Lara.apply(&mut e, 0.);
        assert!(e.balls.iter().all(|b| !b.is_held() && b.velocity_y < 0.));
        e.advance_heroes(0.1, false);
        assert_eq!(e.falling_power_ups[0].x, 35.);
        e.advance_heroes(10., false);
        e.falling_power_ups[0].x = 0.;
        e.advance_heroes(1., false);
        assert_eq!(e.falling_power_ups[0].x, 0.);
    }

    #[test]
    fn triple_threat_keeps_longer_fire_and_expires_independently() {
        let mut e = GameEntities::new(0, 0, &[]);
        ignite(&mut e.balls, 7.);
        Hero::Amelia.apply(&mut e, 2.);
        assert_eq!(e.balls.len(), 4);
        for (i, b) in e.balls.iter().enumerate() {
            let BallEffect::Fire { expires_at, .. } = b.ball_effect else {
                panic!()
            };
            assert_eq!(expires_at, if i == 0 { 7. } else { 5. });
        }
        assert_eq!(e.heroes.auto, 3.);
        e.advance_heroes(3., false);
        assert_eq!(e.heroes.auto, 0.);
    }

    #[test]
    fn piercing_is_shared_by_real_balls_only() {
        let mut e = GameEntities::new(0, 0, &[]);
        for b in e.blocks.iter_mut().flatten() {
            b.hits_left = 0;
        }
        for b in &mut e.blocks[0] {
            b.hits_left = 3;
        }
        e.balls = (0..7)
            .map(|i| {
                let mut ball = Ball::new();
                ball.x = 25. + 50. * i as f32;
                ball.y = 29.;
                ball.prev_x = ball.x;
                ball.prev_y = 30.;
                ball.velocity_x = 0.;
                ball.velocity_y = -1.;
                ball
            })
            .collect();
        Hero::Gertrude.apply(&mut e, 0.);
        handle_block_collision(&mut e, true);
        assert!(e.blocks[0][..6].iter().all(|b| b.hits_left == 0));
        assert_eq!(e.blocks[0][6].hits_left, 1);
        assert_eq!(e.blocks[0][9].hits_left, 2);
        assert_eq!(e.heroes.pierce, 0);
        assert!(e.balls[..6].iter().all(|b| b.velocity_y < 0.));
        assert!(e.balls[6].velocity_y > 0.);
    }

    #[test]
    fn gold_rush_and_cleaver_destroy_six_strongest_and_use_only_enabled_regular_drops() {
        let mut e = GameEntities::new(
            0,
            0,
            &[PowerUp::ElDorado, PowerUp::VerraeterAnBord, PowerUp::Pool],
        );
        for b in &mut e.blocks[0][..6] {
            b.hits_left = 3;
            b.power_up = Some(PowerUp::ElDorado);
        }
        Hero::Scrooge.apply(&mut e, 0.);
        Hero::Mary.apply(&mut e, 0.);
        assert!(e.blocks[0][..6].iter().all(|b| b.hits_left == 0));
        assert_eq!(e.heroes.gold, 0);
        assert_eq!(e.falling_power_ups.len(), 6);
        assert!(
            e.falling_power_ups
                .iter()
                .all(|item| item.pickup.kind() == PowerUp::Pool)
        );
        destroy_block(&mut e, 1, 2);
        assert_eq!(e.falling_power_ups.len(), 6);
    }

    #[test]
    fn wishes_ignore_repeated_targets_and_stop_at_three() {
        let mut e = GameEntities::new(0, 0, &[]);
        Hero::Nathan.apply(&mut e, 0.);
        let before = targets(&e).count();
        for i in [12, 12, 13, 14, 15] {
            e.wish(i);
        }
        assert_eq!(targets(&e).count(), before - 3);
        assert_eq!(e.blocks[1][5].hits_left, 1);
    }
}
