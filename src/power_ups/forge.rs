use crate::entities::PowerUp;

#[derive(Clone, Copy, Default)]
pub struct Forge {
    pub charges: u32,
}

impl Forge {
    pub fn collect(&mut self) {
        self.charges = self.charges.saturating_add(5);
    }

    pub fn spend(&mut self, item: PowerUp) -> bool {
        if self.charges == 0 || upgrade(item).is_none() {
            return false;
        }
        self.charges -= 1;
        true
    }
}

#[derive(Clone, Copy)]
pub enum Upgrade {
    Double,
    Longer,
    MoreWaves,
}

pub fn upgrade(item: PowerUp) -> Option<Upgrade> {
    use PowerUp::*;
    match item {
        ExtraBall | EspressoMartini => Some(Upgrade::Double),
        PartyBox => Some(Upgrade::MoreWaves),
        PaddleExpand | StickyPaddle | FireBall | BeerFountain | Pool | Grill | LavaLamp
        | Kenner | Sauna | PinkDonut | Fliesentisch => Some(Upgrade::Longer),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::power_ups::catalog::POWER_UP_CATALOG;

    #[test]
    fn charges_stack_and_only_eligible_drops_spend_them() {
        let mut forge = Forge::default();
        forge.collect();
        forge.collect();
        for item in POWER_UP_CATALOG {
            if upgrade(item.power_up).is_none() {
                assert!(!forge.spend(item.power_up));
            }
        }
        assert_eq!(forge.charges, 10);
        assert_eq!(
            POWER_UP_CATALOG
                .iter()
                .filter(|i| upgrade(i.power_up).is_some())
                .count(),
            14
        );
        for _ in 0..10 {
            assert!(forge.spend(PowerUp::Fliesentisch));
        }
        assert!(!forge.spend(PowerUp::ExtraBall));
    }
}
