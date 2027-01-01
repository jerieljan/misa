// A candidate is private to this dialog. Only choosing it changes the presenter.
use super::*;
use crate::{library_theme, service};
use rune::Key;

fn choices(s: &State) -> Vec<(&'static str, Theme)> {
    let mut items = Vec::new();
    for theme in library_theme::all().filter(|t| t.is_set()) {
        items.push(("Theme sets", theme));
    }
    for theme in library_theme::all().filter(|t| !t.is_set()) {
        items.push(("Library", theme));
    }
    if service::has_design(&s.deck().pages[s.selected.page]) || s.preferred_theme == Theme::Service
    {
        items.push(("Slide designs", Theme::Service));
    }
    items.extend(Theme::STANDARD.map(|theme| ("Standard", theme)));
    items
}

fn focus(theme: Theme, tx: &mut Tx) {
    let id = format!("choose-{}", theme.id());
    tx.focus_when_shown(id.clone(), true);
    tx.scroll_into_view(id);
}

pub(super) fn open(s: &mut State, tx: &mut Tx) {
    s.jump = None;
    s.theme_preview = Some(s.preferred_theme);
    focus(s.preferred_theme, tx);
}

fn choose(s: &mut State, theme: Theme, tx: &mut Tx) {
    s.theme_preview = None;
    s.theme(theme);
    tx.focus_when_shown("theme", false);
    crate::reveal(s, tx);
}

pub(crate) fn key(s: &mut State, key: &Key, tx: &mut Tx) -> bool {
    let Some(current) = s.theme_preview else {
        return false;
    };
    match key {
        Key::Escape => {
            s.theme_preview = None;
            tx.focus_when_shown("theme", true);
        }
        Key::Up | Key::Down => {
            let items = choices(s);
            let index = items.iter().position(|(_, t)| *t == current).unwrap_or(0);
            let next = if *key == Key::Up {
                index.saturating_sub(1)
            } else {
                (index + 1).min(items.len() - 1)
            };
            let theme = items[next].1;
            s.theme_preview = Some(theme);
            focus(theme, tx);
        }
        Key::Text(t) if t.eq_ignore_ascii_case("b") => {
            s.theme_preview = None;
            s.blackout();
        }
        Key::Text(t) if t.eq_ignore_ascii_case("h") => s.freeze(),
        Key::Enter => choose(s, current, tx),
        Key::Text(t) if t == " " => choose(s, current, tx),
        _ => return false,
    }
    true
}

fn theme_list(s: &State, candidate: Theme) -> El {
    let mut list = col()
        .key("theme-list")
        .padding(8.)
        .gap(2.)
        .scroll(ScrollSpec::default());
    let mut group = "";
    for (section, theme) in choices(s) {
        if section != group {
            group = section;
            list = list.child(
                row()
                    .px(10.)
                    .h(31.)
                    .items_center()
                    .child(label(group, 13., MUTED)),
            );
        }
        let selected = s.preferred_theme == theme;
        let color = if selected { GOLD } else { WHITE };
        let mut item = row()
            .key(format!("choose-{}", theme.id()))
            .role("button")
            .label(format!("{group} · {}", theme.name()))
            .a11y_selected(selected)
            .focusable(true)
            .h(36.)
            .px(10.)
            .radius(6.)
            .gap(6.)
            .items_center()
            .fill(c(if theme == candidate { HOVER } else { PANEL }))
            .child(
                label(theme.name(), 15., color)
                    .min_w(0.)
                    .grow(1.)
                    .truncate(),
            )
            .on_focus_change(move |s: &mut State, focused, _: &mut Tx| {
                if focused && s.theme_preview.is_some() {
                    s.theme_preview = Some(theme);
                }
            })
            .on_hover(move |s: &mut State| {
                if s.theme_preview.is_some() {
                    s.theme_preview = Some(theme);
                }
            })
            .on_press(move |s: &mut State, tx: &mut Tx| choose(s, theme, tx));
        if selected {
            item = item.child(label("✓", 16., GOLD));
        }
        list = list.child(item);
    }
    list
}

fn assignment(kind: &str, target: Theme, active: bool) -> El {
    let title = match kind {
        "service" => "Services",
        "song" => "Songs",
        "announcement" => "Announcements",
        "" => "Other decks",
        id => id,
    };
    let color = if active { GOLD } else { MUTED };
    row()
        .h(29.)
        .gap(8.)
        .items_center()
        .child(icon(kind_icon(kind), 16.).color(c(color)))
        .child(label(title, 14., color).min_w(0.).shrink().truncate())
        .child(space())
        .child(
            label(target.name(), 14., if active { GOLD } else { WHITE })
                .min_w(0.)
                .shrink()
                .truncate(),
        )
}

fn slide_info(page: &Page, frame: Frame) -> String {
    use library_theme::Template;
    if page.design == "black" {
        return "Black pause".into();
    }
    if page.design == "poster" {
        return "Poster".into();
    }
    let layout = match library_theme::layout(frame.theme, page) {
        Some(Template::Regions(regions)) => format!(
            "{} text region{}",
            regions.len(),
            if regions.len() == 1 { "" } else { "s" }
        ),
        Some(Template::Title) => "Title template".into(),
        Some(Template::List) => "List template".into(),
        Some(Template::Response) => "Response template".into(),
        Some(Template::Verse) => "Verse template".into(),
        None if service::active(page, frame.theme) => "Custom design".into(),
        None => match page.effective_mode(frame.profile) {
            crate::layout::Mode::Fixed => "Fixed positions",
            crate::layout::Mode::Together => "Keep together",
            crate::layout::Mode::Responsive => "Responsive text",
            crate::layout::Mode::Auto => "Automatic layout",
        }
        .to_owned(),
    };
    let layouts = pages(page, frame.theme, frame.profile);
    if let Some(line) = layouts[frame.part].body_lines().next()
        && let rune::tok::Family::Named(font) = line.style(page.font_theme(frame.theme), 1.).family
    {
        return format!("{layout} · {font}");
    }
    layout
}

fn details(s: &State, candidate: Theme, width: f32) -> El {
    let page = &s.deck().pages[s.selected.page];
    let frame = s.themed_frame(candidate);
    let mut detail = col()
        .key(format!("theme-info-{}", candidate.id()))
        .w(width + 32.)
        .padding(16.)
        .gap(9.)
        .fill(c(INK))
        .scroll(ScrollSpec::default())
        .child(
            row()
                .items_center()
                .gap(10.)
                .child(
                    label(candidate.name(), 18., WHITE)
                        .min_w(0.)
                        .grow(1.)
                        .truncate(),
                )
                .child(label(position(frame, s.deck()), 13., MUTED)),
        )
        .child(slide(s, frame, width, "theme-sample"))
        .child(label(slide_info(page, frame), 14., MUTED));
    if let Theme::Library(i) = candidate
        && candidate.is_set()
    {
        let routes = &library_theme::get(i).set;
        let mut kinds = vec!["service", "song"];
        let mut extra: Vec<_> = routes
            .keys()
            .map(String::as_str)
            .filter(|k| !kinds.contains(k))
            .collect();
        extra.sort_unstable();
        kinds.extend(extra);
        let mut rows = col();
        for kind in kinds.iter().copied() {
            rows = rows.child(assignment(
                kind,
                candidate.for_kind(kind),
                kind == page.kind,
            ));
        }
        detail = detail.child(rows.child(assignment(
            "",
            candidate,
            !kinds.contains(&page.kind.as_str()),
        )));
        if candidate.for_kind("service") != candidate.for_kind("song") {
            detail = detail.child(label(
                "Sung responses in a service keep its theme.",
                13.,
                MUTED,
            ));
        }
    } else if candidate != Theme::Service {
        detail = detail.child(label("Applies to all decks, including songs.", 14., MUTED));
    }
    if candidate == Theme::Service
        || matches!(candidate, Theme::Library(i) if library_theme::get(i).set.values().any(|id| id == "service"))
    {
        detail = detail.child(label(
            "Custom uses Ink on slides without a design.",
            13.,
            MUTED,
        ));
    }
    if let Some(warning) =
        pages(page, frame.theme, frame.profile)[frame.part].warning(page, frame.profile)
    {
        detail = detail.child(label(warning, 14., GOLD));
    }
    if s.playback == Playback::Following && frame.theme != s.selected.theme {
        detail = detail.child(label(
            "Follow is on. Choosing a theme updates the display.",
            13.,
            GOLD,
        ));
    }
    detail
}

pub(super) fn dialog(s: &State, candidate: Theme, w: f32, h: f32) -> El {
    let width = (w - 24.).clamp(1., 616.);
    let height = (h - 96.).clamp(100., 488.);
    let mut dialog = row()
        .key("theme-browser")
        .role("dialog")
        .label("Choose a theme")
        .anchored("theme", rune::Side::Bottom, rune::Align::Center, 8.)
        .modal(true, |s: &mut State| s.theme_preview = None)
        .size(width, height)
        .radius(12.)
        .clip_soft(12.)
        .shadow(8., 26., Color::BLACK.alpha(0.62))
        .fill(c(PANEL))
        .border(1., c(EDGE))
        .child(theme_list(s, candidate).min_w(0.).grow(1.));
    // Allow the window to be narrowed while the dialog is open.
    if width >= 500. {
        dialog = dialog.child(details(s, candidate, width - 248.));
    }
    dialog
}
