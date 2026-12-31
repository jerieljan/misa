// One Rune runtime per browser page. Only the presenter receives the private library.
use super::{App, AppSpec, Deck, Frame, Playback, State, Transition, key, library, view};
use serde_json::{Value, json};
use std::cell::OnceCell;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = misa)]
    fn display() -> bool;
    #[wasm_bindgen(js_namespace = misa)]
    pub fn readability() -> String;
    #[wasm_bindgen(js_namespace = misa, js_name = saveReadability)]
    pub fn save_readability(data: &str) -> bool;
    #[wasm_bindgen(js_namespace = misa)]
    fn catalog() -> String;
    #[wasm_bindgen(js_namespace = misa)]
    fn artwork(name: &str) -> Vec<u8>;
    #[wasm_bindgen(js_namespace = misa)]
    fn send(frame: &str);
    #[wasm_bindgen(js_namespace = misa, js_name = canOpenSource)]
    pub fn can_open_source() -> bool;
    #[wasm_bindgen(js_namespace = misa, js_name = enableEditShortcut)]
    pub fn enable_edit_shortcut(enabled: bool);
    #[wasm_bindgen(js_namespace = misa)]
    fn edit(id: &str, page: usize, source: bool);
    #[wasm_bindgen(js_namespace = misa)]
    pub fn edited(id: &str, page: usize) -> bool;
    #[wasm_bindgen(js_namespace = misa, js_name = openDisplay)]
    pub fn open_display();
}

thread_local! {static APP: OnceCell<rune::AppHandle<State>> = const {OnceCell::new()};}

pub fn run() {
    crate::service::init_from_bytes(crate::service::ARTWORK_FILES.map(artwork));
    let audience = display();
    let mut spec = AppSpec::new(
        "Misa",
        (1360., 840.),
        || {
            let decks = if display() { vec![] } else { parse(&catalog()) };
            State::from_decks(decks)
        },
        if audience {
            view::audience
        } else {
            view::presenter
        },
    );
    spec.fonts = super::FONTS;
    let mut app = App::new(spec);
    app = app
        .font_url("/SourceSerif4.ttf")
        .font_url("/AlloVariable.ttf")
        .font_url("/Bitter.ttf")
        .font_url("/LexendDeca.ttf");
    if !audience {
        app = app.on_key_capture(key)
    }
    APP.with(|a| assert!(a.set(app.handle()).is_ok()));
    app.run();
}

fn parse(data: &str) -> Vec<Deck> {
    let values: Vec<Value> = serde_json::from_str(data).expect("Invalid Misa library");
    library::parse(values)
}

pub fn begin_edit(s: &mut State, source: bool) {
    s.freeze();
    s.jump = None;
    edit(&s.deck().id, s.selected.page, source);
}

pub fn publish(s: &State) {
    let d = s.deck();
    let f = s.selected;
    let p = &d.pages[f.page];
    let layouts = super::layout::pages(p, f.theme, f.profile);
    send(
        &super::projection::encode(d, p, f.theme, s.transition, f.part, &layouts[f.part])
            .to_string(),
    );
}

pub fn blackout(effect: Transition) {
    send(&json!({"black": true, "transition": effect.name()}).to_string());
}

#[wasm_bindgen]
pub fn receive(event: &str, data: String) {
    let event = event.to_owned();
    APP.with(|app| {
        app.get().unwrap().update(move |s, _| match event.as_str() {
            "frame" => {
                let Ok(v) = serde_json::from_str::<Value>(&data) else {
                    return;
                };
                let effect = Transition::parse(v["transition"].as_str().unwrap_or_default());
                if v.is_null() || v["black"] == true {
                    s.show(None, None, effect);
                    return;
                }
                let Some((deck, theme)) = super::projection::decode(v) else {
                    return;
                };
                s.show(
                    Some(Frame {
                        deck: super::REMOTE_DECK,
                        page: 0,
                        theme,
                        profile: s.selected.profile,
                        part: 0,
                    }),
                    Some(deck),
                    effect,
                );
            }
            "source" if s.search.is_none() && !s.settings_open => begin_edit(s, true),
            "edited" => {
                if let Some(deck) = parse(&data).pop()
                    && deck.id == s.deck().id
                    && deck.pages.len() == s.deck().pages.len()
                {
                    s.freeze();
                    s.preview_outgoing = None;
                    s.selected.part = 0;
                    s.decks[s.selected.deck] = deck;
                }
            }
            "library" => {
                let decks = parse(&data);
                if decks.is_empty() {
                    return;
                }
                let mut next = State::from_decks(decks);
                // A section can move when the weekly service is edited.
                // Restore its local offset, falling back to the first visible page.
                let restore = |frame: Frame| -> Option<Frame> {
                    let old = &s.decks[frame.deck];
                    let id = next.decks.iter().position(|d| d.id == old.id)?;
                    let deck = &next.decks[id];
                    let section = &old.pages[frame.page].section_id;
                    let offset = old.pages[..frame.page]
                        .iter()
                        .rev()
                        .take_while(|p| p.section_id == *section)
                        .count();
                    let mut candidates = deck
                        .pages
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.section_id == *section);
                    let page = candidates
                        .clone()
                        .nth(offset)
                        .or_else(|| candidates.find(|(_, p)| !p.hidden))
                        .map_or_else(|| deck.first(), |(i, _)| i);
                    Some(Frame {
                        deck: id,
                        page,
                        part: 0,
                        theme: s.preferred_theme.for_page(&deck.pages[page]),
                        ..frame
                    })
                };
                for (deck, &page) in s.positions.iter().enumerate() {
                    if s.decks[deck].collection()
                        && let Some(saved) = restore(Frame {
                            deck,
                            page,
                            ..s.selected
                        })
                    {
                        next.positions[saved.deck] = saved.page;
                    }
                }
                next.service = s.service.and_then(restore);
                if let Some(frame) = restore(s.selected) {
                    next.selected = frame;
                }
                next.selected.profile = s.selected.profile;
                next.selected.theme = s
                    .preferred_theme
                    .for_page(&next.deck().pages[next.selected.page]);
                next.show_hidden = s.show_hidden;
                for (index, group) in s.collapsed.drain() {
                    if let Some(id) = next.decks.iter().position(|d| d.id == s.decks[index].id) {
                        next.collapsed.insert((id, group));
                    }
                }
                next.art = std::mem::take(&mut s.art);
                next.transition = s.transition;
                next.preferred_theme = s.preferred_theme;
                next.backgrounds = std::mem::take(&mut s.backgrounds);
                next.remote = s.remote.take();
                next.live = s.live;
                next.audience_open = s.audience_open;
                next.displays = s.displays;
                *s = next;
            }
            "displays" => s.displays = data.parse().unwrap_or_default(),
            "online" => {
                s.audience_open = data == "true";
                if !s.audience_open {
                    s.playback = Playback::Preview
                }
            }
            "hold" => s.playback = Playback::Preview,
            _ => {}
        })
    });
}
