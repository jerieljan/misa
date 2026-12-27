use serde_json::Value;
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
    pub terms: String,
    pub layout: std::cell::OnceCell<(Vec<super::view::Line>, f32)>,
    pub number: usize,
    pub section: String,
    pub heading: String,
    pub body: String,
    pub footer: String,
    pub notes: String,
    pub hidden: bool,
    pub media: bool,
}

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

pub fn load(root: &Path) -> Vec<Deck> {
    let catalog = read(&root.join("catalog.json"));
    let mut decks = Vec::new();
    for entry in catalog.as_array().unwrap() {
        let deck = read(&root.join(field(entry, "file")));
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
        let mut pages = Vec::new();
        for slide in deck["slides"].as_array().unwrap() {
            let body = slide["boxes"]
                .as_array()
                .unwrap()
                .iter()
                .map(lines)
                .collect::<Vec<_>>()
                .join("\n\n")
                .trim()
                .to_owned();
            let section = ["sectionName", "section", "use"]
                .iter()
                .map(|k| field(slide, k))
                .find(|v| !v.is_empty())
                .unwrap_or_else(|| cue(&body));
            let heading = field(slide, "heading");
            let footer = ["section", "use", "caption", "credit", "footer"]
                .iter()
                .flat_map(|k| {
                    lines(&slide[k])
                        .lines()
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            terms.push_str(&format!(" {heading} {body} {section} {footer}"));
            pages.push(Page {
                layout: Default::default(),
                terms: fold(&format!("{heading} {body} {section} {footer}")),
                number: slide["slide"].as_u64().unwrap() as usize,
                section,
                heading,
                body,
                footer,
                notes: field(slide, "notes"),
                hidden: slide["hidden"] == true,
                media: slide["media"].as_array().is_some_and(|a| !a.is_empty()),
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
    pub fn timeline(&self) -> Vec<(usize, String)> {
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
