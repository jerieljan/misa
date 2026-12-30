// Font sizes are in tenths of a percent of the 900-unit reference canvas.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub preferred: usize,
    pub max: usize,
    pub size: usize,
    pub minimum: usize,
    #[serde(default)]
    pub scale_non_songs: bool,
}

impl Profile {
    pub const PRESETS: [(&'static str, Self); 4] = [
        ("Small TV", Self::new(3, 4, 135, 110)),
        ("Large TV", Self::new(4, 5, 125, 100)),
        ("Projector", Self::new(4, 6, 115, 90)),
        ("Large venue", Self::new(6, 8, 90, 70)),
    ];
    pub const DEFAULT: Self = Self::PRESETS[2].1;

    const fn new(preferred: usize, max: usize, size: usize, minimum: usize) -> Self {
        Self {
            preferred,
            max,
            size,
            minimum,
            scale_non_songs: false,
        }
    }

    pub fn with_scaling(self, scale_non_songs: bool) -> Self {
        Self {
            scale_non_songs,
            ..self
        }
    }

    pub fn name(self) -> &'static str {
        Self::PRESETS
            .into_iter()
            .find(|(_, p)| p.with_scaling(self.scale_non_songs) == self)
            .map_or("Custom", |(name, _)| name)
    }

    pub fn parse(data: &str) -> Option<Self> {
        if let Some((_, profile)) = Self::PRESETS
            .into_iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(data))
        {
            return Some(profile);
        }
        let p: Self = serde_json::from_str(data).ok()?;
        ((1..=8).contains(&p.max)
            && (1..=p.max).contains(&p.preferred)
            && (50..=180).contains(&p.size)
            && (50..=p.size).contains(&p.minimum))
        .then_some(p)
    }

    pub fn load() -> Self {
        #[cfg(target_arch = "wasm32")]
        let saved = super::web::readability();
        #[cfg(not(target_arch = "wasm32"))]
        let saved = {
            if let Ok(value) = std::env::var("MISA_READABILITY") {
                return Self::parse(&value).expect("Invalid MISA_READABILITY preset or JSON");
            }
            if std::env::args().nth(1).as_deref() == Some("rehearse") {
                return Self::DEFAULT;
            }
            location()
                .and_then(|path| std::fs::read_to_string(path).ok())
                .unwrap_or_default()
        };
        Self::parse(&saved).unwrap_or(Self::DEFAULT)
    }

    pub fn save(self) -> bool {
        let data = serde_json::to_string(&self).unwrap();
        #[cfg(target_arch = "wasm32")]
        {
            super::web::save_readability(&data)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if std::env::args().nth(1).as_deref() == Some("rehearse") {
                return true;
            }
            location().is_some_and(|path| {
                std::fs::create_dir_all(path.parent().unwrap())
                    .and_then(|_| std::fs::write(path, data))
                    .is_ok()
            })
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn location() -> Option<std::path::PathBuf> {
    Some(crate::config::directory()?.join("readability.json"))
}
