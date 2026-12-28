# /// script
# requires-python = ">=3.11"
# dependencies = ["pyyaml==6.0.5"]
# ///
"""Compile independent Markdown presentations or seed them from the first import."""
import argparse
from collections import Counter, defaultdict
from pathlib import Path
import json
import re
import unicodedata

import yaml

ROOT = Path(__file__).resolve().parents[1]
LIB = ROOT / "library"
CONTENT = ROOT / "presentations"
BOX = "<!-- box -->"
CUE = "<!-- slide "
ID = re.compile(r"[a-z0-9][a-z0-9_-]*")


class Loader(yaml.SafeLoader):
    def construct_mapping(self, node, deep=False):
        keys = [self.construct_object(k) for k, _ in node.value]
        if len(keys) != len(set(keys)):
            raise ValueError("Duplicate YAML field")
        return super().construct_mapping(node, deep)


def read(path):
    return json.loads(path.read_text(encoding="utf8"))


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf8")


def fold(text):
    plain = unicodedata.normalize("NFKD", text.casefold())
    return " ".join(re.findall(r"[^\W_]+", "".join(c for c in plain if not unicodedata.combining(c))))


def trim(lines):
    start, end = 0, len(lines)
    while start < end and not lines[start].strip():
        start += 1
    while end > start and not lines[end-1].strip():
        end -= 1
    return lines[start:end]


def page(lines, defaults):
    lines = trim(lines)
    attrs = dict(defaults)
    if lines and lines[0].startswith(CUE):
        line = lines.pop(0)
        if not line.endswith(" -->"):
            raise ValueError("Unclosed slide cue")
        cue = yaml.load(line[len(CUE):-4], Loader=Loader)
        if not isinstance(cue, dict):
            raise ValueError("A slide cue must be a mapping")
        for k, v in cue.items():
            if v is None:
                attrs.pop(k, None)
            else:
                attrs[k] = v
    if set(attrs) & {"slide", "passage", "boxes"}:
        raise ValueError("Reserved slide field")
    if not isinstance(attrs.get("hidden", False), bool):
        raise ValueError("hidden must be true or false")
    if attrs.get("layout", "responsive") not in ("responsive", "keep-together", "fixed"):
        raise ValueError("layout must be responsive, keep-together or fixed")
    boxes = [[]]
    for line in trim(lines):
        if line == BOX:
            boxes.append([])
        elif line.startswith(CUE):
            raise ValueError("Slide cues go at the start of a slide")
        else:
            boxes[-1].append(line.removeprefix("\\"))
    boxes = [trim(b) for b in boxes]
    if boxes == [[]]:
        if not attrs.get("type"):
            raise ValueError("Give empty slides an explicit type")
        boxes = []
    if any(not b for b in boxes):
        raise ValueError("Empty text box")
    if "placements" in attrs:
        positions = attrs["placements"]
        if (attrs.get("layout") != "fixed" or not isinstance(positions, list)
                or len(positions) != len(boxes)):
            raise ValueError("Fixed slides need one placement per text box when using placements")
        for pos in positions:
            if (not isinstance(pos, dict) or set(pos) != {"x", "y", "size"}
                    or any(type(n) is not int for n in pos.values())
                    or not (0 <= pos["x"] < 1600 and 0 <= pos["y"] < 900 and 1 <= pos["size"] <= 900)):
                raise ValueError("Use integer x, y and size values on the 1600 × 900 canvas")
    return {**attrs, "boxes": boxes}


def collection(meta, defaults, root):
    entries = meta.get("sections")
    if not isinstance(entries, list) or not entries:
        raise ValueError("A collection needs an ordered list of sections")
    slides, seen = [], set()
    for entry in entries:
        if not isinstance(entry, dict) or set(entry) - {"id", "title", "group", "design", "accent"}:
            raise ValueError(f"Invalid section: {entry}")
        uid = entry.get("id")
        if not isinstance(uid, str) or not ID.fullmatch(uid) or uid in seen:
            raise ValueError(f"Missing, invalid or duplicate section id: {uid}")
        seen.add(uid)
        for field in ("title", "group"):
            if not isinstance(entry.get(field), str) or not entry[field].strip():
                raise ValueError(f"{uid} needs a {field}")
        path = root / "sections" / f"{uid}.md"
        attrs = {**defaults, **{k: entry[k] for k in ("design", "accent") if k in entry}}
        for chunk in path.read_text(encoding="utf8").split("\n---\n"):
            try:
                item = page(chunk.splitlines(), attrs)
                if item.get("design", "") not in ("", "black", "welcome", "celebration",
                        "readings", "response", "acclamation", "prayer-title", "prayer",
                        "notice", "products", "poster", "missal", "dialogue"):
                    raise ValueError("Unknown service design")
                count = {"black": 0, "dialogue": 2, "welcome": 2, "response": 2, "readings": 2,
                         "acclamation": 2, "products": 3, "poster": 1}.get(item.get("design"))
                if count is not None and len(item["boxes"]) != count:
                    raise ValueError(f"{item['design']} needs {count} text boxes")
                accent = item.get("accent", "#8433C9")
                if not isinstance(accent, str) or not re.fullmatch("#[0-9a-fA-F]{6}", accent):
                    raise ValueError("Expected a six-digit hex accent")
            except ValueError as exc:
                raise ValueError(f"{path}: {exc}") from exc
            slides.append(dict(item, slide=len(slides)+1, sectionId=uid,
                               sectionName=entry["title"], sectionGroup=entry["group"]))
    return {**meta, "slides": slides}


def compile_text(text, path=None):
    lines = text.split("\n")
    if not lines or lines[0] != "---":
        raise ValueError("Missing YAML header")
    end = lines.index("---", 1)
    meta = yaml.load("\n".join(lines[1:end]), Loader=Loader)
    if not isinstance(meta, dict) or meta.get("format") not in ("presentation/1", "collection/1"):
        raise ValueError("Expected format presentation/1 or collection/1")
    for key in ("id", "title", "kind"):
        if not isinstance(meta.get(key), str) or not meta[key].strip():
            raise ValueError(f"Missing or invalid {key}")
    if not ID.fullmatch(meta["id"]):
        raise ValueError("Invalid id")
    for field in ("aliases", "tags"):
        if not isinstance(meta.get(field, []), list) or not all(isinstance(v, str) for v in meta.get(field, [])):
            raise ValueError(f"{field} must be a list of strings")
    for field in ("group", "theme", "language", "use"):
        if field in meta and not isinstance(meta[field], str):
            raise ValueError(f"{field} must be text")
    if set(meta) & {"slides", "extends", "inherits", "include"}:
        raise ValueError("Presentations must be self-contained")
    defaults = meta.pop("defaults", {})
    if not isinstance(defaults, dict):
        raise ValueError("defaults must be a mapping")
    if meta["format"] == "collection/1":
        if not path or path.name != "index.md" or trim(lines[end+1:]):
            raise ValueError("A collection needs a header-only index.md")
        return collection(meta, defaults, path.parent)
    sections = {}
    name = None
    current = []
    for line in lines[end+1:]:
        if line.startswith("## "):
            if name is not None or trim(current):
                if name is None:
                    raise ValueError("Name the first section when using headings")
                sections[name].append(page(current, defaults))
            name = line[3:].strip()
            if not name or name in sections:
                raise ValueError(f"Empty or duplicate section {name!r}")
            sections[name] = []
            current = []
        elif line == "---":
            sections.setdefault(name, []).append(page(current, defaults))
            current = []
        else:
            current.append(line)
    sections.setdefault(name, []).append(page(current, defaults))
    if None in sections and len(sections) > 1:
        raise ValueError("Name the first section when using headings")
    order = meta.pop("order", list(sections))
    if not isinstance(order, list) or not order or set(order) != set(sections):
        raise ValueError("order must reference every named section and no unknown sections")
    slides = []
    for section in order:
        for item in sections[section]:
            slides.append({**item, "slide": len(slides)+1, "sectionName": section})
    for show in meta.get("customShows", []):
        if any(not 1 <= i <= len(slides) for i in show["slides"]):
            raise ValueError("Custom show refers to a missing slide")
    return {**meta, "slides": slides}


def expanded(deck):
    for step in deck["sequence"]:
        attrs = {k: v for k, v in step.items() if k not in ("slide", "passage")}
        if "transition" in deck:
            attrs.setdefault("transition", deck["transition"])
        yield {**attrs, "boxes": deck["passages"].get(step.get("passage"), [])}


def encode_page(slide, defaults):
    cue = {k: v for k, v in slide.items() if k != "boxes" and defaults.get(k) != v}
    cue.update({k: None for k in defaults if k not in slide})
    parts = []
    if cue:
        parts.append(CUE + json.dumps(cue, ensure_ascii=False) + " -->")
    for i, box in enumerate(slide["boxes"]):
        if i:
            parts.append(BOX)
        parts.extend(("\\" if line.startswith(("## ", CUE, "\\")) or line in ("---", BOX) else "") + line
                     for line in box)
    return "\n".join(parts)


def markdown(deck, group):
    slides = list(expanded(deck))
    meta = {"format": "presentation/1", **{k: deck[k] for k in ("id", "title", "kind")}}
    if group:
        meta["group"] = group
    for k in ("use", "customShows"):
        if k in deck:
            meta[k] = deck[k]
    defaults = {}
    for k in ("heading", "transition", "inherited_blocks"):
        counts = Counter(json.dumps(s.get(k), ensure_ascii=False) for s in slides)
        value, count = counts.most_common(1)[0]
        if value != "null" and count > len(slides)/2:
            defaults[k] = json.loads(value)
    if defaults:
        meta["defaults"] = defaults
    pages = [encode_page(s, defaults) for s in slides]
    if deck["id"] == "all-my-days-pptx-25bfef66" and len(pages) == 8 and pages[1] == pages[4] == pages[7]:
        meta["order"] = ["Title", "Refrain", "Verse 1", "Refrain", "Verse 2", "Refrain"]
        groups = [("Title", pages[:1]), ("Refrain", pages[1:2]),
                  ("Verse 1", pages[2:4]), ("Verse 2", pages[5:7])]
    elif any(s.get("section") for s in slides):
        groups = []
        seen = Counter()
        last = None
        for i, s in enumerate(slides):
            label = s.get("section") or ("Title" if s.get("type") == "card" else "Part")
            if label != last:
                seen[label] += 1
                name = label if seen[label] == 1 else f"{label} ({seen[label]})"
                groups.append((name, []))
                last = label
            groups[-1][1].append(pages[i])
    else:
        groups = [(None, pages)]
    header = yaml.safe_dump(meta, allow_unicode=True, sort_keys=False, width=100)
    body = "\n\n".join((f"## {name}\n\n" if name else "") + "\n\n---\n\n".join(items)
                        for name, items in groups)
    return "---\n" + header + "---\n\n" + body + "\n"


def seed(root):
    if root.exists() and any(root.iterdir()):
        raise ValueError("Choose an empty destination to protect authored files")
    pending = {}
    folders = {}
    for item in read(LIB / "catalog.json"):
        deck = read(LIB / item["file"])
        group = item.get("titleKey")
        if deck["kind"] == "song" and not group:
            group = fold(deck["title"]).replace(" ", "")
        path = root / deck["kind"]
        if group:
            path /= folders.setdefault(group, "-".join(fold(deck["title"]).split()) or deck["id"])
        path /= deck["id"] + ".md"
        text = markdown(deck, group)
        try:
            result = compile_text(text)
            actual = [{k:v for k,v in s.items() if k not in ("slide", "sectionName")} for s in result["slides"]]
            if actual != list(expanded(deck)):
                raise ValueError("Slide text or cues changed")
        except Exception as exc:
            raise ValueError(f"{path}: {exc}") from exc
        pending[path] = text
    for path, text in pending.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf8")
    print(f"Verified and seeded {len(pending)} presentations")


def browse(root, out, catalog):
    from os.path import relpath
    from urllib.parse import quote
    base = Path(relpath(root.resolve(), out.resolve()))
    lines = ["# Editable presentations", "",
             "Each link opens a presentation or a collection index. The preferred arrangement appears first "
             "in each reviewed song group.", ""]
    for kind in sorted({r["kind"] for r in catalog}):
        lines.extend([f"## {kind.title()}", ""])
        groups = defaultdict(list)
        for row in catalog:
            if row["kind"] == kind:
                groups[row.get("group") or row["id"]].append(row)
        for rows in sorted(groups.values(), key=lambda rows: fold(rows[0]["title"])):
            links = []
            for r in rows:
                label = re.sub(r"-[a-f0-9]{8}$", "", r["id"])
                href = quote((base / r["source"]).as_posix())
                links.append(f"[{label}]({href}) ({r['slides']})")
            lines.append(f"- **{rows[0]['title']}** — " + " · ".join(links))
        lines.append("")
    (out / "INDEX.md").write_text("\n".join(lines), encoding="utf8")


def build(root, out):
    docs, catalog = {}, []
    fragments = set()
    for path in sorted(root.rglob("*.md"), key=lambda p: (p.name != "index.md", p)):
        if path in fragments:
            continue
        try:
            doc = compile_text(path.read_text(encoding="utf8"), path)
            if doc["format"] == "collection/1":
                fragments.update(path.parent / "sections" / (s["id"] + ".md") for s in doc["sections"])
            uid = doc["id"]
            if uid in docs:
                raise ValueError(f"Duplicate id {uid}")
            docs[uid] = doc
            row = {k:doc[k] for k in ("id", "kind", "title", "group", "aliases", "tags", "language", "use") if k in doc}
            row.update(source=path.relative_to(root).as_posix(), slides=len(doc["slides"]), file=f"decks/{uid}.json")
            catalog.append(row)
        except Exception as exc:
            raise ValueError(f"{path}: {exc}") from exc
    if not docs:
        raise ValueError(f"No presentations in {root}")
    # Keep the preferred song first for equal search results in every player.
    # Swapping only within a group preserves the order of unrelated decks.
    choices = root / "song" / "preferred.json"
    if choices.exists():
        first = read(choices)
        for group, uid in first.items():
            doc = docs.get(uid)
            if not doc or doc["kind"] != "song" or doc.get("group") != group:
                raise ValueError(f"{choices}: {uid} is not a song in {group}")
        starts = {}
        for pos, row in enumerate(catalog):
            group = row.get("group")
            if row["kind"] == "song" and group in first:
                start = starts.setdefault(group, pos)
                if row["id"] == first[group]:
                    catalog[pos], catalog[start] = catalog[start], row
    index = defaultdict(list)
    for row in catalog:
        uid = row["id"]
        doc = docs[uid]
        terms = [doc["title"], doc.get("use", ""), *doc.get("aliases", []), *doc.get("tags", [])]
        for slide in doc["slides"]:
            terms.extend([slide.get("heading", ""), slide["sectionName"] or "", slide.get("use", ""),
                          slide.get("sectionGroup", "")])
            terms.extend(line for box in slide["boxes"] for line in box)
        for word in sorted(set(fold(" ".join(terms)).split())):
            index[word].append(uid)
        write(out / "decks" / f"{uid}.json", doc)
    write(out / "catalog.json", catalog)
    write(out / "search.json", dict(sorted(index.items())))
    browse(root, out, catalog)
    print(f"Compiled {len(docs)} decks, {sum(r['slides'] for r in catalog)} slides, {len(index)} search terms")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["seed", "build"])
    parser.add_argument("--source", type=Path, default=CONTENT)
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    args = parser.parse_args()
    if args.command == "seed":
        seed(args.source)
    else:
        build(args.source, args.out)
