use crate::settings::Language;
use macroquad::prelude::*;

#[derive(Clone, Copy)]
enum Icon {
    Image(&'static str),
    Pixel(&'static str),
    Forge,
    PirateBox,
}

/// Stronger items receive fewer tickets in the drop pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    D,
    C,
    B,
    A,
    S,
}

impl Tier {
    pub fn label(self) -> &'static str {
        match self {
            Self::D => "D",
            Self::C => "C",
            Self::B => "B",
            Self::A => "A",
            Self::S => "S",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Self::D => color_u8!(185, 193, 208, 255),
            Self::C => color_u8!(91, 235, 151, 255),
            Self::B => color_u8!(79, 177, 255, 255),
            Self::A => color_u8!(202, 125, 255, 255),
            Self::S => GOLD,
        }
    }

    pub fn intensity(self) -> f32 {
        self as u8 as f32 / Self::S as u8 as f32
    }
}

#[test]
fn glow_increases_with_power() {
    let levels = [Tier::D, Tier::C, Tier::B, Tier::A, Tier::S].map(Tier::intensity);
    assert_eq!(levels[0], 0.);
    assert_eq!(levels[4], 1.);
    assert!(levels.windows(2).all(|pair| pair[0] < pair[1]));
}

#[derive(Clone, Copy)]
pub struct ItemInfo {
    pub tier: Tier,
    pub power_up: PowerUp,
    name: Localized,
    description: Localized,
    pub size: (f32, f32),
    pub centered: bool,
    pub weight: u32,
    pub table_eligible: bool,
    icon: Icon,
}

#[derive(Clone, Copy)]
struct Localized(&'static str, &'static str);

#[test]
fn tier_odds_scale_with_item_weight() {
    let mut item = *PowerUp::FireBall.info();
    let tiers = [Tier::D, Tier::C, Tier::B, Tier::A, Tier::S];
    for weight in [0, 1, 2] {
        item.weight = weight;
        let odds = tiers.map(|tier| {
            item.tier = tier;
            item.drop_weight()
        });
        assert_eq!(odds, [8, 7, 6, 5, 4].map(|n| n * u64::from(weight)));
    }
}

impl ItemInfo {
    fn drop_weight(&self) -> u64 {
        let tickets = match self.tier {
            Tier::D => 8,
            Tier::C => 7,
            Tier::B => 6,
            Tier::A => 5,
            Tier::S => 4,
        };
        tickets * u64::from(self.weight)
    }

    pub fn name(&self, lang: Language) -> &'static str {
        lang.pick(self.name.0, self.name.1)
    }

    pub fn description(&self, lang: Language) -> &'static str {
        lang.pick(self.description.0, self.description.1)
    }
}

// Generate the enum and its lookup table together so their indexes always agree.
macro_rules! catalog {
    (@eligible) => { false };
    (@eligible $value:literal) => { $value };
    ($($kind:ident { tier: $tier:expr, $(table_eligible: $eligible:literal,)? name: $name:expr, $($fields:tt)* }),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum PowerUp { $($kind),+ }
        pub const POWER_UP_CATALOG: &[ItemInfo] = &[
            $(ItemInfo {
                power_up: PowerUp::$kind,
                tier: $tier,
                table_eligible: catalog!(@eligible $($eligible)?),
                name: $name,
                $($fields)*
            }),+
        ];
    };
}

catalog! {
    ExtraBall {
        tier: Tier::C,
        table_eligible: true,
        name: Localized("HOLY Energy", "HOLY Energy"),
        description: Localized("Ein Extraball, geschmiedet zwei.", "Adds one ball, or two when forged."),
        icon: Icon::Image("assets/holy-energy.png"),
        size: (40., 35.),
        centered: false,
        weight: 1,
    },
    PaddleExpand {
        tier: Tier::C,
        table_eligible: true,
        name: Localized("Monster Energy", "Monster Energy"),
        description: Localized("Breiter Schläger für 30 s, geschmiedet 45 s.", "Wider paddle for 30 s, forged 45 s."),
        icon: Icon::Image("assets/monster.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    RainbowMode {
        tier: Tier::D,
        name: Localized("Zauberpilz", "Magic Mushroom"),
        description: Localized("Taucht das Spiel in wechselnde Regenbogenfarben.", "Cycles the game through the colors of the rainbow."),
        icon: Icon::Image("assets/magic-mushroom-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    FireBall {
        tier: Tier::S,
        table_eligible: true,
        name: Localized("Fireball", "Fireball"),
        description: Localized("Bälle durchbrennen Steine für 5 s, geschmiedet 7,5 s.", "Balls burn through bricks for 5 s, forged 7.5 s."),
        icon: Icon::Image("assets/fireball-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    BeerFountain {
        tier: Tier::A,
        name: Localized("Biertrichter", "Beer Funnel"),
        description: Localized("Flasche schießt Bälle nach oben für 20 s, geschmiedet 30 s.", "Upright bottle blasts balls upward for 20 s, forged 30 s."),
        icon: Icon::Image("assets/beer-funnel-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    StickyPaddle {
        tier: Tier::D,
        table_eligible: true,
        name: Localized("Camel Balls", "Camel Balls"),
        description: Localized("Bälle kleben für 30 s, geschmiedet 45 s. Finger heben oder Leertaste drücken.", "Balls stick for 30 s, forged 45 s. Lift or press Space."),
        icon: Icon::Image("assets/camel-balls-power-up.png"),
        size: (50., 60.),
        centered: false,
        weight: 1,
    },
    Grill {
        tier: Tier::A,
        name: Localized("Grill", "Grill"),
        description: Localized("Steine glühen für 20 s, geschmiedet 30 s.", "Turns bricks into hot coals for 20 s, forged 30 s."),
        icon: Icon::Image("assets/grill-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    Cowbell {
        tier: Tier::B,
        name: Localized("Kuhglocke", "Cowbell"),
        description: Localized("Drei Yachter stoßen an und schlagen Bälle nach oben.", "Three Yachter toasts knock balls upward."),
        icon: Icon::Image("assets/cowbell-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    PartyBox {
        tier: Tier::C,
        table_eligible: true,
        name: Localized("JBL PartyBox 300", "JBL PartyBox 300"),
        description: Localized("8 Basswellen bremsen Bälle, geschmiedet 12.", "8 bass waves slow balls, forged 12."),
        icon: Icon::Image("assets/partybox-300.png"),
        size: (28., 56.),
        centered: true,
        weight: 1,
    },
    Pool {
        tier: Tier::A,
        name: Localized("Pool", "Pool"),
        description: Localized("Wasser lässt Bälle 8 s abprallen, geschmiedet 12 s.", "Water bounces balls back for 8 s, forged 12 s."),
        icon: Icon::Image("assets/pool-power-up.png"),
        size: (54., 24.),
        centered: true,
        weight: 1,
    },
    Beamer {
        tier: Tier::A,
        name: Localized("Beamer", "Projector"),
        description: Localized("Spiegelt Bälle für 12 s. Fang nur die echten!", "Mirrors balls for 12 seconds. Catch only the real ones!"),
        icon: Icon::Pixel("assets/beamer-power-up.png"),
        size: (48., 30.),
        centered: true,
        weight: 1,
    },
    Kenner {
        tier: Tier::D,
        name: Localized("KENNER!", "KENNER!"),
        description: Localized("Steuert den Schläger und fängt Items für 6 s, geschmiedet 9 s.", "Steers and catches items for 6 s, forged 9 s."),
        icon: Icon::Pixel("assets/kenner-power-up.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    LavaLamp {
        tier: Tier::A,
        table_eligible: true,
        name: Localized("Lavalampe", "Lava Lamp"),
        description: Localized("Lava steigt 10 s auf und trifft Steine, geschmiedet 15 s.", "Rising lava hits bricks for 10 s, forged 15 s."),
        icon: Icon::Pixel("assets/lava-lamp-power-up.png"),
        size: (24., 64.),
        centered: true,
        weight: 1,
    },
    ElDorado {
        tier: Tier::S,
        name: Localized("El Dorado", "El Dorado"),
        description: Localized("Erreiche den goldenen Tempel und wähle einen Helden.", "Reach the golden temple and choose a hero."),
        icon: Icon::Pixel("assets/el-dorado.png"),
        size: (40., 50.),
        centered: true,
        weight: 1,
    },
    VerraeterAnBord {
        tier: Tier::B,
        name: Localized("Verräter an Bord!", "Traitor on Board!"),
        description: Localized("Finde den Meuterer. Der Kraken trifft eine Steinreihe.", "Find the mutineer to unleash the Kraken on a row of bricks."),
        icon: Icon::PirateBox,
        size: (34., 48.),
        centered: true,
        weight: 1,
    },
    Sauna {
        tier: Tier::A,
        name: Localized("Schwitzfässle", "Schwitzfässle"),
        description: Localized("Steine schwitzen 15 s, geschmiedet 22,5 s. 3 Tropfen geben einen Extraball!", "Bricks sweat for 15 s, forged 22.5 s. Catch 3 drops for an extra ball!"),
        icon: Icon::Pixel("assets/schwitzfaessle.png"),
        size: (54., 42.),
        centered: true,
        weight: 1,
    },
    PinkDonut {
        tier: Tier::B,
        table_eligible: true,
        name: Localized("Rosa Donut", "Pink Donut"),
        description: Localized("Spider-Schwein zieht Steine 12 s zur Decke, geschmiedet 18 s.", "Spider-Pig pulls bricks up for 12 s, forged 18 s."),
        icon: Icon::Image("assets/pink-donut.png"),
        size: (36., 35.),
        centered: true,
        weight: 1,
    },
    EspressoMartini {
        tier: Tier::B,
        table_eligible: true,
        name: Localized("Espresso Martini", "Espresso Martini"),
        description: Localized("Ein Extraleben, geschmiedet zwei.", "One extra life, or two when forged."),
        icon: Icon::Pixel("assets/espresso-martini.png"),
        size: (40., 48.),
        centered: true,
        weight: 1,
    },
    Door {
        tier: Tier::B,
        name: Localized("Boxhandschuh", "Boxing Glove"),
        description: Localized("Hol den Rucksack hinter der verschlossenen Tür!", "Get the backpack behind the locked door!"),
        icon: Icon::Pixel("assets/boxing-glove.png"),
        size: (40., 40.),
        centered: true,
        weight: 1,
    },
    Seppong {
        tier: Tier::A,
        name: Localized("Seppong-Automat", "Seppong Arcade"),
        description: Localized("Spiele Seppong in Seppong! Jeder zerstörte Stein bringt einen Gratistreffer.", "Play Seppong inside Seppong! Each brick you break earns a free hit."),
        icon: Icon::Pixel("assets/seppong-arcade.png"),
        size: (42., 56.),
        centered: true,
        weight: 1,
    },
    Fliesentisch {
        tier: Tier::S,
        name: Localized("Fliesentisch", "Tiled Coffee Table"),
        description: Localized("20 s, geschmiedet 30 s. Jeder Treffer gibt ein normales Item, der letzte zerbricht den Tisch.", "20 s, forged 30 s. Each hit drops a normal item. The last smashes the table!"),
        icon: Icon::Pixel("assets/fliesentisch.png"),
        size: (52., 26.),
        centered: true,
        weight: 1,
    },
    LightSwitch {
        tier: Tier::D,
        name: Localized("Lichtschalter", "Light Switch"),
        description: Localized("Links draußen, rechts drinnen. Drei Glühbirnen oder 20 s Wackelkontakt!", "Left outside, right inside. Win three bulbs or face 20 s of dodgy lights!"),
        icon: Icon::Pixel("assets/light-switch.png"),
        size: (42., 42.),
        centered: true,
        weight: 1,
    },
    CussengAldi {
        tier: Tier::S,
        name: Localized("Cusseng Aldi", "Cusseng Aldi"),
        description: Localized("Sammle Socken, Sneaker und Pullover über mehrere Level. Cusseng Aldi kämpft bis Levelende!", "Collect socks, sneakers and a sweater across levels. Cusseng Aldi fights until level end!"),
        icon: Icon::Pixel("assets/cusseng-aldi.png"),
        size: (44., 44.),
        centered: true,
        weight: 1,
    },
    Forge {
        tier: Tier::S,
        name: Localized("Die Schmiede", "The Forge"),
        description: Localized("Verbessert 5 passende Items aus Steinen. Ladungen sammeln sich über Level hinweg.", "Upgrades the next 5 eligible brick drops. Charges stack and carry over between levels."),
        icon: Icon::Forge,
        size: (48., 44.),
        centered: true,
        weight: 8,
    },
    Forklift {
        tier: Tier::D,
        name: Localized("Gabelstapler", "Forklift"),
        description: Localized("Braucht 30 Sekunden für einen einzigen Stein.", "Takes 30 seconds to move one brick."),
        icon: Icon::Image("assets/gabelstapler.png"),
        size: (66., 44.),
        centered: true,
        weight: 1,
    },
}
impl PowerUp {
    pub fn info(self) -> &'static ItemInfo {
        &POWER_UP_CATALOG[self as usize]
    }

    pub fn choose(items: &[Self]) -> Option<Self> {
        // Skip empty tables without changing the odds among the remaining items.
        let stocked = items.iter().any(|item| item.info().table_eligible);
        let mut choices = items
            .iter()
            .copied()
            .filter(|p| stocked || *p != Self::Fliesentisch);
        let total: u64 = choices.clone().map(|p| p.info().drop_weight()).sum();
        if total == 0 {
            return None;
        }
        let mut ticket = rand::gen_range(0, total);
        choices.find(|p| {
            let weight = p.info().drop_weight();
            if ticket < weight {
                true
            } else {
                ticket -= weight;
                false
            }
        })
    }
}

// Average fine details once at load time so they don't flicker during motion.
fn mobile_icon(kind: PowerUp, image: &Image) -> Option<image::RgbaImage> {
    let (w, h) = (image.width as u32, image.height as u32);
    let source =
        image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(w, h, image.bytes.as_slice()).unwrap();
    // Longest edge in world units, including transparent padding.
    let edge = match kind {
        PowerUp::FireBall => return Some(fireball_icon(&source)),
        PowerUp::ExtraBall => 52,
        PowerUp::PinkDonut => 36,
        PowerUp::PaddleExpand => 65,
        PowerUp::StickyPaddle => 68,
        PowerUp::Grill => 62,
        PowerUp::BeerFountain => 58,
        PowerUp::ElDorado => 53,
        PowerUp::VerraeterAnBord => 49,
        PowerUp::Forklift => 66,
        _ => return None,
    };
    let longest = w.max(h);
    let scaled = |n: u32| ((n * edge + longest / 2) / longest).max(1);
    Some(image::imageops::thumbnail(&source, scaled(w), scaled(h)))
}

#[derive(Clone)]
struct PickupArt {
    original: Texture2D,
    mobile: Option<Texture2D>,
}

#[derive(Clone)]
pub struct PickupTextures(Vec<PickupArt>);

impl PickupTextures {
    pub async fn load(pirate_box: Image) -> Self {
        let mut textures = Vec::with_capacity(POWER_UP_CATALOG.len());
        let touch = crate::touch_layout();
        for item in POWER_UP_CATALOG {
            let loaded;
            let image = match item.icon {
                Icon::Forge => {
                    loaded = crate::draw::forge::icon();
                    &loaded
                }
                Icon::PirateBox => &pirate_box,
                Icon::Image(path) | Icon::Pixel(path) => {
                    loaded = load_image(path).await.unwrap();
                    &loaded
                }
            };
            let original = Texture2D::from_image(image);
            if !matches!(item.icon, Icon::Image(_)) {
                original.set_filter(FilterMode::Nearest);
            }
            let mobile = if touch {
                mobile_icon(item.power_up, image).map(|pixels| {
                    Texture2D::from_rgba8(pixels.width() as u16, pixels.height() as u16, &pixels)
                })
            } else {
                None
            };
            textures.push(PickupArt { original, mobile });
        }
        Self(textures)
    }

    pub fn get(&self, kind: PowerUp) -> &Texture2D {
        &self.0[kind as usize].original
    }

    pub fn mobile(&self, kind: PowerUp) -> Option<&Texture2D> {
        self.0[kind as usize].mobile.as_ref()
    }
}

// Give the label more of the bottle's height at phone scale. The three
// strips in fireball-power-up.png are the neck, label and glass base.
fn fireball_icon(source: &image::ImageBuffer<image::Rgba<u8>, &[u8]>) -> image::RgbaImage {
    use image::imageops::{crop_imm, replace, thumbnail};
    let mut pixels = image::RgbaImage::new(34, 58);
    for (top, height, y, rows) in [(34, 171, 0, 18), (205, 214, 18, 35), (419, 53, 53, 5)] {
        let strip = crop_imm(source, 160, top, 192, height);
        replace(&mut pixels, &thumbnail(&*strip, 34, rows), 0, y);
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_fireball_keeps_a_light_label_and_red_flame() {
        let bottle = Image::from_file_with_format(
            include_bytes!("../../assets/fireball-power-up.png"),
            None,
        )
        .unwrap();
        let icon = mobile_icon(PowerUp::FireBall, &bottle).unwrap();
        assert_eq!(icon.dimensions(), (34, 58));
        let label = icon.get_pixel(8, 39);
        let flame = icon.get_pixel(12, 39);
        assert!(label[1] > 200 && label[3] == 255);
        assert!(flame[0] > 160 && flame[1] < 130 && flame[3] == 255);
    }
}
