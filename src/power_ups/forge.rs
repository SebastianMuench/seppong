use crate::entities::PowerUp;

#[derive(Clone, Copy, Default)]
pub struct Forge {
    pub charges: u32,
}

impl Forge {
    pub fn collect(&mut self) {
        self.charges = self.charges.saturating_add(5);
    }

    pub fn spend(&mut self, item: PowerUp) -> Pickup {
        if self.charges > 0
            && let Some(pickup) = Pickup::forged(item)
        {
            self.charges -= 1;
            return pickup;
        }
        Pickup::normal(item)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pickup {
    kind: PowerUp,
    bonus: Option<Upgrade>,
}

impl Pickup {
    pub fn normal(kind: PowerUp) -> Self {
        Self { kind, bonus: None }
    }

    pub fn forged(kind: PowerUp) -> Option<Self> {
        Some(Self {
            kind,
            bonus: Some(upgrade(kind)?),
        })
    }

    pub fn kind(self) -> PowerUp {
        self.kind
    }

    pub fn bonus(self) -> Option<Upgrade> {
        self.bonus
    }

    pub fn is_forged(self) -> bool {
        self.bonus.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Upgrade {
    Double,
    Longer,
    MoreWaves,
}

fn upgrade(item: PowerUp) -> Option<Upgrade> {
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
                assert!(!forge.spend(item.power_up).is_forged());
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
            assert!(forge.spend(PowerUp::Fliesentisch).is_forged());
        }
        assert!(!forge.spend(PowerUp::ExtraBall).is_forged());
    }
}
