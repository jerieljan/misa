// All measurements use a 1600 x 900 reference frame. Scale the finished lines
// as a unit so a thumbnail cannot reflow differently from the projector.
use crate::{Theme, library::Page, readability::Profile};
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Auto,
    Responsive,
    Together,
    Fixed,
}
#[derive(Deserialize)]
pub struct Placement {
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

use rune::{TextStyle, tok::Family};

#[derive(Clone, Serialize, Deserialize)]
pub struct Line {
    pub x: Option<f32>,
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
        let label = self.minor || self.heading;
        let library_font = match theme {
            Theme::Library(i) => crate::library_theme::get(i).font.as_deref(),
            _ => None,
        };
        if matches!(theme, Theme::Library(_) | Theme::Unavailable) && library_font != Some("inter")
        {
            return style
                .family(Family::Named(match library_font {
                    Some("bitter") => "Bitter",
                    Some("lexend") => "Lexend Deca",
                    _ => "Source Serif 4",
                }))
                .optical_size(self.size)
                .tracking(if self.minor { 0.06 } else { -0.015 } * px);
        }
        if library_font == Some("inter")
            || theme.plain()
            || self.x.is_some()
            || (label
                && matches!(
                    theme,
                    Theme::Olive
                        | Theme::Adoration
                        | Theme::Parol
                        | Theme::Ember
                        | Theme::Vigil
                        | Theme::Spring
                        | Theme::Lent
                        | Theme::Marian
                        | Theme::Missal
                        | Theme::Gaudete
                ))
        {
            style
                .family(Family::Named("Inter"))
                .optical_size(32.)
                .tracking(if self.heading { -0.04 } else { -0.02 } * px)
        } else if self.heading || self.minor {
            style.optical_size(self.size)
        } else {
            // Fix the optical size at the reference canvas. Otherwise Source Serif
            // widens its glyphs on small previews and can clip an already fitted line.
            style
                .family(Family::Named(match theme {
                    Theme::Lent | Theme::Marian | Theme::Missal => "Bitter",
                    Theme::Gaudete => "Lexend Deca",
                    _ => "Source Serif 4",
                }))
                .optical_size(self.size)
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Layout {
    pub lines: Vec<Line>,
    pub size: f32,
    pub body: Option<String>,
    pub fits: bool,
}
impl Page {
    // Fixed placements are calibrated for Inter, even on a serif theme.
    pub fn font_theme(&self, theme: Theme) -> Theme {
        if self.mode == Mode::Fixed {
            Theme::Ink
        } else {
            theme
        }
    }

    pub fn effective_mode(&self, profile: Profile) -> Mode {
        if self.mode == Mode::Auto
            && profile.scale_non_songs
            && !self.song
            && !self.card
            && !self.boxes.is_empty()
            && !matches!(self.design.as_str(), "poster" | "black")
        {
            Mode::Responsive
        } else {
            self.mode
        }
    }
}

impl Layout {
    pub fn body_lines(&self) -> impl Iterator<Item = &Line> {
        self.lines
            .iter()
            .filter(|l| !l.heading && !l.minor && !l.value.trim().is_empty())
    }
    pub fn warning(&self, p: &Page, profile: Profile) -> Option<&'static str> {
        if !p.intentional_blank
            && p.design != "poster"
            && self.lines.iter().all(|l| l.value.trim().is_empty())
        {
            return Some("Empty page");
        }
        if !self.fits {
            return Some(if p.mode == Mode::Fixed {
                "Check text overlap or overflow"
            } else {
                "Text exceeds the slide area"
            });
        }
        if p.mode == Mode::Fixed || self.body_lines().next().is_none() {
            return None;
        }
        if p.effective_mode(profile) != Mode::Auto && self.body_lines().count() > profile.max {
            return Some("Too many lines to keep together");
        }
        if self.size
            < if p.effective_mode(profile) == Mode::Auto {
                40.
            } else {
                profile.minimum as f32 * 0.9
            }
        {
            return Some("Text below minimum size");
        }
        None
    }
}

// Keep enough layouts for a held frame and a preview without accumulating every
// adjustment a presenter tries. The public display receives an immutable page.
pub type Cache = RefCell<Vec<(Theme, Profile, Rc<Vec<Layout>>)>>;
pub fn pages(p: &Page, theme: Theme, profile: Profile) -> Rc<Vec<Layout>> {
    if let Some(projected) = &p.projected {
        return projected.clone();
    }
    let key = theme.layout_key(p);
    let mut cache = p.layouts.borrow_mut();
    if let Some((_, _, pages)) = cache.iter().find(|(t, pr, _)| *t == key && *pr == profile) {
        return pages.clone();
    }
    let result = Rc::new(paginate(p, key, profile));
    if cache.len() >= 3 {
        cache.remove(0);
    }
    cache.push((key, profile, result.clone()));
    result
}
// Keep authored breaks. Within each line, find the narrowest measure that
// preserves its line count so the last word rarely sits on its own.
pub(crate) fn balanced(
    value: &str,
    style: TextStyle,
    width: f32,
    phrases: bool,
) -> Vec<(&str, f32)> {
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
        // A line can widen when shaped in isolation. Rewrap at spaces if that
        // overflows, or if a Unicode break would split a word across pages.
        let start = result.len();
        result.extend(runs.into_iter().map(|(r, _)| {
            let value = line[r].trim();
            (value, rune_text::advance(value, style))
        }));
        let measured = &result[start..];
        if measured.iter().any(|(_, w)| *w > width + 0.5)
            || !line.split_whitespace().eq(measured
                .iter()
                .flat_map(|(text, _)| text.split_whitespace()))
        {
            result.truncate(start);
            let mut rest = line.trim();
            while !rest.is_empty() {
                let mut cut = 0;
                for i in rest
                    .match_indices(char::is_whitespace)
                    .map(|(i, _)| i)
                    .chain([rest.len()])
                {
                    if rune_text::advance(&rest[..i], style) > width {
                        if cut == 0 {
                            cut = i;
                        }
                        break;
                    }
                    cut = i;
                }
                let value = rest[..cut].trim_end();
                result.push((value, rune_text::advance(value, style)));
                rest = rest[cut..].trim_start();
            }
        }
    }
    result
}
fn measure(p: &Page, theme: Theme, boxes: &[String], size: f32, scale: f32) -> Layout {
    measure_space(p, theme, boxes, size, scale).0
}

fn measure_space(p: &Page, theme: Theme, boxes: &[String], size: f32, scale: f32) -> (Layout, f32) {
    let plain = theme.plain();
    let dense = boxes.len() > 10;
    let baseline = plain && !dense;
    let area = theme.area(p.card, dense);
    let title = p.title();
    let pinned = theme.pins_title(p) && !title.is_empty();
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
                x: None,
                value: String::new(),
                size: px * scale,
                y: 0.,
                weight,
                heading,
                minor,
            };
            for (value, w) in balanced(value, proto.style(theme, 1.), area.width, !plain) {
                fits &= w <= area.width + 0.5;
                lines.push(Line {
                    value: value.to_string(),
                    y: height,
                    ..proto
                });
                height += px * scale * leading;
            }
        };
    if baseline && p.card {
        block(&title.to_uppercase(), 103.5, 250., 1., true, false)
    } else if !baseline && !pinned {
        block(
            title,
            if p.card { 86. } else { 34.2 },
            theme.heading_weight(),
            1.2,
            true,
            false,
        )
    }
    for b in boxes {
        block(
            b,
            size,
            theme.body_weight(p.chorus, dense),
            area.leading,
            false,
            false,
        )
    }
    block(&p.footer, 33.3, theme.footer_weight(), 1.1, false, true);
    if baseline && !p.card {
        block(&title.to_uppercase(), 34.2, 300., 1.1, true, false)
    }
    // Keep the label independent of stanza height and any emergency lyric scaling.
    // Use the bottom margin first and reserve space only where it overlaps the body.
    let mut limit = area.height;
    if pinned {
        let label = Line {
            x: None,
            value: String::new(),
            size: 34.2,
            y: 0.,
            weight: theme.heading_weight(),
            heading: true,
            minor: false,
        };
        let rows = balanced(title, label.style(theme, 1.), area.width, false);
        let leading = label.size * 1.1;
        let top = 846. - leading * rows.len() as f32;
        limit = limit.min(top - 18. - area.top);
        for (i, (value, width)) in rows.into_iter().enumerate() {
            fits &= width <= area.width + 0.5;
            lines.push(Line {
                value: value.into(),
                y: top + i as f32 * leading,
                ..label
            });
        }
    }
    let remaining = limit - height;
    let offset = area.top + remaining * area.vertical;
    for l in &mut lines {
        if pinned && l.heading {
            continue;
        }
        l.y += offset;
        if baseline && !p.card && l.heading {
            l.y += remaining
        }
    }
    (
        Layout {
            lines,
            size: size * scale,
            body: None,
            fits: fits && remaining >= -0.01,
        },
        remaining,
    )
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
                if p.card && p.heading.is_empty() && p.footer.is_empty() {
                    &p.song_title
                } else {
                    &p.heading
                },
                if p.body.is_empty() { 1. } else { 0.54 },
                !p.body.is_empty(),
                false,
            ),
            (&p.body, 1., false, false),
            (&p.footer, 0.51, false, true),
        ] {
            let px = size * ratio;
            let proto = Line {
                x: None,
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
// Non-song slides without an author override keep their original layout rules.
fn automatic(p: &Page, t: Theme) -> Vec<Layout> {
    if matches!(t, Theme::Advent | Theme::Contrast) {
        return vec![centered(p, t)];
    }
    let floor = if p.boxes.len() > 10 { 60 } else { 85 };
    let fit = |boxes: &[String]| measure(p, t, boxes, floor as f32 * 0.9, 1.);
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

fn fixed(p: &Page, t: Theme) -> Layout {
    let mut lines = vec![];
    let mut fits = true;
    let mut bounds = vec![];
    let mut block = |text: &str, x: f32, mut y: f32, size: f32, heading, minor| {
        for value in text.lines() {
            let line = Line {
                x: Some(x),
                y,
                size,
                weight: if heading { 700. } else { 400. },
                heading,
                minor,
                value: value.to_owned(),
            };
            let right = x + rune_text::advance(value, line.style(t, 1.));
            let bottom = y + size * 1.1;
            fits &= right <= 1600. && y >= 0. && bottom <= 900.;
            if !value.is_empty() {
                fits &= !bounds
                    .iter()
                    .any(|&(l, top, r, b)| x < r && right > l && y < b && bottom > top);
                bounds.push((x, y, right, bottom));
            }
            lines.push(line);
            y += size * 1.2;
        }
        y
    };
    let mut top = block(&p.heading, 88., 54., 48., true, false);
    for (i, text) in p.boxes.iter().enumerate() {
        let default = Placement {
            x: 88.,
            y: top,
            size: 72.,
        };
        let pos = p.placements.get(i).unwrap_or(&default);
        top = block(text, pos.x, pos.y, pos.size, false, false) + 18.;
    }
    block(
        &p.footer,
        88.,
        846. - p.footer.lines().count() as f32 * 36.,
        30.,
        false,
        true,
    );
    let size = lines
        .iter()
        .filter(|l| !l.heading && !l.minor)
        .map(|l| l.size)
        .reduce(f32::min)
        .unwrap_or(72.);
    Layout {
        lines,
        size,
        body: None,
        fits,
    }
}

// Choose breaks across the entire slide. A greedy fill leaves a single line on
// the last page of a stanza even when two equally sized parts would fit.
fn flow(p: &Page, t: Theme, profile: Profile, size: f32) -> Option<Vec<Layout>> {
    let style = Line {
        x: None,
        y: 0.,
        value: String::new(),
        size,
        weight: t.body_weight(p.chorus, false),
        heading: false,
        minor: false,
    }
    .style(t, 1.);
    let area = t.area(false, false);
    let mut rows = vec![];
    let mut stanza = false;
    for phrase in p.body.lines() {
        if phrase.trim().is_empty() {
            stanza = true;
            continue;
        }
        for (i, (value, w)) in balanced(phrase, style, area.width, true)
            .into_iter()
            .enumerate()
        {
            if w > area.width + 0.5 {
                return None;
            }
            rows.push((value, i == 0, stanza));
            stanza = false;
        }
    }
    let n = rows.len();
    if n == 0 {
        return None;
    }
    // Measure real heading and footer heights once. Each blank stanza separator
    // takes one row of space but does not count toward the visible lyric limit.
    let (probe, remaining) = measure_space(p, t, &["M".into()], size, 1.);
    if !probe.fits {
        return None;
    }
    let leading = size * area.leading;
    let capacity = 1 + ((remaining + 0.01) / leading).floor().max(0.) as usize;
    let mut cost = vec![usize::MAX; n + 1];
    let mut next = vec![n; n];
    cost[n] = 0;
    for start in (0..n).rev() {
        let mut gaps = 0;
        for end in start + 1..=n.min(start + profile.max) {
            let len = end - start;
            if len > 1 && rows[end - 1].2 {
                gaps += 1;
            }
            if len + gaps > capacity {
                break;
            }
            // A one-line variation is gentler than another page turn. Larger
            // departures from the preferred line count cost progressively more.
            let mut score = cost[end]
                + 20
                + len.abs_diff(profile.preferred).pow(2) * 2
                + len.saturating_sub(profile.preferred).pow(2) * 7;
            if len == 1 && n > 1 {
                score += 24;
            }
            if end < n {
                if !rows[end].1 {
                    score += 48;
                } else if !rows[end].2 {
                    score += 10;
                }
            }
            if score <= cost[start] {
                cost[start] = score;
                next[start] = end;
            }
        }
    }
    let mut start = 0;
    let mut parts = vec![];
    while start < n {
        let end = next[start];
        let mut text = String::new();
        for &(value, _, gap) in &rows[start..end] {
            if !text.is_empty() {
                text.push('\n');
                if gap {
                    text.push('\n');
                }
            }
            text.push_str(value);
        }
        let mut part = measure(p, t, std::slice::from_ref(&text), size, 1.);
        if !part.fits || part.body_lines().count() > profile.max {
            return None;
        }
        part.body = Some(text);
        parts.push(part);
        start = end;
    }
    Some(parts)
}

fn paginate(p: &Page, t: Theme, profile: Profile) -> Vec<Layout> {
    let mode = p.effective_mode(profile);
    if crate::service::active(p, t) {
        if mode != Mode::Responsive || !crate::service::has_design(p) {
            return vec![crate::service::measure(p, t, None)];
        }
        let at = |n: usize| {
            crate::service::measure(p, t, Some((n as f32 * 0.9, profile.minimum as f32 * 0.9)))
        };
        let full = at(profile.size);
        if full.body_lines().count() <= profile.max {
            return vec![full];
        }
        let size = largest_fitting_size(profile, |n| at(n).body_lines().count() <= profile.max);
        return vec![at(size)];
    }
    match mode {
        Mode::Fixed => return vec![fixed(p, p.font_theme(t))],
        Mode::Auto => return automatic(p, t),
        _ => {}
    }
    let can_split = mode == Mode::Responsive && p.boxes.len() == 1 && !p.media && !p.card;
    let at = |n: usize| measure(p, t, &p.boxes, n as f32 * 0.9, 1.);
    let acceptable = |l: &Layout| l.fits && l.body_lines().count() <= profile.max;
    let full = at(profile.size);
    if acceptable(&full) && (!can_split || full.body_lines().count() <= profile.preferred) {
        return vec![full];
    }
    if can_split {
        for size in [profile.size, profile.minimum] {
            if let Some(parts) = flow(p, t, profile, size as f32 * 0.9) {
                return parts;
            }
        }
    }
    // Parallel boxes and deliberate compositions must remain on the same page.
    // Prefer a readable overflow warning to silently dropping text or a translation.
    let low = largest_fitting_size(profile, |n| acceptable(&at(n)));
    let mut layout = at(low);
    let mut scale = 1.;
    while !layout.fits && scale > 0.01 {
        scale *= 0.95;
        layout = measure(p, t, &p.boxes, low as f32 * 0.9, scale);
    }
    vec![layout]
}

fn largest_fitting_size(profile: Profile, fits: impl Fn(usize) -> bool) -> usize {
    let mut low = profile.minimum;
    let mut high = profile.size;
    while low < high {
        let mid = (low + high).div_ceil(2);
        if fits(mid) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}
