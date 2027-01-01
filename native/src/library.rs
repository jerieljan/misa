use serde_json::Value;
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::Path};

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
pub fn fold(text: &str) -> String {
    text.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub struct Deck {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub source: String,
    pub group: String,
    pub pages: Vec<Page>,
    pub terms: String,
}
pub struct Page {
    pub kind: String,
    pub terms: String,
    pub layouts: super::layout::Cache,
    pub mode: super::layout::Mode,
    pub placements: Vec<super::layout::Placement>,
    pub projected: Option<std::rc::Rc<Vec<super::layout::Layout>>>,
    pub boxes: Vec<String>,
    pub chorus: bool,
    pub card: bool,
    pub intentional_blank: bool,
    pub song: bool,
    pub song_title: String,
    pub number: usize,
    pub section: String,
    pub section_id: String,
    pub section_group: String,
    pub design: String,
    pub accent: String,
    pub theme_cues: std::collections::HashMap<String, crate::library_theme::Cue>,
    pub heading: String,
    pub body: String,
    pub footer: String,
    pub notes: String,
    pub hidden: bool,
    pub media: bool,
}

#[cfg(not(target_arch = "wasm32"))]
fn read(path: &Path) -> Value {
    let data = fs::read(path).unwrap_or_else(|e| {
        panic!(
            "{}: {e}. Run uv run tools/presentations.py build first.",
            path.display()
        )
    });
    serde_json::from_slice(&data).expect("Invalid presentation JSON")
}
fn field(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().trim().to_owned()
}
fn lines(v: &Value) -> String {
    match v {
        Value::Array(a) => a.iter().map(lines).collect::<Vec<_>>().join("\n"),
        Value::String(s) => s.clone(),
        _ => String::new(),
    }
}

fn cue(body: &str) -> String {
    let line = body.lines().next().unwrap_or("").trim();
    let lower = line.to_lowercase();
    if lower.starts_with("panalangin ng sambayanan")
        || lower.starts_with("panalanging pangkalahatan")
        || lower.starts_with("panalangin sa ")
        || lower.contains("sunday of advent")
    {
        return line.to_owned();
    }
    for name in [
        "announcements",
        "mga patalastas",
        "entrance hymn",
        "pambungad",
        "penitential act",
        "kyrie",
        "gloria",
        "papuri",
        "first reading",
        "unang pagbasa",
        "responsorial psalm",
        "salmong tugunan",
        "second reading",
        "ikalawang pagbasa",
        "gospel acclamation",
        "alleluia",
        "ebanghelyo",
        "gospel",
        "creed",
        "prayers of the faithful",
        "panalangin ng bayan",
        "offertory",
        "paghahandog",
        "holy, holy",
        "sanctus",
        "memorial acclamation",
        "our father",
        "ama namin",
        "lamb of god",
        "kordero ng diyos",
        "communion",
        "pakikinabang",
        "final blessing",
        "recessional",
    ] {
        if lower == name || lower.starts_with(&format!("{name}:")) {
            return line.to_owned();
        }
    }
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load(root: &Path) -> Vec<Deck> {
    let catalog = read(&root.join("catalog.json"));
    parse(
        catalog
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| {
                let mut deck = read(&root.join(field(entry, "file")));
                deck["source"] = entry["source"].clone();
                deck
            })
            .collect(),
    )
}

pub fn parse(values: Vec<Value>) -> Vec<Deck> {
    let mut decks = Vec::new();
    for deck in values {
        let entry = &deck;
        let mut terms = [
            &entry["title"],
            &entry["source"],
            &deck["aliases"],
            &deck["tags"],
            &deck["use"],
        ]
        .into_iter()
        .map(lines)
        .collect::<Vec<_>>()
        .join(" ");
        let mut pages: Vec<Page> = Vec::new();
        let mut repeats = std::collections::HashMap::<String, usize>::new();
        for slide in deck["slides"].as_array().unwrap() {
            let boxes = slide["boxes"]
                .as_array()
                .unwrap()
                .iter()
                .map(lines)
                .collect::<Vec<_>>();
            let body = boxes.join("\n\n").trim().to_owned();
            let section = ["sectionName", "section", "use"]
                .iter()
                .map(|k| field(slide, k))
                .find(|v| !v.is_empty())
                .unwrap_or_else(|| cue(&body));
            let heading = field(slide, "heading");
            let footer = ["section", "use", "credit", "caption", "footer"]
                .iter()
                .flat_map(|k| {
                    lines(&slide[k])
                        .lines()
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            let section_group = field(slide, "sectionGroup");
            let design = field(slide, "design");
            let content = format!("{heading} {body} {section} {footer} {section_group}");
            terms.push(' ');
            terms.push_str(&content);
            let song = deck["kind"] == "song";
            let card = slide["type"] == "card";
            let label = ["section", "sectionName"]
                .iter()
                .map(|k| field(slide, k))
                .find(|v| !v.is_empty())
                .unwrap_or_default()
                .to_lowercase();
            let prefix = label
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or("");
            let mut chorus = slide["chorus"] == true
                || (song
                    && matches!(
                        prefix,
                        "chorus" | "refrain" | "koro" | "korus" | "tugon" | "ref" | "cho"
                    ));
            if song
                && matches!(prefix, "" | "part" | "section")
                && slide["hidden"] != true
                && boxes.len() == 1
                && body.lines().filter(|l| !l.trim().is_empty()).count() >= 2
            {
                let first = *repeats.entry(body.clone()).or_insert(pages.len());
                if pages.len() > first + 1 {
                    pages[first].chorus = true;
                    chorus = true;
                }
            }
            pages.push(Page {
                kind: field(&deck, "kind"),
                layouts: Default::default(),
                projected: None,
                mode: match slide["layout"].as_str() {
                    Some("fixed") => super::layout::Mode::Fixed,
                    Some("keep-together") => super::layout::Mode::Together,
                    Some("responsive") => super::layout::Mode::Responsive,
                    _ if song && !card && !boxes.is_empty() => super::layout::Mode::Responsive,
                    _ => super::layout::Mode::Auto,
                },
                placements: serde_json::from_value(slide["placements"].clone()).unwrap_or_default(),
                card,
                intentional_blank: slide["type"] == "no-text",
                chorus,
                song,
                song_title: if song && slide["heading"].is_null() && (card || !boxes.is_empty()) {
                    field(entry, "title")
                } else {
                    String::new()
                },
                boxes,
                terms: fold(&content),
                section_id: field(slide, "sectionId"),
                section_group,
                theme_cues: serde_json::from_value(slide["themes"].clone()).unwrap_or_default(),
                accent: field(slide, "accent"),
                design: design.clone(),
                number: slide["slide"].as_u64().unwrap() as usize,
                section,
                heading,
                body,
                footer,
                notes: field(slide, "notes"),
                hidden: slide["hidden"] == true,
                media: slide["omittedMedia"] == true
                    || design.is_empty()
                        && slide["media"].as_array().is_some_and(|a| !a.is_empty()),
            });
        }
        if !pages.is_empty() {
            decks.push(Deck {
                id: field(entry, "id"),
                title: field(entry, "title"),
                kind: field(entry, "kind"),
                source: field(entry, "source"),
                group: field(entry, "group"),
                pages,
                terms: fold(&terms),
            });
        }
    }
    decks.sort_by_cached_key(|d| d.title.to_lowercase());
    decks
}

impl Page {
    pub fn missing_media(&self, theme: crate::Theme) -> bool {
        if let Some(layout) = crate::library_theme::layout(theme, self) {
            return self.media || (layout.portrait() && crate::library_theme::missing(theme));
        }
        self.media || (crate::service::active(self, theme) && crate::service::missing(&self.design))
    }
    pub fn title(&self) -> &str {
        if self.heading.is_empty() {
            &self.song_title
        } else {
            &self.heading
        }
    }

    pub fn excerpt(&self) -> &str {
        if !self.body.is_empty() {
            self.body.lines().next().unwrap()
        } else if !self.heading.is_empty() {
            &self.heading
        } else if !self.footer.is_empty() {
            &self.footer
        } else {
            "Blank slide"
        }
    }
}
impl Deck {
    pub fn adjacent(&self, at: usize, delta: isize) -> Option<usize> {
        let mut i = at;
        loop {
            i = i.checked_add_signed(delta)?;
            if !self.pages.get(i)?.hidden {
                return Some(i);
            }
        }
    }
    pub fn first(&self) -> usize {
        self.pages.iter().position(|p| !p.hidden).unwrap_or(0)
    }
    pub fn collection(&self) -> bool {
        !self.pages[0].section_id.is_empty()
    }
    pub fn timeline(&self, hidden: bool) -> Vec<(usize, String)> {
        if self.collection() {
            let mut start = 0;
            return self
                .pages
                .chunk_by(|a, b| a.section_id == b.section_id)
                .filter_map(|section| {
                    let base = start;
                    start += section.len();
                    let offset = section
                        .iter()
                        .position(|p| !p.intentional_blank && !p.hidden)
                        .or_else(|| section.iter().position(|p| !p.hidden))
                        .or_else(|| hidden.then_some(0))?;
                    Some((base + offset, section[0].section.clone()))
                })
                .collect();
        }
        let mut result = vec![];
        let mut last = "";
        for (i, p) in self.pages.iter().enumerate() {
            if p.hidden {
                continue;
            }
            if !p.section.is_empty() && p.section != last {
                last = &p.section;
                result.push((i, p.section.clone()));
            } else if result.is_empty()
                || (p.section.is_empty() && i - result.last().unwrap().0 >= 8)
            {
                last = "";
                result.push((i, p.excerpt().to_owned()));
            }
        }
        result
    }
}
