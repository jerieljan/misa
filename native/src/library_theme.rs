//! Library themes share reusable layouts. Only public styles travel to the display.
use crate::{State, Theme, layout::Mode, library::Page, service};
use base64::{Engine, engine::general_purpose::STANDARD};
use rune::{Color, El, SurfaceFit, el};
use std::{collections::HashMap, sync::OnceLock};

#[derive(serde::Deserialize)]
pub struct Definition {
    pub id: String,
    pub name: String,
    pub background: u32,
    pub text: u32,
    pub accent: u32,
    pub refrain: u32,
    layouts: HashMap<String, Template>,
    portrait: String,
    #[serde(rename = "portraitFrom")]
    portrait_from: Option<String>,
    #[serde(default)]
    pub plain: bool,
    pub font: Option<String>,
    surface: Option<String>,
    pub area: Option<[f32; 4]>,
    #[serde(default)]
    pub set: HashMap<String, String>,
}

#[derive(serde::Deserialize)]
pub struct Region {
    rect: [f32; 4],
    size: f32,
    weight: f32,
    align: f32,
    label: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Template {
    Title,
    List,
    Response,
    Verse,
    #[serde(untagged)]
    Regions(Vec<Region>),
}

// A session owns one compiled library. Stable IDs, never indices, cross the wire.
static THEMES: OnceLock<Vec<Definition>> = OnceLock::new();
pub fn init(json: &str) {
    let _ = THEMES.set(serde_json::from_str(json).unwrap_or_default());
}
pub fn get(i: usize) -> &'static Definition {
    &THEMES.get().unwrap()[i]
}
pub fn all() -> impl ExactSizeIterator<Item = Theme> {
    (0..THEMES.get().map_or(0, Vec::len)).map(Theme::Library)
}

pub fn layout(t: Theme, p: &Page) -> Option<&'static Template> {
    let Theme::Library(i) = t else { return None };
    let template = get(i).layouts.get(&p.design)?;
    let count = match template {
        Template::Title => 1,
        // Regions bind only boxes and a footer. Keep explicit headings visible.
        Template::Regions(_) if !p.heading.is_empty() => return None,
        Template::Regions(regions) => regions.len(),
        _ => 2,
    };
    (p.mode == Mode::Auto && !p.song && p.boxes.len() == count).then_some(template)
}

fn art_index(i: usize) -> usize {
    if let Some(Theme::Library(base)) = get(i).portrait_from.as_deref().and_then(Theme::parse) {
        return base;
    }
    i
}

pub fn missing(t: Theme) -> bool {
    matches!(t, Theme::Library(i) if get(art_index(i)).portrait.is_empty())
}

#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct Cue {
    prefix: String,
    focus: String,
    caption: String,
    lines: Vec<String>,
}

impl Template {
    pub fn portrait(&self) -> bool {
        matches!(self, Self::Title | Self::List)
    }

    pub fn measure(
        &self,
        p: &Page,
        theme: Theme,
        block: &mut impl FnMut(&str, [f32; 4], f32, f32, f32, bool),
    ) {
        let empty = Cue::default();
        let cue = p.theme_cues.get(theme.id()).unwrap_or(&empty);
        let b = |i: usize| p.boxes.get(i).map(String::as_str).unwrap_or("");
        match self {
            Self::Regions(regions) => {
                for (region, text) in regions.iter().zip(&p.boxes) {
                    block(
                        text,
                        region.rect,
                        region.size,
                        region.weight,
                        region.align,
                        region.label,
                    );
                }
            }
            Self::Title => {
                // Never replace the current title with stale wording after a quick edit.
                let split = p
                    .body
                    .strip_prefix(&cue.prefix)
                    .filter(|s| cue.prefix.is_empty() || s.starts_with(char::is_whitespace))
                    .and_then(|s| s.trim_start().strip_prefix(&cue.focus))
                    .filter(|s| {
                        !cue.focus.is_empty()
                            && s.starts_with(char::is_whitespace)
                            && !s.trim().is_empty()
                    });
                if let Some(rest) = split {
                    block(
                        &cue.prefix.to_uppercase(),
                        [48., 122., 780., 66.],
                        36.,
                        540.,
                        0.5,
                        true,
                    );
                    block(&cue.focus, [48., 183., 780., 200.], 170., 480., 0.5, true);
                    block(rest.trim(), [55., 382., 766., 245.], 102., 460., 0.5, false);
                } else {
                    block(&p.body, [55., 105., 766., 522.], 100., 470., 0.5, false);
                }
                if split.is_some() || (cue.focus.is_empty() && cue.prefix.is_empty()) {
                    block(
                        &cue.caption.to_uppercase(),
                        [48., 722., 780., 84.],
                        34.,
                        530.,
                        0.5,
                        true,
                    );
                }
            }
            Self::List => {
                block(
                    &cue.prefix.to_uppercase(),
                    [48., 72., 780., 94.],
                    36.,
                    540.,
                    0.5,
                    true,
                );
                block(b(0), [40., 245., 796., 390.], 86., 460., 0.5, false);
                block(b(1), [48., 720., 780., 130.], 44., 480., 0.5, true);
            }
            _ => {
                let label = usize::from(matches!(self, Self::Verse));
                block(
                    &b(label).to_uppercase(),
                    [80., 42., 1440., 88.],
                    46.,
                    540.,
                    0.5,
                    true,
                );
                // Alternate line breaks must never override edits to the projected words.
                let original = b(1 - label);
                let arranged = cue.lines.join("\n");
                let body = if arranged.split_whitespace().eq(original.split_whitespace()) {
                    &arranged
                } else {
                    original
                };
                block(
                    body,
                    [90., 195., 1420., 625.],
                    if label == 1 { 82. } else { 134. },
                    480.,
                    0.5,
                    false,
                );
            }
        }
        block(&p.footer, [54., 850., 1492., 48.], 36., 520., 0.5, true);
    }
}

pub fn background(s: &State, i: usize, root: El, p: &Page, k: f32, slot: &str) -> El {
    let theme = Theme::Library(i);
    let spec = get(i);
    let template = layout(theme, p);
    let mut screen = root.fill(Color::srgb(spec.background));
    let portrait = template.filter(|t| t.portrait()).and_then(|_| {
        let art = art_index(i);
        s.library_art[art]
            .get_or_init(|| service::decode(&STANDARD.decode(&get(art).portrait).ok()?))
            .as_ref()
    });
    if portrait.is_some() || spec.surface.as_deref() != Some("solid") {
        let field = portrait.unwrap_or_else(|| {
            s.backgrounds[&theme].get_or_init(|| {
                let [_, r, g, b] = spec.background.to_be_bytes();
                crate::theme::painted_background(|x, y, grain| {
                    let glow = (1. - ((x - 800.) / 1000.).powi(2) - (y / 1080.).powi(2)).max(0.);
                    let v = glow * glow * 14. + grain * 4.;
                    [
                        (r as f32 + v) as u8,
                        (g as f32 + v) as u8,
                        (b as f32 + 1.6 * v) as u8,
                    ]
                })
            })
        });
        screen = screen.child(
            el().key(format!("{slot}-library-{i}"))
                .absolute(0., 0.)
                .size(1600. * k, 900. * k)
                .pixels_fit(field, SurfaceFit::Fill),
        );
    }
    let Some(template) = template else {
        return screen;
    };
    let accent = Color::srgb(spec.accent);
    let rule = |x: f32, y: f32, root: El| {
        let mut root = root;
        for dx in [-142., 24.] {
            root = root.child(
                el().absolute((x + dx) * k, y * k)
                    .size(118. * k, 1.8 * k)
                    .fill(accent.alpha(0.7)),
            );
        }
        root.child(
            el().absolute((x - 7.) * k, (y - 7.) * k)
                .size(14. * k, 14. * k)
                .radius(7. * k)
                .fill(accent),
        )
    };
    match template {
        Template::Regions(_) => screen,
        Template::Title => rule(438., 677., screen),
        Template::List => rule(438., 675., rule(438., 205., screen)),
        _ => rule(800., 158., screen),
    }
}
