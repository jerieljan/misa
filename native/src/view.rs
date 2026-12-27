use super::{
    Frame, State,
    layout::{Theme, pages},
};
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

#[cfg(not(target_arch = "wasm32"))]
pub fn fit(p: &super::library::Page, t: Theme) -> (f32, usize) {
    let layouts = pages(p, t);
    (
        layouts.iter().map(|l| l.size).fold(f32::MAX, f32::min),
        layouts.iter().map(|l| l.lines.len()).sum(),
    )
}
fn themes(current: Theme) -> El {
    let mut group = row().role("radiogroup").label("Theme").gap(3.);
    for (theme, name) in Theme::ALL
        .into_iter()
        .zip(["Paper", "Ink", "Advent", "Contrast"])
    {
        group = group.child(
            button(theme.id(), name, move |s| s.theme(theme))
                .px(8.)
                .fill(c(if current == theme { 0x425775 } else { PANEL }))
                .role("radio")
                .checked(current == theme),
        );
    }
    group
}
fn position(f: Frame, d: &super::Deck) -> String {
    let p = &d.pages[f.page];
    let count = pages(p, f.theme).len();
    if count > 1 {
        format!("{} · Part {} / {}", p.number, f.part + 1, count)
    } else {
        format!("{} / {}", p.number, d.pages.len())
    }
}
fn slide(s: &State, f: Frame, w: f32, slot: &str) -> El {
    let p = &s.frame_deck(f).pages[f.page];
    let t = f.theme;
    let scale = w / 1600.;
    let h = 900. * scale;
    let root = col().size(w, h).clip_soft(0.);
    let mut screen = match t {
        Theme::Paper => root.linear_gradient(
            165f32.to_radians(),
            [(0.32, Color::WHITE), (1., c(0xededed))],
        ),
        Theme::Ink => root.linear_gradient(
            165f32.to_radians(),
            [(0., c(0x141414)), (0.72, Color::BLACK)],
        ),
        Theme::Advent => root.child(
            el().key(format!("{slot}-sky"))
                .absolute(0., 0.)
                .size(w, h)
                .pixels_fit(s.sky.get_or_init(super::advent::sky), SurfaceFit::Fill),
        ),
        Theme::Contrast => root.fill(Color::BLACK),
    };
    for (i, line) in pages(p, t)[f.part].lines.iter().enumerate() {
        let color = match t {
            Theme::Paper => Color::BLACK,
            Theme::Advent if line.heading || line.minor => c(GOLD),
            _ => Color::WHITE,
        };
        let mut band = row()
            .key(format!("{slot}-line-{i}"))
            .absolute(88. * scale, line.y * scale)
            .w(1424. * scale);
        if !t.plain() || p.boxes.len() > 10 {
            band = band.justify_center()
        } else if p.card {
            band = band.justify_end()
        }
        screen = screen.child(
            band.child(
                text(line.value.clone())
                    .font(line.style(t, scale).lh(line.size * 1.1 * scale))
                    .color(color),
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
                .px(if w < 460. { 4. } else { 12. })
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
        .padding(if w < 460. { 10. } else { 20. })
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
            if w < 460. {
                format!("{} results", s.results.len())
            } else {
                format!(
                    "{} results      ↑ ↓  Select      Enter  Preview      Esc  Close",
                    s.results.len()
                )
            },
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
    let panel = panel.child(list);
    if w < 820. {
        return panel.min_h(0.);
    }
    let width = w * 0.38;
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
            part: 0,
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
    if w < 940. || h < 530. {
        return compact(s, w, h);
    }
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
    #[cfg(target_arch = "wasm32")]
    {
        bar = bar.child(button("open-display", "Open display", |_| {
            super::web::open_display()
        }));
    }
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
        bar = bar.child(themes(f.theme));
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
        let live = s.live.is_some_and(|live| {
            s.frame_deck(live).id == deck.id
                && deck.pages[i..end]
                    .iter()
                    .any(|p| p.number == s.frame_deck(live).pages[live.page].number)
        });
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
        .child(label(position(f, deck), 14., MUTED))
        .child(button("next", "→", |s| s.step(1)).label("Next slide"))
        .child(space());
    if !s.audience_open && cfg!(target_arch = "wasm32") {
        controls = controls.child(label("Disconnected", 14., LIVE))
    } else if !s.audience_open {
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
                        Frame {
                            page: i,
                            part: if i == f.page { f.part } else { 0 },
                            ..f
                        },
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
                        s.frame_deck(l).title,
                        s.frame_deck(l).pages[l.page].number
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
                        if cfg!(target_arch = "wasm32") {
                            "Disconnected"
                        } else {
                            "Window closed"
                        }
                    },
                    14.,
                    MUTED,
                )),
        )
    };
    rail = rail
        .child(button("blackout", "Black screen    B", State::blackout))
        .child(label("Up next", 16., GOLD));
    if let Some((i, part)) = s.adjacent(1) {
        rail = rail.child(
            label(
                pages(&deck.pages[i], f.theme)[part]
                    .body
                    .as_deref()
                    .and_then(|b| b.lines().next())
                    .unwrap_or(deck.pages[i].excerpt()),
                16.,
                WHITE,
            )
            .key("up-next")
            .role("button")
            .focusable(true)
            .hover(c(RAISED))
            .wrap()
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.step(1);
                super::reveal(s, tx)
            }),
        );
    } else {
        rail = rail.child(label("End of presentation", 14., MUTED))
    }
    if p.media {
        rail = rail.child(label("Original media omitted", 14., GOLD).key("media"))
    }
    if pages(p, f.theme)[f.part].size < 40. {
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

// Keep projection controls on screen when the presenter shares a small laptop
// screen with another app. The long cue list scrolls independently.
fn compact(s: &State, w: f32, h: f32) -> El {
    let f = s.selected;
    let d = s.deck();
    let p = &d.pages[f.page];
    let mut header = row()
        .items_center()
        .gap(8.)
        .child(label("✦ Misa", 17., GOLD))
        .child(space());
    if s.search.is_some() {
        header = header.child(button("close", "Close", |s| s.search = None));
    } else {
        header = header.child(
            control("find", "Library").on_press(|s: &mut State, tx: &mut Tx| {
                s.search(String::new());
                tx.focus_when_shown("query", false)
            }),
        );
        #[cfg(target_arch = "wasm32")]
        {
            header = header.child(button("open-display", "Display", |_| {
                super::web::open_display()
            }))
        }
    }
    header = header.child(button("blackout", "Black", State::blackout));
    let root = col()
        .w_full()
        .h_full()
        .padding(10.)
        .gap(10.)
        .fill(c(INK))
        .child(header);
    if s.search.is_some() {
        return root.child(library(s, w - 20.));
    }
    let width = (w - 20.).min((h - 226.).max(64.) * 16. / 9.).max(1.);
    let mut actions = row()
        .gap(6.)
        .items_center()
        .child(button("previous", "←", |s| s.step(-1)).label("Previous slide"))
        .child(label(position(f, d), 13., MUTED))
        .child(button("next", "→", |s| s.step(1)).label("Next slide"))
        .child(space());
    actions = actions.child(if !s.audience_open {
        label("Disconnected", 14., LIVE)
    } else if p.hidden {
        label("Hidden", 14., GOLD)
    } else if s.following {
        button("hold", "Hold output", State::hold)
    } else {
        button("publish", "Go live", State::publish).fill(c(0x206450))
    });
    let mut options = col().gap(8.).child(themes(f.theme));
    if s.service.is_some() && d.kind != "service" {
        options = options.child(button("resume", "Return to service", State::resume))
    }
    let mut cues = col()
        .min_h(0.)
        .grow(1.)
        .gap(6.)
        .scroll(ScrollSpec::default())
        .child(options);
    if p.media || pages(p, f.theme)[f.part].size < 40. {
        cues = cues.child(label(
            format!(
                "{} {}",
                if p.media {
                    "Original media omitted"
                } else {
                    ""
                },
                if pages(p, f.theme)[f.part].size < 40. {
                    "Small text"
                } else {
                    ""
                }
            ),
            13.,
            GOLD,
        ))
    }
    if !p.notes.is_empty() {
        cues = cues.child(label(&p.notes, 14., MUTED).wrap())
    }
    for (i, name) in d.timeline() {
        cues = cues.child(button(
            &format!("cue-{i}"),
            &format!("{}    {}", d.pages[i].number, name),
            move |s| s.go(i),
        ))
    }
    let output = s
        .live
        .map(|live| {
            let deck = s.frame_deck(live);
            format!(
                "●  Audience   {} · {}",
                deck.title, deck.pages[live.page].number
            )
        })
        .unwrap_or_else(|| "Audience   Black screen".into());
    root.child(label(output, 14., if s.live.is_some() { LIVE } else { MUTED }).truncate())
        .child(
            label(
                format!(
                    "{}   {}",
                    if s.following { "Live" } else { "Preview" },
                    d.title
                ),
                16.,
                WHITE,
            )
            .truncate(),
        )
        .child(row().center().child(slide(s, f, width, "preview")))
        .child(actions)
        .child(cues)
}
