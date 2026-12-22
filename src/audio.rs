//! Game events trigger short sounds. The current screen selects a single soundtrack.
use crate::{
    events::GameEvent,
    minigames::{
        Minigame,
        seppong::{Phase, SCRATCH_TIME},
    },
    power_ups::PowerUp,
    settings::GameSettings,
    state::GameState,
};
use macroquad::{
    audio::{PlaySoundParams, Sound, load_sound, play_sound, set_sound_volume, stop_sound},
    experimental::coroutines::{Coroutine, start_coroutine},
    time::get_time,
};

macro_rules! clips {
    ($($name:ident => $file:literal),+ $(,)?) => {
        #[derive(Copy,Clone,Debug,PartialEq,Eq)]
        enum Clip { $($name),+ }
        const PATHS:&[&str]=&[$(concat!("assets/audio/",$file,".ogg")),+];
    }
}
clips! {
    Menu=>"cap-hop", Sunny=>"sunny-side-up", Boogie=>"bottle-boogie",
    Parade=>"pixel-parade", Dark=>"after-dark",
    Two=>"overdrive-2", Three=>"overdrive-3", Four=>"overdrive-4",
    Victory=>"caps-off", Defeat=>"last-drop",
    ZoomThree=>"zoom-2-3", ZoomFour=>"zoom-3-4", Scratch=>"record-scratch",
    Paddle=>"paddle-clink", Brick=>"stone-split", Wall=>"wall-blip",
    Pickup=>"pickup-spark", Lost=>"cap-whistle", Fountain=>"fountain-fizz",
    Bell=>"cowbell", Left=>"partybox-left", Right=>"partybox-right",
    Shot=>"web-shot", Stick=>"web-stick",
    Breaker=>"breaker",
    Punch=>"door-punch", Swish=>"glove-swish",
}

fn soundtrack(state: GameState, level: usize) -> Option<Clip> {
    use Clip::*;
    Some(match state {
        GameState::Menu | GameState::Settings | GameState::ItemOverview => Menu,
        GameState::GameWon => Victory,
        GameState::GameOver => Defeat,
        GameState::Minigame(Minigame::Seppong(c)) => match c.phase {
            Phase::Zoom => match c.depth {
                3 => ZoomThree,
                4 => ZoomFour,
                _ => return None,
            },
            Phase::Play => match c.depth {
                2 => Two,
                3 => Three,
                _ => Four,
            },
            Phase::Finale if c.elapsed < SCRATCH_TIME => Four,
            Phase::Finale => Scratch,
            Phase::Reward => return None,
        },
        GameState::Playing
        | GameState::Pause(_)
        | GameState::LevelCleared
        | GameState::Minigame(_) => match level {
            0 | 1 => Sunny,
            2 | 3 => Boogie,
            4 => Parade,
            _ => Dark,
        },
    })
}

fn effect(event: GameEvent) -> Option<Clip> {
    use GameEvent::*;
    Some(match event {
        WallHit(_) => Clip::Wall,
        PaddleHit(_) => Clip::Paddle,
        BrickDestroyed { .. } => Clip::Brick,
        BallLost => Clip::Lost,
        PowerUpCollected { pickup, .. } => match pickup.kind() {
            PowerUp::BeerFountain => Clip::Fountain,
            PowerUp::PartyBox => Clip::Left,
            _ => Clip::Pickup,
        },
        BassWave(i) => {
            if i % 2 == 0 {
                Clip::Left
            } else {
                Clip::Right
            }
        }
        Breaker => Clip::Breaker,
        Forged | ToastClink => Clip::Bell,
        WebShot => Clip::Shot,
        WebAttached => Clip::Stick,
        DoorPunch { landed: true } => Clip::Punch,
        DoorPunch { landed: false } => Clip::Swish,
        _ => return None,
    })
}

struct Sample {
    loading: Option<Coroutine<Option<Sound>>>,
    sound: Option<Sound>,
    last_play: f64,
}

pub struct Audio {
    samples: Vec<Sample>,
    current: Option<Clip>,
    gain: f32,
    effects_volume: u8,
}

impl Audio {
    pub fn new(settings: &GameSettings) -> Self {
        #[cfg(target_arch = "wasm32")]
        let enabled = {
            unsafe extern "C" {
                fn seppong_audio_available() -> i32;
            }
            unsafe { seppong_audio_available() != 0 }
        };
        #[cfg(not(target_arch = "wasm32"))]
        let enabled = true;
        // In browsers decode the clips independently so a slow request can't block play.
        let samples = PATHS
            .iter()
            .chain(["assets/audio/cusseng-aldi.ogg"].iter())
            .map(|&path| Sample {
                loading: enabled.then(|| {
                    start_coroutine(async move {
                        match load_sound(path).await {
                            Ok(sound) => Some(sound),
                            Err(e) => {
                                macroquad::logging::warn!("Failed to load {path}: {e:?}");
                                None
                            }
                        }
                    })
                }),
                sound: None,
                last_play: f64::NEG_INFINITY,
            })
            .collect();
        Self {
            samples,
            current: None,
            gain: 0.,
            effects_volume: settings.effects_volume,
        }
    }

    fn trigger(&mut self, clip: Clip, volume: u8) {
        if volume == 0 {
            return;
        }
        let sample = &mut self.samples[clip as usize];
        let now = get_time();
        // Many bricks or balls can disappear together on one tick.
        if now - sample.last_play < 0.055 {
            return;
        }
        if let Some(sound) = &sample.sound {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: f32::from(volume) * 0.065,
                },
            );
            sample.last_play = now;
        }
    }

    pub fn on_event(&mut self, event: GameEvent, volume: u8) {
        if let Some(clip) = effect(event) {
            self.trigger(clip, volume);
        }
    }

    pub fn summon(&mut self, t: f32) {
        if t == 0.
            && let Some(sound) = &self.samples.last().unwrap().sound
        {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: f32::from(self.effects_volume) * 0.08,
                },
            );
        }
        if let Some(clip) = self.current
            && let Some(sound) = &self.samples[clip as usize].sound
        {
            self.gain *= (1. - t * 2.).max(0.1);
            set_sound_volume(sound, self.gain);
        }
    }

    pub fn update(&mut self, state: GameState, level: usize, settings: &GameSettings) {
        for sample in &mut self.samples {
            if let Some(loaded) = sample.loading.as_ref().and_then(Coroutine::retrieve) {
                sample.sound = loaded;
                sample.loading = None;
            }
        }
        if self.effects_volume != settings.effects_volume {
            self.effects_volume = settings.effects_volume;
            self.trigger(Clip::Paddle, self.effects_volume);
        }
        let next = soundtrack(state, level);
        if self.current != next
            && let Some(old) = self.current.take()
        {
            stop_sound(self.samples[old as usize].sound.as_ref().unwrap());
        }
        let Some(clip) = next else {
            return;
        };
        let Some(sound) = &self.samples[clip as usize].sound else {
            return;
        };
        let sting = matches!(clip, Clip::ZoomThree | Clip::ZoomFour | Clip::Scratch);
        let gain = if sting {
            f32::from(settings.effects_volume) * 0.08
        } else if matches!(state, GameState::Pause(_)) {
            0.
        } else {
            f32::from(settings.music_volume) * 0.045
        };
        if self.current.is_none() {
            let looped = !sting && !matches!(clip, Clip::Victory | Clip::Defeat);
            play_sound(
                sound,
                PlaySoundParams {
                    looped,
                    volume: gain,
                },
            );
            self.current = Some(clip);
        } else if self.gain != gain {
            set_sound_volume(sound, gain);
        }
        self.gain = gain;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        levels::Grid,
        minigames::seppong::Challenge,
        power_ups::{partybox::PartyBox, toast::Toast},
        world::World,
    };

    #[test]
    fn soundtrack_follows_level_and_result() {
        use Clip::*;
        assert_eq!(soundtrack(GameState::Settings, 5), Some(Menu));
        for (i, c) in [Sunny, Sunny, Boogie, Boogie, Parade, Dark]
            .into_iter()
            .enumerate()
        {
            assert_eq!(soundtrack(GameState::Playing, i), Some(c));
        }
        assert_eq!(soundtrack(GameState::GameWon, 5), Some(Victory));
        assert_eq!(soundtrack(GameState::GameOver, 5), Some(Defeat));
    }

    #[test]
    fn zooms_lead_into_faster_loops_and_scratch_stops_the_music() {
        use Clip::*;
        let track = |c| soundtrack(GameState::Minigame(Minigame::Seppong(c)), 0);
        let mut c = Challenge::new();
        for (depth, zoom, music) in [
            (2, None, Two),
            (3, Some(ZoomThree), Three),
            (4, Some(ZoomFour), Four),
        ] {
            c.depth = depth;
            c.phase = Phase::Zoom;
            assert_eq!(track(c), zoom);
            c.phase = Phase::Play;
            assert_eq!(track(c), Some(music));
        }
        c.phase = Phase::Finale;
        assert_eq!(track(c), Some(Four));
        c.elapsed = SCRATCH_TIME;
        assert_eq!(track(c), Some(Scratch));
        c.phase = Phase::Reward;
        assert_eq!(track(c), None);
    }

    #[test]
    fn timed_sounds_follow_their_own_clocks() {
        let mut world = World::new(0, Grid::Standard, &Default::default());
        let mut sounds = Vec::new();
        world.active.toast = Some(Toast::default());
        world.active.partybox = Some(PartyBox::default());
        let ball = &mut world.entities.balls[0];
        ball.velocity_x = 0.;
        ball.velocity_y = 0.;
        let settings = GameSettings::default();
        for _ in 0..11 * 90 {
            // Hold the slow factor constant even as new waves cross the ball.
            world.entities.balls[0].slow_remaining = 1.;
            world.tick(Default::default(), 1., &settings);
            sounds.extend(world.entities.events.iter().copied().filter_map(effect));
        }
        use Clip::*;
        // The pickup itself supplies the first left pulse. The remaining seven
        // alternate at full speed while toasts follow the slowed level clock.
        assert_eq!(sounds.iter().filter(|&&c| c == Bell).count(), 3);
        sounds.retain(|&c| c != Bell);
        assert_eq!(sounds, [Right, Left, Right, Left, Right, Left, Right]);
        assert!(
            (world.timers.now - 11. * f64::from(crate::power_ups::partybox::SLOW_FACTOR)).abs()
                < 0.001
        );
    }
}
