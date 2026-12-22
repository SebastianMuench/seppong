use crate::{
    BALL_SPEED_MULTIPLIER, KEYBOARD_PADDLE_STEP,
    entities::{Ball, BallEffect, Block, FallingPowerUp, Paddle, PowerUp},
    events::GameEvent,
    input::PlayerInput,
    levels::{Board, Grid, LEVEL_COUNT},
    minigames::{ChallengeOutcome, Minigame, Reward},
    power_ups::ActiveEffects,
    settings::{GameSettings, GameSpeed},
    system::*,
};

pub enum RoundOutcome {
    Playing,
    Minigame(Minigame),
    GameOver,
    LevelCleared,
    GameWon,
}

#[derive(Clone)]
pub struct GameEntities {
    pub heroes: crate::power_ups::heroes::HeroEffects,
    pub door_boost: bool,
    pub lava_lamp: crate::power_ups::lava_lamp::LavaLamp,
    pub events: Vec<GameEvent>,
    pub player: Paddle,
    pub balls: Vec<Ball>,
    pub bulbs: Vec<Ball>,
    pub bulb_charges: u8,
    pub extra_lives: u32,
    pub blocks: Board,
    pub grid: Grid,
    pub level: usize,
    pub falling_power_ups: Vec<FallingPowerUp>,
}

impl GameEntities {
    #[cfg(test)]
    pub fn new(level: usize, drop_chance: u32, items: &[PowerUp]) -> Self {
        Self::for_level(level, drop_chance, items, Grid::Standard)
    }

    fn for_level(level: usize, drop_chance: u32, items: &[PowerUp], grid: Grid) -> Self {
        GameEntities {
            heroes: crate::power_ups::heroes::HeroEffects::new(items),
            door_boost: false,
            lava_lamp: Default::default(),
            events: Vec::new(),
            player: if grid.mobile() {
                Paddle::mobile()
            } else {
                Paddle::new()
            },
            balls: vec![Ball::new()],
            bulbs: Vec::new(),
            bulb_charges: 0,
            extra_lives: 0,
            grid,
            blocks: grid.new_board(level, drop_chance, items),
            level,
            falling_power_ups: Vec::new(),
        }
    }

    pub fn recalculate_power_ups(&mut self, drop_chance: u32, items: &[PowerUp]) {
        for block in self.blocks.iter_mut().flatten().filter(|b| b.hits_left > 0) {
            block.power_up = Block::get_random_power_up(drop_chance, items);
        }
    }

    fn round_state(&self) -> RoundOutcome {
        if self.balls.is_empty() {
            RoundOutcome::GameOver
        } else if self.blocks.iter().flatten().any(|b| b.hits_left > 0) {
            RoundOutcome::Playing
        } else if self.level + 1 < LEVEL_COUNT {
            RoundOutcome::LevelCleared
        } else {
            RoundOutcome::GameWon
        }
    }
}

// Movement constants are distances per tick at the target arcade pace.
const TICKS_PER_SECOND: f64 = 90.;
pub const STEP: f32 = (1. / TICKS_PER_SECOND) as f32;
const POST_MINIGAME_PAUSE: f64 = 1.;

#[derive(Clone)]
pub struct GameTimers {
    fractional_ticks: f64,
    resume_delay: f64,
    // Level clock advances only during live play.
    pub now: f64,
    next_speed_increase_time: f64,
}

impl GameTimers {
    pub fn resume_fraction(&self) -> f64 {
        self.resume_delay / POST_MINIGAME_PAUSE
    }

    // Match timed bonuses to the slowest free ball, even after the last wave.
    fn advance(&mut self, balls: &[Ball]) -> f32 {
        let factor = if balls.iter().any(|b| !b.is_held() && b.slow_remaining > 0.) {
            crate::power_ups::partybox::SLOW_FACTOR
        } else {
            1.
        };
        self.now += f64::from(factor) / TICKS_PER_SECOND;
        STEP * factor
    }

    pub fn ticks_due(&mut self, elapsed: f32, speed: GameSpeed) -> u32 {
        // Bound catch-up after a stall or a backgrounded tab.
        let elapsed = f64::from(elapsed).clamp(0., 0.1);
        // Show the board for a full second at any game speed. Only the part
        // of a frame after the pause can contribute to live gameplay.
        let paused = self.resume_delay.min(elapsed);
        self.resume_delay -= paused;
        self.fractional_ticks += (elapsed - paused) * TICKS_PER_SECOND * speed.multiplier();
        let ticks = self.fractional_ticks.floor();
        self.fractional_ticks -= ticks;
        ticks as u32
    }

    fn new() -> Self {
        GameTimers {
            fractional_ticks: 0.,
            resume_delay: 0.,
            now: 0.,
            next_speed_increase_time: 10.0,
        }
    }
}

#[derive(Clone)]
pub struct World {
    pub entities: GameEntities,
    pub timers: GameTimers,
    pub active: ActiveEffects,
}

#[derive(Debug, PartialEq)]
pub enum PlayFrame {
    Frozen,
    Pause,
    Live(u32),
}

impl World {
    pub fn begin_frame(&mut self, elapsed: f32, speed: GameSpeed, pause: bool) -> PlayFrame {
        if self.entities.heroes.aldi.advance_summon(elapsed) {
            PlayFrame::Frozen
        } else if pause {
            PlayFrame::Pause
        } else {
            PlayFrame::Live(self.timers.ticks_due(elapsed, speed))
        }
    }

    pub fn frozen(&self) -> bool {
        self.entities.heroes.aldi.summon_time().is_some()
    }

    pub fn start_level(
        level: usize,
        grid: Grid,
        settings: &GameSettings,
        cleared: Option<&Self>,
    ) -> Self {
        let mut world = Self::new(level, grid, settings);
        if let Some(previous) = cleared.filter(|w| level == w.entities.level + 1) {
            let old = &previous.entities;
            let next = &mut world.entities;
            next.extra_lives = old.extra_lives;
            next.heroes.forge = old.heroes.forge;
            next.heroes.aldi = old.heroes.aldi.next_level();
            if next.heroes.aldi.owned[crate::aldi::SWEATER] {
                next.player.add_sweater();
            }
        }
        world
    }

    pub fn new(level: usize, grid: Grid, settings: &GameSettings) -> Self {
        Self {
            entities: GameEntities::for_level(
                level,
                settings.item_frequency.drop_chance(),
                &settings.enabled_items,
                grid,
            ),
            timers: GameTimers::new(),
            active: ActiveEffects::default(),
        }
    }

    pub fn tick(
        &mut self,
        input: PlayerInput,
        board_aspect: f32,
        settings: &GameSettings,
    ) -> RoundOutcome {
        self.entities.events.clear();
        if self.frozen() {
            return RoundOutcome::Playing;
        }
        let effect_dt = self.timers.advance(&self.entities.balls);
        self.entities.advance_heroes(
            effect_dt,
            self.active.beer_fountain_end_time > self.timers.now,
        );
        self.entities.heroes.aldi.advance(effect_dt);
        self.active.before_input(effect_dt);
        self.apply_input(input);
        self.update_entities(effect_dt, board_aspect, settings);
        let session = self.handle_collision(effect_dt, settings);
        self.resolve_round(session)
    }

    pub fn apply_reward(&mut self, reward: Reward) {
        match reward {
            Reward::FreeHit => {
                let targets: Vec<_> = crate::power_ups::heroes::targets(&self.entities).collect();
                let count = targets.len();
                if count > 0 {
                    let i = targets[macroquad::rand::gen_range(0, count)];
                    damage_block(
                        &mut self.entities,
                        i / crate::BLOCKS_W,
                        i % crate::BLOCKS_W,
                        false,
                    );
                }
            }
            Reward::Backpack => {
                self.active.door_boost_end_time = self.timers.now + 15.;
                let mut targets: Vec<_> =
                    crate::power_ups::heroes::targets(&self.entities).collect();
                for _ in 0..targets.len().min(3) {
                    let choice = macroquad::rand::gen_range(0, targets.len());
                    let index = targets.swap_remove(choice);
                    destroy_block(
                        &mut self.entities,
                        index / crate::BLOCKS_W,
                        index % crate::BLOCKS_W,
                    );
                }
            }
            Reward::Hero(hero) => hero.apply(&mut self.entities, self.timers.now),
            Reward::Wish(index) => self.entities.wish(index),
            Reward::Kraken { row, columns } => {
                for column in 0..columns {
                    destroy_block(&mut self.entities, row, column);
                }
            }
        }
    }

    pub fn resolve_minigame(
        &mut self,
        session: Minigame,
        outcome: ChallengeOutcome,
    ) -> RoundOutcome {
        let event = match outcome {
            ChallengeOutcome::Running => return RoundOutcome::Minigame(session),
            ChallengeOutcome::Won => GameEvent::MinigameWon,
            ChallengeOutcome::Lost => GameEvent::MinigameLost,
        };
        if let Minigame::LightSwitch(challenge) = session {
            if outcome == ChallengeOutcome::Won {
                self.entities.bulb_charges = 3;
                self.active.blackout = None;
            } else {
                self.active.blackout = Some(crate::minigames::light_switch::Blackout::new(
                    self.timers.now,
                    challenge.insult,
                ));
            }
        }
        self.entities.events.push(event);
        let outcome = self.resolve_round(None);
        if matches!(outcome, RoundOutcome::Playing) {
            self.timers.resume_delay = POST_MINIGAME_PAUSE;
        }
        outcome
    }

    // A terminal result takes precedence over a challenge caught on the same tick.
    fn resolve_round(&mut self, session: Option<Minigame>) -> RoundOutcome {
        if self.entities.balls.is_empty() && self.entities.extra_lives > 0 {
            self.entities.extra_lives -= 1;
            self.entities.balls.push(Ball::new());
        }
        let outcome = self.entities.round_state();
        match outcome {
            RoundOutcome::Playing => session.map_or(outcome, RoundOutcome::Minigame),
            RoundOutcome::LevelCleared | RoundOutcome::GameWon => {
                self.entities.events.push(GameEvent::LevelCleared);
                outcome
            }
            _ => outcome,
        }
    }

    fn handle_collision(&mut self, effect_dt: f32, settings: &GameSettings) -> Option<Minigame> {
        handle_side_collision(&mut self.entities);
        handle_top_collision(&mut self.entities);
        let fountain = self.active.beer_fountain_end_time > 0.;
        handle_paddle_collision(&mut self.entities, fountain);
        if fountain {
            handle_beer_fountain_collision(&mut self.entities);
        }
        self.entities.door_boost = self.timers.now < self.active.door_boost_end_time;
        handle_block_collision(&mut self.entities, self.active.beamer_remaining > 0.);
        update_lava_lamp(&mut self.entities, effect_dt, fountain);
        self.active
            .sauna
            .advance(&mut self.entities, effect_dt, fountain);
        let session = self
            .active
            .collect(&mut self.entities, settings, self.timers.now);
        if self.automatic() {
            release_sticky_balls(&mut self.entities);
        }
        session
    }

    fn update_entities(&mut self, effect_dt: f32, board_aspect: f32, settings: &GameSettings) {
        self.active
            .before_movement(&mut self.entities, settings, self.timers.now, effect_dt);
        let entities = &mut self.entities;
        let fountain = self.active.beer_fountain_end_time > 0.;
        update_player_position(&mut entities.player, entities.grid, board_aspect);
        for drop in &mut entities.falling_power_ups {
            drop.age += STEP;
        }
        update_falling_power_ups_position(&mut entities.falling_power_ups);
        entities.player.clamp_side_boundary_inside_world(fountain);
        update_held_ball_positions(&mut entities.balls, entities.player.active_hitbox(fountain));
        update_ball_previous_position(&mut entities.balls);
        update_ball_position(&mut entities.balls, STEP);
        update_ball_previous_position(&mut entities.bulbs);
        update_ball_position(&mut entities.bulbs, STEP);
        entities.bulbs.retain(|b| b.y - b.radius <= crate::WORLD_H);
        for ball in &entities.balls {
            if !ball.is_held() {
                entities.events.push(GameEvent::BallMoved {
                    from: macroquad::math::vec2(ball.prev_x, ball.prev_y),
                    fire: matches!(ball.ball_effect, BallEffect::Fire { .. }),
                });
            }
        }
        if let Some(i) = self
            .active
            .partybox
            .as_ref()
            .and_then(|b| b.next_wave(STEP))
        {
            entities.events.push(GameEvent::BassWave(i));
        }
        if self
            .active
            .toast
            .as_ref()
            .is_some_and(|t| t.clinks_within(effect_dt))
        {
            entities.events.push(GameEvent::ToastClink);
        }
        self.active
            .after_movement(&mut entities.balls, STEP, effect_dt);
        let automatic = self.automatic();
        check_ball_out_of_bounds(
            &mut self.entities.balls,
            automatic,
            &mut self.entities.events,
        );
        if self.timers.now > self.timers.next_speed_increase_time {
            self.timers.next_speed_increase_time = self.timers.now + 10.;
            increase_speed(&mut self.entities.balls, BALL_SPEED_MULTIPLIER);
            increase_speed(&mut self.entities.bulbs, BALL_SPEED_MULTIPLIER);
        }
    }

    pub fn automatic(&self) -> bool {
        self.active.kenner.is_some() || self.entities.heroes.auto > 0.
    }

    fn apply_input(&mut self, input: PlayerInput) {
        let beer_fountain_active = self.active.beer_fountain_end_time > self.timers.now;
        if self.automatic() {
            crate::power_ups::kenner::steer(
                &mut self.entities.player,
                &self.entities.balls,
                if self.active.kenner.is_some() {
                    &self.entities.falling_power_ups
                } else {
                    &[]
                },
                beer_fountain_active,
            );
            return;
        }
        let step = KEYBOARD_PADDLE_STEP
            * if self.entities.heroes.aldi.owned[crate::aldi::SOCKS] {
                1.25
            } else {
                1.
            };
        let previous_x = self.entities.player.x;
        {
            let player = &mut self.entities.player;

            if let Some(x) = input.target_x {
                player.x = x - player.width / 2.;
            }
            if input.left {
                player.x -= step;
                player.clamp_side_boundary_inside_world(beer_fountain_active);
            }

            if input.right {
                player.x += step;
                player.clamp_side_boundary_inside_world(beer_fountain_active);
            }

            player.clamp_side_boundary_inside_world(beer_fountain_active);
            player.velocity_x = player.x - previous_x;
        }

        if input.release_ball {
            release_sticky_balls(&mut self.entities);
        }
    }
}

#[cfg(test)]
mod light_switch_tests {
    use super::*;
    use crate::minigames::light_switch::Challenge;

    #[test]
    fn switch_pickup_starts_one_challenge_and_preserves_other_items() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        let p = world.entities.player.active_hitbox(false);
        for power_up in [
            PowerUp::LightSwitch,
            PowerUp::EspressoMartini,
            PowerUp::Door,
        ] {
            world.entities.falling_power_ups.push(FallingPowerUp {
                age: 0.,
                piece: None,
                x: p.x + p.width / 2.,
                y: p.y - 5.,
                width: 10.,
                height: 10.,
                pickup: crate::power_ups::forge::Pickup::normal(power_up),
                velocity_y: 0.,
            });
        }
        let session = world.handle_collision(STEP, &settings);
        assert!(matches!(session, Some(Minigame::LightSwitch(_))));
        assert_eq!(world.entities.extra_lives, 1);
        assert!(world.entities.falling_power_ups.is_empty());
    }

    #[test]
    fn last_brick_hit_by_a_bulb_drops_its_item_and_clears_the_board() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        for b in world.entities.blocks.iter_mut().flatten() {
            b.hits_left = 0;
        }
        world.entities.blocks[0][0] = Block {
            carried: None,
            hits_left: 1,
            power_up: Some(PowerUp::LightSwitch),
        };
        world.entities.bulbs.push(Ball {
            x: 25.,
            y: 28.,
            prev_x: 25.,
            prev_y: 32.,
            radius: 5.,
            velocity_x: 0.,
            velocity_y: -4.,
            ..Ball::new()
        });
        let session = world.handle_collision(STEP, &settings);
        assert!(matches!(
            world.resolve_round(session),
            RoundOutcome::LevelCleared
        ));
        assert_eq!(world.entities.falling_power_ups.len(), 1);
        assert_eq!(
            world.entities.falling_power_ups[0].pickup.kind(),
            PowerUp::LightSwitch
        );
    }

    #[test]
    fn switch_resolution_and_charges_stay_with_the_level() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        let switch = Minigame::LightSwitch(Challenge::new());
        world.resolve_minigame(switch, ChallengeOutcome::Running);
        assert_eq!(world.entities.bulb_charges, 0);
        world.resolve_minigame(switch, ChallengeOutcome::Lost);
        assert!(world.active.blackout.is_some());
        assert_eq!(world.timers.resume_fraction(), 1.);
        world.timers.now = 20.;
        world.update_entities(STEP, 1., &settings);
        assert!(world.active.blackout.is_none());
        world.resolve_minigame(switch, ChallengeOutcome::Lost);
        world.entities.bulb_charges = 1;
        world.resolve_minigame(switch, ChallengeOutcome::Won);
        assert_eq!(world.entities.bulb_charges, 3);
        assert!(world.active.blackout.is_none());
        let next = World::new(1, Grid::Standard, &settings);
        assert_eq!(next.entities.bulb_charges, 0);
        assert!(next.entities.bulbs.is_empty());
    }

    #[test]
    fn bulbs_neither_cost_nor_save_a_life() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        world.entities.extra_lives = 1;
        world.entities.bulbs.push(Ball {
            y: crate::WORLD_H + 100.,
            ..Ball::new()
        });
        world.update_entities(STEP, 1., &settings);
        assert!(world.entities.bulbs.is_empty());
        assert!(
            !world
                .entities
                .events
                .iter()
                .any(|e| matches!(e, GameEvent::BallLost))
        );
        world.entities.bulbs.push(Ball::new());
        world.entities.balls.clear();
        assert!(matches!(world.resolve_round(None), RoundOutcome::Playing));
        assert_eq!(world.entities.extra_lives, 0);
        world.entities.balls.clear();
        assert!(matches!(world.resolve_round(None), RoundOutcome::GameOver));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_lives_are_used_only_after_the_last_ball_is_lost() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        world.entities.extra_lives = 2;
        world.entities.balls.push(Ball::new());
        world.entities.balls.pop();
        assert!(matches!(world.resolve_round(None), RoundOutcome::Playing));
        assert_eq!(world.entities.extra_lives, 2);
        world.entities.balls.clear();
        assert!(matches!(world.resolve_round(None), RoundOutcome::Playing));
        assert_eq!(world.entities.extra_lives, 1);
        assert_eq!(world.entities.balls.len(), 1);
        world.entities.balls.clear();
        assert!(matches!(world.resolve_round(None), RoundOutcome::Playing));
        world.entities.balls.clear();
        assert!(matches!(world.resolve_round(None), RoundOutcome::GameOver));
    }

    #[test]
    fn lost_ball_is_reported_once_across_consecutive_ticks() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        world.entities.balls.push(Ball {
            y: crate::WORLD_H + 20.,
            ..Ball::new()
        });
        for expected in [1, 0] {
            let outcome = world.tick(PlayerInput::default(), 1., &settings);
            assert!(matches!(outcome, RoundOutcome::Playing));
            assert_eq!(
                world
                    .entities
                    .events
                    .iter()
                    .filter(|event| matches!(event, GameEvent::BallLost))
                    .count(),
                expected
            );
        }
    }

    #[test]
    fn both_minigame_results_give_one_second_to_react_at_every_speed() {
        for result in [ChallengeOutcome::Won, ChallengeOutcome::Lost] {
            for speed in [GameSpeed::Slow, GameSpeed::Normal, GameSpeed::Fast] {
                let mut world = World::new(0, Grid::Standard, &GameSettings::default());
                assert!(matches!(
                    world.resolve_minigame(Minigame::pirates(), result),
                    RoundOutcome::Playing
                ));
                for _ in 0..60 {
                    assert_eq!(world.timers.ticks_due(1. / 60., speed), 0);
                }
                assert_eq!(world.timers.ticks_due(1. / 60., speed), 1);
            }
        }
    }

    #[test]
    fn sauna_follows_slowdown_pauses_and_stays_with_its_round() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Portrait, &settings);
        world.active.sauna.activate();
        world.entities.balls[0].slow_remaining = STEP;
        world
            .active
            .sauna
            .drops
            .push(macroquad::math::vec2(50., 50.));
        world.tick(PlayerInput::default(), 1., &settings);
        let remaining = world.active.sauna.remaining;
        let drop = world.active.sauna.drops[0];
        assert!((15. - remaining - world.timers.now).abs() < 1e-8);
        assert!(remaining > 15. - STEP as f64);
        assert!((drop.y - 50. - 165. * world.timers.now as f32).abs() < 0.001);
        let RoundOutcome::Minigame(session) =
            world.resolve_minigame(Minigame::pirates(), ChallengeOutcome::Running)
        else {
            panic!()
        };
        world.resolve_minigame(session, ChallengeOutcome::Won);
        assert_eq!(world.timers.ticks_due(0.1, GameSpeed::Normal), 0);
        assert_eq!(world.active.sauna.remaining, remaining);
        assert_eq!(world.active.sauna.drops, [drop]);
        for block in world.entities.blocks.iter_mut().flatten() {
            block.hits_left = 0;
        }
        assert!(matches!(
            world.resolve_round(None),
            RoundOutcome::LevelCleared
        ));
        let next = World::new(1, Grid::Portrait, &settings);
        assert!(!next.active.sauna.active() && next.active.sauna.drops.is_empty());
    }

    #[test]
    fn resume_only_counts_the_live_part_of_a_frame() {
        let mut timers = GameTimers::new();
        timers.resume_delay = 0.075;
        assert_eq!(timers.ticks_due(0.1, GameSpeed::Normal), 2);
    }

    #[test]
    fn kraken_forges_in_order_after_hero_selection_and_misses_do_not_refund() {
        use crate::entities::PowerUp;
        let settings = GameSettings {
            enabled_items: vec![PowerUp::EspressoMartini],
            ..Default::default()
        };
        let mut world = World::new(0, Grid::Standard, &settings);
        world.entities.heroes.gold = 1;
        world.entities.heroes.forge.charges = 2;
        for (i, kind) in [
            PowerUp::Door,
            PowerUp::Forge,
            PowerUp::ExtraBall,
            PowerUp::Pool,
        ]
        .into_iter()
        .enumerate()
        {
            let brick = &mut world.entities.blocks[0][i];
            brick.hits_left = 2;
            brick.power_up = Some(kind);
        }
        world.apply_reward(Reward::Kraken { row: 0, columns: 4 });
        let e = &mut world.entities;
        assert_eq!(e.heroes.forge.charges, 0);
        assert_eq!(
            e.falling_power_ups[0].pickup.kind(),
            PowerUp::EspressoMartini
        );
        assert_eq!(
            e.falling_power_ups
                .iter()
                .map(|p| p.pickup.is_forged())
                .collect::<Vec<_>>(),
            [true, false, true, false]
        );
        let hitbox = e.player.active_hitbox(false);
        for drop in &mut e.falling_power_ups {
            drop.x = hitbox.x;
            drop.y = if drop.pickup.kind() == PowerUp::ExtraBall {
                crate::WORLD_H + 1.
            } else {
                hitbox.y
            };
        }
        let balls = e.balls.len();
        world.active.collect(e, &settings, 0.);
        assert_eq!(e.extra_lives, 2);
        assert_eq!(e.balls.len(), balls);
        assert_eq!(e.heroes.forge.charges, 5);
        assert!(e.falling_power_ups.is_empty());
    }

    #[test]
    fn kraken_break_precedes_completion_and_final_celebration() {
        use crate::minigames::pirates::{Challenge, Input};
        let settings = GameSettings::default();
        let mut world = World::new(LEVEL_COUNT - 1, Grid::Standard, &settings);
        for block in world.entities.blocks.iter_mut().flatten() {
            block.hits_left = 0;
        }
        world.entities.blocks[1][2].hits_left = 3;
        let mut challenge = Challenge::new(0);
        challenge.advance(&mut world, Input::Confirm, 0.);
        challenge.advance(&mut world, Input::None, 1.5);
        assert_eq!(
            challenge.advance(&mut world, Input::None, 1.5),
            ChallengeOutcome::Won
        );
        assert!(matches!(
            world.resolve_minigame(Minigame::Pirates(challenge), ChallengeOutcome::Won),
            RoundOutcome::GameWon
        ));
        assert!(matches!(
            world.entities.events.as_slice(),
            [
                GameEvent::BrickDestroyed {
                    hits_before: 3,
                    piercing: true,
                    ..
                },
                GameEvent::MinigameWon,
                GameEvent::LevelCleared
            ]
        ));
        assert_eq!(world.timers.now, 0.);
        assert_eq!(world.timers.resume_delay, 0.);
    }

    #[test]
    fn keyboard_moves_a_held_ball_and_release_launches_it() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        let hitbox = world.entities.player.hitbox();
        let ball = &mut world.entities.balls[0];
        let x = hitbox.x + hitbox.width / 2.;
        ball.x = x;
        ball.hold_on_paddle(hitbox);
        let right = PlayerInput {
            right: true,
            ..Default::default()
        };
        assert!(matches!(
            world.tick(right, 1., &settings),
            RoundOutcome::Playing
        ));
        assert_eq!(world.entities.balls[0].x, x + KEYBOARD_PADDLE_STEP);
        let left = PlayerInput {
            left: true,
            ..Default::default()
        };
        world.tick(left, 1., &settings);
        assert_eq!(world.entities.balls[0].x, x);
        let release = PlayerInput {
            release_ball: true,
            ..Default::default()
        };
        world.tick(release, 1., &settings);
        let ball = &world.entities.balls[0];
        assert!(!ball.is_held() && ball.velocity_y < 0.);
    }

    #[test]
    fn pointer_target_and_mobile_dimensions_follow_the_viewport() {
        let settings = GameSettings::default();
        for grid in [Grid::Portrait, Grid::Landscape] {
            let mut world = World::new(0, grid, &settings);
            for aspect in [0.9, 1.5] {
                let input = PlayerInput {
                    target_x: Some(200.),
                    ..Default::default()
                };
                world.tick(input, aspect, &settings);
                let paddle = &world.entities.player;
                assert_eq!(paddle.x + paddle.width / 2., 200.);
                assert_eq!(paddle.height, 35. * aspect);
                assert_eq!(paddle.y + paddle.height, crate::WORLD_H);
            }
        }
    }

    #[test]
    fn only_the_level_after_a_clear_inherits_rewards() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        let width = world.entities.player.width;
        world.entities.extra_lives = 2;
        world.entities.heroes.forge.charges = 3;
        world.entities.heroes.aldi.owned[crate::aldi::SWEATER] = true;
        world.entities.player.add_sweater();

        let start = |level, cleared| World::start_level(level, Grid::Standard, &settings, cleared);
        for fresh in [
            start(0, Some(&world)),
            start(2, Some(&world)),
            start(1, None),
        ] {
            assert_eq!(fresh.entities.extra_lives, 0);
            assert_eq!(fresh.entities.heroes.forge.charges, 0);
            assert_eq!(fresh.entities.heroes.aldi.owned, [false; 3]);
            assert_eq!(fresh.entities.player.width, width);
        }

        let mut next = start(1, Some(&world));
        assert_eq!(next.entities.extra_lives, 2);
        assert_eq!(next.entities.heroes.forge.charges, 3);
        assert_eq!(
            next.entities.heroes.aldi.owned,
            world.entities.heroes.aldi.owned
        );
        assert_eq!(next.entities.player.width, width * 1.25);

        next.entities.heroes.aldi.owned = [true; 3];
        let after = start(2, Some(&next));
        assert_eq!(after.entities.heroes.aldi.owned, [false; 3]);
        assert_eq!(after.entities.player.width, width);
    }

    #[test]
    fn summon_stops_remaining_ticks_in_the_frame() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        world.entities.heroes.aldi.owned = [true, true, false];
        let player = &world.entities.player;
        world.entities.falling_power_ups.push(FallingPowerUp {
            age: 0.,
            piece: Some(2),
            x: player.x,
            y: player.y,
            width: 10.,
            height: 10.,
            velocity_y: 1.,
            pickup: crate::power_ups::forge::Pickup::normal(PowerUp::CussengAldi),
        });
        let PlayFrame::Live(ticks) = world.begin_frame(0.1, settings.speed, false) else {
            panic!("expected a live frame");
        };
        assert!(ticks > 1);
        let mut executed = 0;
        crate::game::run_live_ticks(ticks, || {
            executed += 1;
            let outcome = world.tick(PlayerInput::default(), 1., &settings);
            world.frozen() || !matches!(outcome, RoundOutcome::Playing)
        });
        assert!(world.frozen());
        assert_eq!(executed, 1);
        assert_eq!(world.entities.heroes.aldi.summon_time(), Some(0.));
    }

    #[test]
    fn aldi_collected_together_freezes_world_and_stacks_with_expansion() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        let e = &mut world.entities;
        let width = e.player.width;
        for piece in [Some(1), None, Some(0), Some(2)] {
            e.falling_power_ups.push(FallingPowerUp {
                age: 0.,
                piece,
                x: e.player.x,
                y: e.player.y,
                width: 10.,
                height: 10.,
                velocity_y: 1.,
                pickup: crate::power_ups::forge::Pickup::normal(if piece.is_some() {
                    PowerUp::CussengAldi
                } else {
                    PowerUp::PaddleExpand
                }),
            });
        }
        world.tick(PlayerInput::default(), 1., &settings);
        assert!(world.frozen());
        assert_eq!(world.entities.heroes.aldi.summon_time(), Some(0.));
        let now = world.timers.now;
        world.tick(PlayerInput::default(), 1., &settings);
        assert_eq!(world.timers.now, now);
        let speed = settings.speed;
        let half = crate::aldi::DURATION / 2.;
        assert_eq!(world.begin_frame(half, speed, true), PlayFrame::Frozen);
        assert_eq!(world.entities.heroes.aldi.summon_time(), Some(half));
        assert_eq!(world.begin_frame(half, speed, false), PlayFrame::Frozen);
        assert!(!world.frozen());
        assert_eq!(world.timers.now, now);
        assert_eq!(world.begin_frame(0., speed, true), PlayFrame::Pause);
        assert_eq!(world.begin_frame(0., speed, false), PlayFrame::Live(0));
        world.tick(PlayerInput::default(), 1., &settings);
        assert_eq!(world.entities.player.width, width * 2.5);
        let x = world.entities.player.x;
        world.apply_input(PlayerInput {
            right: true,
            ..Default::default()
        });
        assert!((world.entities.player.x - x - KEYBOARD_PADDLE_STEP * 1.25).abs() < 0.001);
    }

    #[test]
    fn a_challenge_pickup_cannot_override_a_finished_round() {
        let settings = GameSettings::default();
        for finished in [false, true] {
            let mut world = World::new(0, Grid::Standard, &settings);
            let e = &mut world.entities;
            if finished {
                for block in e.blocks.iter_mut().flatten() {
                    block.hits_left = 0;
                }
            }
            e.falling_power_ups.push(FallingPowerUp {
                age: 0.,
                piece: None,
                x: e.player.x,
                y: e.player.y,
                width: 10.,
                height: 10.,
                velocity_y: 1.,
                pickup: crate::power_ups::forge::Pickup::normal(PowerUp::VerraeterAnBord),
            });
            let outcome = world.tick(PlayerInput::default(), 1., &settings);
            assert!(world.entities.falling_power_ups.is_empty());
            assert!(matches!(
                (finished, outcome),
                (true, RoundOutcome::LevelCleared)
                    | (false, RoundOutcome::Minigame(Minigame::Pirates(_)))
            ));
        }
    }

    #[test]
    fn partybox_stretches_bonuses_only_while_free_balls_are_slow() {
        let mut timers = GameTimers::new();
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut active = ActiveEffects {
            rainbow_mode_end_time: 0.008,
            beamer_remaining: 0.008,
            partybox: Some(Default::default()),
            ..Default::default()
        };
        entities.balls[0].slow_remaining = STEP;
        entities.balls.push(Ball::new());
        let settings = GameSettings::default();
        let dt = timers.advance(&entities.balls);
        active.before_movement(&mut entities, &settings, timers.now, dt);
        update_ball_position(&mut entities.balls, STEP);
        active.after_movement(&mut entities.balls, STEP, dt);
        assert!(active.rainbow_mode_end_time > 0. && active.beamer_remaining > 0.);
        assert_eq!(active.partybox.as_ref().unwrap().elapsed, STEP);
        let dt = timers.advance(&entities.balls);
        assert_eq!(dt, STEP);
        active.before_movement(&mut entities, &settings, timers.now, dt);
        assert_eq!(active.rainbow_mode_end_time, 0.);
        assert_eq!(active.beamer_remaining, 0.);
    }

    #[test]
    fn ball_travels_the_same_distance_per_second_at_different_refresh_rates() {
        for fps in [30, 60, 90, 120, 144, 240] {
            let mut timers = GameTimers::new();
            let mut balls = [Ball {
                x: 0.,
                y: 0.,
                velocity_x: 0.75,
                velocity_y: 0.75,
                ..Ball::new()
            }];
            for _ in 0..fps {
                for _ in 0..timers.ticks_due(1. / fps as f32, GameSpeed::Normal) {
                    update_ball_position(&mut balls, STEP);
                }
            }
            assert_eq!((balls[0].x, balls[0].y), (67.5, 67.5), "{fps} FPS");
        }
    }

    #[test]
    fn speed_scales_live_ticks_independently_of_refresh_rate() {
        for (speed, expected) in [
            (GameSpeed::Slow, 72),
            (GameSpeed::Normal, 90),
            (GameSpeed::Fast, 108),
        ] {
            for fps in [30, 60, 90, 120, 144, 240] {
                let mut timers = GameTimers::new();
                let ticks: u32 = (0..fps)
                    .map(|_| timers.ticks_due(1. / fps as f32, speed))
                    .sum();
                assert_eq!(ticks, expected, "{speed:?} at {fps} FPS");
            }
        }
    }

    #[test]
    fn clock_keeps_partial_ticks_without_replaying_long_stalls() {
        let mut timers = GameTimers::new();
        assert_eq!(timers.ticks_due(STEP / 2., GameSpeed::Normal), 0);
        assert_eq!(timers.ticks_due(30., GameSpeed::Normal), 9);
        assert_eq!(timers.ticks_due(STEP / 2., GameSpeed::Normal), 1);
        assert_eq!(timers.ticks_due(0., GameSpeed::Normal), 0);
    }

    #[test]
    fn portrait_round_uses_full_width_for_hits_and_drops() {
        let mut e = GameEntities::for_level(0, 0, &[], Grid::Portrait);
        let rect = e.grid.block_rect(7, 3);
        assert_eq!(rect.x + rect.width, crate::WORLD_W);
        // Open a path from below and cross the bottom face in one tick.
        e.blocks[4][7].hits_left = 0;
        let ball = &mut e.balls[0];
        ball.x = rect.x + rect.width / 2.;
        ball.prev_x = ball.x;
        ball.prev_y = rect.y + rect.height + ball.radius;
        ball.y = ball.prev_y - 1.;
        ball.velocity_x = 0.;
        ball.velocity_y = -1.;
        e.blocks[3][7].power_up = Some(PowerUp::PartyBox);
        handle_block_collision(&mut e, false);
        assert_eq!(e.blocks[3][7].hits_left, 0);
        assert_eq!(e.blocks[3][6].hits_left, 1);
        assert_eq!(e.falling_power_ups.len(), 1);
        assert!(e.falling_power_ups[0].x > rect.x);
        assert_eq!(e.player.width, 105.);
        assert_eq!(e.player.y + e.player.height, crate::WORLD_H);
    }

    #[test]
    fn immediate_heroes_finish_short_boards() {
        use crate::power_ups::heroes::Hero;
        for hero in [Hero::Nathan, Hero::Mary] {
            for level in [0, LEVEL_COUNT - 1] {
                let mut e = GameEntities::new(level, 0, &[]);
                for b in e.blocks.iter_mut().flatten() {
                    b.hits_left = 0;
                }
                e.blocks[1][2].hits_left = 3;
                hero.apply(&mut e, 0.);
                if hero == Hero::Nathan {
                    e.wish(12);
                }
                assert_eq!(e.heroes.wishes, 0);
                assert!(matches!(
                    (level, e.round_state()),
                    (0, RoundOutcome::LevelCleared) | (_, RoundOutcome::GameWon)
                ));
            }
        }
    }

    #[test]
    fn kraken_can_finish_a_level_or_win_the_game() {
        use crate::minigames::pirates::{Challenge, Input};
        for level in 0..LEVEL_COUNT {
            let mut world = World::new(level, Grid::Standard, &GameSettings::default());
            for block in world.entities.blocks.iter_mut().flatten() {
                block.hits_left = 0;
            }
            world.entities.blocks[2][4].hits_left = 3;
            let mut challenge = Challenge::new(0);
            challenge.advance(&mut world, Input::Confirm, 0.);
            challenge.advance(&mut world, Input::None, 1.5);
            assert_eq!(
                challenge.advance(&mut world, Input::None, 1.5),
                ChallengeOutcome::Won
            );
            if level + 1 == LEVEL_COUNT {
                assert!(matches!(
                    world.entities.round_state(),
                    RoundOutcome::GameWon
                ));
            } else {
                assert!(matches!(
                    world.entities.round_state(),
                    RoundOutcome::LevelCleared
                ));
            }
        }
    }

    #[test]
    fn backpack_reward_can_clear_a_round() {
        let mut world = World::new(0, Grid::Standard, &GameSettings::default());
        for block in world.entities.blocks.iter_mut().flatten() {
            block.hits_left = 0;
        }
        world.entities.blocks[0][0].hits_left = 3;
        world.timers.now = 4.;
        world.apply_reward(Reward::Backpack);
        assert_eq!(world.entities.blocks[0][0].hits_left, 0);
        assert_eq!(world.active.door_boost_end_time, 19.);
        let session = Minigame::Door(crate::minigames::door::Challenge::new());
        assert!(matches!(
            world.resolve_minigame(session, ChallengeOutcome::Won),
            RoundOutcome::LevelCleared
        ));
    }

    #[test]
    fn backpack_smashes_three_bricks_and_refreshes_until_expiry() {
        let settings = GameSettings::default();
        let mut world = World::new(0, Grid::Standard, &settings);
        let count = |w: &World| crate::power_ups::heroes::targets(&w.entities).count();
        let initial = count(&world);
        world.apply_reward(Reward::Backpack);
        assert_eq!(count(&world), initial - 3);
        world.timers.now = 9.;
        world.apply_reward(Reward::Backpack);
        world.timers.now = 23.99;
        world.handle_collision(STEP, &settings);
        assert!(world.entities.door_boost);
        world.timers.now = 24.;
        world.handle_collision(STEP, &settings);
        assert!(!world.entities.door_boost);
    }

    #[test]
    fn only_the_last_board_ends_the_game() {
        for level in 0..LEVEL_COUNT {
            let mut entities = GameEntities::new(level, 0, &[]);
            for block in entities.blocks.iter_mut().flatten() {
                block.hits_left = 0;
            }
            entities.blocks[0][0].hits_left = 1;
            assert!(matches!(entities.round_state(), RoundOutcome::Playing));
            entities.blocks[0][0].hits_left = 0;
            if level + 1 == LEVEL_COUNT {
                assert!(matches!(entities.round_state(), RoundOutcome::GameWon));
            } else {
                assert!(matches!(entities.round_state(), RoundOutcome::LevelCleared));
            }
        }
    }

    #[test]
    fn losing_the_last_ball_ends_the_round() {
        let mut entities = GameEntities::new(1, 0, &[]);
        entities.balls.clear();
        assert!(matches!(entities.round_state(), RoundOutcome::GameOver));
    }

    #[test]
    fn lava_breaks_the_last_brick_one_hit_at_a_time_and_drops_its_item() {
        for level in [0, LEVEL_COUNT - 1] {
            let mut entities = GameEntities::new(level, 0, &[]);
            for block in entities.blocks.iter_mut().flatten() {
                block.hits_left = 0;
            }
            entities.blocks[9][5] = Block {
                carried: None,
                hits_left: 2,
                power_up: Some(PowerUp::LavaLamp),
            };
            entities.balls[0].ball_effect = crate::entities::BallEffect::Fire {
                expires_at: 20.,
                animation: crate::entities::Animation::new(4, 0.1),
            };
            entities
                .lava_lamp
                .collect(entities.player.active_hitbox(false));
            update_lava_lamp(&mut entities, 2.5, false);
            assert_eq!(entities.blocks[9][5].hits_left, 1);
            assert!(entities.falling_power_ups.is_empty());
            update_lava_lamp(&mut entities, 1., false);
            assert_eq!(entities.falling_power_ups.len(), 1);
            assert!(entities.falling_power_ups[0].pickup.kind() == PowerUp::LavaLamp);
            assert!(matches!(
                (level, entities.round_state()),
                (0, RoundOutcome::LevelCleared) | (_, RoundOutcome::GameWon)
            ));
        }
    }
}
