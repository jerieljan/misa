use crate::library::Page;

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Paper,
    Ink,
    Advent,
    Contrast,
    Vine,
    Paschal,
    Ember,
    Parol,
    Allo,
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
    pub const ALL: [Self; 9] = [
        Self::Paper,
        Self::Ink,
        Self::Advent,
        Self::Contrast,
        Self::Vine,
        Self::Paschal,
        Self::Ember,
        Self::Parol,
        Self::Allo,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Paper => "Paper",
            Self::Ink => "Ink",
            Self::Advent => "Advent",
            Self::Contrast => "Contrast",
            Self::Vine => "Vine",
            Self::Paschal => "Paschal",
            Self::Ember => "Ember",
            Self::Parol => "Parol",
            Self::Allo => "Allo",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Ink => "ink",
            Self::Advent => "advent",
            Self::Contrast => "contrast",
            Self::Vine => "vine",
            Self::Paschal => "paschal",
            Self::Ember => "ember",
            Self::Parol => "parol",
            Self::Allo => "allo",
        }
    }
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.id() == id)
    }
    pub fn plain(self) -> bool {
        matches!(self, Self::Paper | Self::Ink)
    }

    pub fn area(self, card: bool, dense: bool) -> TextArea {
        match self {
            Self::Paper | Self::Ink if !dense => TextArea {
                left: 88.,
                top: 54.,
                width: 1424.,
                height: if card { 684. } else { 792. },
                horizontal: if card { 1. } else { 0. },
                vertical: if card { 1. } else { 0. },
                leading: 1.18,
            },
            Self::Paper | Self::Ink | Self::Advent | Self::Contrast => {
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
            Self::Vine => TextArea {
                left: 245.,
                top: 80.,
                width: 1265.,
                height: 740.,
                horizontal: 0.,
                vertical: 0.5,
                leading: 1.23,
            },
            Self::Paschal => TextArea {
                left: 80.,
                top: 180.,
                width: 1440.,
                height: 660.,
                horizontal: 0.5,
                vertical: 0.5,
                leading: 1.24,
            },
            Self::Parol => TextArea {
                left: 74.,
                top: 108.,
                width: 1220.,
                height: 670.,
                horizontal: 0.5,
                vertical: 0.5,
                leading: 1.21,
            },
            Self::Allo => TextArea {
                left: 96.,
                top: 70.,
                width: 1408.,
                height: 700.,
                horizontal: 0.,
                vertical: 0.5,
                leading: 1.16,
            },
            Self::Ember => TextArea {
                left: 76.,
                top: 60.,
                width: 1224.,
                height: 768.,
                horizontal: 0.,
                vertical: 1.,
                leading: 1.14,
            },
        }
    }

    pub fn body_weight(self, chorus: bool, dense: bool) -> f32 {
        match self {
            Self::Allo => {
                if chorus {
                    720.
                } else {
                    510.
                }
            }
            Self::Ember => {
                if chorus {
                    760.
                } else {
                    570.
                }
            }
            _ if chorus => 700.,
            _ if dense => 600.,
            Self::Vine | Self::Paschal | Self::Parol => 500.,
            _ => 400.,
        }
    }

    pub fn heading_weight(self) -> f32 {
        match self {
            Self::Vine | Self::Paschal => 650.,
            Self::Ember => 680.,
            Self::Allo => 625.,
            Self::Parol => 560.,
            _ => 500.,
        }
    }

    pub fn footer_weight(self) -> f32 {
        match self {
            Self::Vine => 450.,
            Self::Paschal => 500.,
            Self::Ember | Self::Allo => 480.,
            _ => 400.,
        }
    }

    pub fn text_color(self, heading: bool, minor: bool, chorus: bool) -> u32 {
        let (body, refrain, title, footer) = match self {
            Self::Paper => return 0x000000,
            Self::Ink | Self::Contrast => return 0xffffff,
            Self::Advent => (0xffffff, 0xffffff, 0xffd497, 0xffd497),
            Self::Vine => (0xf0fdf4, 0xfef3c7, 0xfde68a, 0xa7f3d0),
            Self::Paschal => (0x1c1917, 0x451a03, 0x50270a, 0x36312c),
            Self::Parol => (0xfffbeb, 0xfef3c7, 0xfcd34d, 0xfde68a),
            Self::Allo => (0x172554, 0x1e3a8a, 0x1e40af, 0x164e63),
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
