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
    fn catalog() -> String;
    #[wasm_bindgen(js_namespace = misa)]
    fn send(frame: &str);
    #[wasm_bindgen(js_namespace = misa, js_name = openDisplay)]
    pub fn open_display();
}

thread_local! {static APP: OnceCell<rune::AppHandle<State>> = const {OnceCell::new()};}

pub fn run() {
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
    app = app.font_url("/SourceSerif4.ttf");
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

// Construct the public projection explicitly. Never serialize the original deck or notes.
pub fn publish(s: &State) {
    let d = s.deck();
    let p = &d.pages[s.selected.page];
    let part = &super::layout::pages(p, s.selected.theme)[s.selected.part];
    let boxes = part
        .body
        .as_ref()
        .map_or_else(|| p.boxes.clone(), |text| vec![text.clone()]);
    let theme = s.selected.theme;
    let heading = if p.heading.is_empty() && theme.plain() {
        &p.song_title
    } else {
        &p.heading
    };
    let public = json!({
        "id":d.id, "kind":d.kind, "title":d.title, "theme":theme.id(), "transition":s.transition.name(),
        "page":{
            "slide":p.number, "part":s.selected.part+1, "heading":heading,
            "type":if p.card{"card"}else{"text"},
            "chorus":p.chorus, "omittedMedia":p.media,
            "boxes":boxes.iter().map(|b|b.split('\n').collect::<Vec<_>>()).collect::<Vec<_>>(),
            "footer":[p.footer]
        }
    });
    send(&public.to_string());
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
                let Ok(mut v) = serde_json::from_str::<Value>(&data) else {
                    return;
                };
                let effect = Transition::parse(v["transition"].as_str().unwrap_or_default());
                if v.is_null() || v["black"] == true {
                    s.show(None, None, effect);
                    return;
                }
                let page = v["page"].take();
                if !page["boxes"].is_array() || page["slide"].as_u64().is_none() {
                    return;
                }
                let Some(theme) = v["theme"].as_str().and_then(super::Theme::parse) else {
                    return;
                };
                v["slides"] = json!([page]);
                let Some(deck) = library::parse(vec![v]).pop() else {
                    return;
                };
                s.show(
                    Some(Frame {
                        deck: super::REMOTE_DECK,
                        page: 0,
                        theme,
                        part: 0,
                    }),
                    Some(deck),
                    effect,
                );
            }
            "library" => {
                let decks = parse(&data);
                if decks.is_empty() {
                    return;
                }
                let mut next = State::from_decks(decks);
                if let Some(id) = next.decks.iter().position(|d| d.id == s.deck().id) {
                    let number = s.deck().pages[s.selected.page].number;
                    let i = next.decks[id]
                        .pages
                        .iter()
                        .position(|p| p.number == number)
                        .unwrap_or(next.positions[id]);
                    next.selected = Frame {
                        deck: id,
                        page: i,
                        theme: s.selected.theme,
                        part: 0,
                    };
                }
                next.transition = s.transition;
                next.sky = std::mem::take(&mut s.sky);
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
