use macroquad::prelude::*;

use crate::{
    WORLD_H,
    entities::{
        BEER_FOUNTAIN_DURATION_SECONDS, Ball, FallingPowerUp, GRILL_DURATION_SECONDS, PaddleEffect,
        PowerUp, Rect as EntityRect,
    },
    events::GameEvent,
    minigames::Minigame,
    settings::GameSettings,
    world::GameEntities,
};

use super::{BallModifier, fire_ball, partybox::PartyBox, pool::Pool, toast::Toast};

#[derive(Clone, Default)]
pub struct ActiveEffects {
    pub rainbow_mode_end_time: f64,
    pub door_boost_end_time: f64,
    pub beer_fountain_end_time: f64,
    pub grill_end_time: f64,
    pub kenner: Option<crate::power_ups::kenner::Kenner>,
    pub toast: Option<Toast>,
    pub pool: Option<Pool>,
    pub table: Option<super::table::Table>,
    pub beamer_remaining: f32,
    pub blackout: Option<crate::minigames::light_switch::Blackout>,
    pub spider_pig: Option<super::spider_pig::SpiderPig>,
    pub forklifts: Vec<super::forklift::Delivery>,
    pub sauna: super::sauna::Sauna,
    pub partybox: Option<PartyBox>,
}

impl ActiveEffects {
    pub fn before_input(&mut self, dt: f32) {
        if let Some(effect) = &mut self.kenner
            && effect.advance(dt)
        {
            self.kenner = None;
        }
    }

    pub fn after_movement(&mut self, balls: &mut [Ball], step: f32, dt: f32) {
        // Waves use real gameplay time. The other bonuses follow the level clock.
        advance_modifier(&mut self.partybox, step, balls);
        advance_modifier(&mut self.toast, dt, balls);
        advance_modifier(&mut self.pool, dt, balls);
    }

    pub fn collect(
        &mut self,
        entities: &mut GameEntities,
        settings: &GameSettings,
        now: f64,
    ) -> Option<Minigame> {
        let paddle_hitbox = entities
            .player
            .active_hitbox(self.beer_fountain_end_time > 0.0);

        let first_pickup = entities.events.len();
        let mut pieces = std::collections::VecDeque::new();

        entities.falling_power_ups.retain(|power_up| {
            if power_up_collides_with_paddle(power_up, paddle_hitbox) {
                if let Some(piece) = power_up.piece {
                    pieces.push_back(piece);
                }
                entities.events.push(GameEvent::PowerUpCollected {
                    power_up: power_up.power_up,
                    position: vec2(power_up.x + power_up.width / 2., paddle_hitbox.y),
                });
                false
            } else {
                power_up.y <= WORLD_H
            }
        });

        let mut session = None;
        // Snapshot the range so activation can append events without replaying them.
        for index in first_pickup..entities.events.len() {
            let GameEvent::PowerUpCollected { power_up, .. } = entities.events[index] else {
                continue;
            };
            // Apply ordinary pickups even when several boxes land in the same frame.
            if power_up == PowerUp::CussengAldi
                && let Some(piece) = pieces.pop_front()
            {
                entities.heroes.aldi.collect(piece);
                if piece == crate::aldi::SWEATER {
                    entities.player.add_sweater();
                }
            }
            let request = self.activate(entities, settings, now, power_up);
            session = session.or(request);
        }
        session
    }

    fn activate(
        &mut self,
        entities: &mut GameEntities,
        settings: &GameSettings,
        now: f64,
        power_up: PowerUp,
    ) -> Option<Minigame> {
        match power_up {
            PowerUp::LightSwitch => {
                return Some(Minigame::LightSwitch(
                    crate::minigames::light_switch::Challenge::new(),
                ));
            }
            PowerUp::Door => return Some(Minigame::Door(crate::minigames::door::Challenge::new())),
            PowerUp::Seppong => {
                return Some(Minigame::Seppong(
                    crate::minigames::seppong::Challenge::new(),
                ));
            }
            PowerUp::VerraeterAnBord => return Some(Minigame::pirates()),
            PowerUp::CussengAldi => {} // Piece resolved by collect.
            PowerUp::ExtraBall => entities.balls.push(Ball::new()),
            PowerUp::EspressoMartini => {
                entities.extra_lives = entities.extra_lives.saturating_add(1);
            }
            PowerUp::PaddleExpand => {
                entities.player.paddle_effects.push(PaddleEffect::Expanded {
                    expires_at: now + 30.0,
                });
            }
            PowerUp::RainbowMode => {
                self.rainbow_mode_end_time = now + 30.0;
            }
            PowerUp::FireBall => fire_ball::ignite(&mut entities.balls, now + 5.),
            PowerUp::ElDorado => {
                return Some(Minigame::Expedition(
                    crate::minigames::expedition::Challenge::new(),
                ));
            }
            PowerUp::BeerFountain => {
                self.beer_fountain_end_time = now + BEER_FOUNTAIN_DURATION_SECONDS;
            }
            PowerUp::StickyPaddle => {
                entities.player.paddle_effects.push(PaddleEffect::Sticky {
                    expires_at: now + 30.0,
                });
            }
            PowerUp::LavaLamp => entities.lava_lamp.collect(
                entities
                    .player
                    .active_hitbox(self.beer_fountain_end_time > 0.),
            ),
            PowerUp::Kenner => self.kenner = Some(Default::default()),
            PowerUp::Beamer => self.beamer_remaining = 12.,
            PowerUp::PinkDonut => self.spider_pig = Some(Default::default()),
            PowerUp::Forklift => {
                if let Some(trip) = super::forklift::start(
                    entities,
                    self.beamer_remaining > 0.,
                    now,
                    &self.forklifts,
                ) {
                    self.forklifts.push(trip);
                }
            }
            PowerUp::Sauna => self.sauna.activate(),
            PowerUp::Fliesentisch => self.table = super::table::Table::new(&settings.enabled_items),
            PowerUp::Pool => activate_modifier(&mut self.pool),
            PowerUp::PartyBox => activate_modifier(&mut self.partybox),
            PowerUp::Cowbell => activate_modifier(&mut self.toast),
            PowerUp::Grill => {
                self.grill_end_time = now + GRILL_DURATION_SECONDS;
                entities.recalculate_power_ups(10, &settings.enabled_items);
            }
        }
        None
    }

    pub fn before_movement(
        &mut self,
        entities: &mut GameEntities,
        settings: &GameSettings,
        now: f64,
        dt: f32,
    ) {
        if let Some(table) = &mut self.table
            && table.advance(entities, dt)
        {
            self.table = None;
        }
        if let Some(pig) = &mut self.spider_pig
            && pig.advance(entities, dt)
        {
            self.spider_pig = None;
        }
        self.beamer_remaining = (self.beamer_remaining - dt).max(0.);
        self.forklifts
            .retain(|delivery| delivery.advance(now, entities));
        if self.blackout.is_some_and(|b| b.expired(now)) {
            self.blackout = None;
        }
        entities.player.update_paddle_effects(now);
        if now > self.rainbow_mode_end_time {
            self.rainbow_mode_end_time = 0.0;
        }

        if now > self.beer_fountain_end_time {
            self.beer_fountain_end_time = 0.0;
        }

        if self.grill_end_time > 0.0 && now > self.grill_end_time {
            self.grill_end_time = 0.0;
            entities.recalculate_power_ups(
                settings.item_frequency.drop_chance(),
                &settings.enabled_items,
            );
        }

        fire_ball::advance(&mut entities.balls, now, dt);
    }
}

fn activate_modifier<T: BallModifier>(slot: &mut Option<T>) {
    match slot {
        Some(effect) => effect.refresh(),
        None => *slot = Some(T::default()),
    }
}

fn advance_modifier<T: BallModifier>(slot: &mut Option<T>, dt: f32, balls: &mut [Ball]) {
    if let Some(effect) = slot {
        effect.advance(dt, balls);
        if effect.finished() {
            *slot = None;
        }
    }
}

fn power_up_collides_with_paddle(power_up: &FallingPowerUp, paddle_hitbox: EntityRect) -> bool {
    power_up.y + power_up.height >= paddle_hitbox.y
        && power_up.y <= paddle_hitbox.y + paddle_hitbox.height
        && power_up.x + power_up.width >= paddle_hitbox.x
        && power_up.x <= paddle_hitbox.x + paddle_hitbox.width
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::BallEffect;

    #[test]
    fn espresso_martinis_stack_extra_lives() {
        let settings = GameSettings::default();
        let mut entities = GameEntities::new(0, 0, &settings.enabled_items);
        let mut effects = ActiveEffects::default();
        effects.activate(&mut entities, &settings, 0., PowerUp::EspressoMartini);
        effects.activate(&mut entities, &settings, 0., PowerUp::EspressoMartini);
        assert_eq!(entities.extra_lives, 2);
    }

    #[test]
    fn simultaneous_boxes_allow_other_items_to_apply_in_order() {
        use PowerUp::{ElDorado, Seppong, VerraeterAnBord};
        for [first, second, last] in [
            [ElDorado, Seppong, VerraeterAnBord],
            [VerraeterAnBord, Seppong, ElDorado],
            [Seppong, ElDorado, VerraeterAnBord],
        ] {
            let mut entities = GameEntities::new(0, 0, &[]);
            let mut active = ActiveEffects::default();
            let hitbox = entities.player.hitbox();
            let pickups = [
                first,
                PowerUp::PinkDonut,
                PowerUp::Forklift,
                PowerUp::Sauna,
                PowerUp::ExtraBall,
                PowerUp::FireBall,
                second,
                last,
            ];
            for power_up in pickups {
                let (width, height) = power_up.info().size;
                entities.falling_power_ups.push(FallingPowerUp {
                    piece: None,
                    x: hitbox.x,
                    y: hitbox.y,
                    width,
                    height,
                    power_up,
                    velocity_y: 1.,
                });
            }
            let settings = GameSettings::default();
            assert!(matches!(
                (first, active.collect(&mut entities, &settings, 2.)),
                (VerraeterAnBord, Some(Minigame::Pirates(_)))
                    | (ElDorado, Some(Minigame::Expedition(_)))
                    | (Seppong, Some(Minigame::Seppong(_)))
            ));
            let collected: Vec<_> = entities
                .events
                .iter()
                .filter_map(|event| match event {
                    GameEvent::PowerUpCollected { power_up, .. } => Some(*power_up),
                    _ => None,
                })
                .collect();
            assert_eq!(collected, pickups);
            assert!(active.spider_pig.is_some());
            assert_eq!(active.forklifts.len(), 1);
            assert_eq!(entities.balls.len(), 2);
            assert!(active.sauna.active());
            assert!(
                entities
                    .balls
                    .iter()
                    .all(|b| matches!(b.ball_effect, BallEffect::Fire { expires_at: 7., .. }))
            );
            assert!(active.collect(&mut entities, &settings, 2.).is_none());
            active.before_movement(&mut entities, &settings, 7.1, 0.1);
            assert!(
                entities
                    .balls
                    .iter()
                    .all(|b| matches!(b.ball_effect, BallEffect::Normal))
            );
        }
    }

    #[test]
    fn kenner_skips_an_unreachable_drop_and_catches_the_next_one() {
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut active = ActiveEffects {
            kenner: Some(Default::default()),
            ..Default::default()
        };
        let settings = GameSettings::default();
        let paddle = entities.player.hitbox();
        entities.balls[0].x = 30.;
        entities.balls[0].velocity_y = 1.;
        entities.balls[0].velocity_x = 0.;
        let item = FallingPowerUp {
            piece: None,
            x: 420.,
            y: paddle.y - 60.,
            width: 20.,
            height: 20.,
            velocity_y: 1.,
            power_up: PowerUp::ExtraBall,
        };
        entities.falling_power_ups.extend([
            FallingPowerUp {
                piece: None,
                x: 0.,
                y: paddle.y + paddle.height - 1.,
                ..item
            },
            item,
        ]);
        for _ in 0..40 {
            crate::power_ups::kenner::steer(
                &mut entities.player,
                &entities.balls,
                &entities.falling_power_ups,
                false,
            );
            for drop in &mut entities.falling_power_ups {
                drop.y += drop.velocity_y;
            }
            active.collect(&mut entities, &settings, 0.);
        }
        assert_eq!(entities.balls.len(), 2);
        assert!(entities.player.x > paddle.x);
    }

    #[test]
    fn modifiers_refresh_independently_and_expire_on_their_own_clocks() {
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut active = ActiveEffects::default();
        let settings = GameSettings::default();
        let items = [PowerUp::Pool, PowerUp::Cowbell, PowerUp::PartyBox];
        for item in items {
            active.activate(&mut entities, &settings, 0., item);
        }
        active.after_movement(&mut [], 8., 7.);
        assert!(active.toast.is_none());
        assert_eq!(active.partybox.as_ref().unwrap().elapsed, 8.);
        let surface = active.pool.as_ref().unwrap().surface();
        for item in items {
            active.activate(&mut entities, &settings, 7., item);
        }
        assert_eq!(active.pool.as_ref().unwrap().surface(), surface);
        assert_eq!(active.partybox.as_ref().unwrap().elapsed, 0.);
        active.after_movement(&mut [], 10., 5.);
        assert!(active.partybox.is_none());
        assert!(active.pool.is_some() && active.toast.is_some());
        active.after_movement(&mut [], 3., 3.);
        assert!(active.pool.is_none() && active.toast.is_none());
    }

    #[test]
    fn beamer_refreshes_and_expires() {
        let mut entities = GameEntities::new(0, 0, &[]);
        let mut active = ActiveEffects::default();
        let settings = GameSettings::default();
        for now in [0., 5.] {
            active.activate(&mut entities, &settings, now, PowerUp::Beamer);
            active.before_movement(&mut entities, &settings, now + 5., 5.);
            assert_eq!(active.beamer_remaining, 7.);
        }
        active.before_movement(&mut entities, &settings, 18., 8.);
        assert_eq!(active.beamer_remaining, 0.);
    }
}
