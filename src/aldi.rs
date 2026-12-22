use crate::entities::{FallingPowerUp, PowerUp};
use macroquad::prelude::*;

pub const DURATION: f32 = 3.8;
pub const SOCKS: usize = 0;
pub const SHOES: usize = 1;
pub const SWEATER: usize = 2;
#[derive(Default, Debug, Clone, Copy)]
pub struct CussengAldi {
    pub owned: [bool; 3],
    summon: Option<f32>,
    pub target: Vec2,
    pub cooldown: f32,
    pub pose: usize,
}
impl CussengAldi {
    pub fn complete(&self) -> bool {
        self.owned == [true; 3]
    }
    pub fn next_level(self) -> Self {
        if self.complete() {
            Self::default()
        } else {
            self
        }
    }
    pub fn resolve(&self, drops: &mut Vec<FallingPowerUp>) {
        let mut taken = self.owned;
        for piece in drops.iter().filter_map(|d| d.piece) {
            taken[piece] = true;
        }
        drops.retain_mut(|d| {
            if d.pickup.kind() != PowerUp::CussengAldi || d.piece.is_some() {
                return true;
            }
            let mut missing = (0..3).filter(|&i| !taken[i]);
            let n = missing.clone().count();
            if n == 0 {
                return false;
            }
            let piece = missing.nth(rand::gen_range(0, n)).unwrap();
            d.piece = Some(piece);
            taken[piece] = true;
            true
        });
    }
    pub fn summon_time(&self) -> Option<f32> {
        self.summon
    }

    /// The summon owns the whole frame, including the frame it ends on.
    pub fn advance_summon(&mut self, elapsed: f32) -> bool {
        let Some(time) = self.summon else {
            return false;
        };
        let time = time + elapsed;
        self.summon = (time < DURATION).then_some(time);
        true
    }

    pub fn collect(&mut self, piece: usize) {
        if !self.owned[piece] {
            self.owned[piece] = true;
            if self.complete() {
                self.summon = Some(0.);
            }
        }
    }
    pub fn advance(&mut self, dt: f32) {
        self.cooldown = (self.cooldown - dt).max(0.);
    }
    pub fn intervene(&mut self, pos: Vec2) -> bool {
        if !self.complete() || self.summon.is_some() || self.cooldown > 0.00001 {
            return false;
        }
        self.target = pos;
        self.cooldown = 0.8;
        self.pose = self.pose % 4 + 1;
        true
    }
}
