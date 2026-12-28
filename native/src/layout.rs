// All measurements use a 1600 x 900 reference frame. Scale the finished lines
// as a unit so a thumbnail cannot reflow differently from the projector.
use crate::library::Page;
use rune::{TextStyle, tok::Family};

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Paper,
    Ink,
    Advent,
    Contrast,
}
impl Theme {
    pub const ALL: [Self; 4] = [Self::Paper, Self::Ink, Self::Advent, Self::Contrast];
    pub fn name(self) -> &'static str {
        match self {
            Self::Paper => "Paper",
            Self::Ink => "Ink",
            Self::Advent => "Advent",
            Self::Contrast => "Contrast",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Ink => "ink",
            Self::Advent => "advent",
            Self::Contrast => "contrast",
        }
    }
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.id() == id)
    }
    pub fn plain(self) -> bool {
        matches!(self, Self::Paper | Self::Ink)
    }
}
pub struct Line {
    pub value: String,
    pub size: f32,
    pub y: f32,
    pub weight: f32,
    pub heading: bool,
    pub minor: bool,
}
impl Line {
    pub fn style(&self, theme: Theme, scale: f32) -> TextStyle {
        let px = self.size * scale;
        let style = TextStyle::new(px, self.weight);
        if theme.plain() {
            style
                .family(Family::Named("Inter"))
                .optical_size(32.)
                .tracking(if self.heading { -0.04 } else { -0.02 } * px)
        } else if self.heading || self.minor {
            style
        } else {
            style.family(Family::Named(if cfg!(target_arch = "wasm32") {
                "Source Serif 4"
            } else {
                "Georgia, Times New Roman, DejaVu Serif"
            }))
        }
    }
}
pub struct Layout {
    pub lines: Vec<Line>,
    pub size: f32,
    pub body: Option<String>,
    pub fits: bool,
}
pub fn pages(p: &Page, theme: Theme) -> &[Layout] {
    let key = if theme == Theme::Ink {
        Theme::Paper
    } else {
        theme
    };
    p.layouts[key as usize].get_or_init(|| paginate(p, key))
}
// Keep authored breaks. Within each line, find the narrowest measure that
// preserves its line count so the last word rarely sits on its own.
fn balanced(value: &str, style: TextStyle, width: f32, phrases: bool) -> Vec<(&str, f32)> {
    let mut result = Vec::new();
    for line in value.lines() {
        if line.trim().is_empty() {
            result.push(("", 0.));
            continue;
        }
        let mut runs = rune_text::measure_lines(line, style, Some(width));
        if runs.len() > 1 {
            let (mut lo, mut hi) = (0., width);
            for _ in 0..7 {
                let mid = (lo + hi) / 2.;
                let attempt = rune_text::measure_lines(line, style, Some(mid));
                if attempt.len() > runs.len() {
                    lo = mid
                } else {
                    hi = mid;
                    runs = attempt
                }
            }
        }
        // For a two-line phrase prefer a natural pause near the midpoint.
        if runs.len() == 2 && phrases {
            let mut best = runs
                .iter()
                .map(|(r, _)| rune_text::advance(line[r.clone()].trim(), style))
                .fold(0f32, f32::max)
                * 1.23;
            for (i, mark) in line.match_indices([',', ';', ':', '!', '?', '—']) {
                let at = i + mark.len();
                if line[at..].trim().is_empty() {
                    continue;
                }
                let a = rune_text::advance(&line[..at], style);
                let b = rune_text::advance(line[at..].trim(), style);
                if a.max(b) <= width && a.max(b) < best {
                    best = a.max(b);
                    runs = vec![(0..at, a), (at..line.len(), b)];
                }
            }
        }
        result.extend(runs.into_iter().map(|(r, _)| {
            let value = line[r].trim();
            (value, rune_text::advance(value, style))
        }));
    }
    result
}
fn measure(p: &Page, theme: Theme, boxes: &[String], size: f32, scale: f32) -> Layout {
    let plain = theme.plain();
    let dense = boxes.len() > 10;
    let baseline = plain && !dense;
    let width = if baseline { 1424. } else { 1390. };
    let limit = match theme {
        Theme::Advent => 512.,
        Theme::Contrast => 512.,
        _ if dense => 810.,
        _ if p.card => 684.,
        _ => 792.,
    };
    let mut lines = vec![];
    let mut height = 0.;
    let mut fits = true;
    let mut block =
        |value: &str, px: f32, weight: f32, leading: f32, heading: bool, minor: bool| {
            if value.is_empty() {
                return;
            }
            if !lines.is_empty() {
                height += if dense { 27. } else { 18. } * scale
            }
            let proto = Line {
                value: String::new(),
                size: px * scale,
                y: 0.,
                weight,
                heading,
                minor,
            };
            for (value, w) in balanced(value, proto.style(theme, 1.), width, !plain) {
                fits &= w <= width + 0.5;
                lines.push(Line {
                    value: value.to_string(),
                    y: height,
                    ..proto
                });
                height += px * scale * leading;
            }
        };
    let title = if p.heading.is_empty() && plain {
        &p.song_title
    } else {
        &p.heading
    };
    if baseline && p.card {
        block(&title.to_uppercase(), 103.5, 250., 1., true, false)
    } else if !baseline {
        block(
            title,
            if p.card { 86. } else { 34.2 },
            500.,
            1.2,
            true,
            false,
        )
    }
    for b in boxes {
        block(
            b,
            size,
            if p.chorus {
                700.
            } else if dense {
                600.
            } else {
                400.
            },
            if baseline { 1.18 } else { 1.22 },
            false,
            false,
        )
    }
    block(&p.footer, 33.3, 400., 1.1, false, true);
    if baseline && !p.card {
        block(&title.to_uppercase(), 34.2, 300., 1.1, true, false)
    }
    let offset = if !baseline {
        (900. - height) / 2.
    } else if p.card {
        738. - height
    } else {
        54.
    };
    let remaining = limit - height;
    for l in &mut lines {
        l.y += offset;
        if baseline && !p.card && l.heading {
            l.y += remaining
        }
    }
    Layout {
        lines,
        size: size * scale,
        body: None,
        fits: fits && remaining >= -0.01,
    }
}

// Keep the centered, proportional layout for high contrast and non-lyric Advent slides.
fn centered(p: &Page, t: Theme) -> Layout {
    let mut size = if p.body.chars().count() < 34 {
        89.
    } else {
        72.
    };
    loop {
        let mut lines = Vec::new();
        let mut height = 0.;
        let mut fits = true;
        for (value, ratio, heading, minor) in [
            (
                &p.heading,
                if p.body.is_empty() { 1. } else { 0.54 },
                !p.body.is_empty(),
                false,
            ),
            (&p.body, 1., false, false),
            (&p.footer, 0.51, false, true),
        ] {
            let px = size * ratio;
            let proto = Line {
                value: String::new(),
                size: px,
                y: 0.,
                weight: if heading || minor { 500. } else { 400. },
                heading,
                minor,
            };
            for (value, width) in balanced(value, proto.style(t, 1.), 1390., true) {
                fits &= width <= 1400.;
                lines.push(Line {
                    value: value.to_owned(),
                    y: height,
                    ..proto
                });
                height += px * 1.26 * if value.is_empty() { 0.42 } else { 1. };
            }
        }
        if (fits && height <= 512.) || size <= 1. {
            for l in &mut lines {
                l.y += (900. - height) / 2.
            }
            return Layout {
                lines,
                size,
                body: None,
                fits: fits && height <= 512.,
            };
        }
        size = (size - 2.).min(size * 0.95).max(1.);
    }
}
fn paginate(p: &Page, t: Theme) -> Vec<Layout> {
    let lyrics =
        p.song && !p.card && !p.media && (1..=10).contains(&p.boxes.len()) && t != Theme::Contrast;
    if !t.plain() && !lyrics {
        return vec![centered(p, t)];
    }
    // Same units as the original viewer: tenths of one percent of slide height.
    let target = if lyrics {
        115
    } else if p.boxes.len() > 10 {
        60
    } else {
        85
    };
    let floor = if !lyrics {
        target
    } else if p.boxes.len() > 1 {
        30
    } else {
        50
    };
    let fit = |boxes: &[String]| {
        let mut low = floor;
        let mut high = target;
        let at = |n: i32| measure(p, t, boxes, n as f32 * 0.9, 1.);
        let full = at(target);
        if full.fits || low == high {
            return full;
        }
        while low < high {
            let mid = (low + high + 1) / 2;
            if at(mid).fits {
                low = mid
            } else {
                high = mid - 1
            }
        }
        at(low)
    };
    let mut result = fit(&p.boxes);
    if result.fits {
        return vec![result];
    }
    // Keep parallel text and media together. Split only at authored lines,
    // preferring a stanza boundary and refitting every resulting part.
    if p.boxes.len() == 1 && !p.media {
        let lines: Vec<_> = p.boxes[0].split('\n').collect();
        let mut parts = vec![];
        let mut start = 0;
        while start < lines.len() {
            let mut end = start;
            let mut stanza = start;
            while end < lines.len()
                && measure(
                    p,
                    t,
                    &[lines[start..=end].join("\n")],
                    floor as f32 * 0.9,
                    1.,
                )
                .fits
            {
                if end > start && lines[end].trim().is_empty() {
                    stanza = end + 1
                }
                end += 1
            }
            if end < lines.len() && stanza > start {
                end = stanza
            }
            let body = lines[start..end].join("\n");
            if body.trim().is_empty() {
                break;
            }
            let mut part = fit(std::slice::from_ref(&body));
            part.body = Some(body);
            parts.push(part);
            start = end;
        }
        if start == lines.len() {
            return parts;
        }
    }
    let mut scale = 1.;
    while !result.fits && scale > 0.01 {
        scale *= 0.95;
        result = measure(p, t, &p.boxes, floor as f32 * 0.9, scale);
    }
    vec![result]
}
