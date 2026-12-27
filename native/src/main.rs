mod advent;
mod agent;
mod library;
mod view;
use library::Deck;
use rune::{App, AppSpec, Key, KeyEvent, Pixels, SharedWindowSpec, Tx};
use std::{env, path::Path};

#[derive(Clone, Copy, PartialEq)]
struct Frame {
    deck: usize,
    page: usize,
    advent: bool,
}
struct State {
    decks: Vec<Deck>,
    sky: std::cell::OnceCell<Pixels>,
    selected: Frame,
    live: Option<Frame>,
    following: bool,
    positions: Vec<usize>,
    service: Option<usize>,
    search: Option<String>,
    input: rune::TextEdit,
    kind: &'static str,
    audience_open: bool,
    strip_offset: isize,
    results: Vec<(usize, usize)>,
    cursor: usize,
}
impl State {
    fn new() -> Self {
        let root = env::var_os("MISA_LIBRARY")
            .map(Into::into)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist"));
        let decks = library::load(&root);
        let id = env::var("MISA_DECK").unwrap_or_else(|_| {
            decks
                .iter()
                .find(|d| d.id == "mass-key-ab734e1a")
                .or_else(|| decks.first())
                .expect("The library contains no slides")
                .id
                .clone()
        });
        let deck = decks
            .iter()
            .position(|d| d.id == id)
            .expect("Unknown MISA_DECK");
        let positions = decks.iter().map(Deck::first).collect::<Vec<_>>();
        let page = if let Ok(n) = env::var("MISA_SLIDE") {
            let number = n
                .parse::<usize>()
                .expect("MISA_SLIDE must be a slide number");
            decks[deck]
                .pages
                .iter()
                .position(|p| p.number == number)
                .expect("Unknown slide")
        } else {
            positions[deck]
        };
        let selected = Frame {
            deck,
            page,
            advent: true,
        };
        Self {
            decks,
            sky: Default::default(),
            selected,
            live: None,
            following: false,
            positions,
            service: None,
            search: None,
            input: rune::TextEdit::new(""),
            kind: "",
            audience_open: true,
            strip_offset: 0,
            results: vec![],
            cursor: 0,
        }
    }
    fn deck(&self) -> &Deck {
        &self.decks[self.selected.deck]
    }
    fn open(&mut self, d: usize, page: usize) {
        if self.deck().kind == "service" {
            self.service = Some(self.selected.deck)
        }
        self.positions[self.selected.deck] = self.selected.page;
        self.strip_offset = 0;
        self.selected.deck = d;
        self.selected.page = page;
        self.following = false;
        self.search = None;
    }
    fn publish(&mut self) {
        if self.audience_open && !self.deck().pages[self.selected.page].hidden {
            self.live = Some(self.selected);
            self.following = true;
        }
    }
    fn hold(&mut self) {
        self.following = false
    }
    fn blackout(&mut self) {
        self.live = None;
        self.following = false
    }
    fn go(&mut self, i: usize) {
        self.strip_offset = 0;
        self.selected.page = i;
        if self.deck().pages[i].hidden {
            self.following = false
        }
        if self.following {
            self.publish()
        }
    }
    fn step(&mut self, delta: isize) {
        if let Some(i) = self.deck().adjacent(self.selected.page, delta) {
            self.go(i)
        }
    }
    fn search(&mut self, q: String) {
        if self.search.is_none() {
            self.input = rune::TextEdit::new(&q);
            self.kind = ""
        }
        let query = library::fold(&q);
        let matches = |text: &str| query.split_whitespace().all(|w| text.contains(w));
        self.positions[self.selected.deck] = self.selected.page;
        let mut hits = vec![];
        for (id, d) in self.decks.iter().enumerate() {
            if (!self.kind.is_empty() && d.kind != self.kind) || !matches(&d.terms) {
                continue;
            }
            let title = library::fold(&d.title);
            let score = if title == query {
                0
            } else if title.starts_with(&query) {
                1
            } else if title.contains(&query) {
                2
            } else {
                3
            };
            let page = if score == 3 {
                d.pages
                    .iter()
                    .position(|p| !p.hidden && p.terms.contains(&query))
                    .or_else(|| d.pages.iter().position(|p| !p.hidden && matches(&p.terms)))
            } else {
                None
            };
            hits.push((
                score + u8::from(score == 3 && page.is_none()),
                id,
                page.unwrap_or(self.positions[id]),
            ));
        }
        hits.sort_by_key(|h| h.0);
        let mut groups = std::collections::HashSet::new();
        hits.retain(|&(_, id, _)| {
            let d = &self.decks[id];
            d.group.is_empty() || groups.insert((&d.kind, &d.group))
        });
        self.results = hits.into_iter().map(|(_, d, p)| (d, p)).collect();
        self.cursor = 0;
        self.search = Some(q)
    }
    fn resume(&mut self) {
        if let Some(i) = self.service
            && self.deck().kind != "service"
        {
            self.open(i, self.positions[i])
        }
    }
}

fn key(s: &mut State, e: &KeyEvent, tx: &mut Tx) -> bool {
    if e.mods.cmd || e.mods.ctrl || e.mods.alt {
        return false;
    }
    if s.search.is_some() {
        match &e.key {
            Key::Escape => s.search = None,
            Key::Enter => {
                if let Some(&(d, p)) = s.results.get(s.cursor) {
                    s.open(d, p)
                }
            }
            Key::Down => s.cursor = (s.cursor + 1).min(s.results.len().saturating_sub(1)),
            Key::Up => s.cursor = s.cursor.saturating_sub(1),
            _ => return false,
        }
    } else {
        match &e.key {
            Key::Right | Key::Down | Key::PageDown => s.step(1),
            Key::Left | Key::Up | Key::PageUp => s.step(-1),
            Key::Text(t) => match t.to_lowercase().as_str() {
                "/" => {
                    s.search(String::new());
                    tx.focus_when_shown("query", false)
                }
                "f" => s.publish(),
                "b" => s.blackout(),
                "h" => s.hold(),
                " " => s.step(1),
                "r" => s.resume(),
                _ => return false,
            },
            _ => return false,
        }
    }
    reveal(s, tx);
    true
}
fn reveal(s: &State, tx: &mut Tx) {
    if s.search.is_some() {
        tx.scroll_into_view(format!("result-{}", s.cursor))
    }
    if s.search.is_none()
        && let Some((i, _)) = s
            .deck()
            .timeline()
            .into_iter()
            .rev()
            .find(|(i, _)| *i <= s.selected.page)
    {
        tx.scroll_into_view(format!("cue-{i}"))
    }
}

fn audience_window() -> SharedWindowSpec<State> {
    SharedWindowSpec::new("audience", "Misa · Audience", (1280., 720.), view::audience)
        .on_close_request(|s: &mut State, _| {
            s.audience_open = false;
            s.blackout();
            rune::CloseResponse::Close
        })
}
fn main() {
    let spec = AppSpec {
        min_size: Some((960., 640.)),

        scenes: &[
            ("live", State::publish),
            ("black", State::blackout),
            ("library", |s| s.search("Adeste".into())),
        ],
        ..AppSpec::new("Misa", (1360., 840.), State::new, view::presenter)
    };
    let mut app = App::new(spec).on_key_capture(key);
    if env::args().nth(1).as_deref() == Some("rehearse") {
        return agent::run(app, env::args().skip(2));
    }
    app.shared_window(audience_window());
    app.run();
}
