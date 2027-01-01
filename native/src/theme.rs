use crate::library::Page;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Theme {
    Paper,
    Ink,
    Advent,
    Contrast,
    Olive,
    Adoration,
    Vigil,
    Ember,
    Parol,
    Spring,
    Lent,
    Marian,
    Library(usize),
    // A remote frame whose library theme was added after this display connected.
    Unavailable,
    Missal,
    Gaudete,
    Service,
}

// The same rectangle drives wrapping, pagination, placement and transitions.
// Alignment is a fraction of the space left after placing the text.
#[derive(Clone, Copy)]
pub struct TextArea {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub horizontal: f32,
    pub vertical: f32,
    pub leading: f32,
}

impl Theme {
    pub const STANDARD: [Self; 14] = [
        Self::Paper,
        Self::Ink,
        Self::Advent,
        Self::Contrast,
        Self::Olive,
        Self::Adoration,
        Self::Vigil,
        Self::Ember,
        Self::Parol,
        Self::Spring,
        Self::Lent,
        Self::Marian,
        Self::Missal,
        Self::Gaudete,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Paper => "Paper",
            Self::Ink | Self::Unavailable => "Ink",
            Self::Service => "Custom",
            Self::Advent => "Advent",
            Self::Contrast => "Contrast",
            Self::Olive => "Olive",
            Self::Adoration => "Adoration",
            Self::Vigil => "Vigil",
            Self::Ember => "Ember",
            Self::Parol => "Parol",
            Self::Spring => "Spring",
            Self::Lent => "Lent",
            Self::Marian => "Marian",
            Self::Library(i) => &crate::library_theme::get(i).name,
            Self::Missal => "Missal",
            Self::Gaudete => "Gaudete",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Ink | Self::Unavailable => "ink",
            Self::Service => "service",
            Self::Advent => "advent",
            Self::Contrast => "contrast",
            Self::Olive => "olive",
            Self::Adoration => "adoration",
            Self::Vigil => "vigil",
            Self::Ember => "ember",
            Self::Parol => "parol",
            Self::Spring => "spring",
            Self::Lent => "lent",
            Self::Marian => "marian",
            Self::Library(i) => &crate::library_theme::get(i).id,
            Self::Missal => "missal",
            Self::Gaudete => "gaudete",
        }
    }
    pub fn parse(id: &str) -> Option<Self> {
        let id = match id {
            "custom" => "service",
            "vine" => "olive",
            "paschal" => "adoration",
            "allo" => "spring",
            _ => id,
        };
        Self::STANDARD
            .into_iter()
            .chain([Self::Service])
            .chain(crate::library_theme::all())
            .find(|t| t.id() == id)
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn startup(id: &str) -> Self {
        Self::parse(id).unwrap_or_else(|| {
            eprintln!("Theme {id} unavailable, using Ink");
            Self::Ink
        })
    }
    pub fn is_set(self) -> bool {
        matches!(self, Self::Library(i) if !crate::library_theme::get(i).set.is_empty())
    }

    pub fn for_kind(self, kind: &str) -> Self {
        // Resolve exactly once. A route selects the target's appearance, never its routes.
        match self {
            Self::Library(i) => crate::library_theme::get(i)
                .set
                .get(kind)
                .and_then(|id| Self::parse(id))
                .unwrap_or(self),
            _ => self,
        }
    }

    pub fn for_page(self, page: &Page) -> Self {
        let theme = self.for_kind(&page.kind);
        if theme == Self::Service && !crate::service::has_design(page) {
            Self::Ink
        } else {
            theme
        }
    }

    pub fn plain(self) -> bool {
        matches!(self, Self::Paper | Self::Ink | Self::Service)
            || matches!(self, Self::Library(i) if crate::library_theme::get(i).plain)
    }

    pub fn layout_key(self, page: &Page) -> Self {
        if let Self::Library(i) = self {
            let spec = crate::library_theme::get(i);
            if spec.area.is_some() || spec.font.as_deref() != Some("inter") {
                return self;
            }
        }
        if self.plain() && !crate::service::active(page, self) {
            Self::Paper
        } else {
            self
        }
    }

    pub fn area(self, card: bool, dense: bool) -> TextArea {
        match self {
            Self::Paper | Self::Ink | Self::Service if !dense => TextArea {
                left: 88.,
                top: 54.,
                width: 1424.,
                height: if card { 684. } else { 792. },
                horizontal: if card { 1. } else { 0. },
                vertical: if card { 1. } else { 0. },
                leading: 1.18,
            },
            Self::Paper | Self::Ink | Self::Service | Self::Advent | Self::Contrast => {
                let height = if self.plain() { 810. } else { 512. };
                TextArea {
                    left: 105.,
                    top: (900. - height) / 2.,
                    width: 1390.,
                    height,
                    horizontal: 0.5,
                    vertical: 0.5,
                    leading: 1.22,
                }
            }
            Self::Lent => TextArea {
                left: 290.,
                top: 84.,
                width: 1020.,
                height: 732.,
                horizontal: 0.5,
                vertical: 0.5,
                leading: 1.34,
            },
            Self::Library(i) => {
                let spec = crate::library_theme::get(i);
                let mut area = if spec.plain {
                    Self::Paper
                } else {
                    Self::Unavailable
                }
                .area(card, dense);
                if let Some([left, top, width, height]) = spec.area {
                    area = TextArea {
                        left,
                        top,
                        width,
                        height,
                        ..area
                    };
                }
                area
            }
            Self::Unavailable => TextArea {
                left: 92.,
                top: 70.,
                width: 1416.,
                height: 730.,
                horizontal: 0.5,
                vertical: 0.5,
                leading: 1.16,
            },
            Self::Marian => TextArea {
                left: 260.,
                top: 90.,
                width: 1240.,
                height: 700.,
                horizontal: 1.,
                vertical: 0.5,
                leading: 1.22,
            },
            Self::Missal => TextArea {
                left: 130.,
                top: 100.,
                width: 1340.,
                height: 700.,
                horizontal: 0.,
                vertical: 0.,
                leading: 1.26,
            },
            Self::Gaudete => TextArea {
                left: 90.,
                top: 76.,
                width: 1420.,
                height: 448.,
                horizontal: 0.5,
                vertical: 0.25,
                leading: 1.2,
            },
            Self::Olive => TextArea {
                left: 245.,
                top: 80.,
                width: 1265.,
                height: 740.,
                horizontal: 0.,
                vertical: 0.5,
                leading: 1.23,
            },
            Self::Adoration => TextArea {
                left: 80.,
                top: 180.,
                width: 1440.,
                height: 660.,
                horizontal: 0.5,
                vertical: 0.5,
                leading: 1.24,
            },
            Self::Spring => TextArea {
                left: 96.,
                top: 76.,
                width: 1408.,
                height: 690.,
                horizontal: 0.5,
                vertical: 0.5,
                leading: 1.22,
            },
            Self::Parol | Self::Ember | Self::Vigil => TextArea {
                left: 74.,
                top: 90.,
                width: 1220.,
                height: 690.,
                horizontal: 0.5,
                vertical: 0.5,
                leading: 1.21,
            },
        }
    }

    pub fn body_weight(self, chorus: bool, dense: bool) -> f32 {
        match self {
            _ if chorus => 700.,
            _ if dense => 600.,
            Self::Missal => 450.,
            Self::Gaudete => 550.,
            _ if self.plain() || matches!(self, Self::Advent | Self::Contrast) => 400.,
            _ => 500.,
        }
    }

    pub fn heading_weight(self) -> f32 {
        match self {
            Self::Lent
            | Self::Marian
            | Self::Missal
            | Self::Gaudete
            | Self::Olive
            | Self::Adoration => 650.,
            Self::Ember | Self::Spring | Self::Vigil | Self::Parol => 560.,
            _ => 500.,
        }
    }

    pub fn footer_weight(self) -> f32 {
        match self {
            Self::Olive => 450.,
            Self::Adoration | Self::Lent | Self::Marian | Self::Gaudete => 500.,
            Self::Missal => 600.,
            Self::Ember | Self::Spring => 480.,
            _ => 400.,
        }
    }

    pub fn text_color(self, heading: bool, minor: bool, chorus: bool) -> u32 {
        let (body, refrain, title, footer) = match self {
            Self::Lent => (0xfff6df, 0xffebc2, 0xefd9bf, 0xe3d4cb),
            Self::Library(i) => {
                let theme = crate::library_theme::get(i);
                (theme.text, theme.refrain, theme.accent, theme.accent)
            }
            Self::Marian => (0xfffcf2, 0xffedbd, 0xffdc87, 0xffe5af),
            Self::Missal => (0x1c1917, 0x561d24, 0x9f1d1d, 0x9f1d1d),
            Self::Gaudete => (0xfffaf4, 0xffedca, 0xffedda, 0xfff2eb),
            Self::Paper => return 0x000000,
            Self::Ink | Self::Service | Self::Contrast | Self::Unavailable => return 0xffffff,
            Self::Advent => (0xffffff, 0xffffff, 0xffd497, 0xffd497),
            Self::Olive => (0xf0fdf4, 0xfef3c7, 0xfde68a, 0xa7f3d0),
            Self::Adoration => (0x1c1917, 0x451a03, 0x50270a, 0x36312c),
            Self::Parol => (0xfffbeb, 0xfef3c7, 0xfcd34d, 0xfde68a),
            Self::Spring => (0x172f42, 0x123e52, 0x235462, 0x315362),
            Self::Vigil => (0xfff8e9, 0xffe2a0, 0xffd47a, 0xe6cda1),
            Self::Ember => (0xffffff, 0xfff7ed, 0xffedd5, 0xffe4e6),
        };
        if heading {
            title
        } else if minor {
            footer
        } else if chorus {
            refrain
        } else {
            body
        }
    }

    pub fn pins_title(self, page: &Page) -> bool {
        !self.plain() && page.song && !page.card && page.mode != crate::layout::Mode::Fixed
    }
}

// Use the same fine, deterministic grain at every display scale.
pub fn painted_background(paint: impl Fn(f32, f32, f32) -> [u8; 3]) -> rune::Pixels {
    let mut data = vec![255; 1600 * 900 * 4];
    let mut seed = 17u32;
    for (i, pixel) in data.chunks_exact_mut(4).enumerate() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let grain = (seed >> 24) as f32 / 256. - 0.5;
        pixel[..3].copy_from_slice(&paint((i % 1600) as f32, (i / 1600) as f32, grain));
    }
    let pixels = rune::Pixels::new();
    pixels.set(1600, 900, data);
    pixels
}
