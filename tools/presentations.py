# /// script
# requires-python = ">=3.11"
# dependencies = ["pyyaml==6.0.5", "pillow==13.0.0"]
# ///
"""Compile independent Markdown presentations or seed them from the first import."""
import argparse
import base64
import io
import json
import os
import re
import sys
import unicodedata
from collections import Counter, defaultdict
from pathlib import Path

import yaml
from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parents[1]
LIB = ROOT / "library"
CONTENT = ROOT / "presentations"
BOX = "<!-- box -->"
CUE = "<!-- slide "
ID = re.compile(r"[a-z0-9][a-z0-9_-]*")


DESIGNS = {"black", "welcome", "celebration", "readings", "response", "acclamation",
           "prayer-title", "prayer", "notice", "products", "poster", "missal", "dialogue"}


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
                if item.get("design", "") not in DESIGNS | {""}:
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


def theme_bytes(path, limit):
    def opener(name, flags):
        return os.open(name, flags | getattr(os, "O_NOFOLLOW", 0))

    with open(path, "rb", opener=opener) as stream:
        data = stream.read(limit + 1)
    if len(data) > limit:
        raise ValueError(f"file exceeds {limit} bytes")
    return data


def public_portrait(path):
    data = theme_bytes(path, 8 * 1024 * 1024)
    with Image.open(io.BytesIO(data), formats=["JPEG"]) as image:
        if image.width * image.height > 16_000_000:
            raise ValueError("portrait exceeds 16 megapixels")
        image.load()
        # Preserve clean JFIF artwork exactly. Re-export camera images without
        # EXIF, thumbnails, comments or trailing data before sharing on the LAN.
        if (image.mode == "RGB" and data.find(b"\xff\xd9") == len(data) - 2
                and not re.search(rb"\xff[\xe1-\xef\xfe]", data)
                and all(key == "APP0" and len(value) == 14 for key, value in image.applist)):
            return data
        clean = ImageOps.exif_transpose(image).convert("RGB")
        clean.info.clear()
        output = io.BytesIO()
        clean.save(output, "JPEG", quality=95)
        return output.getvalue()


PALETTE = ("background", "text", "accent", "refrain")
BUILTINS = {"paper", "ink", "service", "advent", "contrast", "olive", "adoration", "vigil",
            "ember", "parol", "spring", "lent", "marian", "missal", "gaudete"}


def rectangle(rect, bottom):
    if not isinstance(rect, list) or len(rect) != 4 or any(type(n) is not int for n in rect):
        raise ValueError("expected [left, top, width, height] in whole units")
    x, y, w, h = rect
    if min(x, y) < 0 or min(w, h) < 32 or x + w > 1600 or y + h > bottom:
        raise ValueError(f"rectangle outside 1600 × {bottom}")
    return rect


def regions(layout):
    if not isinstance(layout, list) or not 1 <= len(layout) <= 8:
        raise ValueError("expected one region per box (1–8)")
    result = []
    for region in layout:
        if not isinstance(region, dict) or region.keys() - {"rect", "size", "align", "weight", "label"}:
            raise ValueError("invalid region fields")
        x, y, w, h = rectangle(region["rect"], 840)
        for previous in result:
            a, b, c, d = previous["rect"]
            if x < a + c and a < x + w and y < b + d and b < y + h:
                raise ValueError("overlapping text regions")
        size, weight = region["size"], region.get("weight", 480)
        align, label = region.get("align", "center"), region.get("label", False)
        if (type(size) is not int or not 24 <= size <= 220 or type(weight) is not int
                or not 200 <= weight <= 900 or type(label) is not bool):
            raise ValueError("invalid region size, weight or label")
        result.append(dict(rect=region["rect"], size=size, weight=weight, label=label,
                           align={"left": 0, "center": 0.5, "right": 1}[align]))
    if all(region["label"] for region in result):
        raise ValueError("at least one region must contain body text")
    return result


def compile_theme(key, spec, parent):
    v2 = spec.get("format", "theme/1") == "theme/2"
    if not v2 and (spec.get("format", "theme/1") != "theme/1" or "extends" in spec):
        raise ValueError("expected theme/2 for inheritance")
    name = spec["name"].strip()
    if not name or len(name) > 32 or not name.isprintable():
        raise ValueError("expected a short display name")
    theme = {**parent, "id": key, "name": name, "portrait": ""}
    if parent.get("portrait"):
        theme["portraitFrom"] = parent["id"]
    for field in PALETTE:
        if field not in spec and field in theme:
            continue
        if field == "refrain" and field not in spec:
            theme[field] = theme["text"]
            continue
        color = spec[field]
        if not isinstance(color, str) or not re.fullmatch(r"#[0-9a-fA-F]{6}", color):
            raise ValueError(f"invalid {field} color")
        theme[field] = int(color[1:], 16)
    layouts = spec.get("layouts", {})
    if not isinstance(layouts, dict):
        raise ValueError("layouts must be an object")
    theme["layouts"] = dict(parent.get("layouts", {}))
    for design, layout in layouts.items():
        if design not in DESIGNS - {"poster", "black", "products"}:
            raise ValueError(f"invalid design {design}")
        if layout in ("title", "list", "response", "verse"):
            theme["layouts"][design] = layout
        elif v2 and layout is None:
            theme["layouts"].pop(design, None)
        elif v2:
            theme["layouts"][design] = regions(layout)
        else:
            raise ValueError(f"invalid layout for {design}")
    if v2:
        theme["format"] = "theme/2"
        unknown = spec.keys() - set(PALETTE) - {"name", "format", "extends", "layouts", "font",
                                                "surface", "area", "set"}
        if unknown:
            raise ValueError(f"unknown theme fields {sorted(unknown)}")
        for field, choices in (("font", ("inter", "serif", "bitter", "lexend")),
                               ("surface", ("solid", "glow"))):
            if field in spec:
                if spec[field] not in choices:
                    raise ValueError(f"invalid {field}")
                theme[field] = spec[field]
        if "area" in spec:
            area = rectangle(spec["area"], 900)
            if area[2] < 480 or area[3] < 270:
                raise ValueError("area must be at least 480 × 270")
            theme["area"] = area
        routes = spec.get("set", {})
        if not isinstance(routes, dict) or any(not ID.fullmatch(k) or not isinstance(v, str)
                                              for k, v in routes.items()):
            raise ValueError("expected a theme ID for each deck kind")
        theme["set"] = routes
    return theme


def public_themes(directory):
    """Only package public style fields and the named JPEG. Never publish the source tree."""
    if directory.is_symlink() or not directory.is_dir():
        return []
    try:
        folders = sorted(directory.iterdir())
    except OSError as exc:
        print(f"Ignoring {directory}: {exc}", file=sys.stderr)
        return []
    specs = {}
    for folder in folders:
        if (folder.name == "service" or folder.is_symlink() or not folder.is_dir()
                or not ID.fullmatch(folder.name) or len(folder.name) > 64):
            continue
        manifest = folder / "theme.json"
        if manifest.is_symlink() or not manifest.is_file():
            continue
        try:
            spec = json.loads(theme_bytes(manifest, 16384))
            if not isinstance(spec, dict):
                raise ValueError("expected a theme object")
            specs["library:" + folder.name] = (manifest, spec)
        except (ValueError, OSError, RecursionError) as exc:
            print(f"Ignoring {manifest}: {exc}", file=sys.stderr)

    compiled = {}
    names = set()
    remaining = 16 * 1024 * 1024
    # Compile independent packs first. Library variants may only use an independent base.
    def has_library_parent(key):
        base = specs[key][1].get("extends")
        return isinstance(base, str) and base.startswith("library:")

    for key in sorted(specs, key=has_library_parent):
        manifest, spec = specs[key]
        try:
            base = spec.get("extends")
            parent = {}
            if base in ("paper", "ink"):
                text = 0 if base == "paper" else 0xffffff
                parent = dict(background=0xffffff - text, text=text, accent=text, refrain=text,
                              plain=True, font="inter", surface="solid")
            elif base is not None:
                if base not in compiled or has_library_parent(base):
                    raise ValueError(f"missing or nested base {base}")
                parent = compiled[base]
            theme = compile_theme(key, spec, parent)
            name = theme["name"].casefold()
            if name in names:
                raise ValueError(f"duplicate theme name {name}")
            portrait = manifest.with_name("portrait.jpg")
            if remaining and not portrait.is_symlink() and portrait.is_file():
                try:
                    data = public_portrait(portrait)
                    if len(data) > remaining:
                        raise ValueError("library portraits exceed 16 MiB")
                    remaining -= len(data)
                    theme["portrait"] = base64.b64encode(data).decode("ascii")
                    theme.pop("portraitFrom", None)
                except (OSError, ValueError, SyntaxError, Image.DecompressionBombError) as exc:
                    print(f"Ignoring {portrait}: {exc}", file=sys.stderr)
            names.add(name)
            compiled[key] = theme
        except (AttributeError, KeyError, TypeError, ValueError, OSError, RecursionError) as exc:
            print(f"Ignoring {manifest}: {exc}", file=sys.stderr)
    for key, theme in compiled.items():
        for kind, target in list(theme.get("set", {}).items()):
            if target not in BUILTINS and target not in compiled:
                print(f"Ignoring {key} route for {kind}: missing theme {target}", file=sys.stderr)
                del theme["set"][kind]
    return [compiled[key] for key in sorted(compiled)]


def build(root, out, *, markdown_only=False):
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
    if not markdown_only:
        write(out / "themes.json", public_themes(Path(os.path.abspath(root)).parent / "themes"))
    write(out / "search.json", dict(sorted(index.items())))
    browse(root, out, catalog)
    print(f"Compiled {len(docs)} decks, {sum(r['slides'] for r in catalog)} slides, {len(index)} search terms")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["seed", "build"])
    parser.add_argument("--source", type=Path, default=CONTENT)
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    parser.add_argument("--markdown-only", action="store_true", help="Keep the running server's theme catalog")
    args = parser.parse_args()
    if args.command == "seed":
        seed(args.source)
    else:
        build(args.source, args.out, markdown_only=args.markdown_only)
