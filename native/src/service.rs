// Collection designs share one measured canvas across thumbnails and projection.
use crate::{
    State, Theme,
    layout::{Layout, Line, balanced},
    library::Page,
};
use rune::{Color, El, Pixels, SurfaceFit, el};
use std::sync::OnceLock;
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, io, path::Path};

pub const ARTWORK_FILES: [&str; 4] = ["church.jpg", "chapel.jpg", "products.jpg", "poster.jpg"];
static ARTWORK: OnceLock<[Vec<u8>; ARTWORK_FILES.len()]> = OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub fn init_from_dir(dir: Option<&Path>) {
    let loaded = ARTWORK_FILES.map(|name| {
        let Some(dir) = dir else {
            return Vec::new();
        };
        match fs::read(dir.join(name)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => panic!("Cannot read {}: {e}", dir.join(name).display()),
        }
    });
    let _ = ARTWORK.set(loaded);
}

#[cfg(target_arch = "wasm32")]
pub fn init_from_bytes(bytes: [Vec<u8>; ARTWORK_FILES.len()]) {
    let _ = ARTWORK.set(bytes);
}

fn art(index: usize) -> &'static [u8] {
    ARTWORK
        .get()
        .map(|all| all[index].as_slice())
        .unwrap_or(&[])
}

pub fn missing(design: &str) -> bool {
    match design {
        "poster" => art(3).is_empty(),
        "products" => art(2).is_empty(),
        "prayer-title" => art(1).is_empty(),
        "welcome" | "celebration" | "response" | "readings" | "acclamation" => art(0).is_empty(),
        _ => false,
    }
}

pub fn has_design(p: &Page) -> bool {
    p.mode == crate::layout::Mode::Auto && !matches!(p.design.as_str(), "" | "poster" | "black")
}

pub fn active(p: &Page, t: Theme) -> bool {
    custom_background(p, t) || crate::library_theme::layout(t, p).is_some()
}

pub fn custom_background(p: &Page, t: Theme) -> bool {
    (t == Theme::Service && has_design(p)) || matches!(p.design.as_str(), "poster" | "black")
}

// Fit each block in its own rectangle. Footer labels and responses never compete
// for space, and long translations retain their authored page boundaries.
pub fn measure(p: &Page, t: Theme, sizing: Option<(f32, f32)>) -> Layout {
    let mut layout = Layout {
        lines: vec![],
        size: f32::MAX,
        body: None,
        fits: true,
    };
    let mut block = |text: &str,
                     [x, y, w, h]: [f32; 4],
                     mut size: f32,
                     weight: f32,
                     align: f32,
                     minor: bool| {
        if text.is_empty() {
            return;
        }
        if !minor && let Some((target, minimum)) = sizing {
            // Scale from the largest body block, keeping smaller blocks readable.
            let reference = match (t, p.design.as_str()) {
                (Theme::Service, "welcome" | "dialogue") => 110.,
                (Theme::Service, "products") if !art(2).is_empty() => 91.,
                _ => size,
            };
            size = (target * (size / reference)).max(minimum);
        }
        loop {
            let line = Line {
                x: Some(x),
                y,
                value: String::new(),
                size,
                weight,
                heading: false,
                minor,
            };
            let rows = balanced(text, line.style(t, 1.), w, true);
            let leading = size * 1.14;
            let height = rows.len() as f32 * leading;
            let fits = height <= h && rows.iter().all(|(_, width)| *width <= w + 0.5);
            if fits || size <= 16. {
                layout.fits &= fits;
                if !minor {
                    layout.size = layout.size.min(size);
                }
                for (i, (value, width)) in rows.into_iter().enumerate() {
                    layout.lines.push(Line {
                        value: value.into(),
                        x: Some(x + (w - width) * align),
                        y: y + if t == Theme::Service && p.design == "readings" && !minor {
                            0.
                        } else {
                            (h - height) / 2.
                        } + i as f32 * leading,
                        ..line
                    });
                }
                break;
            }
            size -= 2.;
        }
    };
    if let Some(template) = crate::library_theme::layout(t, p) {
        template.measure(p, t, &mut block);
    } else {
        custom_blocks(p, &mut block);
    }
    if layout.size == f32::MAX {
        layout.size = 120.;
    }
    layout
}

fn custom_blocks(p: &Page, block: &mut impl FnMut(&str, [f32; 4], f32, f32, f32, bool)) {
    let b = |i: usize| p.boxes.get(i).map(String::as_str).unwrap_or("");
    match p.design.as_str() {
        "welcome" | "dialogue" => {
            block(b(0), [80., 140., 1440., 270.], 82., 420., 0.5, false);
            block(b(1), [70., 414., 1460., 280.], 110., 620., 0.5, false);
        }
        "celebration" | "readings" => {
            let readings = p.design == "readings";
            if readings {
                block(b(0), [80., 46., 1460., 500.], 92., 540., 1., false);
            }
            let title = if readings { b(1) } else { &p.body };
            block(
                &title.to_uppercase(),
                [170., 592., 1360., 235.],
                104.,
                720.,
                1.,
                readings,
            );
        }
        "response" | "acclamation" => {
            let label = usize::from(p.design != "response");
            block(
                b(1 - label),
                [80., 60., 1440., 640.],
                106.,
                620.,
                0.5,
                false,
            );
            block(
                &b(label).to_uppercase(),
                [110., 740., 1410., 100.],
                59.,
                640.,
                1.,
                true,
            );
        }
        "prayer-title" => block(&p.body, [480., 60., 1040., 780.], 88., 680., 1., false),
        "products" if art(2).is_empty() => {
            block(&p.body, [95., 70., 1410., 760.], 90., 620., 0.5, false)
        }
        "poster" if art(3).is_empty() => {
            block(&p.body, [95., 70., 1410., 760.], 90., 620., 0.5, false)
        }
        "products" => {
            block(b(0), [832., 65., 710., 300.], 91., 730., 0.5, false);
            block(b(1), [832., 370., 710., 200.], 83., 730., 0.5, false);
            block(b(2), [832., 580., 710., 230.], 62., 570., 0.5, false);
        }
        "black" | "poster" => {}
        _ => block(
            &p.body,
            [
                86.,
                42.,
                1428.,
                if p.footer.is_empty() { 816. } else { 710. },
            ],
            108.,
            480.,
            0.5,
            false,
        ),
    }
    block(&p.footer, [54., 760., 1492., 120.], 43., 650., 0., true);
}

pub(crate) fn decode(bytes: &[u8]) -> Option<Pixels> {
    let mut decoder = jpeg_decoder::Decoder::new(bytes);
    decoder.set_max_decoding_buffer_size(48 * 1024 * 1024);
    decoder.read_info().ok()?;
    let info = decoder.info()?;
    if info.pixel_format != jpeg_decoder::PixelFormat::RGB24
        || u64::from(info.width) * u64::from(info.height) > 16_000_000
    {
        return None;
    }
    let rgb = decoder.decode().ok()?;
    let rgba = rgb
        .chunks_exact(3)
        .flat_map(|p| [p[0], p[1], p[2], 255])
        .collect::<Vec<_>>();
    let pixels = Pixels::new();
    pixels.set(info.width.into(), info.height.into(), rgba);
    Some(pixels)
}

fn accent(p: &Page) -> u32 {
    u32::from_str_radix(p.accent.trim_start_matches('#'), 16).unwrap_or(0x8433c9)
}

pub fn dark_banner_text(p: &Page, line: &Line) -> bool {
    let banner = match p.design.as_str() {
        "celebration" => true,
        "readings" | "response" | "acclamation" => line.minor,
        _ => false,
    };
    banner && accent(p) == 0xffffff
}

pub fn background(s: &State, root: El, p: &Page, k: f32, slot: &str) -> El {
    let photo = |root: El, i: usize, data: &'static [u8], [x, y, w, h]: [f32; 4]| {
        if data.is_empty() {
            return root;
        }
        let Some(pixels) = s.art[i].get_or_init(|| decode(data)) else {
            return root;
        };
        root.child(
            el().key(format!("{slot}-art-{i}"))
                .absolute(x * k, y * k)
                .size(w * k, h * k)
                .pixels_fit(pixels, SurfaceFit::Fill),
        )
    };
    let black = root.fill(Color::BLACK);
    if p.design == "poster" {
        return photo(black, 3, art(3), [350., 0., 900., 900.]);
    }

    match p.design.as_str() {
        "notice" => black.fill(Color::srgb(0x125451)),
        "products" => photo(black.fill(Color::WHITE), 2, art(2), [12., 110., 802., 680.]),
        "prayer-title" => photo(black, 1, art(1), [0., -150., 1600., 1200.]).child(
            el().absolute(0., 0.)
                .size(1600. * k, 900. * k)
                .fill(Color::BLACK)
                .opacity(0.48),
        ),
        "welcome" | "celebration" | "response" | "readings" | "acclamation" => {
            let title = matches!(p.design.as_str(), "celebration" | "readings");
            let screen = photo(black, 0, art(0), [0., 0., 1600., 900.]).child(
                el().absolute(0., 0.)
                    .size(1600. * k, 900. * k)
                    .fill(Color::BLACK)
                    .opacity(if title { 0.20 } else { 0.58 }),
            );
            if p.design == "welcome" {
                return screen;
            }
            let accent = accent(p);
            let (x, y, h) = if title {
                (132., 584., 252.)
            } else {
                (0., 730., 120.)
            };
            screen.child(
                el().absolute(x * k, y * k)
                    .size((1600. - x) * k, h * k)
                    .fill(Color::srgb(accent)),
            )
        }
        _ => black,
    }
}
