// Operate a private Rune runtime. No windows, network or live session.
use super::{Frame, State, view};
use rune::{App, Env, Key, KeyEvent};
use serde_json::{Value, json};

#[path = "../sha256.rs"]
mod sha256;

fn describe(s: &State, f: Frame) -> Value {
    let deck = &s.decks[f.deck];
    let p = &deck.pages[f.page];
    json!({"deck":deck.id,"slide":p.number,"hidden":p.hidden,"theme":f.theme.id(),"profile":f.profile,"part":f.part+1})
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
    if !commands
        .peek()
        .is_some_and(|command| command == "audit" || command == "certify")
    {
        rt.frame(0.);
    }
    while let Some(command) = commands.next() {
        match command.as_str() {
            "certify" => {
                certify(&rt.state);
                continue;
            }
            _ if command.starts_with("theme=") => {
                rt.state
                    .theme(super::Theme::parse(&command[6..]).expect("Unknown theme"));
                rt.frame(1. / 60.);
            }
            _ if command.starts_with("readability=") => {
                rt.state
                    .readability(super::Profile::parse(&command[12..]).expect("Invalid profile"));
                rt.frame(1. / 60.);
            }
            "audit" => {
                for deck in &rt.state.decks {
                    for p in &deck.pages {
                        let theme = rt.state.preferred_theme.for_page(p);
                        let (size, lines) = view::fit(p, theme, rt.state.selected.profile);
                        println!(
                            "{}",
                            json!({"deck":deck.id,"slide":p.number,"hidden":p.hidden,"media":p.missing_media(theme),"lines":lines,"bodyPx":size,"small":size<40.})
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
                while rt.state.adjacent(1).is_some() {
                    let before = rt.state.selected;
                    rt.key(KeyEvent::from(Key::Right));
                    rt.frame(1. / 60.);
                    assert!(
                        rt.state.selected != before,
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
        json!({"action":command,"preview":describe(s,s.selected),"audience":s.live.map(|f|describe(s,f)),"following":s.playback != super::Playback::Preview,"locked":s.playback == super::Playback::Following,"search":s.search,"matches":s.search.as_ref().map(|_|s.results.len())})
    );
}

// Emit one record per logical song slide and configuration, including hidden
// slides. The report builder groups failures without treating a pass as approval.
fn certify(s: &State) {
    use super::{
        Profile, Theme,
        layout::{Mode, pages},
        projection,
    };
    for deck in s.decks.iter().filter(|d| d.kind == "song") {
        for p in &deck.pages {
            for (preset, profile) in Profile::PRESETS {
                for selection in Theme::STANDARD
                    .into_iter()
                    .chain(super::library_theme::all())
                {
                    let theme = selection.for_page(p);
                    let parts = pages(p, theme, profile);
                    let mut issues = std::collections::BTreeSet::new();
                    let mut rendered = vec![];
                    let mut metrics = vec![];
                    let mut geometry = sha256::Sha256::new();
                    let area = theme.area(p.card, p.boxes.len() > 10);
                    let font = p.font_theme(theme);
                    if p.missing_media(theme) {
                        issues.insert("Original media omitted");
                    }
                    if parts.len() > 1
                        && (p.boxes.len() > 1 || p.mode == Mode::Together || p.mode == Mode::Fixed)
                    {
                        issues.insert("Composition separated");
                    }
                    for (index, part) in parts.iter().enumerate() {
                        if let Some(message) = part.warning(p, profile) {
                            issues.insert(message);
                        }
                        // Hash the actual page breaks, text, positions and typography.
                        // Theme IDs, paint and unrelated engine changes are immaterial.
                        geometry.update(&serde_json::to_vec(&part.lines).unwrap());
                        for line in &part.lines {
                            let style = line.style(font, 1.);
                            let width = rune_text::advance(&line.value, style);
                            let left = line
                                .x
                                .unwrap_or(area.left + area.horizontal * (area.width - width));
                            geometry.update(format!("{style:?}/{left}/{width}\n").as_bytes());
                        }
                        let lines = part.body_lines().collect::<Vec<_>>();
                        if lines.is_empty() && !p.body.is_empty() {
                            issues.insert("Empty page");
                        }
                        rendered.extend(lines.iter().flat_map(|l| l.value.split_whitespace()));
                        let encoded = projection::encode(deck, p, theme, s.transition, index, part);
                        let wire = encoded.to_string();
                        if wire.len() > 256000
                            || !projection::decode(serde_json::from_str(&wire).unwrap())
                                .is_some_and(|(remote, t)| {
                                    let replay = pages(&remote.pages[0], t, Profile::DEFAULT);
                                    t == theme
                                        && replay.len() == 1
                                        && json!(replay[0]) == encoded["projection"]
                                })
                        {
                            issues.insert("Audience page differs");
                        }
                        metrics.push(json!({"px":part.size,"lines":lines.len(),
                            "words":lines.iter().map(|l|l.value.split_whitespace().count()).collect::<Vec<_>>()}));
                    }
                    if !p.body.is_empty() && !p.body.split_whitespace().eq(rendered) {
                        issues.insert("Words changed or split");
                    }
                    if p.mode == Mode::Responsive
                        && !p.body.is_empty()
                        && parts
                            .iter()
                            .any(|part| part.size < profile.size as f32 * 0.9 * 0.85)
                    {
                        issues.insert("Text size drops over 15%");
                    }
                    println!(
                        "{}",
                        json!({"deck":deck.id,"slide":p.number,"hidden":p.hidden,"theme":selection.id(),
                        "preset":preset,"fixed":p.mode==Mode::Fixed,"parts":metrics,"issues":issues,"geometry":geometry.finish_hex()})
                    );
                }
            }
        }
    }
}
