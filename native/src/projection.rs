use super::{
    Deck, Transition,
    layout::{Layout, Theme},
    library,
};
use serde_json::{Value, json};

// Send only this displayed part, never the source deck or its private notes.
pub fn encode(
    d: &Deck,
    p: &library::Page,
    theme: Theme,
    transition: Transition,
    index: usize,
    part: &Layout,
) -> Value {
    let boxes = part
        .body
        .as_ref()
        .map_or_else(|| p.boxes.clone(), |text| vec![text.clone()]);
    let heading = if p.heading.is_empty() && theme.plain() {
        &p.song_title
    } else {
        &p.heading
    };
    json!({
        "id":d.id, "kind":d.kind, "title":d.title, "theme":theme.id(), "transition":transition.name(),
        "projection":part,
        "page":{
            "slide":p.number, "part":index+1, "heading":heading,
            "type":if p.card{"card"}else{"text"},
            "chorus":p.chorus, "omittedMedia":p.media,
            "boxes":boxes.iter().map(|b|b.split('\n').collect::<Vec<_>>()).collect::<Vec<_>>(),
            "footer":[p.footer]
        }
    })
}

// Accept older frames without measured lines while the server holds a slide.
pub fn decode(mut v: Value) -> Option<(Deck, Theme)> {
    let page = v["page"].take();
    if !page["boxes"].is_array() || page["slide"].as_u64().is_none() {
        return None;
    }
    let theme = v["theme"].as_str().and_then(super::Theme::parse)?;
    v["slides"] = json!([page]);
    let projection = serde_json::from_value::<super::layout::Layout>(v["projection"].take()).ok();
    let mut deck = library::parse(vec![v]).pop()?;
    deck.pages[0].projected = projection.map(|part| std::rc::Rc::new(vec![part]));
    Some((deck, theme))
}
