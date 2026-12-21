mod catalog;
mod fire_ball;
pub mod forge;
pub mod forklift;
pub mod heroes;
pub mod kenner;
pub mod lava_lamp;
mod manager;
pub mod partybox;
pub mod pool;
pub mod sauna;
pub mod spider_pig;
pub mod table;
pub mod toast;

pub use catalog::{ItemInfo, POWER_UP_CATALOG, PickupTextures, PowerUp};
pub use manager::ActiveEffects;

/// Effects that interact with balls after movement and before loss detection.
trait BallModifier: Default {
    fn refresh(&mut self) {
        *self = Self::default();
    }
    fn advance(&mut self, dt: f32, balls: &mut [crate::entities::Ball]);
    fn finished(&self) -> bool;
}
