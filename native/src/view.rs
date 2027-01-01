use super::{
    Frame, Outgoing, Playback, Profile, State, Theme, Transition,
    layout::{Layout, Line, pages},
    library::Page,
    theme::TextArea,
};
use rune::{
    Color, Cx, El, HasPopup, Icon, PopupItem, PopupMenu, PopupMenuStyle, ScrollSpec, SurfaceFit,
    TextStyle, Tx, col, el, icon, row, text, tok::motion,
};
const INK: u32 = 0x101c20;
const PANEL: u32 = 0x192c30;
const RAISED: u32 = 0x294145;
const WHITE: u32 = 0xfff9e9;
const MUTED: u32 = 0xb3c8c6;
const GOLD: u32 = 0xffcd66;
const HOVER: u32 = 0x365458;
const EDGE: u32 = 0x506e71;
const LIVE: u32 = 0xff897f;
fn c(v: u32) -> Color {
    Color::srgb(v)
}
fn panel(surface: El) -> El {
    surface
        .fill(c(PANEL))
        .shadow(2., 4., Color::BLACK.alpha(0.35))
        .shadow(8., 18., Color::BLACK.alpha(0.24))
}

fn brand(size: f32) -> El {
    const MISSAL: Icon = Icon {
        name: "open-missal",
        view: 64.,
        body: include_str!("../../web/favicon.svg"),
    };
    row()
        .items_center()
        .gap(6.)
        .child(icon(&MISSAL, size))
        .child(
            text("Misa")
                .font(
                    TextStyle::new(size * 0.9, 600.)
                        .family(rune::tok::Family::Named("Source Serif 4"))
                        .optical_size(48.),
                )
                .color(c(WHITE)),
        )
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
    control_frame(id, name).child(label(name, 14., WHITE).truncate())
}
fn control_frame(id: &str, name: &str) -> El {
    action_frame(id, name)
        .shadow(1., 2., Color::BLACK.alpha(0.42))
        .shadow(4., 7., Color::BLACK.alpha(0.24))
        .box_shadow(rune::Shadow {
            inset: true,
            y: 1.,
            color: Color::WHITE.alpha(0.14),
            ..Default::default()
        })
}

fn action_frame(id: &str, name: &str) -> El {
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
        .hover(c(HOVER))
        .press(c(EDGE))
        .motion(motion::SNAPPY)
}
fn space() -> El {
    el().grow(1.)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn fit(p: &Page, t: Theme, profile: Profile) -> (f32, usize) {
    let layouts = pages(p, t, profile);
    (
        layouts.iter().map(|l| l.size).fold(f32::MAX, f32::min),
        layouts.iter().map(|l| l.lines.len()).sum(),
    )
}
fn menu_style() -> PopupMenuStyle {
    PopupMenuStyle::new()
        .background(c(PANEL))
        .text(c(WHITE))
        .muted(c(MUTED))
        .separator(c(EDGE))
        .item_corner_radius(0.)
        .highlight(c(RAISED))
        .font_family("Inter, sans-serif")
        .font_size(14.)
}

pub(crate) mod theme_browser;

fn theme_picker(s: &State, wide: bool) -> El {
    let current = if s.preferred_theme.is_set() || wide {
        s.preferred_theme
    } else {
        s.selected.theme
    };
    let custom = Theme::Service;
    let available = super::service::has_design(&s.deck().pages[s.selected.page]);
    let name = if current == s.selected.theme {
        current.name().to_owned()
    } else {
        format!("{} · {}", current.name(), s.selected.theme.name())
    };
    let mut picker = control_frame("theme", &format!("Theme: {name}"))
        .help(format!("Choose theme · {name}"))
        .max_w(if wide { 210. } else { 114. })
        .press_on_return()
        .gap(6.);
    if current == custom {
        picker = picker.child(icon(&CUSTOM_ICON, 14.).color(c(GOLD)));
    }
    let caption = if !wide && current != s.selected.theme {
        col()
            .child(label(current.name(), 12., GOLD).truncate())
            .child(label(s.selected.theme.name(), 14., WHITE).truncate())
    } else {
        label(name, 14., WHITE).truncate()
    };
    let picker = picker
        .child(caption.min_w(0.).shrink())
        .child(icon(&CHEVRON_DOWN, 14.).color(c(MUTED)));
    if wide {
        return picker
            .has_popup(HasPopup::Dialog)
            .expanded(s.theme_preview.is_some())
            .on_press(theme_browser::open);
    }
    picker
        .has_popup(HasPopup::Menu)
        .on_press(move |_: &mut State, tx: &mut Tx| {
            let mut menu = PopupMenu::new().style(menu_style());
            if available {
                // Rune only draws SF Symbols in native macOS menus.
                #[cfg(target_os = "macos")]
                let item = PopupItem::new(custom.id(), custom.name()).symbol("sparkles");
                #[cfg(not(target_os = "macos"))]
                let item = PopupItem::new(custom.id(), format!("✦  {}", custom.name()));
                menu = menu.item(item.checked(current == custom)).separator();
            }
            if super::library_theme::all().len() > 0 {
                menu = menu
                    .items(super::library_theme::all().map(|theme| {
                        let group = if theme.is_set() { "Set" } else { "Library" };
                        PopupItem::new(theme.id(), format!("{group} · {}", theme.name()))
                            .checked(theme == current)
                    }))
                    .separator();
            }
            let menu =
                menu.items(Theme::STANDARD.map(|theme| {
                    PopupItem::new(theme.id(), theme.name()).checked(theme == current)
                }));
            tx.popup_menu(menu, "theme", |s: &mut State, picked, tx| {
                if let Some(theme) = picked.and_then(Theme::parse) {
                    s.theme(theme);
                    super::reveal(s, tx);
                }
            });
        })
}
fn transition_picker(current: Transition, compact: bool) -> El {
    let name = format!("Slide transition: {}", current.name());
    let mut picker = control_frame("transition", &name)
        .has_popup(HasPopup::Menu)
        .help(name)
        .press_on_return()
        .gap(6.)
        .px(9.)
        .child(icon(&TRANSITION_ICON, 18.).color(c(WHITE)));
    if !compact {
        picker = picker
            .child(label(current.name(), 14., WHITE))
            .child(icon(&CHEVRON_DOWN, 14.).color(c(MUTED)));
    }
    picker.on_press(move |_: &mut State, tx: &mut Tx| {
        let menu = PopupMenu::new()
            .items(Transition::ALL.map(|effect| {
                PopupItem::new(effect.name(), effect.name()).checked(effect == current)
            }))
            .style(menu_style());
        tx.popup_menu(menu, "transition", |s: &mut State, picked, _| {
            if let Some(name) = picked {
                s.transition = Transition::parse(name);
            }
        });
    })
}

fn position(f: Frame, d: &super::Deck) -> String {
    let p = &d.pages[f.page];
    let count = pages(p, f.theme, f.profile).len();
    if count > 1 {
        format!("{} · Part {} / {}", p.number, f.part + 1, count)
    } else {
        format!("{} / {}", p.number, d.pages.len())
    }
}
fn slide(s: &State, f: Frame, w: f32, slot: &str) -> El {
    let layer = Layer::new(s.frame_deck(f), f, &[]);
    draw_slide(s, &layer, layer.lines(), w, slot, None)
}

struct Move<'a> {
    other: &'a [Line],
    other_layer: Option<&'a Layer<'a>>,
    other_area: TextArea,
    other_theme: Theme,
    amount: f32,
    drift: Option<f32>,
    other_size: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MatchedRole {
    All,
    OutgoingOnly,
    IncomingFull,
}

fn line_left(line: &Line, theme: Theme, area: TextArea, size: f32) -> f32 {
    line.x.unwrap_or_else(|| {
        let width = rune_text::advance(&line.value, line.style(theme, size / line.size));
        area.left + area.horizontal * (area.width - width)
    })
}

fn same_background(a: &Layer, b: &Layer) -> bool {
    if a.frame.theme != b.frame.theme {
        return false;
    }
    let a_authored = super::service::active(a.page, a.frame.theme);
    let b_authored = super::service::active(b.page, b.frame.theme);
    if !a_authored && !b_authored {
        return true;
    }
    a_authored && b_authored && a.page.design == b.page.design && a.page.accent == b.page.accent
}

fn line_color(layer: &Layer, line: &Line) -> Color {
    let t = layer.frame.theme;
    if !super::service::custom_background(layer.page, t) {
        return c(t.text_color(line.heading, line.minor, layer.page.chorus));
    }
    if t == Theme::Service && layer.page.design == "products" {
        c(if (370.0..580.0).contains(&line.y) {
            0xb91c1c
        } else if line.y < 370. {
            0x174eaa
        } else {
            0x151515
        })
    } else if super::service::dark_banner_text(layer.page, line) {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

fn slide_background(s: &State, layer: &Layer, w: f32, slot: &str) -> El {
    let t = layer.frame.theme;
    let scale = w / 1600.;
    let h = 900. * scale;
    let root = col().size(w, h).clip_soft(0.);
    let illustrated = |root: El, paint: fn() -> rune::Pixels| {
        let background = s.backgrounds[&t].get_or_init(paint);
        root.child(
            el().key(format!("{slot}-background"))
                .absolute(0., 0.)
                .size(w, h)
                .pixels_fit(background, SurfaceFit::Fill),
        )
    };
    if super::service::custom_background(layer.page, t) {
        super::service::background(s, root, layer.page, scale, slot)
    } else {
        match t {
            Theme::Paper => root.linear_gradient(
                165f32.to_radians(),
                [(0.32, Color::WHITE), (1., c(0xededed))],
            ),
            Theme::Library(i) => {
                super::library_theme::background(s, i, root, layer.page, scale, slot)
            }
            Theme::Ink | Theme::Service | Theme::Unavailable => root.linear_gradient(
                165f32.to_radians(),
                [(0., c(0x141414)), (0.72, Color::BLACK)],
            ),
            Theme::Contrast => root.fill(Color::BLACK),
            Theme::Advent => illustrated(root, super::advent::sky),
            Theme::Olive => illustrated(root, super::olive::background),
            Theme::Adoration => illustrated(root, super::adoration::background),
            Theme::Vigil => illustrated(root, super::vigil::background),
            Theme::Lent => illustrated(root, super::lent::background),
            Theme::Marian => illustrated(root, super::marian::background),
            Theme::Missal => illustrated(root, super::missal::background),
            Theme::Gaudete => illustrated(root, super::gaudete::background),
            Theme::Ember => illustrated(root, super::ember::background),
            Theme::Parol => illustrated(root, super::parol::background),
            Theme::Spring => illustrated(root, super::spring::background),
        }
    }
}

fn draw_lines(
    mut screen: El,
    layer: &Layer,
    lines: &[Line],
    w: f32,
    slot: &str,
    movement: Option<Move<'_>>,
    alpha: f32,
    matched_role: MatchedRole,
) -> El {
    let t = layer.frame.theme;
    let scale = w / 1600.;
    let area = layer.area();
    let font_theme = layer.page.font_theme(t);
    for (i, line) in lines.iter().enumerate() {
        let mut y = line.y;
        let mut size = line.size;
        let mut offset = 0.;
        let mut line_alpha = alpha;
        let base_color = line_color(layer, line);
        if let Some(motion) = &movement {
            // Pair repeated lines in reading order, including a song title moving
            // from its title card to the bottom of the first verse.
            let same_text = |l: &&Line| l.value == line.value;
            let occurrence = lines[..i].iter().filter(same_text).count();
            // When a resize changes line breaks, fade or wipe each text block
            // as a unit. Moving just one shared line can run it into its neighbor.
            let rewrapped = motion.other_size.is_some()
                && motion.other_theme == t
                && motion.drift.is_none()
                && line.x.is_none()
                && !line.heading
                && !line.minor;
            let matched = if rewrapped {
                None
            } else {
                motion.other.iter().filter(same_text).nth(occurrence)
            };
            if let Some(target) = matched {
                // Only Magic Move carries a title between its card and a slide heading.
                let scale_body = !line.heading && !target.heading && target.size != line.size;
                let from = line_left(line, t, area, line.size);
                let to = line_left(target, motion.other_theme, motion.other_area, target.size);
                if motion.drift.is_some() || scale_body {
                    y += (target.y - y) * motion.amount;
                    size += (target.size - size) * motion.amount;
                    offset = from + (to - from) * motion.amount - line_left(line, t, area, size);
                }
                if matched_role != MatchedRole::All
                    && let Some(other_layer) = motion.other_layer
                    && line_color(other_layer, target) == base_color
                {
                    let same_track = motion.drift.is_some()
                        || scale_body
                        || (line.y == target.y && line.size == target.size && from == to);
                    if same_track {
                        match matched_role {
                            MatchedRole::OutgoingOnly => continue,
                            MatchedRole::IncomingFull => line_alpha = 1.,
                            MatchedRole::All => {}
                        }
                    }
                }
            } else {
                // A new wrap can leave no matching lines. Grow the larger layout
                // from the smaller size, keeping the smaller layout within bounds.
                if let Some(other_size) = motion.other_size
                    && line.x.is_none()
                    && !line.heading
                    && !line.minor
                    && other_size < size
                {
                    let anchor = area.top + area.height * area.vertical;
                    let ratio = 1. + (other_size / size - 1.) * motion.amount;
                    y = anchor + (y - anchor) * ratio;
                    size *= ratio;
                }
                y += motion.drift.unwrap_or(0.) * motion.amount;
            }
        }
        if line_alpha <= 0. {
            continue;
        }
        let color = if line_alpha < 1. {
            base_color.alpha(line_alpha)
        } else {
            base_color
        };
        let mut band = row()
            .key(format!("{slot}-line-{i}"))
            .absolute((line.x.unwrap_or(area.left) + offset) * scale, y * scale)
            .w(if line.x.is_some() {
                // Preserve authored lines even when the fixed canvas clips an overflow.
                rune_text::advance(
                    &line.value,
                    line.style(font_theme, scale * size / line.size),
                ) + 2.
            } else {
                area.width * scale
            });
        if line.x.is_none() && area.horizontal == 0.5 {
            band = band.justify_center()
        } else if line.x.is_none() && area.horizontal == 1. {
            band = band.justify_end()
        }
        let font = line
            .style(font_theme, scale * (size / line.size))
            .lh(size * 1.1 * scale);
        if t == Theme::Service
            && layer.page.design == "readings"
            && !line.minor
            && super::service::active(layer.page, t)
        {
            band = band.child(
                text(line.value.clone())
                    .font(font)
                    .absolute(3. * scale, 5. * scale)
                    .color(Color::BLACK.alpha(0.85 * line_alpha)),
            );
        }
        screen = screen.child(band.child(text(line.value.clone()).font(font).color(color)));
    }
    screen
}

fn draw_slide(
    s: &State,
    layer: &Layer,
    lines: &[Line],
    w: f32,
    slot: &str,
    movement: Option<Move<'_>>,
) -> El {
    let screen = slide_background(s, layer, w, slot);
    draw_lines(
        screen,
        layer,
        lines,
        w,
        slot,
        movement,
        1.,
        MatchedRole::All,
    )
}
fn preview(s: &State, cx: &Cx<State>, width: f32) -> El {
    projection(
        s,
        cx,
        Some(s.selected),
        width,
        "preview",
        s.preview_outgoing.as_ref(),
    )
    .expect("Preview always has a slide")
}

// Resolve each end once. A remote display keeps the old and new public
// pages in separate decks, even though their frame indices are identical.
struct Layer<'a> {
    deck: &'a str,
    page: &'a Page,
    frame: Frame,
    layouts: std::rc::Rc<Vec<Layout>>,
    interrupted: &'a [Line],
}

impl<'a> Layer<'a> {
    fn new(deck: &'a super::Deck, frame: Frame, interrupted: &'a [Line]) -> Self {
        let page = &deck.pages[frame.page];
        Self {
            deck: &deck.id,
            page,
            frame,
            layouts: pages(page, frame.theme, frame.profile),
            interrupted,
        }
    }

    fn layout(&self) -> &Layout {
        &self.layouts[self.frame.part]
    }

    fn lines(&self) -> &[Line] {
        if self.interrupted.is_empty() {
            &self.layout().lines
        } else {
            self.interrupted
        }
    }

    fn area(&self) -> TextArea {
        self.frame
            .theme
            .area(self.page.card, self.page.boxes.len() > 10)
    }
}

impl Outgoing {
    // When only the size and spacing change, a single layer keeps glyphs sharp.
    // The last drawn positions become the starting point if the slider moves again.
    fn resize(
        &self,
        start: &[Line],
        end: &[Line],
        elapsed: i64,
        eased: f32,
    ) -> Option<std::cell::RefMut<'_, Vec<Line>>> {
        if start.len() != end.len()
            || !start.iter().zip(end).all(|(a, b)| {
                a.value == b.value
                    && a.x == b.x
                    && a.weight == b.weight
                    && a.heading == b.heading
                    && a.minor == b.minor
            })
        {
            return None;
        }
        let amount = if self.interrupted.is_empty() {
            eased
        } else {
            // Avoid restarting a slow ease-in at each slider tick.
            1. - (1. - elapsed as f32 / 150.).max(0.).powi(3)
        };
        let mut displayed = self.displayed.borrow_mut();
        if displayed.is_empty() {
            displayed.extend_from_slice(end);
        }
        for ((a, b), line) in start.iter().zip(end).zip(displayed.iter_mut()) {
            line.size = a.size + (b.size - a.size) * amount;
            line.y = a.y + (b.y - a.y) * amount;
        }
        Some(displayed)
    }
}

fn projection(
    s: &State,
    cx: &Cx<State>,
    f: Option<Frame>,
    width: f32,
    slot: &'static str,
    outgoing: Option<&Outgoing>,
) -> Option<El> {
    // Only the slide effect should animate these layers, even on button-driven commits.
    let surface = || {
        col()
            .size(width, width * 9. / 16.)
            .key(slot)
            .instant_changes()
            .transition(rune::Transition::none())
    };
    let still = || f.map(|frame| surface().child(slide(s, frame, width, slot)));
    let Some(old) = outgoing else {
        return still();
    };
    let now = cx.unix_ms();
    let elapsed = now - old.started.get_or_init(|| now);
    let duration = match old.effect {
        Transition::None => return still(),
        Transition::Crossfade => 350,
        Transition::Wipe => 600,
        Transition::MagicMove => 450,
    };
    if elapsed < 0 || elapsed >= duration {
        old.displayed.borrow_mut().clear();
        return still();
    }
    cx.wake_at_unix(now + 10);
    let progress = elapsed as f32 / duration as f32;
    let eased = progress * progress * (3. - 2. * progress);
    let from = old.frame.map(|frame| {
        Layer::new(
            old.remote.as_ref().unwrap_or_else(|| s.frame_deck(frame)),
            frame,
            &old.interrupted,
        )
    });
    let to = f.map(|frame| Layer::new(s.frame_deck(frame), frame, &[]));
    let pair = from.as_ref().zip(to.as_ref());
    let same_slide = pair.is_some_and(|(a, b)| a.deck == b.deck && a.page.number == b.page.number);
    if let Some((a, b)) = pair
        && same_slide
        && a.frame.theme == b.frame.theme
        && let Some(lines) = old.resize(a.lines(), b.lines(), elapsed, eased)
    {
        return Some(surface().child(draw_slide(s, b, &lines, width, slot, None)));
    }

    let previous = format!("{slot}-previous");
    if cx.renderer_kind().is_cpu()
        && let Some((a, b)) = pair
        && same_background(a, b)
    {
        // Keep the shared background static on CPU so transitions only animate text
        // instead of resampling and compositing full-screen artwork twice per frame.
        let height = width * 9. / 16.;
        let base = slide_background(s, b, width, slot);
        let text_layer = |current: &Layer,
                          other: &Layer,
                          key: &str,
                          amount: f32,
                          drift: f32,
                          alpha: f32,
                          role: MatchedRole| {
            let movement = if old.effect != Transition::MagicMove
                && !same_slide
                && (current.page.card || other.page.card)
            {
                None
            } else {
                Some(Move {
                    other: other.lines(),
                    other_layer: Some(other),
                    other_size: same_slide.then(|| other.layout().size),
                    other_area: other.area(),
                    other_theme: other.frame.theme,
                    amount,
                    drift: (old.effect == Transition::MagicMove).then_some(drift),
                })
            };
            draw_lines(
                col().size(width, height),
                current,
                current.lines(),
                width,
                key,
                movement,
                alpha,
                role,
            )
        };
        if old.effect == Transition::Wipe {
            let feather = height * 0.30;
            let edge = progress * (height + feather);
            let box_h = height + feather;
            let out_lines = text_layer(a, b, &previous, eased, -48., 1., MatchedRole::All);
            let in_lines = text_layer(b, a, slot, 1. - eased, 48., 1., MatchedRole::All);
            let outgoing = col()
                .key(format!("{slot}-outgoing"))
                .size(width, box_h)
                .clip_fade_linear(0., feather, 0., 0.)
                .child(out_lines.absolute(0., feather - edge));
            let incoming = col()
                .key(format!("{slot}-incoming"))
                .size(width, box_h)
                .clip_fade_linear(0., 0., 0., feather)
                .child(in_lines.absolute(0., box_h - edge));
            return Some(
                surface().child(
                    base.child(outgoing.absolute(0., edge - feather))
                        .child(incoming.absolute(0., edge - box_h)),
                ),
            );
        }
        let outgoing = text_layer(
            a,
            b,
            &previous,
            eased,
            -48.,
            1. - eased,
            MatchedRole::OutgoingOnly,
        );
        let incoming = text_layer(
            b,
            a,
            slot,
            1. - eased,
            48.,
            eased,
            MatchedRole::IncomingFull,
        );
        return Some(
            surface().child(
                base.child(outgoing.key(format!("{slot}-outgoing")).absolute(0., 0.))
                    .child(incoming.key(format!("{slot}-incoming")).absolute(0., 0.)),
            ),
        );
    }

    let layer = |current: Option<&Layer>, other: Option<&Layer>, key: &str, amount, drift| {
        let Some(current) = current else {
            return el().size(width, width * 9. / 16.).fill(Color::BLACK);
        };
        // Plain title cards can store their title as body text.
        if old.effect != Transition::MagicMove
            && !same_slide
            && (current.page.card || other.is_some_and(|l| l.page.card))
        {
            return draw_slide(s, current, current.lines(), width, key, None);
        }
        let movement = Move {
            other: other.map_or(&[][..], Layer::lines),
            other_layer: other,
            other_size: other.filter(|_| same_slide).map(|l| l.layout().size),
            other_area: other.unwrap_or(current).area(),
            other_theme: other.unwrap_or(current).frame.theme,
            amount,
            drift: (old.effect == Transition::MagicMove).then_some(drift),
        };
        draw_slide(s, current, current.lines(), width, key, Some(movement))
    };
    let outgoing = layer(from.as_ref(), to.as_ref(), &previous, eased, -48.);
    let incoming = layer(to.as_ref(), from.as_ref(), slot, 1. - eased, 48.);
    let incoming = if old.effect == Transition::Wipe && cx.renderer_kind().is_cpu() {
        // The CPU renderer supports a feathered clip but skips layer masks.
        // Move the clip edge while keeping the slide at its full size.
        let height = width * 9. / 16.;
        let feather = height * 0.30;
        let edge = progress * (height + feather);
        // Composite the illustration and text together before fading the edge.
        let slide = col().size(width, height).fill(Color::BLACK).child(incoming);
        col()
            .size(width, edge)
            .clip_fade_linear(0., 0., 0., feather)
            .child(slide.absolute(0., 0.))
    } else if old.effect == Transition::Wipe {
        // Sweep a soft edge entirely past both ends of the slide.
        let feather = 0.30;
        let edge = progress * (1. + feather);
        let alpha = |y: f32| ((edge - y) / feather).clamp(0., 1.);
        incoming.mask_linear(
            std::f32::consts::PI,
            [
                (0., alpha(0.)),
                ((edge - feather).max(0.), alpha(0.)),
                (edge.min(1.), alpha(1.)),
                (1., alpha(1.)),
            ],
        )
    } else {
        incoming.opacity(eased)
    };
    Some(
        surface()
            .child(outgoing.key(format!("{slot}-outgoing")))
            .child(incoming.key(format!("{slot}-incoming")).absolute(0., 0.)),
    )
}

pub fn audience(s: &State, cx: &mut Cx<State>) -> El {
    let (w, h) = cx.window_size();
    let mut root = col()
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK)
        .on_double_press(|_: &mut State, tx: &mut Tx| tx.toggle_full_screen());
    if let Some(output) = projection(
        s,
        cx,
        s.live,
        w.min(h * 16. / 9.),
        "output",
        s.live_outgoing.as_ref(),
    ) {
        root = root.child(output);
    }
    root
}
const ALL_ICON: Icon = Icon {
    name: "library-all",
    view: 24.,
    body: r#"<path d="M4 5h16M4 12h16M4 19h16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
};
const CUSTOM_ICON: Icon = Icon {
    name: "custom-design",
    view: 24.,
    body: r#"<path d="M10 3Q11 12 20 13Q11 14 10 23Q9 14 0 13Q9 12 10 3ZM19 0Q19.5 4.5 24 5Q19.5 5.5 19 10Q18.5 5.5 14 5Q18.5 4.5 19 0Z" fill="currentColor"/>"#,
};
const CHEVRON_DOWN: Icon = Icon {
    name: "theme-chevron",
    view: 24.,
    body: r#"<path d="m6 9 6 6 6-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const RETURN_ICON: Icon = Icon {
    name: "return-to-service",
    view: 24.,
    body: r#"<path d="M9 4 3 10l6 6M3 10h12a6 6 0 0 1 6 6v4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const TRANSITION_ICON: Icon = Icon {
    name: "slide-transition",
    view: 24.,
    body: r#"<path d="M3 5h18v14H3zM12 5v14M15 8h.5M18 8h.5M15 12h.5M18 12h.5M15 16h.5M18 16h.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const PLAY_ICON: Icon = Icon {
    name: "go-live",
    view: 24.,
    body: r#"<path d="M6 3.5 21 12 6 20.5Z" fill="currentColor"/>"#,
};
const FREEZE_ICON: Icon = Icon {
    name: "snowflake",
    view: 24.,
    body: r#"<path d="M12 2v20M9 4l3 3 3-3M9 20l3-3 3 3M3.34 7l17.32 10M3.6 10.6l4.07-1.1-1.1-4.1M17.43 18.6l-1.1-4.1 4.07-1.1M3.34 17 20.66 7M3.6 13.4l4.07 1.1-1.1 4.1M17.43 5.4l-1.1 4.1 4.07 1.1" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const STOP_ICON: Icon = Icon {
    name: "stop",
    view: 24.,
    body: r#"<rect x="4" y="4" width="16" height="16" rx="2" fill="currentColor"/>"#,
};
const FOLLOW_ICON: Icon = Icon {
    name: "follow-selection",
    view: 24.,
    body: r#"<circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 2v4m0 12v4M2 12h4m12 0h4" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="12" r="3" fill="currentColor"/>"#,
};
const DISPLAY_ICON: Icon = Icon {
    name: "audience-display",
    view: 24.,
    body: r#"<path d="M3 4h18v13H3zM8 21h8m-4-4v4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const SONG_ICON: Icon = Icon {
    name: "library-song",
    view: 24.,
    body: r#"<path d="M10 17V5l10-2v12M10 7l10-2M10 17c0 1.7-1.6 3-3.5 3S3 19 3 17.5 4.6 15 6.5 15H10m10 0c0 1.7-1.6 3-3.5 3S13 17 13 15.5 14.6 13 16.5 13H20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const SERVICE_ICON: Icon = Icon {
    name: "library-service",
    view: 24.,
    body: r#"<path d="M12 2v6M9 5h6M3 21v-7l9-6 9 6v7H3zm7 0v-4a2 2 0 0 1 4 0v4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const PRAYER_ICON: Icon = Icon {
    name: "library-prayer",
    view: 24.,
    body: r#"<path d="M12 6v15M3 4h4a5 5 0 0 1 5 4 5 5 0 0 1 5-4h4v14h-4a5 5 0 0 0-5 3 5 5 0 0 0-5-3H3z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const EVENT_ICON: Icon = Icon {
    name: "library-event",
    view: 24.,
    body: r#"<path d="M8 3v4m8-4v4M4 10h16M4 5h16v15H4zM8 14h2m4 0h2" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

fn kind_icon(kind: &str) -> &'static Icon {
    match kind {
        "song" => &SONG_ICON,
        "service" => &SERVICE_ICON,
        "prayer" => &PRAYER_ICON,
        "event" => &EVENT_ICON,
        _ => &ALL_ICON,
    }
}

fn library_back() -> El {
    control("close", "Back")
        .label("Back to presentation")
        .on_press(super::close_library)
}

fn icon_control(id: &str, name: &'static str, symbol: &'static Icon) -> El {
    control_frame(id, name)
        .size(36., 36.)
        .px(0.)
        .help(name)
        .press_on_return()
        .child(icon(symbol, 19.).color(c(WHITE)))
}

fn library_button() -> El {
    icon_control("find", "Open library", &ALL_ICON).on_press(|s: &mut State, tx: &mut Tx| {
        s.search(String::new());
        tx.focus_when_shown("query", false)
    })
}

fn library(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let wide = w >= 1200. && w >= h * 1.5;
    let preview_width = if wide {
        (w * 0.36).clamp(420., 720.)
    } else {
        (w * 0.49).max(w - 620.)
    };
    let mut filters = row().gap(4.).role("radiogroup").label("Presentation type");
    for (kind, name) in [
        ("", "All"),
        ("song", "Songs"),
        ("service", "Services"),
        ("prayer", "Prayers"),
        ("event", "Events"),
    ] {
        let filter = control_frame(&format!("kind-{name}"), name)
            .px(if w < 460. { 4. } else { 8. })
            .gap(4.)
            .role("radio")
            .checked(kind == s.kind)
            .child(icon(kind_icon(kind), 15.).color(c(WHITE)))
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.kind = kind;
                s.search(s.input.text.to_string());
                tx.focus("query", false);
                super::reveal(s, tx)
            })
            .fill(c(if kind == s.kind { 0x206450 } else { RAISED }));
        filters = filters.child(if w < 340. {
            filter.grow(1.)
        } else {
            filter.child(label(name, if w < 380. { 12. } else { 14. }, WHITE))
        });
    }
    let local = s.kind == "sections";
    if local {
        filters = row()
            .child(button("all-library", "Search entire library", |s| {
                s.kind = "";
                s.search(s.input.text.to_string())
            }))
            .child(label(&s.deck().title, 15., GOLD).truncate())
            .items_center()
            .gap(8.);
    }
    let panel = panel(col())
        .min_h(0.)
        .min_w(0.)
        .gap(6.)
        .padding(if w < 460. { 10. } else { 20. })
        .child(
            rune::text_input(&s.input, TextStyle::new(21., 500.))
                .key("query")
                .label("Search library")
                .single_line()
                .autofocus()
                .w_full()
                .h(40.)
                .color(c(WHITE))
                .placeholder(
                    if local {
                        "Find a section or text"
                    } else {
                        "Find a presentation"
                    },
                    c(MUTED),
                )
                .on_edit(|s: &mut State| &mut s.input)
                .on_input_change(|s: &mut State, tx: &mut Tx| {
                    s.search(s.input.text.to_string());
                    tx.scroll_into_view("result-0")
                }),
        )
        .child(filters)
        .child(label(format!("{} results", s.results.len()), 14., MUTED));
    let mut list = col()
        .key("results")
        .grow(1.)
        .min_h(0.)
        .gap(6.)
        .scroll(ScrollSpec::default());
    for (i, &(d, p)) in s.results.iter().enumerate() {
        let deck = &s.decks[d];
        let selected = s.cursor == i;
        list = list.child(
            row()
                .key(format!("result-{i}"))
                .role("button")
                .label(if local {
                    deck.pages[p].section.clone()
                } else {
                    deck.title.clone()
                })
                .px(14.)
                .h(58.)
                .items_center()
                .gap(12.)
                .fill(c(if selected { RAISED } else { PANEL }))
                .a11y_selected(selected)
                .child(icon(kind_icon(&deck.kind), 20.).color(c(if selected {
                    GOLD
                } else {
                    MUTED
                })))
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .gap(3.)
                        .child(
                            label(
                                if local {
                                    &deck.pages[p].section
                                } else {
                                    &deck.title
                                },
                                17.,
                                WHITE,
                            )
                            .truncate(),
                        )
                        .child(
                            label(
                                format!(
                                    "{}   /   {}   ·   {}",
                                    if deck.collection() {
                                        if local {
                                            &deck.pages[p].section_group
                                        } else {
                                            &deck.pages[p].section
                                        }
                                    } else {
                                        &deck.source
                                    },
                                    deck.pages[p].number,
                                    deck.pages[p].excerpt()
                                ),
                                13.,
                                MUTED,
                            )
                            .truncate(),
                        ),
                )
                .on_hover(move |s: &mut State| s.cursor = i)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.open(d, p);
                    super::reveal(s, tx)
                }),
        );
    }
    let panel = panel.child(list);
    let Some(&(deck, page)) = s.results.get(s.cursor) else {
        return panel.grow(1.);
    };
    let slide_text = library_slide_text(s, deck, page);
    if w < 820. {
        return col()
            .grow(1.)
            .min_h(0.)
            .gap(1.)
            .child(panel.grow(1.))
            .child(slide_text.h((h * 0.27).min(200.)));
    }
    let preview_height = h * 0.58;
    let slide_width = if wide {
        preview_width - 40.
    } else {
        (preview_width - 40.).min((preview_height - 112.).max(64.) * 16. / 9.)
    };
    let preview = library_preview(s, cx, deck, page, slide_width);
    let layout = row().key("library").grow(1.).min_h(0.);
    if wide {
        layout
            .child(panel.w((w * 0.34).clamp(425., 600.)))
            .child(preview.w(preview_width))
            .child(slide_text.grow(1.))
    } else {
        layout.child(panel.grow(1.)).child(
            col()
                .w(preview_width)
                .min_h(0.)
                .child(preview.h(preview_height))
                .child(slide_text.grow(1.)),
        )
    }
}

fn library_slide_text(s: &State, deck: usize, page: usize) -> El {
    let p = &s.decks[deck].pages[page];
    let mut content = col()
        .key(format!("slide-text-{deck}-{page}"))
        .grow(1.)
        .min_h(0.)
        .gap(12.)
        .scroll(ScrollSpec::default());
    let heading = p.title();
    for (value, size, weight, color) in [
        (heading, 18., 500., WHITE),
        (&p.body, 17., 400., WHITE),
        (&p.footer, 14., 400., MUTED),
    ] {
        if !value.is_empty() {
            content = content.child(
                text(value)
                    .font(TextStyle::new(size, weight).lh(size * 1.4))
                    .color(c(color))
                    .wrap()
                    .selectable(true),
            );
        }
    }
    if heading.is_empty() && p.body.is_empty() && p.footer.is_empty() {
        content = content.child(label("This slide has no text.", 15., MUTED));
    }
    panel(col())
        .min_h(0.)
        .min_w(0.)
        .padding(16.)
        .gap(10.)
        .child(label(format!("Slide {} text", p.number), 15., GOLD))
        .child(content)
}

fn versions<'a>(
    s: &'a State,
    deck: &'a super::Deck,
) -> impl Iterator<Item = (usize, &'a super::Deck)> + Clone {
    s.decks.iter().enumerate().filter(move |(_, d)| {
        !deck.group.is_empty() && d.group == deck.group && d.kind == deck.kind
    })
}

fn version_label(deck: &super::Deck) -> String {
    let source = deck
        .source
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(&deck.title);
    let count = deck.pages.len();
    let unit = if count == 1 { "slide" } else { "slides" };
    format!("{source} · {count} {unit}")
}

fn title_choices<'a>(
    s: &'a State,
    deck: &'a super::Deck,
) -> impl Iterator<Item = (usize, &'a super::Deck)> {
    s.decks.iter().enumerate().filter(move |(_, d)| {
        if deck.collection() {
            d.collection()
        } else {
            !deck.group.is_empty() && d.group == deck.group && d.kind == deck.kind
        }
    })
}

fn presentation_title(s: &State, size: f32) -> El {
    let deck = s.deck();
    let title = label(&deck.title, size, WHITE)
        .min_w(0.)
        .shrink()
        .truncate();
    let content = if title_choices(s, deck).nth(1).is_some() {
        let action = if deck.collection() {
            "Switch collection"
        } else {
            "Choose a version"
        };
        action_frame("version", action)
            .has_popup(HasPopup::Menu)
            .help(action)
            .press_on_return()
            .min_w(0.)
            .shrink()
            .px(0.)
            .gap(8.)
            .fill(c(PANEL))
            .child(title)
            .child(icon(&CHEVRON_DOWN, 18.).color(c(MUTED)))
            .on_press(|s: &mut State, tx: &mut Tx| {
                let menu = PopupMenu::new()
                    .items(title_choices(s, s.deck()).map(|(id, d)| {
                        PopupItem::new(
                            d.id.clone(),
                            if d.collection() {
                                d.title.clone()
                            } else {
                                version_label(d)
                            },
                        )
                        .checked(id == s.selected.deck)
                    }))
                    .style(menu_style());
                tx.popup_menu(menu, "version", |s: &mut State, picked, tx| {
                    let Some(key) = picked else { return };
                    let selected = title_choices(s, s.deck())
                        .find(|(_, d)| d.id == key)
                        .map(|(id, _)| id);
                    if let Some(id) = selected
                        && id != s.selected.deck
                    {
                        s.open(id, s.positions[id]);
                        super::reveal(s, tx);
                    }
                });
            })
    } else {
        title
    };
    row().min_w(0.).grow(1.).items_center().child(content)
}

fn library_preview(s: &State, cx: &Cx<State>, deck: usize, page: usize, width: f32) -> El {
    let f = Frame {
        deck,
        page,
        part: 0,
        theme: s.preferred_theme.for_page(&s.decks[deck].pages[page]),
        ..s.selected
    };
    let mut detail = col()
        .min_h(0.)
        .padding(20.)
        .gap(10.)
        .scroll(ScrollSpec::default())
        .child(label(&s.decks[deck].title, 18., WHITE).wrap())
        .child(row().justify_center().child(slide(s, f, width, "result")))
        .child(button("open-result", "Open in preview", move |s| {
            s.open(deck, page)
        }));
    let choices = versions(s, &s.decks[deck]);
    if choices.clone().nth(1).is_some() {
        for (id, v) in choices {
            detail = detail.child(button(
                &format!("version-{id}"),
                &version_label(v),
                move |s| s.open(id, s.positions[id]),
            ));
        }
    }
    detail
        .child(audience_heading(s))
        .child(audience_preview(s, cx, width * 0.52))
}

fn audience_heading(s: &State) -> El {
    #[cfg(target_arch = "wasm32")]
    let count = s.displays;
    #[cfg(not(target_arch = "wasm32"))]
    let count = usize::from(s.audience_open);
    let status = if cfg!(target_arch = "wasm32") && !s.audience_open {
        "Disconnected".into()
    } else if count == 1 {
        "1 display connected".into()
    } else {
        format!("{count} displays connected")
    };
    let title = if s.live.is_some() {
        label("●  Audience", 17., LIVE)
    } else {
        label("Audience", 17., WHITE)
    };
    col().gap(4.).child(title).child(label(status, 13., MUTED))
}

fn display_target() -> El {
    col()
        .key("open-display")
        .role("button")
        .label("Open display")
        .focusable(true)
        .press_on_return()
        .hover_group()
        .on_press(State::open_display)
}

fn audience_preview(s: &State, cx: &Cx<State>, width: f32) -> El {
    let height = width * 9. / 16.;
    let output = projection(s, cx, s.live, width, "monitor", s.live_outgoing.as_ref())
        .unwrap_or_else(|| {
            col()
                .key("monitor-black")
                .transition(rune::Transition::none())
                .size(width, height)
                .center()
                .fill(Color::BLACK)
                .child(label("Black screen", 14., MUTED))
        });
    let chip = row()
        .center()
        .gap(7.)
        .h(30.)
        .px(12.)
        .radius(15.)
        .fill(c(RAISED))
        .border(1., c(EDGE))
        .child(icon(&DISPLAY_ICON, 16.).color(c(WHITE)))
        .child(label("Open display", 13., WHITE));
    display_target().size(width, height).child(output).child(
        row()
            .absolute(0., height - 40.)
            .w(width)
            .justify_center()
            .group_opacity(0., 1.)
            .child(chip),
    )
}

fn playback_controls(s: &State) -> El {
    const BLUE: u32 = 0x91abff;
    const PURPLE: u32 = 0xd4a0ff;
    let (name, marker, color, border) = match s.playback {
        Playback::Preview if s.live.is_none() => {
            return control_frame("start", "Start")
                .size(239., 44.)
                .gap(6.)
                .radius(11.)
                .fill(c(0x147354))
                .hover(c(0x18825f))
                .press(c(0x10563f))
                .press_on_return()
                .child(icon(&PLAY_ICON, 19.).color(c(WHITE)))
                .child(label("Start", 15., WHITE))
                .on_press(State::play);
        }
        Playback::Preview => ("Frozen", icon(&FREEZE_ICON, 18.).color(c(BLUE)), BLUE, BLUE),
        Playback::Live => (
            "Live",
            el().size(12., 12.).radius(6.).fill(c(LIVE)),
            LIVE,
            GOLD,
        ),
        Playback::Following => (
            "Following",
            icon(&FOLLOW_ICON, 18.).color(c(PURPLE)),
            PURPLE,
            PURPLE,
        ),
    };
    let following = s.playback == Playback::Following;
    let follow = icon_control("follow", "Follow", &FOLLOW_ICON)
        .fill(c(if following { 0x624084 } else { RAISED }))
        .hover(c(if following { 0x79519e } else { HOVER }))
        .help(if following {
            "Return to Live"
        } else {
            "Follow selections, theme changes and edits"
        })
        .on_press(|s: &mut State, _: &mut Tx| s.toggle_follow());
    let frozen = s.playback == Playback::Preview;
    let freeze = icon_control("freeze", "Freeze", &FREEZE_ICON)
        .fill(c(if frozen { 0x355ac4 } else { RAISED }))
        .hover(c(if frozen { 0x4169d0 } else { HOVER }))
        .help(if frozen { "Return to Live" } else { "Freeze" })
        .on_press(|s: &mut State, tx: &mut Tx| {
            if s.playback == Playback::Preview {
                s.play(tx);
            } else {
                s.freeze();
            }
        });
    let stop = icon_control("stop", "Stop", &STOP_ICON)
        .fill(c(0x78383d))
        .help("Stop and return to black")
        .on_press(|s: &mut State, _: &mut Tx| s.blackout());
    row()
        .key("playback")
        .role("group")
        .label("Playback")
        .items_center()
        .padding(4.)
        .gap(3.)
        .radius(11.)
        .fill(c(INK))
        .border(1., c(border))
        .child(
            row()
                .w(114.)
                .center()
                .gap(6.)
                .child(marker)
                .child(label(name, 15., color)),
        )
        .child(follow)
        .child(freeze)
        .child(stop)
}

fn readability_button(s: &State) -> El {
    let description = format!("Readability · {}", s.selected.profile.name());
    control_frame("readability", &description)
        .help(description)
        .has_popup(HasPopup::Dialog)
        .expanded(s.settings_open)
        .press_on_return()
        .w(40.)
        .px(0.)
        .child(label("Aa", 16., if s.settings_open { GOLD } else { WHITE }))
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.jump = None;
            s.settings_open = !s.settings_open;
            if s.settings_open {
                tx.focus_when_shown("profile", true);
            }
        })
}

fn setting(
    id: &'static str,
    title: &str,
    value: String,
    choices: Vec<(String, Profile)>,
    current: Profile,
) -> El {
    let name = format!("{title} {value}");
    control_frame(id, &name)
        .has_popup(HasPopup::Menu)
        .press_on_return()
        .px(8.)
        .gap(6.)
        .grow(1.)
        .child(label(value, 14., WHITE).truncate())
        .child(icon(&CHEVRON_DOWN, 12.).color(c(MUTED)))
        .on_press(move |_: &mut State, tx: &mut Tx| {
            let menu = PopupMenu::new()
                .items(
                    choices
                        .iter()
                        .map(|(label, p)| {
                            PopupItem::new(serde_json::to_string(p).unwrap(), label.clone())
                                .checked(*p == current)
                        })
                        .collect::<Vec<_>>(),
                )
                .style(menu_style());
            tx.popup_menu(menu, id, |s: &mut State, picked, tx| {
                if let Some(profile) = picked.and_then(Profile::parse) {
                    s.readability(profile);
                    super::reveal(s, tx);
                }
            });
        })
}

fn settings(s: &State, w: f32, h: f32) -> El {
    use rune_kit_core::{Kit, RangeHandle, RangeSlider};
    let width = (w - 16.).clamp(1., 300.);
    let p = s.selected.profile;
    let caption = |name: &str, profile: Profile| {
        format!("{name} ({}–{} lines)", profile.preferred, profile.max)
    };
    let preset = setting(
        "profile",
        "Preset",
        caption(p.name(), p),
        Profile::PRESETS
            .into_iter()
            .map(|(name, pr)| (caption(name, pr), pr.with_scaling(p.scale_non_songs)))
            .collect(),
        p,
    );
    let preferred = setting(
        "preferred",
        "Aim for",
        p.preferred.to_string(),
        (1..=8)
            .map(|n| {
                (
                    format!("{n} lines"),
                    Profile {
                        preferred: n,
                        max: p.max.max(n),
                        ..p
                    },
                )
            })
            .collect(),
        p,
    );
    let maximum = setting(
        "maximum",
        "Line limit",
        p.max.to_string(),
        (1..=8)
            .map(|n| {
                (
                    format!("{n} lines"),
                    Profile {
                        max: n,
                        preferred: p.preferred.min(n),
                        ..p
                    },
                )
            })
            .collect(),
        p,
    );
    let percent = |n: usize| format!("{}%", n as f32 / 10.);
    let mut kit = Kit::neutral(true);
    kit.c.bg_accent = c(GOLD);
    kit.c.layer_03 = c(0x6c898b);
    let slider = RangeSlider::new("text-size", p.minimum as f32, p.size as f32)
        .range(50.0..=180.0)
        .step(5.)
        .width((width - 32.).max(1.))
        .low_label("Minimum text size")
        .high_label("Preferred text size")
        .low_value_text(percent(p.minimum))
        .high_value_text(percent(p.size))
        .on_change(|s: &mut State, handle, value, done| {
            let mut profile = s.selected.profile;
            match handle {
                RangeHandle::Low => profile.minimum = value as usize,
                RangeHandle::High => profile.size = value as usize,
            }
            s.adjust_readability(profile, done);
        })
        .build(&kit);
    // On tall, narrow screens keep the slide visible above the controls.
    let (anchor, align) = if w < 940. && h >= (w - 20.) * 9. / 16. + 426. {
        ("preview", rune::Align::Center)
    } else {
        ("readability", rune::Align::Start)
    };
    let mut panel = col()
        .key("readability-panel")
        .role("dialog")
        .label("Readability")
        .anchored(anchor, rune::Side::Bottom, align, 8.)
        .modal(true, |s: &mut State| s.settings_open = false)
        .w(width)
        .padding(16.)
        .gap(10.)
        .radius(12.)
        .shadow(8., 26., Color::BLACK.alpha(0.62))
        .fill(c(PANEL))
        .border(1., c(EDGE))
        .child(row().child(preset))
        .child(
            row()
                .items_center()
                .gap(10.)
                .child(label("Lines", 14., WHITE))
                .child(preferred)
                .child(label("–", 14., MUTED))
                .child(maximum),
        )
        .child(slider)
        .child(
            row()
                .center()
                .gap(6.)
                .child(label(format!("Text {}", percent(p.size)), 15., WHITE))
                .child(label(format!("(Min {})", percent(p.minimum)), 15., MUTED)),
        );
    panel = panel.child(
        control_frame("scale-non-songs", "Scale non-song text")
            .role("checkbox")
            .checked(p.scale_non_songs)
            .press_on_return()
            .child(label("Scale non-song text", 14., WHITE))
            .child(space())
            .child(label(
                if p.scale_non_songs { "On" } else { "Off" },
                14.,
                if p.scale_non_songs { GOLD } else { MUTED },
            ))
            .on_press(|s: &mut State, tx: &mut Tx| {
                let profile = s.selected.profile;
                s.readability(profile.with_scaling(!profile.scale_non_songs));
                super::reveal(s, tx);
            }),
    );
    if s.save_failed {
        panel = panel.child(label("Unsaved", 13., GOLD));
    }
    panel
}

fn pickers(s: &State, w: f32, wide: bool) -> El {
    let compact = !wide || w < 1170.;
    row()
        .items_center()
        .gap(if compact { 6. } else { 10. })
        .child(theme_picker(s, wide))
        .child(readability_button(s))
        .child(transition_picker(s.transition, compact))
}

fn presentation_controls(s: &State, w: f32, wide: bool) -> El {
    let compact = !wide || w < 1170.;
    let mut actions = row().items_center().gap(if compact { 6. } else { 10. });
    if s.search.is_none() {
        if w >= 530. {
            actions = actions.child(pickers(s, w, wide));
        }
        if !s.audience_open && cfg!(target_arch = "wasm32") {
            actions = actions.child(label("Disconnected", 14., LIVE));
        }
    }
    if s.audience_open || !cfg!(target_arch = "wasm32") {
        actions = actions.child(playback_controls(s));
    }
    actions
}

fn paging(s: &State, cx: &Cx<State>, width: f32) -> El {
    let indicator = if let Some(jump) = s.pending_jump(cx.unix_ms()) {
        cx.wake_at_unix(jump.expires_ms);
        label(format!("Go to {} ↵", jump.digits), 15., GOLD).truncate()
    } else {
        label(position(s.selected, s.deck()), 14., MUTED)
    };
    let mut controls = row()
        .justify_center()
        .items_center()
        .gap(8.)
        .child(button("previous", "←", |s| s.step(-1)).label("Previous slide"))
        .child(indicator)
        .child(button("next", "→", |s| s.step(1)).label("Next slide"));
    if s.service.is_some() && s.deck().kind != "service" {
        let mut back = control_frame("resume", "Return to service")
            .absolute(0., 0.)
            .press_on_return()
            .gap(8.)
            .child(icon(&RETURN_ICON, 17.).color(c(WHITE)))
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.resume();
                super::reveal(s, tx);
            });
        if width >= 560. {
            back = back.child(label("Return to service", 14., WHITE));
        } else {
            back = back.w(36.).px(0.).help("Return to service");
        }
        controls = controls.child(back);
    }
    controls
}

pub fn presenter(s: &State, cx: &mut Cx<State>) -> El {
    #[cfg(target_arch = "wasm32")]
    super::web::enable_edit_shortcut(
        s.search.is_none() && !s.settings_open && s.theme_preview.is_none(),
    );
    let (w, h) = cx.window_size();
    if s.search.is_some() {
        cx.press_on_return();
    }
    let root = if w < 940. || h < 530. {
        compact(s, cx, w, h)
    } else {
        wide(s, cx, w, h)
    };
    if let Some(candidate) = s.theme_preview {
        root.child(theme_browser::dialog(s, candidate, w, h))
    } else if s.settings_open && s.search.is_none() {
        root.child(settings(s, w, h))
    } else {
        root
    }
}

fn outline(s: &State, mut timeline: El) -> El {
    let f = s.selected;
    let deck = s.deck();
    if deck.collection() {
        let mut actions = col().px(12.).py(8.).gap(8.).child(
            control("find-section", "Find section  ·  S").on_press(|s: &mut State, tx: &mut Tx| {
                s.find_section();
                tx.focus_when_shown("query", false)
            }),
        );
        if deck.pages.iter().any(|p| p.hidden) {
            actions = actions.child(button(
                "alternatives",
                if s.show_hidden {
                    "Hide skipped"
                } else {
                    "Show skipped"
                },
                |s| s.show_hidden = !s.show_hidden,
            ));
        }
        timeline = timeline.child(actions);
    }
    let cues = deck.timeline(s.show_hidden);
    let mut previous = "";

    for (n, (i, name)) in cues.iter().enumerate() {
        let i = *i;
        let end = cues.get(n + 1).map_or(deck.pages.len(), |v| v.0);
        let page = &deck.pages[i];
        let selected = if deck.collection() {
            let group = &page.section_group;
            let key = (f.deck, group.clone());
            let closed = s.collapsed.contains(&key);
            if previous != group {
                previous = group;
                let caption = format!("{}  {group}", if closed { "▸" } else { "▾" });
                timeline = timeline.child(
                    action_frame(&format!("group-{i}"), &caption)
                        .fill(c(PANEL))
                        .justify_start()
                        .px(8.)
                        .child(
                            label(
                                caption,
                                13.,
                                if deck.pages[f.page].section_group == *group {
                                    GOLD
                                } else {
                                    MUTED
                                },
                            )
                            .truncate(),
                        )
                        .on_press(move |s: &mut State, _: &mut Tx| {
                            if !s.collapsed.remove(&key) {
                                s.collapsed.insert(key.clone());
                            }
                        }),
                );
            }
            if closed {
                continue;
            }
            page.section_id == deck.pages[f.page].section_id
        } else {
            (i..end).contains(&f.page)
        };
        let live = s.live.is_some_and(|live| {
            let output = s.frame_deck(live);
            let number = output.pages[live.page].number;
            output.id == deck.id
                && if deck.collection() {
                    deck.pages
                        .get(number.saturating_sub(1))
                        .is_some_and(|p| p.section_id == page.section_id)
                } else {
                    deck.pages[i..end].iter().any(|p| p.number == number)
                }
        });
        timeline = timeline.child(
            row()
                .key(format!("cue-{i}"))
                .role("button")
                .label(name.clone())
                .focusable(true)
                .min_h(38.)
                .py(5.)
                .px(8.)
                .items_center()
                .gap(9.)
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
                .child(
                    label(
                        if page.hidden {
                            format!("Skipped · {name}")
                        } else {
                            name.clone()
                        },
                        14.,
                        if selected { GOLD } else { WHITE },
                    )
                    .min_w(0.)
                    .shrink()
                    .wrap(),
                )
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.go(i);
                    super::reveal(s, tx)
                }),
        );
    }
    timeline
}

#[cfg(target_arch = "wasm32")]
fn edit_controls(s: &State) -> El {
    const PENCIL: Icon = Icon {
        name: "quick-edit",
        view: 24.,
        body: r#"<path d="M3 21l1.2-5.2L16.5 3.5a2.12 2.12 0 0 1 3 0l1 1a2.12 2.12 0 0 1 0 3L8.2 19.8 3 21Zm11-15 4 4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
    };
    const OPEN_SOURCE: Icon = Icon {
        name: "edit-source",
        view: 24.,
        body: r#"<path d="M10 5H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5M10 14 21 3m-7 0h7v7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
    };
    let mut actions = row().items_center().gap(6.);
    if !s.deck().pages[s.selected.page].boxes.is_empty() {
        let mut quick = icon_control("quick-edit", "Quick edit", &PENCIL)
            .help("Quick edit (E)")
            .on_press(|s: &mut State| super::web::begin_edit(s, false));
        if super::web::edited(&s.deck().id, s.selected.page) {
            quick = quick
                .label("Quick edit, temporary edit applied")
                .help("Quick edit (E) · Edit or restore original text")
                .child(
                    el().absolute(25., 25.)
                        .size(7., 7.)
                        .radius(3.5)
                        .fill(c(GOLD)),
                );
        }
        actions = actions.child(quick);
    }
    if super::web::can_open_source() {
        actions = actions.child(
            icon_control("edit-source", "Edit source", &OPEN_SOURCE)
                .help("Edit source in the default Markdown app (Cmd/Ctrl+E)")
                .on_press(|s: &mut State| super::web::begin_edit(s, true)),
        );
    }
    actions
}

fn wide(s: &State, cx: &mut Cx<State>, w: f32, h: f32) -> El {
    let f = s.selected;
    let deck = s.deck();
    let p = &deck.pages[f.page];
    let browsing = s.search.is_some();
    let left = (w * 0.18).clamp(182., 310.);
    let right = (w * 0.23).clamp(226., 430.);
    let pane_gap = 22.;
    let mid = (w - left - right - 2. * pane_gap - 20.).max(1.);
    let sw = mid.min((h - 336.) * 16. / 9.).max(1.);
    let mut bar = panel(row().h(66.).px(20.).items_center().gap(12.));
    if browsing {
        bar = bar
            .child(library_back())
            .child(label("Library", 21., GOLD))
            .child(space());
    } else {
        let brand = row()
            .w(left + pane_gap - 20. - 12.)
            .items_center()
            .gap(12.)
            .child(library_button())
            .child(brand(30.));
        bar = bar.child(brand).child(presentation_title(s, 20.));
    }
    let root = col()
        .w_full()
        .h_full()
        .fill(c(INK))
        .child(bar.child(presentation_controls(s, w, true)));
    if browsing {
        return root.child(library(s, cx, w, h - 66.));
    }
    let mut timeline = panel(col())
        .key("timeline")
        .w(left)
        .h_full()
        .py(12.)
        .scroll(ScrollSpec::default())
        .child(
            row().px(12.).child(
                label(
                    if deck.kind == "service" {
                        "Order of service"
                    } else {
                        "Sections"
                    },
                    16.,
                    WHITE,
                )
                .h(26.),
            ),
        );
    timeline = outline(s, timeline);
    let section = label(&p.section, 14., GOLD).truncate();
    #[cfg(target_arch = "wasm32")]
    let section = row()
        .items_center()
        .gap(6.)
        .child(section.min_w(0.).grow(1.))
        .child(edit_controls(s));
    let mut center = col().w(mid).h_full().gap(12.).py(18.).child(
        col().grow(1.).center().child(
            col()
                .w(sw)
                .gap(10.)
                .child(section)
                .child(preview(s, cx, sw))
                .child(paging(s, cx, sw)),
        ),
    );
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
                            theme: s.preferred_theme.for_page(page),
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
        .min_h(0.)
        .grow(1.)
        .gap(12.)
        .scroll(ScrollSpec::default())
        .child(audience_heading(s))
        .child(audience_preview(s, cx, right));
    if let Some(live) = s.live {
        let deck = s.frame_deck(live);
        rail = rail.child(
            label(
                format!("{}  ·  {}", deck.title, deck.pages[live.page].number),
                14.,
                MUTED,
            )
            .key("monitor-caption")
            .truncate(),
        );
    }
    if p.missing_media(f.theme) {
        rail = rail.child(label("Original media omitted", 14., GOLD).key("media"))
    }
    if let Some(warning) = pages(p, f.theme, f.profile)[f.part].warning(p, f.profile) {
        rail = rail.child(label(warning, 14., GOLD).key("fit").wrap())
    }
    if !p.notes.is_empty() {
        rail = rail
            .child(label("Presenter notes", 16., GOLD).key("notes-heading"))
            .child(label(&p.notes, 14., MUTED).key("notes").wrap())
    }
    let mut next = col().gap(7.).child(label("Up next", 16., GOLD));
    if let Some((i, part)) = s.adjacent(1) {
        let page = &deck.pages[i];
        let layouts = pages(page, s.preferred_theme.for_page(page), f.profile);
        let excerpt = layouts[part]
            .body
            .as_deref()
            .and_then(|body| body.lines().next())
            .unwrap_or(page.excerpt());
        next = next
            .key("up-next")
            .role("button")
            .label(format!("Up next: {excerpt}"))
            .focusable(true)
            .press_on_return()
            .hover(c(RAISED))
            .child(label(excerpt, 16., WHITE).wrap().max_lines(2))
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.step(1);
                super::reveal(s, tx)
            });
    } else {
        next = next.child(label("End of presentation", 14., MUTED));
    }
    let rail = col()
        .w(right)
        .h_full()
        .py(18.)
        .gap(12.)
        .child(rail)
        .child(el().h(1.).fill(c(RAISED)))
        .child(next.min_h(tw * 9. / 16. + 8.));
    root.child(
        row()
            .grow(1.)
            .min_h(0.)
            .gap(pane_gap)
            .child(timeline)
            .child(center)
            .child(rail),
    )
}

// Keep projection controls on screen when the presenter shares a small laptop
// screen with another app. The long cue list scrolls independently.
fn compact(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let f = s.selected;
    let d = s.deck();
    let p = &d.pages[f.page];
    let browsing = s.search.is_some();
    let header = row().items_center().gap(8.);
    let header = if browsing {
        header
            .child(library_back())
            .child(label("Library", 17., GOLD).grow(1.))
    } else {
        let mut header = header.child(library_button());
        // Reserve room for the presentation title beside the theme picker.
        if w >= 440. {
            header = header.child(brand(21.));
        }
        header.child(presentation_title(s, 16.))
    };
    let separate_pickers = w < 530.;
    let header = if separate_pickers && !browsing {
        header.child(pickers(s, w, false))
    } else {
        header
    };
    let actions = presentation_controls(s, w, false);
    let single_row = w >= 760.;
    let header = if single_row {
        col().child(header.child(actions))
    } else {
        col()
            .gap(8.)
            .child(header)
            .child(row().justify_end().child(actions))
    };
    let root = col()
        .w_full()
        .h_full()
        .padding(10.)
        .gap(10.)
        .fill(c(INK))
        .child(header);
    if browsing {
        let header_height = if single_row { 66. } else { 110. };
        return root.child(library(s, cx, w - 20., (h - header_height).max(0.)));
    }
    let reserved = if single_row { 252. } else { 296. };
    let width = (w - 20.).min((h - reserved).max(64.) * 16. / 9.).max(1.);
    let mut cues = panel(col())
        .radius(8.)
        .min_h(0.)
        .grow(1.)
        .py(6.)
        .scroll(ScrollSpec::default());

    let mut notes = col().px(12.).gap(5.);
    if p.missing_media(f.theme) {
        notes = notes.child(label("Original media omitted", 13., GOLD));
    }
    if let Some(warning) = pages(p, f.theme, f.profile)[f.part].warning(p, f.profile) {
        notes = notes.child(label(warning, 13., GOLD).wrap());
    }
    if !p.notes.is_empty() {
        notes = notes.child(label(&p.notes, 14., MUTED).wrap())
    }
    cues = outline(s, cues.child(notes));
    #[cfg(target_arch = "wasm32")]
    let cues = col()
        .min_h(0.)
        .grow(1.)
        .gap(6.)
        .child(edit_controls(s))
        .child(cues);
    let caption = s
        .live
        .map(|live| {
            let deck = s.frame_deck(live);
            format!("{} · {}", deck.title, deck.pages[live.page].number)
        })
        .unwrap_or_else(|| "Black screen".into());
    root.child(
        display_target().radius(7.).hover(c(RAISED)).child(
            row()
                .items_center()
                .gap(10.)
                .child(audience_heading(s))
                .child(label(caption, 14., MUTED).min_w(0.).grow(1.).truncate())
                .child(icon(&DISPLAY_ICON, 18.).color(c(WHITE))),
        ),
    )
    .child(
        row().justify_center().child(
            col()
                .w(width)
                .gap(8.)
                .child(preview(s, cx, width))
                .child(paging(s, cx, width)),
        ),
    )
    .child(cues)
}
