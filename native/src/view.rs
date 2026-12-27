use super::{Frame, State, library::Page};
use rune::{Color, Cx, El, ScrollSpec, SurfaceFit, TextStyle, Tx, col, el, row, text, tok::motion};
const INK: u32 = 0x10151d;
const PANEL: u32 = 0x19212d;
const RAISED: u32 = 0x293749;
const WHITE: u32 = 0xf7f6f2;
const MUTED: u32 = 0xa9b9cd;
const GOLD: u32 = 0xffd497;
const LIVE: u32 = 0xff897f;
fn c(v: u32) -> Color {
    Color::srgb(v)
}
fn label(t: impl Into<String>, size: f32, color: u32) -> El {
    text(t.into())
        .font(TextStyle::new(size, 500.))
        .color(c(color))
}
fn button(id: &str, name: &str, action: impl Fn(&mut State) + 'static) -> El {
    control(id, name).on_press(move |s: &mut State, tx: &mut Tx| {
        action(s);
        super::reveal(s, tx)
    })
}
fn control(id: &str, name: &str) -> El {
    row()
        .key(id.to_owned())
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .center()
        .h(36.)
        .px(12.)
        .radius(7.)
        .fill(c(RAISED))
        .hover(c(0x40526b))
        .press(c(0x536883))
        .motion(motion::SNAPPY)
        .child(label(name, 14., WHITE).truncate())
}
fn space() -> El {
    el().grow(1.)
}

pub struct Line {
    value: String,
    size: f32,
    accent: bool,
}
pub fn fit(page: &Page) -> (f32, usize) {
    let (lines, size) = compose(page);
    (*size, lines.len())
}
fn typeface(size: f32, accent: bool) -> TextStyle {
    if accent {
        TextStyle::new(size, 500.)
    } else {
        TextStyle::new(size, 400.).family(rune::tok::Family::Named(
            "Georgia, Times New Roman, DejaVu Serif",
        ))
    }
}
// Keep authored breaks. Within each line, find the narrowest measure that
// preserves its line count so the last word rarely sits on its own.
fn balanced(value: &str, style: TextStyle) -> Vec<(&str, f32)> {
    let mut result = Vec::new();
    for line in value.lines() {
        if line.trim().is_empty() {
            result.push(("", 0.));
            continue;
        }
        let mut runs = rune_text::measure_lines(line, style, Some(1390.));
        if runs.len() > 1 {
            let (mut lo, mut hi) = (0., 1390.);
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
        if runs.len() == 2 {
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
                if a.max(b) <= 1390. && a.max(b) < best {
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
fn compose(page: &Page) -> &(Vec<Line>, f32) {
    page.layout.get_or_init(|| layout(page))
}
fn layout(page: &Page) -> (Vec<Line>, f32) {
    let mut size = if page.body.is_empty() || page.body.chars().count() < 34 {
        89.
    } else {
        72.
    };
    loop {
        let mut lines = Vec::new();
        let mut height = 0.;
        let mut width = 0f32;
        for (value, scale, accent) in [
            (
                &page.heading,
                if page.body.is_empty() { 1. } else { 0.54 },
                !page.body.is_empty(),
            ),
            (&page.body, 1., false),
            (&page.footer, 0.51, true),
        ] {
            let px = size * scale;
            for (value, w) in balanced(value, typeface(px, accent)) {
                lines.push(Line {
                    value: value.to_owned(),
                    size: if value.is_empty() { px * 0.42 } else { px },
                    accent,
                });
                width = width.max(w);
                height += px * 1.26 * if value.is_empty() { 0.42 } else { 1. };
            }
        }
        if (height <= 512. && width <= 1400.) || size <= 1. {
            return (lines, size);
        }
        size = (size - 2.).min(size * 0.95).max(1.);
    }
}
fn slide(s: &State, f: Frame, w: f32, slot: &str) -> El {
    let p = &s.decks[f.deck].pages[f.page];
    let h = w * 9. / 16.;
    let mut screen = col().size(w, h).center().fill(Color::BLACK).clip_soft(0.);
    if f.advent {
        screen = screen.child(
            el().key(format!("{slot}-sky"))
                .absolute(0., 0.)
                .size(w, h)
                .pixels_fit(s.sky.get_or_init(super::advent::sky), SurfaceFit::Fill),
        )
    }
    let (lines, _) = compose(p);
    for (index, line) in lines.iter().enumerate() {
        let size = line.size * w / 1600.;
        screen = screen.child(
            row()
                .key(format!("{slot}-line-{index}"))
                .center()
                .h(size * 1.26)
                .child(
                    label(
                        &line.value,
                        size,
                        if line.accent && f.advent { GOLD } else { WHITE },
                    )
                    .font(typeface(size, line.accent)),
                ),
        );
    }
    screen
}
pub fn audience(s: &State, cx: &mut Cx<State>) -> El {
    let (w, h) = cx.window_size();
    let mut root = col()
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK)
        .on_double_press(|_: &mut State, tx: &mut Tx| tx.toggle_full_screen());
    if let Some(f) = s.live {
        root = root.child(slide(s, f, w.min(h * 16. / 9.), "audience").key("output"))
    }
    root
}
fn library(s: &State, w: f32) -> El {
    let mut filters = row().gap(4.);
    for (kind, name) in [
        ("", "All"),
        ("song", "Songs"),
        ("service", "Services"),
        ("prayer", "Prayers"),
        ("event", "Events"),
    ] {
        filters = filters.child(
            control(&format!("kind-{name}"), name)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.kind = kind;
                    s.search(s.input.text.to_string());
                    tx.focus("query", false);
                    super::reveal(s, tx)
                })
                .fill(c(if kind == s.kind { 0x206450 } else { RAISED })),
        );
    }
    let panel = col()
        .h_full()
        .min_w(0.)
        .grow(1.)
        .gap(6.)
        .padding(20.)
        .fill(c(PANEL))
        .child(
            rune::text_input(&s.input, TextStyle::new(21., 500.))
                .key("query")
                .label("Search library")
                .single_line()
                .autofocus()
                .w_full()
                .h(40.)
                .color(c(WHITE))
                .placeholder("Find a presentation", c(MUTED))
                .on_edit(|s: &mut State| &mut s.input)
                .on_input_change(|s: &mut State, tx: &mut Tx| {
                    s.search(s.input.text.to_string());
                    tx.scroll_into_view("result-0")
                }),
        )
        .child(filters)
        .child(label(
            format!(
                "{} results      ↑ ↓  Select      Enter  Preview      Esc  Close",
                s.results.len()
            ),
            14.,
            MUTED,
        ));
    let mut list = col()
        .key("results")
        .grow(1.)
        .min_h(0.)
        .gap(6.)
        .scroll(ScrollSpec::default());
    for (i, &(d, p)) in s.results.iter().enumerate() {
        let deck = &s.decks[d];
        list = list.child(
            col()
                .key(format!("result-{i}"))
                .role("button")
                .label(deck.title.clone())
                .radius(6.)
                .px(14.)
                .h(58.)
                .justify_center()
                .gap(3.)
                .fill(c(if s.cursor == i { RAISED } else { PANEL }))
                .hover(c(RAISED))
                .child(label(&deck.title, 17., WHITE).truncate())
                .child(
                    label(
                        format!(
                            "{}   /   {}   ·   {}",
                            deck.source,
                            deck.pages[p].number,
                            deck.pages[p].excerpt()
                        ),
                        13.,
                        MUTED,
                    )
                    .truncate(),
                )
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.open(d, p);
                    super::reveal(s, tx)
                }),
        );
    }
    let width = w * 0.38;
    let panel = panel.child(list);
    let mut detail = col()
        .h_full()
        .min_h(0.)
        .w(width + 40.)
        .padding(20.)
        .gap(14.)
        .scroll(ScrollSpec::default());
    if let Some(&(deck, page)) = s.results.get(s.cursor) {
        let f = Frame {
            deck,
            page,
            ..s.selected
        };
        detail = detail
            .child(label("Preview", 16., GOLD))
            .child(slide(s, f, width, "result"))
            .child(label(&s.decks[deck].title, 18., WHITE).wrap())
            .child(button(
                "open-result",
                "Open in preview    Enter",
                move |s| s.open(deck, page),
            ));
    }
    if let Some(&(d, _)) = s.results.get(s.cursor) {
        let selected = &s.decks[d];
        if !selected.group.is_empty()
            && s.decks.iter().any(|v| {
                v.id != selected.id && v.group == selected.group && v.kind == selected.kind
            })
        {
            for (id, v) in s
                .decks
                .iter()
                .enumerate()
                .filter(|(_, v)| v.group == selected.group && v.kind == selected.kind)
            {
                detail = detail.child(button(
                    &format!("version-{id}"),
                    &format!(
                        "{} · {}",
                        v.pages.len(),
                        v.source.rsplit('/').next().unwrap_or("")
                    ),
                    move |s| s.open(id, s.positions[id]),
                ));
            }
        }
    }
    if let Some(f) = s.live {
        detail = detail.child(label("●  Audience", 16., LIVE)).child(slide(
            s,
            f,
            width * 0.52,
            "library-monitor",
        ));
    }
    row()
        .key("library")
        .grow(1.)
        .min_h(0.)
        .child(panel)
        .child(detail)
}

pub fn presenter(s: &State, cx: &mut Cx<State>) -> El {
    let (w, h) = cx.window_size();
    let f = s.selected;
    let deck = s.deck();
    let p = &deck.pages[f.page];
    let mut bar = row()
        .h(66.)
        .px(20.)
        .items_center()
        .gap(12.)
        .fill(c(PANEL))
        .child(label("✦  Misa", 21., GOLD))
        .child(
            control("find", "Library    /").on_press(|s: &mut State, tx: &mut Tx| {
                s.search(String::new());
                tx.focus_when_shown("query", false)
            }),
        );
    if s.search.is_some() {
        bar = bar
            .child(space())
            .child(button("blackout", "Black screen", State::blackout))
            .child(button("close", "Close    Esc", |s| s.search = None));
    } else {
        bar = bar.child(label(&deck.title, 20., WHITE).truncate());
        if !deck.group.is_empty() {
            let versions = s
                .decks
                .iter()
                .enumerate()
                .filter(|(_, d)| d.group == deck.group)
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            if versions.len() > 1 {
                let current = versions.iter().position(|i| *i == f.deck).unwrap();
                let next = versions[(current + 1) % versions.len()];
                bar = bar.child(button(
                    "version",
                    &format!("Version {} / {}", current + 1, versions.len()),
                    move |s| s.open(next, s.positions[next]),
                ));
            }
        }
        bar = bar.child(space());
        if s.service.is_some() && deck.kind != "service" {
            bar = bar.child(button("resume", "Return to service    R", State::resume))
        }
        bar = bar.child(button(
            "theme",
            if f.advent {
                "✦   Advent"
            } else {
                "High contrast"
            },
            |s| {
                s.selected.advent = !s.selected.advent;
                s.following = false
            },
        ));
    }
    let root = col().w_full().h_full().fill(c(INK)).child(bar);
    if s.search.is_some() {
        return root.child(library(s, w));
    }
    let left = (w * 0.18).clamp(182., 310.);
    let right = (w * 0.23).clamp(226., 430.);
    let mid = (w - left - right - 64.).max(1.);
    let sw = mid.min((h - 336.) * 16. / 9.).max(1.);
    let mut timeline = col()
        .key("timeline")
        .w(left)
        .h_full()
        .gap(4.)
        .padding(12.)
        .fill(c(PANEL))
        .scroll(ScrollSpec::default())
        .child(
            label(
                if deck.kind == "service" {
                    "Order of service"
                } else {
                    "Sections"
                },
                16.,
                WHITE,
            )
            .h(33.),
        );
    let cues = deck.timeline();
    for (n, (i, name)) in cues.iter().enumerate() {
        let i = *i;
        let end = cues.get(n + 1).map_or(deck.pages.len(), |v| v.0);
        let selected = (i..end).contains(&f.page);
        let live = s
            .live
            .is_some_and(|live| live.deck == f.deck && (i..end).contains(&live.page));
        timeline = timeline.child(
            row()
                .key(format!("cue-{i}"))
                .role("button")
                .label(name.clone())
                .focusable(true)
                .h(40.)
                .px(8.)
                .items_center()
                .gap(9.)
                .radius(6.)
                .fill(c(if selected { RAISED } else { PANEL }))
                .hover(c(RAISED))
                .motion(motion::SNAPPY)
                .child(
                    label(
                        if live {
                            "●".into()
                        } else {
                            deck.pages[i].number.to_string()
                        },
                        13.,
                        if live { LIVE } else { MUTED },
                    )
                    .w(24.),
                )
                .child(label(name, 14., if selected { GOLD } else { WHITE }).truncate())
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.go(i);
                    super::reveal(s, tx)
                }),
        );
    }
    let mut controls = row()
        .items_center()
        .gap(8.)
        .child(button("previous", "←", |s| s.step(-1)).label("Previous slide"))
        .child(label(
            format!("{} / {}", p.number, deck.pages.len()),
            14.,
            MUTED,
        ))
        .child(button("next", "→", |s| s.step(1)).label("Next slide"))
        .child(space());
    if !s.audience_open {
        controls = controls.child(control("reopen", "Reopen audience").on_press(
            |s: &mut State, tx: &mut Tx| {
                tx.open_shared_window(super::audience_window());
                s.audience_open = true;
            },
        ))
    } else if !p.hidden && !s.following {
        controls =
            controls.child(button("publish", "Go live    F", State::publish).fill(c(0x206450)));
    } else if p.hidden {
        controls = controls.child(label("Hidden", 16., LIVE))
    } else {
        controls = controls.child(button("hold", "Hold output    H", State::hold))
    }
    let mut center = col()
        .w(mid)
        .h_full()
        .gap(12.)
        .py(18.)
        .child(
            row()
                .items_center()
                .gap(12.)
                .child(label(
                    if s.following { "●  Live" } else { "Preview" },
                    17.,
                    if s.following { LIVE } else { WHITE },
                ))
                .child(label(&p.section, 14., GOLD).truncate()),
        )
        .child(
            col()
                .grow(1.)
                .center()
                .child(slide(s, f, sw, "preview").key("preview")),
        )
        .child(controls);
    let mut strip = row().gap(8.);
    let count = ((mid / 115.).floor() as usize).max(1);
    let start = f
        .page
        .saturating_sub(count / 2)
        .saturating_add_signed(s.strip_offset)
        .min(deck.pages.len().saturating_sub(count));
    strip = strip.on_wheel(move |s: &mut State, e, _| {
        let delta = if e.dx.abs() > e.dy.abs() { e.dx } else { e.dy };
        let base = s.selected.page.saturating_sub(count / 2);
        let end = s.deck().pages.len().saturating_sub(count);
        let pos = base.saturating_add_signed(s.strip_offset).min(end);
        s.strip_offset =
            pos.saturating_add_signed(delta.signum() as isize).min(end) as isize - base as isize;
        true
    });
    let tw = (mid + 8.) / count as f32 - 8.;
    for (i, page) in deck.pages.iter().enumerate().skip(start).take(count) {
        strip = strip.child(
            col()
                .key(format!("slide-{}", page.number))
                .role("button")
                .label(format!("Slide {}", page.number))
                .focusable(true)
                .gap(5.)
                .child(
                    slide(
                        s,
                        Frame { page: i, ..f },
                        tw,
                        &format!("slide-{}", page.number),
                    )
                    .border(2., if i == f.page { c(GOLD) } else { c(RAISED) })
                    .motion(motion::SNAPPY),
                )
                .child(
                    label(
                        format!(
                            "{}  {}",
                            page.number,
                            if page.hidden { "Hidden" } else { &page.section }
                        ),
                        12.,
                        if i == f.page { GOLD } else { MUTED },
                    )
                    .w(tw)
                    .truncate(),
                )
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.go(i);
                    super::reveal(s, tx)
                }),
        );
    }
    if (start..start + count).contains(&f.page) {
        strip = strip.child(
            el().key("playhead")
                .absolute((f.page - start) as f32 * (tw + 8.), -5.)
                .size(tw, 3.)
                .radius(1.5)
                .fill(c(GOLD))
                .frame_motion(rune::Curve::tween(0.16, rune::Easing::EASE_OUT)),
        );
    }
    center = center.child(strip);
    let mut rail = col()
        .w(right)
        .h_full()
        .py(18.)
        .gap(12.)
        .scroll(ScrollSpec::default())
        .child(label(
            if s.live.is_some() {
                "●  Audience"
            } else {
                "Audience"
            },
            17.,
            if s.live.is_some() { LIVE } else { WHITE },
        ));
    rail = if let Some(l) = s.live {
        rail.child(slide(s, l, right, "monitor").key("monitor"))
            .child(
                label(
                    format!(
                        "{}  ·  {}",
                        s.decks[l.deck].title, s.decks[l.deck].pages[l.page].number
                    ),
                    14.,
                    MUTED,
                )
                .key("monitor-caption")
                .truncate(),
            )
    } else {
        rail.child(
            col()
                .key("monitor-black")
                .size(right, right * 9. / 16.)
                .center()
                .fill(Color::BLACK)
                .child(label(
                    if s.audience_open {
                        "Black screen"
                    } else {
                        "Window closed"
                    },
                    14.,
                    MUTED,
                )),
        )
    };
    rail = rail
        .child(button("blackout", "Black screen    B", State::blackout))
        .child(label("Up next", 16., GOLD));
    if let Some(i) = deck.adjacent(f.page, 1) {
        rail = rail.child(
            label(deck.pages[i].excerpt(), 16., WHITE)
                .key("up-next")
                .role("button")
                .focusable(true)
                .hover(c(RAISED))
                .wrap()
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.go(i);
                    super::reveal(s, tx)
                }),
        );
    } else {
        rail = rail.child(label("End of presentation", 14., MUTED))
    }
    if p.media {
        rail = rail.child(label("Original media omitted", 14., GOLD).key("media"))
    }
    if compose(p).1 < 40. {
        rail = rail.child(label("Small text · review fit", 14., GOLD).key("fit"))
    }
    if !p.notes.is_empty() {
        rail = rail
            .child(label("Presenter notes", 16., GOLD).key("notes-heading"))
            .child(label(&p.notes, 14., MUTED).key("notes").wrap())
    }
    root.child(
        row()
            .grow(1.)
            .min_h(0.)
            .gap(22.)
            .child(timeline)
            .child(center)
            .child(rail),
    )
}
