// Operate a private Rune runtime. No windows, network or live session.
use super::{Frame, State, view};
use rune::{App, Env, Key, KeyEvent};
use serde_json::{Value, json};

fn describe(s: &State, f: Frame) -> Value {
    let deck = &s.decks[f.deck];
    let p = &deck.pages[f.page];
    json!({"deck":deck.id,"slide":p.number,"hidden":p.hidden,"theme":if f.advent{"advent"}else{"contrast"}})
}

pub fn run(app: App<State>, commands: impl Iterator<Item = String>) {
    let mut rt = app.headless_runtime(
        (1360., 840.),
        Env {
            system_dark: true,
            scale: 1.,
        },
    );
    let mut commands = commands.peekable();
    if !commands.peek().is_some_and(|command| command == "audit") {
        rt.frame(0.);
    }
    while let Some(command) = commands.next() {
        match command.as_str() {
            "audit" => {
                for deck in &rt.state.decks {
                    for p in &deck.pages {
                        let (size, lines) = view::fit(p);
                        println!(
                            "{}",
                            json!({"deck":deck.id,"slide":p.number,"hidden":p.hidden,"media":p.media,"lines":lines,"bodyPx":size,"small":size<40.})
                        );
                    }
                }
                if commands.peek().is_some() {
                    rt.frame(0.);
                }
                continue;
            }
            "inspect" => {}
            _ if command.starts_with("click=") => {
                rt.click(&command[6..]);
                rt.frame(1. / 60.);
            }
            "finish" => {
                while rt
                    .state
                    .deck()
                    .adjacent(rt.state.selected.page, 1)
                    .is_some()
                {
                    let before = rt.state.selected.page;
                    rt.key(KeyEvent::from(Key::Right));
                    rt.frame(1. / 60.);
                    assert!(
                        rt.state.selected.page > before,
                        "Cannot advance while search is open"
                    );
                    report(&rt.state, "next");
                }
                continue;
            }
            _ => {
                let key = match command.as_str() {
                    "next" => Key::Right,
                    "pgup" => Key::PageUp,
                    "pgdn" => Key::PageDown,
                    "backspace" => Key::Backspace,
                    "prev" => Key::Left,
                    "down" => Key::Down,
                    "up" => Key::Up,
                    "enter" => Key::Enter,
                    "esc" => Key::Escape,
                    _ if command.starts_with("type=") => Key::Text(command[5..].to_string()),
                    _ if command.chars().count() == 1 => Key::Text(command.clone()),
                    _ => panic!("Unknown rehearsal action {command}"),
                };
                rt.key(KeyEvent::from(key));
                rt.frame(1. / 60.);
            }
        }
        report(&rt.state, &command);
    }
}
fn report(s: &State, command: &str) {
    println!(
        "{}",
        json!({"action":command,"preview":describe(s,s.selected),"audience":s.live.map(|f|describe(s,f)),"following":s.following,"search":s.search,"matches":s.search.as_ref().map(|_|s.results.len())})
    );
}
