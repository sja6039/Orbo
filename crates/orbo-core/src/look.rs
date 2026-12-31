//! How the planet and screen look. Reads the same JSON that Orbo 0.1.0 saved.

use serde_json::{Map, Value, json};

pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Rock,
    Gas,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planet {
    pub kind: Kind,
    pub seed: i32,
    pub water: i32,
    pub ice: i32,
    pub glow: i32,
    pub bump: i32,
    pub city: i32,
    pub stripes: i32,
    pub swirl: i32,
    pub clouds: i32,
    pub ring: i32,
    pub tilt: i32,
    pub low: Rgb,
    pub mid: Rgb,
    pub high: Rgb,
    pub hot: Rgb,
    pub air: Rgb,
    pub rings: Rgb,
}

pub struct Slider {
    pub key: &'static str,
    pub label: &'static str,
    pub min: i32,
    pub max: i32,
    pub only: Option<Kind>,
    pub get: fn(&Planet) -> i32,
    pub set: fn(&mut Planet) -> &mut i32,
}

pub struct Swatch {
    pub key: &'static str,
    pub rock_label: &'static str,
    pub gas_label: &'static str,
    pub get: fn(&Planet) -> Rgb,
    pub set: fn(&mut Planet) -> &mut Rgb,
}

macro_rules! slider {
    ($field:ident, $label:literal, $min:literal, $max:literal, $only:expr) => {
        Slider {
            key: stringify!($field),
            label: $label,
            min: $min,
            max: $max,
            only: $only,
            get: |p| p.$field,
            set: |p| &mut p.$field,
        }
    };
}

macro_rules! swatch {
    ($field:ident, $rock:literal, $gas:literal) => {
        Swatch {
            key: stringify!($field),
            rock_label: $rock,
            gas_label: $gas,
            get: |p| p.$field,
            set: |p| &mut p.$field,
        }
    };
}

pub const SLIDERS: [Slider; 11] = [
    slider!(seed, "Shape", 1, 999, None),
    slider!(water, "Water", 0, 100, Some(Kind::Rock)),
    slider!(ice, "Ice caps", 0, 100, Some(Kind::Rock)),
    slider!(glow, "Lava", 0, 100, Some(Kind::Rock)),
    slider!(bump, "Mountains", 0, 100, Some(Kind::Rock)),
    slider!(city, "City lights", 0, 100, Some(Kind::Rock)),
    slider!(stripes, "Stripes", 1, 100, Some(Kind::Gas)),
    slider!(swirl, "Swirl", 0, 100, Some(Kind::Gas)),
    slider!(clouds, "Clouds", 0, 100, None),
    slider!(ring, "Ring width", 15, 100, None),
    slider!(tilt, "Tilt", 0, 100, None),
];

pub const SWATCHES: [Swatch; 6] = [
    swatch!(low, "Water", "Dark stripes"),
    swatch!(mid, "Land", "Mid stripes"),
    swatch!(high, "Peaks", "Light stripes"),
    swatch!(hot, "Lava", "Storm"),
    swatch!(air, "Sky glow", "Sky glow"),
    swatch!(rings, "Rings", "Rings"),
];

const TERRA: Planet = Planet {
    kind: Kind::Rock,
    seed: 9,
    water: 52,
    ice: 30,
    glow: 0,
    bump: 55,
    city: 55,
    stripes: 50,
    swirl: 45,
    clouds: 60,
    ring: 70,
    tilt: 45,
    low: [0x1f, 0x63, 0x90],
    mid: [0x4f, 0x7d, 0x3c],
    high: [0xe8, 0xe4, 0xda],
    hot: [0xff, 0x7a, 0x3d],
    air: [0x7f, 0xb8, 0xff],
    rings: [0xff, 0x96, 0x50],
};

pub const PRESETS: [(&str, Planet); 6] = [
    ("Terra", TERRA),
    (
        "Giant",
        Planet {
            kind: Kind::Gas,
            clouds: 0,
            stripes: 46,
            low: [0x8a, 0x4d, 0x33],
            mid: [0xd7, 0x9a, 0x64],
            high: [0xf4, 0xe3, 0xc4],
            hot: [0xbd, 0x4a, 0x2e],
            air: [0xff, 0xc4, 0x8a],
            rings: [0xff, 0xc4, 0x78],
            ..TERRA
        },
    ),
    (
        "Ember",
        Planet {
            water: 0,
            ice: 0,
            glow: 62,
            clouds: 8,
            seed: 44,
            bump: 80,
            city: 0,
            low: [0x24, 0x1d, 0x1f],
            mid: [0x3a, 0x2e, 0x30],
            high: [0x6b, 0x55, 0x52],
            hot: [0xff, 0x78, 0x28],
            air: [0xff, 0x6a, 0x3a],
            rings: [0xff, 0x6a, 0x30],
            ..TERRA
        },
    ),
    (
        "Frost",
        Planet {
            water: 30,
            ice: 78,
            clouds: 22,
            seed: 120,
            city: 25,
            low: [0x3f, 0x7f, 0x9c],
            mid: [0xa9, 0xcf, 0xdd],
            high: [0xf7, 0xfb, 0xfc],
            hot: [0x5f, 0xe0, 0xff],
            air: [0xa8, 0xf0, 0xff],
            rings: [0x8f, 0xe6, 0xf7],
            ..TERRA
        },
    ),
    (
        "Rust",
        Planet {
            water: 0,
            ice: 22,
            clouds: 5,
            seed: 310,
            bump: 85,
            city: 15,
            low: [0x6b, 0x2f, 0x1f],
            mid: [0xb5, 0x58, 0x3a],
            high: [0xe3, 0xa8, 0x78],
            hot: [0xff, 0x7a, 0x3d],
            air: [0xe8, 0xb7, 0x9a],
            rings: [0xe8, 0xa0, 0x6c],
            ..TERRA
        },
    ),
    (
        "Violet",
        Planet {
            kind: Kind::Gas,
            clouds: 0,
            stripes: 24,
            swirl: 80,
            seed: 77,
            low: [0x3d, 0x2a, 0x5c],
            mid: [0x8a, 0x6b, 0xb0],
            high: [0xe6, 0xd3, 0xf0],
            hot: [0xf2, 0xa6, 0x5a],
            air: [0xc7, 0xa5, 0xff],
            rings: [0xe3, 0xb6, 0xff],
            ..TERRA
        },
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Volume,
    Launch,
    Music,
    Pc,
    Mute,
}

impl Action {
    pub const ALL: [Self; 5] = [Self::Volume, Self::Launch, Self::Music, Self::Pc, Self::Mute];

    pub fn label(self) -> &'static str {
        match self {
            Self::Volume => "Volume",
            Self::Launch => "Launcher",
            Self::Music => "Now playing",
            Self::Pc => "PC stats",
            Self::Mute => "Mute",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Volume => "volume",
            Self::Launch => "launch",
            Self::Music => "music",
            Self::Pc => "pc",
            Self::Mute => "mute",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lettering {
    InterTight,
    Jost,
    PlexMono,
}

impl Lettering {
    pub const ALL: [Self; 3] = [Self::InterTight, Self::Jost, Self::PlexMono];

    pub fn label(self) -> &'static str {
        match self {
            Self::InterTight => "Inter Tight",
            Self::Jost => "Jost",
            Self::PlexMono => "Plex Mono",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub planet: Planet,
    pub dashboard: bool,
    pub clock_24h: bool,
    pub lettering: Lettering,
    pub buttons: [Action; 4],
}

impl Default for Look {
    fn default() -> Self {
        Self {
            planet: TERRA,
            dashboard: true,
            clock_24h: false,
            lettering: Lettering::InterTight,
            buttons: [Action::Volume, Action::Launch, Action::Music, Action::Pc],
        }
    }
}

pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn parse_hex(v: &Value) -> Option<Rgb> {
    let digits = v.as_str()?.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(digits, 16).ok()?;
    let [_, r, g, b] = n.to_be_bytes();
    Some([r, g, b])
}

impl Planet {
    pub fn to_json(&self) -> Value {
        let kind = match self.kind {
            Kind::Rock => "rock",
            Kind::Gas => "gas",
        };
        let entries = std::iter::once(("type".to_owned(), json!(kind)))
            .chain(SLIDERS.iter().map(|s| (s.key.to_owned(), json!((s.get)(self)))))
            .chain(SWATCHES.iter().map(|s| (s.key.to_owned(), json!(hex((s.get)(self))))));
        Value::Object(entries.collect::<Map<_, _>>())
    }

    /// Unknown or damaged values fall back to Terra's.
    pub fn from_json(v: &Value) -> Self {
        let mut planet = TERRA;
        if v["type"] == "gas" {
            planet.kind = Kind::Gas;
        }
        for s in &SLIDERS {
            if let Some(n) = v[s.key].as_f64() {
                *(s.set)(&mut planet) = n.round().clamp(f64::from(s.min), f64::from(s.max)) as i32;
            }
        }
        for s in &SWATCHES {
            if let Some(c) = parse_hex(&v[s.key]) {
                *(s.set)(&mut planet) = c;
            }
        }
        planet
    }

    /// The text people swap. It holds the planet only.
    pub fn share_code(&self) -> String {
        format!("{:#}", json!({ "planet": self.to_json() }))
    }

    pub fn from_share_code(code: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(code).ok()?;
        v["planet"].is_object().then(|| Self::from_json(&v["planet"]))
    }
}

impl Look {
    pub fn to_json(&self) -> Value {
        json!({
            "planet": self.planet.to_json(),
            "layout": if self.dashboard { "dash" } else { "simple" },
            "clock": if self.clock_24h { "24" } else { "12" },
            "font": self.lettering.label(),
            "buttons": self.buttons.map(Action::key),
        })
    }

    pub fn from_json(v: &Value) -> Self {
        let base = Self::default();
        let button = |i: usize| {
            let key = v["buttons"][i].as_str();
            Action::ALL.into_iter().find(|a| Some(a.key()) == key).unwrap_or(base.buttons[i])
        };
        Self {
            planet: Planet::from_json(&v["planet"]),
            dashboard: v["layout"] != "simple",
            clock_24h: v["clock"] == "24",
            lettering: Lettering::ALL.into_iter().find(|l| v["font"] == l.label()).unwrap_or(base.lettering),
            buttons: std::array::from_fn(button),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_survives_sharing() {
        for (name, planet) in PRESETS {
            assert_eq!(Planet::from_share_code(&planet.share_code()), Some(planet), "{name}");
        }
    }

    #[test]
    fn junk_values_fall_back_and_ranges_hold() {
        let p = Planet::from_json(&json!({"type": 4, "water": 900, "ring": -5, "low": "red", "ice": "x"}));
        assert_eq!((p.kind, p.water, p.ring, p.low, p.ice), (Kind::Rock, 100, 15, TERRA.low, 30));
        for junk in ["", "[]", "{}", "{\"planet\": 1}", "null"] {
            assert_eq!(Planet::from_share_code(junk), None);
        }
    }

    #[test]
    fn looks_survive_saving() {
        let look = Look {
            planet: PRESETS[5].1.clone(),
            dashboard: false,
            clock_24h: true,
            lettering: Lettering::Jost,
            buttons: [Action::Mute, Action::Pc, Action::Volume, Action::Launch],
        };
        assert_eq!(Look::from_json(&look.to_json()), look);
    }
}
