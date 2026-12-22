use crate::events::{GameEvent, Wall};
use macroquad::prelude::*;

use crate::{
    PADDLE_MOVE_DELTA, WORLD_H, WORLD_W,
    entities::{
        Ball, BallEffect, Block, BlockCoordinates, FallingPowerUp, PowerUp, Rect as EntityRect,
    },
    world::GameEntities,
};

const PADDLE_ENGLISH_STRENGTH: f32 = 0.45;
const MAX_HORIZONTAL_BOUNCE_RATIO: f32 = 0.85;
const PADDLE_STILL_EPSILON: f32 = 0.01;
const BEER_FOUNTAIN_PUSH_SPEED: f32 = WORLD_H * 0.003;

pub fn handle_block_collision(entities: &mut GameEntities, beamer: bool) {
    // Resolve every real bounce before a projection can remove its target.
    let mut contacts = Vec::new();
    let mut strike = None;
    let mut projected_hits = Vec::new();
    for ball in &mut entities.balls {
        let previous = std::mem::take(&mut ball.projection_contacts);
        if ball.is_held() {
            continue;
        }
        let fire = matches!(ball.ball_effect, BallEffect::Fire { .. });

        // Sample before bounce correction pushes the ball clear of the row.
        if beamer && let Some(x) = ball.projection_x() {
            for (j, row) in entities.blocks.iter().enumerate() {
                for (i, block) in row.iter().enumerate() {
                    if block.hits_left == 0 {
                        continue;
                    }
                    let rect = block.rect(entities.grid, i, j);
                    let center = vec2(x, ball.y);
                    let lo = vec2(rect.x, rect.y);
                    let closest = center.clamp(lo, lo + vec2(rect.width, rect.height));
                    if center.distance_squared(closest) >= ball.radius * ball.radius {
                        continue;
                    }
                    let bit = 1 << i;
                    ball.projection_contacts[j] |= bit;
                    if previous[j] & bit == 0 || fire {
                        projected_hits.push((i, j, fire));
                    }
                }
            }
        }

        // A neighboring brick's corner can overlap the same tick as a flat
        // face. Resolve contacts in travel order, including piercing hits.
        for (j, row) in entities.blocks.iter().enumerate() {
            for (i, block) in row.iter().enumerate() {
                if block.hits_left == 0 {
                    continue;
                }
                let rect = block.rect(entities.grid, i, j);
                if let Some(contact) = super::block_contact::contact(ball, rect) {
                    contacts.push((contact, i, j, rect));
                }
            }
        }
        contacts.sort_by(|a, b| a.0.time.total_cmp(&b.0.time));
        for (contact, i, j, rect) in contacts.drain(..) {
            let pierce = entities.heroes.spend_pierce() || fire;
            hit_ball_block(
                &mut entities.blocks[j][i],
                rect,
                pierce,
                u8::from(entities.door_boost)
                    + u8::from(entities.heroes.aldi.owned[crate::aldi::SHOES]),
                &mut entities.events,
                &mut entities.falling_power_ups,
                &mut entities.heroes,
            );
            if entities
                .heroes
                .aldi
                .intervene(vec2(rect.x + rect.width / 2., rect.y + rect.height / 2.))
            {
                strike = Some((i, j));
            }
            if !pierce {
                contact.bounce(ball);
                break;
            }
        }
    }

    if let Some((x, y)) = strike {
        for j in y.saturating_sub(1)..=(y + 1).min(entities.blocks.len() - 1) {
            for i in x.saturating_sub(1)..=(x + 1).min(entities.blocks[j].len() - 1) {
                let block = &mut entities.blocks[j][i];
                if block.hits_left > 0 {
                    hit_ball_block(
                        block,
                        block.rect(entities.grid, i, j),
                        false,
                        2,
                        &mut entities.events,
                        &mut entities.falling_power_ups,
                        &mut entities.heroes,
                    );
                }
            }
        }
    }
    for (i, j, fire) in projected_hits {
        let block = &mut entities.blocks[j][i];
        if block.hits_left > 0 {
            hit_ball_block(
                block,
                block.rect(entities.grid, i, j),
                fire,
                u8::from(entities.door_boost),
                &mut entities.events,
                &mut entities.falling_power_ups,
                &mut entities.heroes,
            );
        }
    }
    hit_with_bulbs(entities);
}

fn hit_with_bulbs(entities: &mut GameEntities) {
    // Use the same swept contact as a real ball, but only damage the first
    // brick along the path, even when crossing a seam at high speed.
    let mut bulbs = std::mem::take(&mut entities.bulbs);
    bulbs.retain(|bulb| {
        let mut first = None;
        for (j, row) in entities.blocks.iter().enumerate() {
            for (i, block) in row.iter().enumerate() {
                if block.hits_left == 0 {
                    continue;
                }
                let rect = block.rect(entities.grid, i, j);
                if let Some(hit) = super::block_contact::contact(bulb, rect)
                    && first.is_none_or(|(time, _, _)| hit.time < time)
                {
                    first = Some((hit.time, j, i));
                }
            }
        }
        let Some((_, j, i)) = first else {
            return true;
        };
        damage_block(entities, j, i, false);
        entities
            .events
            .push(GameEvent::BulbShattered(vec2(bulb.x, bulb.y)));
        false
    });
    entities.bulbs = bulbs;
}

pub fn update_lava_lamp(entities: &mut GameEntities, dt: f32, fountain: bool) {
    use crate::power_ups::lava_lamp::RADIUS;
    let paddle = entities.player.active_hitbox(fountain);
    entities.lava_lamp.advance(dt, paddle, |pos| {
        for (j, row) in entities.blocks.iter_mut().enumerate().rev() {
            for (i, block) in row.iter_mut().enumerate() {
                let rect = block.rect(entities.grid, i, j);
                if block.hits_left > 0 && block_collides(pos.x, pos.y, RADIUS, &rect) {
                    hit_block(
                        block,
                        rect,
                        false,
                        &mut entities.events,
                        &mut entities.falling_power_ups,
                        &mut entities.heroes,
                    );
                    entities.events.push(GameEvent::LavaSplash(pos));
                    return true;
                }
            }
        }
        false
    });
}

pub fn destroy_block(entities: &mut GameEntities, row: usize, column: usize) {
    damage_block(entities, row, column, true);
}

pub(crate) fn damage_block(entities: &mut GameEntities, row: usize, column: usize, piercing: bool) {
    let block = &mut entities.blocks[row][column];
    if block.hits_left > 0 {
        hit_block(
            block,
            block.rect(entities.grid, column, row),
            piercing,
            &mut entities.events,
            &mut entities.falling_power_ups,
            &mut entities.heroes,
        );
    }
}

fn hit_block(
    block: &mut Block,
    rect: BlockCoordinates,
    fire: bool,
    events: &mut Vec<GameEvent>,
    drops: &mut Vec<FallingPowerUp>,
    heroes: &mut crate::power_ups::heroes::HeroEffects,
) {
    hit_ball_block(block, rect, fire, 0, events, drops, heroes);
}

fn hit_ball_block(
    block: &mut Block,
    rect: BlockCoordinates,
    fire: bool,
    extra_damage: u8,
    events: &mut Vec<GameEvent>,
    drops: &mut Vec<FallingPowerUp>,
    heroes: &mut crate::power_ups::heroes::HeroEffects,
) {
    let hits_before = block.hits_left;
    block.hits_left = if fire {
        0
    } else {
        hits_before.saturating_sub(1 + extra_damage)
    };
    if block.hits_left == 0 {
        events.push(GameEvent::BrickDestroyed {
            rect,
            hits_before,
            piercing: fire,
        });
        if let Some(item) = heroes.drop_for(block.power_up.take()) {
            let pickup = heroes.forge.spend(item);
            spawn_falling_power_up(drops, rect, pickup);
            if pickup.is_forged() {
                events.push(GameEvent::Forged);
            }
            if item == PowerUp::CussengAldi {
                heroes.aldi.resolve(drops);
            }
        }
    } else {
        events.push(GameEvent::BrickDamaged { rect, hits_before });
    }
}

fn spawn_falling_power_up(
    falling_power_ups: &mut Vec<FallingPowerUp>,
    block_rect: BlockCoordinates,
    pickup: crate::power_ups::forge::Pickup,
) {
    let power_up = pickup.kind();
    let center_x = block_rect.x + block_rect.width / 2.0;
    let center_y = block_rect.y + block_rect.height / 2.0;
    let velocity_y = WORLD_H * 0.002;

    let (width, height) = power_up.info().size;
    // The original five pickups start at the brick center's lower-right quadrant.
    let (x, y) = if power_up.info().centered {
        (center_x - width / 2., center_y - height / 2.)
    } else {
        (center_x, center_y)
    };
    falling_power_ups.push(FallingPowerUp {
        pickup,
        age: 0.,
        piece: None,
        x,
        y,
        width,
        height,
        velocity_y,
    });
}

pub(crate) fn block_collides(x: f32, y: f32, radius: f32, block: &BlockCoordinates) -> bool {
    x + radius > block.x
        && x - radius < block.x + block.width
        && y + radius > block.y
        && y - radius < block.y + block.height
}

pub fn handle_side_collision(entities: &mut GameEntities) {
    for ball in entities.balls.iter_mut().chain(&mut entities.bulbs) {
        if ball.is_held() {
            continue;
        }

        if ball.x - ball.radius <= 0.0 {
            entities.events.push(GameEvent::WallHit(Wall::Left));
            ball.velocity_x = ball.velocity_x.abs();
            ball.x = ball.radius;
        } else if ball.x + ball.radius >= WORLD_W {
            entities.events.push(GameEvent::WallHit(Wall::Right));
            ball.velocity_x = -ball.velocity_x.abs();
            ball.x = WORLD_W - ball.radius;
        }
    }
}

pub fn handle_top_collision(entities: &mut GameEntities) {
    for ball in entities.balls.iter_mut().chain(&mut entities.bulbs) {
        if ball.is_held() {
            continue;
        }

        if ball.y - ball.radius <= 0.0 {
            entities.events.push(GameEvent::WallHit(Wall::Top));
            ball.velocity_y = ball.velocity_y.abs();
            ball.y = ball.radius;
        }
    }
}

pub(crate) fn calculate_paddle_bounce_velocity(
    ball_velocity_x: f32,
    ball_velocity_y: f32,
    paddle_velocity_x: f32,
) -> (f32, f32) {
    if paddle_velocity_x.abs() < PADDLE_STILL_EPSILON {
        return (ball_velocity_x, -ball_velocity_y);
    }

    let speed = ball_velocity_x.hypot(ball_velocity_y);
    if speed == 0.0 {
        return (0.0, 0.0);
    }

    let paddle_motion = (paddle_velocity_x / PADDLE_MOVE_DELTA).clamp(-1.0, 1.0);
    let max_horizontal_velocity = speed * MAX_HORIZONTAL_BOUNCE_RATIO;
    let new_velocity_x = (ball_velocity_x + paddle_motion * speed * PADDLE_ENGLISH_STRENGTH)
        .clamp(-max_horizontal_velocity, max_horizontal_velocity);
    let new_velocity_y = -((speed * speed - new_velocity_x * new_velocity_x)
        .max(0.0)
        .sqrt());

    (new_velocity_x, new_velocity_y)
}

fn handle_ball_paddle_collision(
    ball: &mut Ball,
    paddle_hitbox: EntityRect,
    paddle_velocity_x: f32,
    sticky_active: bool,
) -> bool {
    if ball.is_held() {
        return false;
    }

    if ball.y + ball.radius >= paddle_hitbox.y
        && ball.y - ball.radius <= paddle_hitbox.y + paddle_hitbox.height
        && ball.x >= paddle_hitbox.x
        && ball.x <= paddle_hitbox.x + paddle_hitbox.width
        && ball.velocity_y > 0.0
    {
        if sticky_active {
            ball.hold_on_paddle(paddle_hitbox);
        } else {
            (ball.velocity_x, ball.velocity_y) = calculate_paddle_bounce_velocity(
                ball.velocity_x,
                ball.velocity_y,
                paddle_velocity_x,
            );
            ball.y = paddle_hitbox.y - ball.radius;
        }

        return true;
    }

    false
}

fn launch_bulb(mut ball: Ball) -> Ball {
    // Sticky catches stash the incoming velocity and zero both components.
    if let Some(held) = ball.held_by_paddle.take() {
        ball.velocity_x = held.release_velocity_x;
        ball.velocity_y = held.release_velocity_y;
    }
    let speed = ball.velocity_x.hypot(ball.velocity_y);
    let angle = ball.velocity_x.atan2(ball.velocity_y.abs());
    let offset = if angle > 0. { -0.36 } else { 0.36 };
    ball.velocity_x = (angle + offset).sin() * speed;
    ball.velocity_y = -(angle + offset).cos() * speed;
    ball.prev_x = ball.x;
    ball.prev_y = ball.y;
    ball.ball_effect = BallEffect::Normal;
    ball.slow_remaining = 0.;
    ball.projection_contacts = Default::default();
    ball
}

pub fn handle_paddle_collision(entities: &mut GameEntities, fountain: bool) {
    let paddle_hitbox = entities.player.active_hitbox(fountain);
    let paddle_velocity_x = entities.player.velocity_x;
    let sticky_active = entities.player.has_sticky_effect();

    // Resolve existing bulbs first. Their returns never spend a charge.
    for bulb in &mut entities.bulbs {
        handle_ball_paddle_collision(bulb, paddle_hitbox, paddle_velocity_x, false);
    }
    for ball in &mut entities.balls {
        if handle_ball_paddle_collision(ball, paddle_hitbox, paddle_velocity_x, sticky_active) {
            if entities.bulb_charges > 0 {
                entities.bulb_charges -= 1;
                entities.bulbs.push(launch_bulb(*ball));
            }
            entities
                .events
                .push(GameEvent::PaddleHit(vec2(ball.x, paddle_hitbox.y)));
        }
    }
}

pub fn handle_beer_fountain_collision(entities: &mut GameEntities) {
    let fountain_hitbox = entities.player.beer_fountain_hitbox();

    for ball in entities.balls.iter_mut() {
        if ball.is_held() {
            continue;
        }

        push_ball_from_beer_fountain(ball, &fountain_hitbox);
    }
}

fn push_ball_from_beer_fountain(ball: &mut Ball, fountain_hitbox: &EntityRect) -> bool {
    if ball.is_held() || !ball_overlaps_rect(ball, fountain_hitbox) {
        return false;
    }

    ball.velocity_y = ball.velocity_y.min(-BEER_FOUNTAIN_PUSH_SPEED);
    true
}

fn ball_overlaps_rect(ball: &Ball, rect: &EntityRect) -> bool {
    let closest_x = ball.x.clamp(rect.x, rect.x + rect.width);
    let closest_y = ball.y.clamp(rect.y, rect.y + rect.height);
    let distance_x = ball.x - closest_x;
    let distance_y = ball.y - closest_y;

    distance_x * distance_x + distance_y * distance_y <= ball.radius * ball.radius
}

pub fn release_sticky_balls(entities: &mut GameEntities) {
    let paddle_velocity_x = entities.player.velocity_x;

    for ball in entities.balls.iter_mut() {
        release_sticky_ball(ball, paddle_velocity_x);
    }
}

fn release_sticky_ball(ball: &mut Ball, paddle_velocity_x: f32) -> bool {
    if let Some((release_velocity_x, release_velocity_y)) = ball.release_from_paddle() {
        (ball.velocity_x, ball.velocity_y) = calculate_paddle_bounce_velocity(
            release_velocity_x,
            release_velocity_y,
            paddle_velocity_x,
        );

        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BLOCKS_H, BLOCKS_W};

    const EPSILON: f32 = 0.0001;

    fn assert_approx_eq(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < EPSILON,
            "expected {actual} to be close to {expected}",
        );
    }

    fn speed(velocity_x: f32, velocity_y: f32) -> f32 {
        velocity_x.hypot(velocity_y)
    }

    fn ball_at(x: f32, y: f32, velocity_x: f32, velocity_y: f32) -> Ball {
        Ball {
            x,
            y,
            prev_x: x,
            prev_y: y,
            radius: 5.0,
            velocity_x,
            velocity_y,
            ball_effect: BallEffect::Normal,
            slow_remaining: 0.,
            projection_contacts: Default::default(),
            held_by_paddle: None,
        }
    }

    fn reinforced_board() -> GameEntities {
        use crate::entities::Block;
        let mut entities = GameEntities::new(0, 0, &[]);
        entities.blocks = [[Block::new(0, 0, &[]); BLOCKS_W]; BLOCKS_H];
        entities.blocks[0][0] = Block {
            carried: None,
            hits_left: 3,
            power_up: Some(PowerUp::Grill),
        };
        entities
    }

    #[test]
    fn three_bulbs_only_on_real_paddle_hits() {
        let mut game = reinforced_board();
        game.bulb_charges = 3;
        let p = game.player.active_hitbox(false);
        let incoming = ball_at(p.x + p.width / 2., p.y - 4., 3., 4.);
        game.balls[0] = incoming;
        handle_paddle_collision(&mut game, false);
        assert_eq!(game.bulb_charges, 2);
        assert_eq!(game.bulbs.len(), 1);
        let b = game.bulbs[0];
        assert!(b.velocity_y < 0. && b.velocity_x != game.balls[0].velocity_x);
        assert_approx_eq(speed(b.velocity_x, b.velocity_y), 5.);
        game.bulbs[0] = incoming;
        handle_paddle_collision(&mut game, false);
        assert_eq!(game.bulb_charges, 2);
        assert!(game.bulbs[0].velocity_y < 0.);
        game.player
            .paddle_effects
            .push(crate::entities::PaddleEffect::Sticky { expires_at: 20. });
        game.balls = vec![incoming; 3];
        handle_paddle_collision(&mut game, false);
        handle_paddle_collision(&mut game, false);
        assert_eq!(game.bulb_charges, 0);
        assert_eq!(game.bulbs.len(), 3);
        assert!(game.balls.iter().all(Ball::is_held));
        assert!(game.bulbs.iter().all(|b| !b.is_held() && b.velocity_y < 0.));
    }

    #[test]
    fn bulb_shatters_on_first_brick_without_boost_or_projection() {
        let mut game = reinforced_board();
        game.balls.clear();
        game.door_boost = true;
        game.blocks[0][1] = game.blocks[0][0];
        game.bulbs.push(Ball {
            prev_x: 54.,
            prev_y: 29.,
            ..ball_at(53., 28., -1., -1.)
        });
        handle_block_collision(&mut game, true);
        assert!(game.bulbs.is_empty());
        assert_eq!(game.blocks[0][0].hits_left, 3);
        assert_eq!(game.blocks[0][1].hits_left, 2);
        assert!(game.falling_power_ups.is_empty());
        assert_eq!(
            game.events
                .iter()
                .filter(|e| matches!(e, GameEvent::BulbShattered(_)))
                .count(),
            1
        );
    }

    #[test]
    fn corner_near_miss_does_not_count_as_a_hit() {
        let mut game = reinforced_board();
        game.balls[0] = ball_at(54., 29., -1., -1.);
        handle_block_collision(&mut game, false);
        assert!(game.events.is_empty());
        assert_eq!(game.blocks[0][0].hits_left, 3);
    }

    #[test]
    fn projected_corner_near_miss_preserves_the_brick() {
        let mut game = reinforced_board();
        game.balls[0] = ball_at(WORLD_W - 54., 29., 1., -1.);
        handle_block_collision(&mut game, true);
        assert!(game.events.is_empty());
    }

    #[test]
    fn fast_graze_hits_between_ticks_but_a_near_miss_does_not() {
        for (x, expected) in [(51., 2), (52., 3)] {
            let mut game = reinforced_board();
            game.balls[0] = Ball {
                prev_x: x,
                prev_y: 31.,
                ..ball_at(x + 5., 26., 5., -5.)
            };
            // Move diagonally past the bottom-right corner.
            handle_block_collision(&mut game, false);
            assert_eq!(game.blocks[0][0].hits_left, expected);
        }
    }

    #[test]
    fn diagonal_corner_hit_reflects_both_components_once() {
        let mut game = reinforced_board();
        game.balls[0] = Ball {
            prev_x: 54.,
            prev_y: 29.,
            ..ball_at(53., 28., -1., -1.)
        };
        handle_block_collision(&mut game, false);
        let b = &game.balls[0];
        assert_approx_eq(b.velocity_x, 1.);
        assert_approx_eq(b.velocity_y, 1.);
        assert_approx_eq((b.x - 50.).hypot(b.y - 25.), b.radius);
        handle_block_collision(&mut game, false);
        assert_eq!(game.blocks[0][0].hits_left, 2);
    }

    #[test]
    fn glancing_hit_uses_the_corner_normal_at_first_contact() {
        let mut game = reinforced_board();
        // The ball reaches the corner at (53, 29), with normal (3/5, 4/5).
        game.balls[0] = Ball {
            prev_x: 53.,
            prev_y: 31.,
            ..ball_at(53., 27., 0., -4.)
        };
        handle_block_collision(&mut game, false);
        let b = &game.balls[0];
        assert_approx_eq(b.velocity_x, 3.84);
        assert_approx_eq(b.velocity_y, 1.12);
        assert_approx_eq(speed(b.velocity_x, b.velocity_y), 4.);
    }

    #[test]
    fn flat_seam_hits_the_face_before_the_adjacent_corner() {
        let mut game = reinforced_board();
        game.blocks[0][1] = game.blocks[0][0];
        game.balls[0] = Ball {
            prev_x: 51.,
            prev_y: 31.,
            ..ball_at(51., 29., 0., -2.)
        };
        handle_block_collision(&mut game, false);
        assert_eq!(game.blocks[0][0].hits_left, 3);
        assert_eq!(game.blocks[0][1].hits_left, 2);
        let b = &game.balls[0];
        assert_eq!((b.velocity_x, b.velocity_y), (0., 2.));
    }

    #[test]
    fn each_bounce_removes_one_hit_and_only_the_last_drops_an_item() {
        let mut entities = reinforced_board();
        for remaining in [2, 1, 0] {
            entities.balls[0] = ball_at(25., 29., 0., -1.);
            handle_block_collision(&mut entities, false);
            assert_eq!(entities.balls[0].velocity_y, 1.);
            // A ball sitting flush against the brick must not hit it again.
            handle_block_collision(&mut entities, false);
            assert_eq!(entities.blocks[0][0].hits_left, remaining);
            assert_eq!(
                entities.falling_power_ups.len(),
                usize::from(remaining == 0)
            );
        }
        assert!(matches!(
            entities.events.as_slice(),
            [
                GameEvent::BrickDamaged { hits_before: 3, .. },
                GameEvent::BrickDamaged { hits_before: 2, .. },
                GameEvent::BrickDestroyed {
                    hits_before: 1,
                    piercing: false,
                    ..
                }
            ]
        ));
    }

    #[test]
    fn door_boost_doubles_ball_damage_without_piercing_or_duplicate_drops() {
        let mut entities = reinforced_board();
        entities.door_boost = true;
        entities.balls[0] = ball_at(25., 29., 0., -1.);
        handle_block_collision(&mut entities, false);
        assert_eq!(entities.blocks[0][0].hits_left, 1);
        assert_eq!(entities.balls[0].velocity_y, 1.);
        assert_eq!(entities.falling_power_ups.len(), 0);
        entities.balls[0] = ball_at(25., 29., 0., -1.);
        handle_block_collision(&mut entities, false);
        assert_eq!(entities.blocks[0][0].hits_left, 0);
        assert_eq!(entities.falling_power_ups.len(), 1);
        assert!(matches!(
            entities.events.last(),
            Some(GameEvent::BrickDestroyed {
                hits_before: 1,
                piercing: false,
                ..
            })
        ));
    }

    #[test]
    fn aldi_drops_are_unique_and_misses_return() {
        let mut e = reinforced_board();
        for i in 0..4 {
            e.blocks[0][i].hits_left = 1;
            e.blocks[0][i].power_up = Some(PowerUp::CussengAldi);
            destroy_block(&mut e, 0, i);
        }
        assert_eq!(e.falling_power_ups.len(), 3);
        let missed = e.falling_power_ups.pop().unwrap().piece.unwrap();
        for d in &e.falling_power_ups {
            e.heroes.aldi.collect(d.piece.unwrap());
        }
        let mut next = e.heroes.aldi.next_level();
        assert_eq!(next.owned.iter().filter(|&&b| b).count(), 2);
        assert!(!next.owned[missed]);
        let mut drops = std::mem::take(&mut e.falling_power_ups);
        drops.truncate(1);
        drops[0].piece = None;
        next.resolve(&mut drops);
        assert_eq!(drops[0].piece, Some(missed));
        next.collect(missed);
        assert_eq!(next.summon_time(), Some(0.));
        assert!(!next.intervene(Vec2::ZERO));
        drops[0].piece = None;
        next.resolve(&mut drops);
        assert!(drops.is_empty());
        next.advance_summon(crate::aldi::DURATION);
        for _ in 0..50 {
            assert!(next.intervene(Vec2::ZERO));
            next.advance(0.79);
            assert!(!next.intervene(Vec2::ZERO));
            next.advance(0.01);
        }
        let reset = next.next_level();
        assert_eq!(reset.owned, [false; 3]);
        assert_eq!(reset.pose, 0);
    }

    #[test]
    fn aldi_multiball_stacks_damage_and_clears_last_neighbor_once() {
        let mut e = reinforced_board();
        e.heroes.aldi.owned = [true; 3];
        e.door_boost = true;
        e.blocks[0][0].hits_left = 10;
        e.blocks[1][1].hits_left = 3;
        e.blocks[1][1].power_up = Some(PowerUp::ExtraBall);
        e.balls = vec![ball_at(15., 29., 0., -1.), ball_at(35., 29., 0., -1.)];
        handle_block_collision(&mut e, false);
        assert_eq!(e.blocks[0][0].hits_left, 1);
        assert_eq!(e.blocks[1][1].hits_left, 0);
        assert_eq!(e.heroes.aldi.pose, 1);
        assert_eq!(e.falling_power_ups.len(), 1);
    }

    #[test]
    fn aldi_clears_the_final_pair_and_releases_the_reward() {
        let mut e = reinforced_board();
        for b in e.blocks.iter_mut().flatten() {
            b.hits_left = 0;
            b.power_up = None;
        }
        e.blocks[0][0].hits_left = 2;
        e.blocks[1][1].hits_left = 3;
        e.blocks[1][1].power_up = Some(PowerUp::ExtraBall);
        e.heroes.aldi.owned = [true; 3];
        e.balls = vec![ball_at(15., 29., 0., -1.)];
        handle_block_collision(&mut e, false);
        assert!(e.blocks.iter().flatten().all(|b| b.hits_left == 0));
        assert_eq!(e.falling_power_ups.len(), 1);
        assert_eq!(e.falling_power_ups[0].pickup.kind(), PowerUp::ExtraBall);
    }

    #[test]
    fn simultaneous_balls_each_damage_the_brick() {
        let mut entities = reinforced_board();
        entities.balls = vec![ball_at(15., 29., 0., -1.), ball_at(35., 29., 0., -1.)];
        handle_block_collision(&mut entities, false);
        assert_eq!(entities.blocks[0][0].hits_left, 1);
        assert!(entities.balls.iter().all(|b| b.velocity_y > 0.));
    }

    #[test]
    fn fire_pierces_adjacent_reinforced_bricks() {
        let mut entities = reinforced_board();
        entities.blocks[0][1] = entities.blocks[0][0];
        let mut ball = ball_at(50., 29., 0., -1.);
        ball.ball_effect = BallEffect::Fire {
            expires_at: 20.,
            animation: crate::entities::Animation::new(4, 0.1),
        };
        entities.balls[0] = ball;
        handle_block_collision(&mut entities, false);
        assert_eq!(entities.blocks[0][0].hits_left, 0);
        assert_eq!(entities.blocks[0][1].hits_left, 0);
        assert_eq!(entities.balls[0].velocity_y, -1.);
        assert_eq!(entities.falling_power_ups.len(), 2);
    }

    #[test]
    fn projection_hits_once_per_contact_without_bouncing() {
        let mut game = reinforced_board();
        game.balls[0] = ball_at(WORLD_W - 25., 29., 1., -2.);
        handle_block_collision(&mut game, false);
        assert_eq!(game.blocks[0][0].hits_left, 3);
        for remaining in [2, 1, 0] {
            handle_block_collision(&mut game, true);
            handle_block_collision(&mut game, true);
            assert_eq!(game.blocks[0][0].hits_left, remaining);
            let ball = &mut game.balls[0];
            assert_eq!((ball.velocity_x, ball.velocity_y), (1., -2.));
            assert_eq!((ball.x, ball.y), (WORLD_W - 25., 29.));
            ball.y = 31.;
            handle_block_collision(&mut game, true);
            game.balls[0].y = 29.;
        }
        assert_eq!(game.falling_power_ups.len(), 1);
        assert_eq!(game.falling_power_ups[0].pickup.kind(), PowerUp::Grill);
    }

    #[test]
    fn projection_cannot_preempt_another_balls_bounce() {
        let mut game = reinforced_board();
        game.blocks[0][0].hits_left = 1;
        game.balls = vec![
            ball_at(WORLD_W - 25., 29., 0., -1.),
            ball_at(25., 29., 0., -1.),
        ];
        handle_block_collision(&mut game, true);
        assert_eq!(game.balls[0].velocity_y, -1.);
        assert_eq!(game.balls[1].velocity_y, 1.);
        assert_eq!(game.falling_power_ups.len(), 1);
    }

    #[test]
    fn mirror_uses_position_before_real_bounce() {
        let mut game = reinforced_board();
        game.blocks[0][BLOCKS_W - 1] = game.blocks[0][0];
        game.balls[0] = ball_at(25., 29., 0., -1.);
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 2);
        assert_eq!(game.blocks[0][BLOCKS_W - 1].hits_left, 2);
        assert_eq!(game.balls[0].velocity_y, 1.);
    }

    #[test]
    fn contacts_follow_each_ball_through_loss_hold_and_release() {
        let mut game = reinforced_board();
        game.balls = vec![ball_at(WORLD_W - 25., 29., 0., -1.); 2];
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 1);
        game.balls.remove(0);
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 1);
        game.balls[0].hold_on_paddle(EntityRect {
            x: WORLD_W - 50.,
            y: 34.,
            width: 50.,
            height: 10.,
        });
        assert!(game.balls[0].projection_x().is_none());
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 1);
        release_sticky_ball(&mut game.balls[0], 0.);
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 0);
    }

    #[test]
    fn projected_fire_burns_through_both_bricks_during_contact() {
        let mut game = reinforced_board();
        game.blocks[0][1] = game.blocks[0][0];
        game.balls[0] = ball_at(WORLD_W - 50., 29., 0., -1.);
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][1].hits_left, 2);
        game.balls[0].ball_effect = BallEffect::Fire {
            expires_at: 20.,
            animation: crate::entities::Animation::new(4, 0.1),
        };
        handle_block_collision(&mut game, true);
        assert_eq!(game.blocks[0][0].hits_left, 0);
        assert_eq!(game.blocks[0][1].hits_left, 0);
        assert_eq!(game.falling_power_ups.len(), 2);
        assert_eq!(game.balls[0].velocity_y, -1.);
    }

    #[test]
    fn still_paddle_keeps_existing_bounce_behavior() {
        let (velocity_x, velocity_y) = calculate_paddle_bounce_velocity(0.2, 0.6, 0.0);
        assert_approx_eq(velocity_x, 0.2);
        assert_approx_eq(velocity_y, -0.6);
    }

    #[test]
    fn moving_right_adds_rightward_ball_velocity() {
        let (velocity_x, velocity_y) =
            calculate_paddle_bounce_velocity(0.0, 1.0, PADDLE_MOVE_DELTA);
        assert!(velocity_x > 0.0);
        assert!(velocity_y < 0.0);
    }

    #[test]
    fn moving_left_adds_leftward_ball_velocity() {
        let (velocity_x, velocity_y) =
            calculate_paddle_bounce_velocity(0.2, 1.0, -PADDLE_MOVE_DELTA);
        assert!(velocity_x < 0.2);
        assert!(velocity_y < 0.0);
    }

    #[test]
    fn moving_paddle_preserves_total_ball_speed() {
        let before = speed(0.3, 0.8);
        let (velocity_x, velocity_y) =
            calculate_paddle_bounce_velocity(0.3, 0.8, PADDLE_MOVE_DELTA);
        assert_approx_eq(velocity_x.hypot(velocity_y), before);
    }

    #[test]
    fn horizontal_velocity_is_clamped() {
        let speed = speed(0.8, 0.6);
        let (velocity_x, velocity_y) =
            calculate_paddle_bounce_velocity(0.8, 0.6, PADDLE_MOVE_DELTA);
        assert_approx_eq(velocity_x, speed * MAX_HORIZONTAL_BOUNCE_RATIO);
        assert!(velocity_y < 0.0);
    }

    #[test]
    fn normal_paddle_collision_keeps_existing_bounce_behavior() {
        let paddle_hitbox = EntityRect {
            x: 100.0,
            y: 200.0,
            width: 50.0,
            height: 10.0,
        };
        let mut ball = ball_at(120.0, 196.0, 0.2, 0.6);

        assert!(handle_ball_paddle_collision(
            &mut ball,
            paddle_hitbox,
            0.0,
            false
        ));
        assert!(!ball.is_held());
        assert_approx_eq(ball.velocity_x, 0.2);
        assert_approx_eq(ball.velocity_y, -0.6);
        assert_approx_eq(ball.y, paddle_hitbox.y - ball.radius);
    }

    #[test]
    fn sticky_paddle_collision_holds_downward_ball() {
        let paddle_hitbox = EntityRect {
            x: 100.0,
            y: 200.0,
            width: 50.0,
            height: 10.0,
        };
        let mut ball = ball_at(120.0, 196.0, 0.2, 0.6);

        assert!(handle_ball_paddle_collision(
            &mut ball,
            paddle_hitbox,
            0.0,
            true
        ));

        let held = ball.held_by_paddle.unwrap();
        assert_approx_eq(held.paddle_offset_x, -5.0);
        assert_approx_eq(held.release_velocity_x, 0.2);
        assert_approx_eq(held.release_velocity_y, 0.6);
        assert_approx_eq(ball.velocity_x, 0.0);
        assert_approx_eq(ball.velocity_y, 0.0);
        assert_approx_eq(ball.y, paddle_hitbox.y - ball.radius);
    }

    #[test]
    fn sticky_release_launches_held_ball_upward() {
        let paddle_hitbox = EntityRect {
            x: 100.0,
            y: 200.0,
            width: 50.0,
            height: 10.0,
        };
        let mut ball = ball_at(120.0, 196.0, 0.2, 0.6);
        ball.hold_on_paddle(paddle_hitbox);

        assert!(release_sticky_ball(&mut ball, 0.0));
        assert!(!ball.is_held());
        assert_approx_eq(ball.velocity_x, 0.2);
        assert_approx_eq(ball.velocity_y, -0.6);
    }

    #[test]
    fn beer_fountain_pushes_overlapping_ball_upward() {
        let hitbox = EntityRect {
            x: 100.0,
            y: 100.0,
            width: 30.0,
            height: 80.0,
        };
        let mut ball = ball_at(115.0, 170.0, 0.4, 0.8);

        assert!(push_ball_from_beer_fountain(&mut ball, &hitbox));
        assert_approx_eq(ball.velocity_x, 0.4);
        assert_approx_eq(ball.velocity_y, -BEER_FOUNTAIN_PUSH_SPEED);
    }

    #[test]
    fn beer_fountain_ignores_non_overlapping_ball() {
        let hitbox = EntityRect {
            x: 100.0,
            y: 100.0,
            width: 30.0,
            height: 80.0,
        };
        let mut ball = ball_at(180.0, 170.0, 0.4, 0.8);

        assert!(!push_ball_from_beer_fountain(&mut ball, &hitbox));
        assert_approx_eq(ball.velocity_x, 0.4);
        assert_approx_eq(ball.velocity_y, 0.8);
    }

    #[test]
    fn beer_fountain_does_not_slow_fast_upward_ball() {
        let hitbox = EntityRect {
            x: 100.0,
            y: 100.0,
            width: 30.0,
            height: 80.0,
        };
        let mut ball = ball_at(115.0, 170.0, 0.4, -BEER_FOUNTAIN_PUSH_SPEED * 2.0);

        assert!(push_ball_from_beer_fountain(&mut ball, &hitbox));
        assert_approx_eq(ball.velocity_y, -BEER_FOUNTAIN_PUSH_SPEED * 2.0);
    }

    #[test]
    fn beer_fountain_hitbox_is_centered_on_paddle() {
        let paddle = crate::entities::Paddle {
            x: 80.0,
            y: 450.0,
            width: 100.0,
            height: 25.0,
            base_width: 100.0,
            base_height: 25.0,
            velocity_x: 0.0,
            paddle_effects: vec![],
        };
        let hitbox = paddle.beer_fountain_hitbox();
        let paddle_center_x = paddle.x + paddle.width / 2.0;
        let hitbox_center_x = hitbox.x + hitbox.width / 2.0;

        assert_approx_eq(hitbox_center_x, paddle_center_x);
    }
}
