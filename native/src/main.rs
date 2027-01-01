mod adoration;
mod advent;
mod ember;
mod gaudete;
mod layout;
mod lent;
mod library_theme;
mod marian;
mod missal;
mod olive;
mod parol;
mod projection;
mod readability;
mod service;
mod spring;
mod theme;
mod vigil;
use readability::Profile;
use theme::Theme;
#[cfg(not(target_arch = "wasm32"))]
const FONTS: &[&[u8]] = &[
    include_bytes!("../../themes/inter-latin.woff2"),
    include_bytes!("../../themes/SourceSerif4.ttf"),
    include_bytes!("../../themes/AlloVariable.ttf"),
    include_bytes!("../../themes/Bitter.ttf"),
    include_bytes!("../../themes/LexendDeca.ttf"),
];
#[cfg(target_arch = "wasm32")]
const FONTS: &[&[u8]] = &[include_bytes!("../../themes/inter-latin.woff2")];
#[cfg(not(target_arch = "wasm32"))]
mod agent;
#[cfg(not(target_arch = "wasm32"))]
mod config;
mod library;
mod view;
#[cfg(target_arch = "wasm32")]
mod web;
use library::Deck;
#[cfg(not(target_arch = "wasm32"))]
use rune::SharedWindowSpec;
use rune::{App, AppSpec, Key, KeyEvent, Pixels, Tx};
#[cfg(not(target_arch = "wasm32"))]
use std::{env, path::Path};

#[derive(Clone, Copy, PartialEq)]
struct Frame {
    deck: usize,
    page: usize,
    theme: Theme,
    profile: Profile,
    part: usize,
}
#[derive(Clone, Copy, PartialEq)]
enum Transition {
    None,
    Crossfade,
    Wipe,
    MagicMove,
}

impl Transition {
    const ALL: [Self; 4] = [Self::None, Self::Crossfade, Self::Wipe, Self::MagicMove];

    fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Crossfade => "Crossfade",
            Self::Wipe => "Gradient wipe",
            Self::MagicMove => "Magic Move",
        }
    }

    fn parse(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|t| t.name() == value)
            .unwrap_or(Self::None)
    }
}

struct Outgoing {
    frame: Option<Frame>,
    remote: Option<Deck>,
    effect: Transition,
    started: std::cell::OnceCell<i64>,
    // The slider can change again before the previous resize has settled.
    interrupted: Vec<layout::Line>,
    displayed: std::cell::RefCell<Vec<layout::Line>>,
}

impl Outgoing {
    fn new(
        frame: Option<Frame>,
        remote: Option<Deck>,
        effect: Transition,
        previous: Option<Self>,
    ) -> Self {
        Self {
            frame,
            remote,
            effect,
            started: Default::default(),
            interrupted: previous
                .map(|old| old.displayed.into_inner())
                .unwrap_or_default(),
            displayed: Default::default(),
        }
    }
}

// A server snapshot remains independent of the searchable library, even after a rebuild.
const REMOTE_DECK: usize = usize::MAX;
#[derive(Clone, Copy, PartialEq)]
enum Playback {
    Preview,
    Live,
    Following,
}

struct SlideJump {
    digits: String,
    expires_ms: i64,
}

struct State {
    decks: Vec<Deck>,
    remote: Option<Deck>,
    art: [std::cell::OnceCell<Option<Pixels>>; service::ARTWORK_FILES.len()],
    backgrounds: std::collections::HashMap<Theme, std::cell::OnceCell<Pixels>>,
    library_art: Vec<std::cell::OnceCell<Option<Pixels>>>,
    // Keep the operator’s choice across slides that temporarily fall back to Ink.
    preferred_theme: Theme,
    selected: Frame,
    jump: Option<SlideJump>,
    settings_open: bool,
    theme_preview: Option<Theme>,
    save_failed: bool,
    live: Option<Frame>,
    transition: Transition,
    preview_outgoing: Option<Outgoing>,
    live_outgoing: Option<Outgoing>,
    playback: Playback,
    positions: Vec<usize>,
    service: Option<Frame>,
    search: Option<String>,
    input: rune::TextEdit,
    kind: &'static str,
    audience_open: bool,
    #[cfg(target_arch = "wasm32")]
    displays: usize,
    strip_offset: isize,
    results: Vec<(usize, usize)>,
    cursor: usize,
    collapsed: std::collections::HashSet<(usize, String)>,
    show_hidden: bool,
}
#[cfg(not(target_arch = "wasm32"))]
fn artwork_dir(library_root: &Path, config: &config::Config) -> Option<std::path::PathBuf> {
    let explicit = env::var_os("MISA_ARTWORK")
        .map(std::path::PathBuf::from)
        .or_else(|| config.artwork.clone());
    let parent = library_root.parent();
    [
        explicit,
        config.data.as_ref().map(|p| p.join("artwork")),
        config.data.as_ref().map(|p| p.join("themes/service")),
        Some(library_root.join("artwork")),
        parent.map(|p| p.join("artwork")),
        parent.map(|p| p.join("themes/service")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_dir())
}

impl State {
    #[cfg(not(target_arch = "wasm32"))]
    fn new() -> Self {
        let library_override = env::var_os("MISA_LIBRARY");
        let mut config = config::Config::load();
        if library_override.is_some() {
            config.data = None;
            config.artwork = None;
        }
        let root = library_override
            .map(Into::into)
            .or_else(|| config.compiled_library())
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist"));
        let art = artwork_dir(&root, &config);
        service::init_from_dir(art.as_deref());
        library_theme::init(&std::fs::read_to_string(root.join("themes.json")).unwrap_or_default());
        let decks = library::load(&root);
        let mut state = Self::from_decks(decks);
        let decks = &state.decks;
        let deck = if let Ok(id) = env::var("MISA_DECK") {
            decks
                .iter()
                .position(|d| d.id == id)
                .expect("Unknown MISA_DECK")
        } else {
            state.selected.deck
        };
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
            state.positions[deck]
        };
        if let Ok(name) = env::var("MISA_THEME") {
            state.preferred_theme = Theme::startup(&name)
        } else if let Some(name) = config.desktop_theme {
            state.preferred_theme = Theme::startup(&name);
        }
        state.selected.deck = deck;
        state.selected.page = page;
        state.selected.theme = state.preferred_theme.for_page(&decks[deck].pages[page]);
        state
    }
    fn from_decks(decks: Vec<Deck>) -> Self {
        let deck = decks
            .iter()
            .position(|d| d.kind == "service" && d.collection())
            .or_else(|| decks.iter().position(|d| d.kind == "service"))
            .unwrap_or(0);
        let positions = decks.iter().map(Deck::first).collect::<Vec<_>>();
        let page = positions.get(deck).copied().unwrap_or(0);
        let selected = Frame {
            deck,
            page,
            theme: Theme::Ink,
            profile: Profile::load(),
            part: 0,
        };
        Self {
            decks,
            remote: None,
            art: Default::default(),
            backgrounds: Theme::STANDARD
                .into_iter()
                .chain(library_theme::all())
                .map(|t| (t, Default::default()))
                .collect(),
            library_art: library_theme::all().map(|_| Default::default()).collect(),
            preferred_theme: selected.theme,
            selected,
            settings_open: false,
            theme_preview: None,
            save_failed: false,
            live: None,
            transition: Transition::Wipe,
            preview_outgoing: None,
            live_outgoing: None,
            playback: Playback::Preview,
            positions,
            service: None,
            jump: None,
            search: None,
            input: rune::TextEdit::new(""),
            kind: "",
            audience_open: !cfg!(target_arch = "wasm32"),
            #[cfg(target_arch = "wasm32")]
            displays: 0,
            strip_offset: 0,
            results: vec![],
            cursor: 0,
            collapsed: Default::default(),
            show_hidden: false,
        }
    }
    fn frame_deck(&self, f: Frame) -> &Deck {
        if f.deck == REMOTE_DECK {
            self.remote.as_ref().unwrap()
        } else {
            &self.decks[f.deck]
        }
    }
    fn deck(&self) -> &Deck {
        &self.decks[self.selected.deck]
    }
    fn pending_jump(&self, now: i64) -> Option<&SlideJump> {
        self.jump.as_ref().filter(|jump| now < jump.expires_ms)
    }
    fn select(&mut self, mut frame: Frame) {
        frame.theme = self
            .preferred_theme
            .for_page(&self.decks[frame.deck].pages[frame.page]);
        self.jump = None;
        if frame == self.selected {
            return;
        }
        self.preview_outgoing = (self.transition != Transition::None).then(|| {
            Outgoing::new(
                Some(self.selected),
                None,
                self.transition,
                self.preview_outgoing.take(),
            )
        });
        self.selected = frame;
        if self.deck().collection() {
            self.collapsed.remove(&(
                frame.deck,
                self.deck().pages[frame.page].section_group.clone(),
            ));
        }
    }
    fn open(&mut self, d: usize, page: usize) {
        if self.search.is_some() && self.kind == "sections" && d == self.selected.deck {
            self.search = None;
            self.go(page);
            return;
        }
        self.open_at(d, page, 0)
    }
    fn open_at(&mut self, d: usize, page: usize, part: usize) {
        if self.deck().kind == "service" {
            self.service = Some(self.selected)
        }
        self.positions[self.selected.deck] = self.selected.page;
        self.strip_offset = 0;
        self.select(Frame {
            deck: d,
            page,
            part,
            ..self.selected
        });
        self.search = None;
        self.follow_or_freeze();
    }
    fn show(&mut self, frame: Option<Frame>, remote: Option<Deck>, effect: Transition) {
        self.live_outgoing =
            (effect != Transition::None && (self.live != frame || remote.is_some())).then(|| {
                Outgoing::new(
                    self.live,
                    self.remote.take(),
                    effect,
                    self.live_outgoing.take(),
                )
            });
        self.remote = remote;
        self.live = frame;
    }
    fn open_display(&mut self, tx: &mut Tx) {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = tx;
            web::open_display();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.audience_open {
            tx.focus_window("audience");
        } else {
            tx.open_shared_window(audience_window());
            self.audience_open = true;
        }
    }
    fn play(&mut self, tx: &mut Tx) {
        if self.deck().pages[self.selected.page].hidden {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !self.audience_open {
            self.open_display(tx);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = tx;
        self.publish();
    }
    fn publish(&mut self) {
        if self.audience_open && !self.deck().pages[self.selected.page].hidden {
            #[cfg(target_arch = "wasm32")]
            web::publish(self);
            #[cfg(not(target_arch = "wasm32"))]
            self.show(Some(self.selected), None, self.transition);
            if self.playback == Playback::Preview {
                self.playback = Playback::Live;
            }
        }
    }
    fn freeze(&mut self) {
        self.playback = Playback::Preview;
    }
    fn toggle_follow(&mut self) {
        if self.playback == Playback::Following {
            self.playback = Playback::Live;
        } else {
            if self.playback == Playback::Preview {
                self.publish();
            }
            self.playback = Playback::Following;
        }
    }
    fn follow_or_freeze(&mut self) {
        if self.playback == Playback::Following {
            self.publish();
        } else {
            self.freeze();
        }
    }
    fn blackout(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if self.audience_open {
            web::blackout(self.transition)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let effect = if self.audience_open {
                self.transition
            } else {
                Transition::None
            };
            self.show(None, None, effect);
        }
        self.playback = Playback::Preview;
    }
    fn readability(&mut self, profile: Profile) {
        self.adjust_readability(profile, true);
    }
    fn adjust_readability(&mut self, profile: Profile, done: bool) {
        // A drag can end at the value already shown by its last move.
        if done {
            self.save_failed = !profile.save();
        }
        if profile == self.selected.profile {
            return;
        }
        // Changing only the non-song preference must not restart a verse or freeze it.
        let page = &self.deck().pages[self.selected.page];
        let current = self.selected.profile;
        if profile == current.with_scaling(profile.scale_non_songs)
            && page.effective_mode(current) == page.effective_mode(profile)
        {
            self.selected.profile = profile;
            return;
        }
        self.select(Frame {
            profile,
            part: 0,
            ..self.selected
        });
        self.follow_or_freeze();
    }
    fn themed_frame(&self, selection: Theme) -> Frame {
        let page = &self.deck().pages[self.selected.page];
        let theme = selection.for_page(page);
        let part = if self.selected.theme.layout_key(page) == theme.layout_key(page) {
            self.selected.part
        } else {
            0
        };
        Frame {
            theme,
            part,
            ..self.selected
        }
    }
    fn theme(&mut self, theme: Theme) {
        self.preferred_theme = theme;
        let frame = self.themed_frame(theme);
        if self.selected.theme != frame.theme {
            self.select(frame);
            self.follow_or_freeze();
        }
    }
    fn go(&mut self, i: usize) {
        self.move_to(i, 0)
    }
    fn move_to(&mut self, i: usize, part: usize) {
        self.select(Frame {
            page: i,
            part,
            ..self.selected
        });
        self.strip_offset = 0;
        if self.deck().pages[i].hidden {
            if self.playback == Playback::Live {
                self.freeze();
            }
        } else if self.playback != Playback::Preview {
            self.publish()
        }
    }
    fn adjacent(&self, delta: isize) -> Option<(usize, usize)> {
        let f = self.selected;
        let d = self.deck();
        if let Some(part) = f.part.checked_add_signed(delta)
            && part < layout::pages(&d.pages[f.page], f.theme, f.profile).len()
        {
            return Some((f.page, part));
        }
        let i = d.adjacent(f.page, delta)?;
        Some((
            i,
            if delta < 0 {
                layout::pages(
                    &d.pages[i],
                    self.preferred_theme.for_page(&d.pages[i]),
                    f.profile,
                )
                .len()
                    - 1
            } else {
                0
            },
        ))
    }
    fn step(&mut self, delta: isize) {
        if let Some((i, part)) = self.adjacent(delta) {
            self.move_to(i, part)
        }
    }
    fn section_step(&mut self, forward: bool) {
        let current = self.selected.page;
        let cues = self.deck().timeline(false);
        let id = &self.deck().pages[current].section_id;
        let target = if forward {
            cues.iter().find(|(i, _)| *i > current)
        } else {
            cues.iter()
                .rev()
                .find(|(i, _)| *i < current && self.deck().pages[*i].section_id != *id)
        };
        if let Some(&(i, _)) = target {
            self.go(i)
        }
    }
    fn find_section(&mut self) {
        self.input = rune::TextEdit::new("");
        self.search = Some(String::new());
        self.kind = "sections";
        self.search(String::new());
    }
    fn search(&mut self, q: String) {
        self.jump = None;
        self.settings_open = false;
        if self.search.is_none() {
            self.input = rune::TextEdit::new(&q);
            self.kind = ""
        }
        let query = library::fold(&q);
        let matches = |text: &str| query.split_whitespace().all(|w| text.contains(w));
        self.positions[self.selected.deck] = self.selected.page;
        if self.kind == "sections" {
            let d = self.deck();
            self.results = d
                .timeline(self.show_hidden)
                .into_iter()
                .filter_map(|(start, _)| {
                    let section = &d.pages[start];
                    d.pages
                        .iter()
                        .enumerate()
                        .skip(start)
                        .take_while(|(_, p)| p.section_id == section.section_id)
                        .find(|(_, p)| (!p.hidden || self.show_hidden) && matches(&p.terms))
                        .map(|(i, _)| (self.selected.deck, i))
                })
                .collect();
            self.cursor = 0;
            self.search = Some(q);
            return;
        }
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
                    .position(|p| !p.hidden && !p.intentional_blank && p.terms.contains(&query))
                    .or_else(|| {
                        d.pages
                            .iter()
                            .position(|p| !p.hidden && !p.intentional_blank && matches(&p.terms))
                    })
            } else {
                None
            };
            hits.push((
                if d.collection()
                    && page.is_some_and(|i| library::fold(&d.pages[i].section).contains(&query))
                {
                    1
                } else {
                    score + u8::from(score == 3 && page.is_none())
                },
                id,
                page.unwrap_or(self.positions[id]),
            ));
        }
        hits.sort_by_key(|&(score, id, _)| (score, !self.decks[id].collection()));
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
        if let Some(saved) = self.service
            && self.deck().kind != "service"
        {
            let page = &self.decks[saved.deck].pages[saved.page];
            let part = if self.selected.profile == saved.profile
                && self.preferred_theme.for_page(page).layout_key(page)
                    == saved.theme.layout_key(page)
            {
                saved.part
            } else {
                0
            };
            self.open_at(saved.deck, saved.page, part);
        }
    }
}

fn key(s: &mut State, e: &KeyEvent, tx: &mut Tx) -> bool {
    if e.mods.cmd || e.mods.ctrl || e.mods.alt {
        return false;
    }
    if s.theme_preview.is_some() {
        return view::theme_browser::key(s, &e.key, tx);
    }
    if matches!(&e.key, Key::Escape) {
        if s.search.is_some() {
            close_library(s, tx);
        } else {
            s.blackout();
            s.jump = None;
            s.settings_open = false;
        }
    } else if s.search.is_some() {
        match &e.key {
            Key::Enter if matches!(tx.focused(), None | Some("query")) => {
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
            Key::Text(t)
                if !s.settings_open && t.len() == 1 && t.as_bytes()[0].is_ascii_digit() =>
            {
                let now = tx.unix_ms();
                let jump = s.jump.get_or_insert_with(|| SlideJump {
                    digits: String::new(),
                    expires_ms: 0,
                });
                if now >= jump.expires_ms {
                    jump.digits.clear();
                }
                jump.digits.push_str(t);
                jump.expires_ms = now + 2_000;
                return true;
            }
            Key::Enter if s.pending_jump(tx.unix_ms()).is_some() => {
                let jump = s.jump.take().unwrap();
                if let Ok(number) = jump.digits.parse::<usize>()
                    && let Some(i) = s.deck().pages.iter().position(|p| p.number == number)
                {
                    s.go(i);
                }
            }
            Key::Left | Key::Right | Key::Up | Key::Down | Key::PageUp | Key::PageDown
                if s.settings_open =>
            {
                return false;
            }
            Key::Right | Key::Down | Key::PageDown => s.step(1),
            Key::Left | Key::Up | Key::PageUp => s.step(-1),
            Key::Text(t) => match t.to_lowercase().as_str() {
                "/" => {
                    s.search(String::new());
                    tx.focus_when_shown("query", false)
                }
                "[" | "]" if s.deck().collection() => s.section_step(t == "]"),
                "s" if s.deck().collection() => {
                    s.find_section();
                    tx.focus_when_shown("query", false)
                }
                #[cfg(target_arch = "wasm32")]
                "e" if !s.settings_open && !s.deck().pages[s.selected.page].boxes.is_empty() => {
                    web::begin_edit(s, false)
                }
                "f" => s.play(tx),
                "b" => s.blackout(),
                "h" => s.freeze(),
                " " if matches!(
                    tx.focused(),
                    Some(
                        "readability"
                            | "quick-edit"
                            | "edit-source"
                            | "scale-non-songs"
                            | "profile"
                            | "preferred"
                            | "maximum"
                            | "text-size-low"
                            | "text-size-high"
                            | "find"
                            | "theme"
                            | "transition"
                            | "version"
                            | "resume"
                            | "open-display"
                            | "start"
                            | "follow"
                            | "freeze"
                            | "stop"
                    )
                ) =>
                {
                    return false;
                }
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
fn close_library(s: &mut State, tx: &mut Tx) {
    s.search = None;
    tx.focus_when_shown("find", true);
}
fn reveal(s: &State, tx: &mut Tx) {
    if s.search.is_some() {
        tx.scroll_into_view(format!("result-{}", s.cursor))
    }
    if s.search.is_none() {
        let deck = s.deck();
        let current = &deck.pages[s.selected.page];
        if let Some((i, _)) = deck
            .timeline(s.show_hidden)
            .into_iter()
            .rev()
            .find(|(i, _)| {
                if deck.collection() {
                    deck.pages[*i].section_id == current.section_id
                } else {
                    *i <= s.selected.page
                }
            })
        {
            tx.scroll_into_view(format!("cue-{i}"))
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn audience_window() -> SharedWindowSpec<State> {
    SharedWindowSpec::new("audience", "Misa · Audience", (1280., 720.), view::audience)
        .on_close_request(|s: &mut State, _| {
            s.audience_open = false;
            s.blackout();
            rune::CloseResponse::Close
        })
}
#[cfg(target_arch = "wasm32")]
fn main() {
    web::run()
}
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    if env::args().nth(1).as_deref() == Some("rehearse")
        && env::args().nth(2).as_deref() == Some("engine-hash")
    {
        println!("{}", env!("MISA_ENGINE_HASH"));
        return;
    }
    let spec = AppSpec {
        fonts: FONTS,
        min_size: Some((960., 640.)),

        scenes: &[
            ("live", State::publish),
            ("readability", |s| s.settings_open = true),
            ("themes", |s| s.theme_preview = Some(s.preferred_theme)),
            ("black", State::blackout),
            ("library", |s| {
                let sample = s
                    .decks
                    .iter()
                    .find(|d| d.kind == "song")
                    .and_then(|d| d.title.split_whitespace().next())
                    .unwrap_or("")
                    .to_owned();
                s.search(sample);
            }),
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
