use crate::{BLOCKS_W, entities::BlockCoordinates, system::block_collides, world::GameEntities};
use macroquad::rand::ChooseRandom;

const DURATION: f64 = 30.;

#[derive(Clone)]
pub struct Delivery {
    pub from: usize,
    pub to: usize,
    started: f64,
}

impl Delivery {
    // Keep the brick in its original slot until delivery. Drawing, damage and
    // drops all follow its moving rectangle, including for the last brick.
    pub fn advance(&self, now: f64, entities: &mut GameEntities) -> bool {
        let grid = entities.grid;
        let blocks = entities.blocks.as_flattened_mut();
        let elapsed = now - self.started;
        if blocks[self.from].hits_left == 0 || elapsed >= DURATION {
            blocks[self.from].carried = None;
            if blocks[self.from].hits_left > 0 {
                blocks.swap(self.from, self.to);
            }
            return false;
        }

        // Lower the load, drive across the aisle, then lift it into the gap.
        // Leave a short pause at each change of direction.
        let phase = |start: f64, end: f64| {
            let t = ((elapsed - start) / (end - start)).clamp(0., 1.) as f32;
            t * t * (3. - 2. * t)
        };
        let from = grid.block_rect(self.from % BLOCKS_W, self.from / BLOCKS_W);
        let to = grid.block_rect(self.to % BLOCKS_W, self.to / BLOCKS_W);
        let aisle = grid.brick_area_height() + 8.;
        blocks[self.from].carried = Some(BlockCoordinates {
            x: from.x + (to.x - from.x) * phase(8., 22.),
            y: from.y + (aisle - from.y) * phase(0., 7.) + (to.y - aisle) * phase(23., DURATION),
            ..from
        });
        true
    }
}

pub fn start(
    entities: &mut GameEntities,
    beamer: bool,
    now: f64,
    trips: &[Delivery],
) -> Option<Delivery> {
    let grid = entities.grid;
    let mut bricks = Vec::new();
    let mut gaps = Vec::new();
    let mut open = Vec::new();
    for col in 0..grid.columns() {
        let mut clear = true;
        for (row, blocks) in entities.blocks.iter().enumerate().rev() {
            let index = row * BLOCKS_W + col;
            if trips.iter().any(|d| d.from == index || d.to == index) {
                continue;
            }
            if blocks[col].hits_left > 0 {
                if clear {
                    bricks.push(index);
                }
                clear = false;
                continue;
            }
            let rect = grid.block_rect(col, row);
            let occupied = entities
                .balls
                .iter()
                .chain(&entities.bulbs)
                .any(|b| block_collides(b.x, b.y, b.radius, &rect))
                || (beamer
                    && entities.balls.iter().any(|b| {
                        b.projection_x()
                            .is_some_and(|x| block_collides(x, b.y, b.radius, &rect))
                    }));
            if !occupied {
                gaps.push(index);
                if clear {
                    open.push(index);
                }
            }
        }
    }

    // Prefer a clear route and a different column so he actually drives.
    let destinations = if open.is_empty() {
        &mut gaps
    } else {
        &mut open
    };
    if let [only] = bricks.as_slice()
        && destinations.iter().any(|i| i % BLOCKS_W != only % BLOCKS_W)
    {
        destinations.retain(|i| i % BLOCKS_W != only % BLOCKS_W);
    }
    let to = *destinations.choose()?;
    if bricks.iter().any(|i| i % BLOCKS_W != to % BLOCKS_W) {
        bricks.retain(|i| i % BLOCKS_W != to % BLOCKS_W);
    }
    let from = *bricks.choose()?;
    let trip = Delivery {
        from,
        to,
        started: now,
    };
    trip.advance(now, entities);
    Some(trip)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        entities::{Block, FallingPowerUp, PowerUp},
        levels::Grid,
        settings::GameSettings,
        system::handle_block_collision,
        world::{RoundOutcome, World},
    };

    #[test]
    fn last_brick_travels_for_thirty_level_seconds_before_changing_slots() {
        let settings = GameSettings::default();
        for grid in [Grid::Standard, Grid::Portrait, Grid::Landscape] {
            let mut world = World::new(0, grid, &settings);
            let e = &mut world.entities;
            e.blocks.as_flattened_mut().fill(Block::new(0, 0, &[]));
            let source = &mut e.blocks[1][1];
            source.hits_left = 3;
            source.power_up = Some(PowerUp::ExtraBall);
            let paddle = e.player.hitbox();
            let (width, height) = PowerUp::Forklift.info().size;
            e.falling_power_ups.push(FallingPowerUp {
                age: 0.,
                pickup: crate::power_ups::forge::Pickup::normal(PowerUp::Forklift),
                piece: None,
                width,
                height,
                x: paddle.x,
                y: paddle.y,
                velocity_y: 1.,
            });
            assert!(matches!(
                world.tick(Default::default(), 1., &settings),
                RoundOutcome::Playing
            ));
            let e = &mut world.entities;
            let started = world.timers.now;
            let active = &mut world.active;
            let trip = &active.forklifts[0];
            let (from, to) = (trip.from, trip.to);
            assert_eq!(from, BLOCKS_W + 1);
            assert!(to % BLOCKS_W < grid.columns());
            assert_eq!(e.blocks.as_flattened()[to].hits_left, 0);
            let moves = |e: &GameEntities| e.blocks.as_flattened()[from].carried.unwrap();
            let initial = moves(e);
            active.before_movement(e, &settings, started + 15., 15.);
            let midway = moves(e);
            assert!(midway.y > grid.brick_area_height());
            let target = grid.block_rect(to % BLOCKS_W, to / BLOCKS_W);
            assert_eq!(midway.x, (initial.x + target.x) / 2.);
            active.before_movement(e, &settings, started + 29.99, 14.99);
            assert_eq!(e.blocks.as_flattened()[to].hits_left, 0);
            assert!((moves(e).y - target.y).abs() < 0.01);
            active.before_movement(e, &settings, started + 30., 0.01);
            assert!(active.forklifts.is_empty());
            assert_eq!(e.blocks.as_flattened()[from].hits_left, 0);
            let delivered = e.blocks.as_flattened()[to];
            assert_eq!(delivered.hits_left, 3);
            assert_eq!(delivered.power_up, Some(PowerUp::ExtraBall));
            assert!(delivered.carried.is_none());
            assert!(e.falling_power_ups.is_empty());
        }
    }

    #[test]
    fn hitting_the_load_drops_its_item_at_the_forks_without_resurrecting_it() {
        let mut e = GameEntities::new(0, 0, &[]);
        let trip = start(&mut e, false, 0., &[]).unwrap();
        assert!(trip.advance(15., &mut e));
        let cargo = &mut e.blocks.as_flattened_mut()[trip.from];
        cargo.hits_left = 1;
        cargo.power_up = Some(PowerUp::Forklift);
        let rect = cargo.carried.unwrap();
        let b = &mut e.balls[0];
        b.x = rect.x + rect.width * 0.5;
        b.prev_x = b.x;
        b.y = rect.y + rect.height + b.radius - 1.;
        b.prev_y = b.y + 2.;
        b.velocity_y = -2.;
        b.velocity_x = 0.;
        handle_block_collision(&mut e, false);
        assert_eq!(e.falling_power_ups.len(), 1);
        let drop = e.falling_power_ups[0];
        assert_eq!(drop.x + drop.width / 2., rect.x + rect.width / 2.);
        assert_eq!(drop.y + drop.height / 2., rect.y + rect.height / 2.);
        assert!(!trip.advance(16., &mut e));
        assert_eq!(e.blocks.as_flattened()[trip.from].hits_left, 0);
        assert_eq!(e.blocks.as_flattened()[trip.to].hits_left, 0);
    }

    #[test]
    fn simultaneous_deliveries_reserve_different_bricks_and_gaps() {
        let mut e = GameEntities::new(0, 0, &[]);
        let before = e.blocks;
        let first = start(&mut e, false, 0., &[]).unwrap();
        let second = start(&mut e, false, 0., std::slice::from_ref(&first)).unwrap();
        assert_ne!(first.from, second.from);
        assert_ne!(first.to, second.to);
        let mut expected = before;
        for d in [first, second] {
            assert!(!d.advance(30., &mut e));
            expected.as_flattened_mut().swap(d.from, d.to);
        }
        for (a, b) in e.blocks.as_flattened().iter().zip(expected.as_flattened()) {
            assert_eq!((a.hits_left, a.power_up), (b.hits_left, b.power_up));
            assert!(a.carried.is_none());
        }
    }

    #[test]
    fn ignores_empty_boards_and_gaps_occupied_by_balls_bulbs_or_projections() {
        let mut e = GameEntities::new(0, 0, &[]);
        e.blocks.as_flattened_mut().fill(Block::new(0, 0, &[]));
        assert!(start(&mut e, false, 0., &[]).is_none());
        e.blocks.as_flattened_mut().fill(Block::new(1, 0, &[]));
        assert!(start(&mut e, false, 0., &[]).is_none());
        e.balls[0].x = 25.;
        e.balls[0].y = 12.;
        e.bulbs.push(e.balls[0]);
        e.bulbs[0].x = 75.;
        for col in [0, 1, 9] {
            e.blocks[0][col].hits_left = 0;
        }
        assert!(start(&mut e, true, 0., &[]).is_none());
        assert_eq!(start(&mut e, false, 0., &[]).unwrap().to, 9);
    }
}
