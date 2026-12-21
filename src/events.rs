use crate::entities::{BlockCoordinates, PowerUp};
use macroquad::math::Vec2;

#[derive(Clone, Copy)]
pub enum Wall {
    Left,
    Right,
    Top,
}

/// Facts in simulation order, valid until the next tick or minigame update.
#[derive(Clone, Copy)]
pub enum GameEvent {
    BallMoved {
        from: Vec2,
        fire: bool,
    },
    BallLost,
    ToastClink,
    Breaker,
    BulbShattered(Vec2),
    BassWave(usize),
    WebShot,
    WebAttached,
    DoorPunch {
        landed: bool,
    },
    WallHit(Wall),
    PaddleHit(Vec2),
    LavaSplash(Vec2),
    BrickDamaged {
        rect: BlockCoordinates,
        hits_before: u8,
    },
    BrickDestroyed {
        rect: BlockCoordinates,
        hits_before: u8,
        piercing: bool,
    },
    Forged,
    PowerUpCollected {
        forged: bool,
        power_up: PowerUp,
        position: Vec2,
    },
    MinigameWon,
    MinigameLost,
    LevelCleared,
}
