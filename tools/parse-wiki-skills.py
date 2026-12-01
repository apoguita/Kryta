#!/usr/bin/env python3
"""Turn the raw Guild Wars Wiki answers saved by fetch-wiki-skills.py into one
record per skill. Works offline; it never contacts the wiki.

Reads   research/wiki-skills/batch-*.json
Writes  research/wiki-skills/parsed/skills.json

What it keeps:
  - the current skill form on each skill page (the "Skill infobox")
  - the number table that follows it (the "Skill progression")
What it leaves out:
  - "<name>/Skill history" pages and any form marked "categorize = n"; those
    are old versions of a skill, kept by the wiki for reference

Nothing is interpreted. Field values are copied as the wiki has them, with
only link and markup syntax removed. Misspelt field names found in the wiki
(for example "casues2") are mapped to the correct name and counted in the
summary printed at the end.

Usage:
  python tools/parse-wiki-skills.py
"""

import argparse
import collections
import json
import re
from pathlib import Path
from typing import Any

FRACTIONS = {"1/4": 0.25, "1/2": 0.5, "3/4": 0.75, "3/2": 1.5}

# Misspelt field names seen in the wiki, mapped to the intended name.
FIELD_FIXES = {
    "casues2": "causes2",
    "cause1": "causes1",
    "remvoes1": "removes1",
    "remove1": "removes1",
    "targert": "target",
    "reqyires2": "requires2",
    "reacharge": "recharge",
    "requires": "requires1",
    "check-health": "checks-health",
    "concise": "concise description",
}

LIST_FIELDS = ("causes", "removes", "requires", "prevents", "special", "aoe", "campaign")
NUMBER_FIELDS = ("energy", "activation", "recharge", "adrenaline", "sacrifice", "upkeep", "overcast")
FLAG_FIELDS = ("elite", "is-pvp", "has-pvp", "has-pve", "pve-only", "pbaoe", "exhaustion", "unblockable")
PROGRESSION_NAMES = (
    "skill progression",
    "skill progression max10",
    "skill progression max12",
    "skill progression max10 old",
)


def find_templates(text: str, names: tuple[str, ...]) -> list[tuple[int, int, str, str]]:
    """Return (start, end, name, body) for each use of the named templates."""
    found = []
    pattern = r"\{\{\s*(" + "|".join(re.escape(name) for name in names) + r")\s*(?=[|}\n])"
    for match in re.finditer(pattern, text, re.I):
        position = match.end()
        depth = 2
        while position < len(text) and depth > 0:
            if text.startswith("{{", position):
                depth += 2
                position += 2
            elif text.startswith("}}", position):
                depth -= 2
                position += 2
            else:
                position += 1
        found.append((match.start(), position, match.group(1).lower(), text[match.end():position - 2]))
    return found


def split_fields(body: str) -> dict[str, str]:
    """Split a template body on top-level '|' into name = value pairs."""
    parts = []
    current = ""
    depth = 0
    position = 0
    while position < len(body):
        pair = body[position:position + 2]
        if pair in ("{{", "[["):
            depth += 1
            current += pair
            position += 2
        elif pair in ("}}", "]]"):
            depth -= 1
            current += pair
            position += 2
        elif body[position] == "|" and depth == 0:
            parts.append(current)
            current = ""
            position += 1
        else:
            current += body[position]
            position += 1
    parts.append(current)
    fields = {}
    for part in parts:
        if "=" in part:
            name, value = part.split("=", 1)
            fields[name.strip().lower()] = value.strip()
    return fields


def strip_comments(text: str) -> str:
    return re.sub(r"<!--.*?-->", "", text, flags=re.S)


def plain(text: str) -> str:
    """Remove wiki markup, keeping the words. A scaling number {{gr|a|b}}
    becomes 'a...b'."""
    text = strip_comments(text)

    def scaling(match: re.Match[str]) -> str:
        arguments = [part.strip() for part in match.group(2).split("|")]
        return "...".join(arguments[:2]) if len(arguments) >= 2 else arguments[0]

    text = re.sub(r"\{\{\s*(gr2?)\s*\|([^{}]*)\}\}", scaling, text, flags=re.I)
    for name in FRACTIONS:
        text = re.sub(r"\{\{\s*" + re.escape(name) + r"\s*\}\}", name, text)
    text = re.sub(r"\{\{\s*gray\s*\|([^{}]*)\}\}", lambda m: m.group(1).split("|")[0], text, flags=re.I)
    text = re.sub(r"\{\{\s*sic\s*(\|[^{}]*)?\}\}", "", text, flags=re.I)
    text = re.sub(r"\{\{[^{}]*\}\}", "", text)
    text = re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r"\1", text)
    text = re.sub(r"<[^>]+>", "", text)
    text = text.replace("'''", "").replace("''", "")
    return re.sub(r"\s+", " ", text).strip()


def scalings(text: str) -> list[dict[str, Any]]:
    """Every scaling number in a description, in order, with its raw arguments."""
    found = []
    for match in re.finditer(r"\{\{\s*(gr2?)\s*\|([^{}]*)\}\}", strip_comments(text), re.I):
        found.append({"template": match.group(1).lower(),
                      "arguments": [part.strip() for part in match.group(2).split("|")]})
    return found


def number(value: str) -> Any:
    """A cost or time as a number when the wiki gives one, else the text as is."""
    cleaned = strip_comments(value).strip()
    fraction = re.fullmatch(r"\{\{\s*([0-9]/[0-9])\s*\}\}", cleaned)
    if fraction and fraction.group(1) in FRACTIONS:
        return FRACTIONS[fraction.group(1)]
    cleaned = plain(cleaned)
    if cleaned == "":
        return None
    try:
        return int(cleaned)
    except ValueError:
        try:
            return float(cleaned)
        except ValueError:
            return cleaned


def numbered(fields: dict[str, str], stem: str) -> list[str]:
    """Collect stem, stem1, stem2 ... as a list of non-empty plain values."""
    keys = [key for key in fields if re.fullmatch(re.escape(stem) + r"\d*", key)]
    keys.sort(key=lambda key: int(key[len(stem):] or 0))
    return [value for value in (plain(fields[key]) for key in keys) if value]


def parse_progression(body: str) -> dict[str, Any]:
    fields = split_fields(body)
    rows: dict[str, dict[str, Any]] = collections.defaultdict(lambda: {"name": "", "values": {}})
    extra = {}
    for key, value in fields.items():
        named = re.fullmatch(r"(varx?\d*) name", key)
        valued = re.fullmatch(r"(var\d+) at(\d+)", key)
        if named:
            rows[named.group(1)]["name"] = plain(value)
        elif valued:
            rows[valued.group(1)]["values"][valued.group(2)] = plain(value)
        elif re.fullmatch(r"varx\d*", key):
            rows[key]["values"]["raw"] = plain(value)
        elif key != "categorize":
            extra[key] = plain(value)
    ordered = [dict(rows[key], key=key) for key in sorted(rows)]
    return {"rows": ordered, **extra}


def parse_page(title: str, text: str, fixes: collections.Counter[str]) -> list[dict[str, Any]]:
    infoboxes = find_templates(text, ("skill infobox",))
    progressions = find_templates(text, PROGRESSION_NAMES)
    records = []
    # A form marked "categorize = n" is normally an old version kept inside a
    # history section. But a skill that never shipped, or was removed, has
    # only such a form; that page is kept and its status says why.
    banner = text.lower()
    if re.search(r"\{\{\s*unimplemented content\s*[|}]", banner):
        page_status = "unimplemented"
    elif re.search(r"\{\{\s*historical content\s*[|}]", banner):
        page_status = "historical"
    else:
        page_status = "current"
    marked_old = [plain(split_fields(box[3]).get("categorize", "")).lower() == "n" for box in infoboxes]
    only_old = bool(infoboxes) and all(marked_old)

    for index, (_, end, _, body) in enumerate(infoboxes):
        raw_fields = split_fields(body)
        fields = {}
        for key, value in raw_fields.items():
            if key in FIELD_FIXES:
                fixes[key + " -> " + FIELD_FIXES[key]] += 1
                key = FIELD_FIXES[key]
            fields[key] = value
        if marked_old[index] and not (only_old and index == 0):
            continue

        next_start = infoboxes[index + 1][0] if index + 1 < len(infoboxes) else len(text)
        own = [p for p in progressions if end <= p[0] < next_start]

        # Most skills have one id. A few (the Kurzick and Luxon twins) list
        # two on one page, with the faction named in a comment; the raw text
        # is kept for those so nothing is lost.
        id_text = fields.get("id", "")
        skill_ids = [int(found) for found in re.findall(r"\d+", strip_comments(id_text))]
        record: dict[str, Any] = {
            "page": title,
            "status": page_status if not marked_old[index] or page_status != "current" else "unmarked",
            "id": skill_ids[0] if len(skill_ids) == 1 else None,
            "ids": skill_ids,
            "id text": id_text if len(skill_ids) > 1 else None,
            "name": plain(fields.get("name", "")) or title,
            "profession": plain(fields.get("profession", "")) or None,
            "attribute": plain(fields.get("attribute", "")) or None,
            "type": plain(fields.get("type", "")) or None,
            "target": plain(fields.get("target", "")) or None,
            "range": plain(fields.get("range", "")) or None,
        }
        for stem in NUMBER_FIELDS:
            record[stem] = number(fields.get(stem, ""))
        for stem in FLAG_FIELDS:
            record[stem] = plain(fields.get(stem, "")) or None
        for stem in LIST_FIELDS:
            record[stem] = numbered(fields, stem)
        record["checks"] = {key: plain(value) for key, value in fields.items()
                            if key.startswith("checks") and plain(value)}
        record["description"] = plain(fields.get("description", ""))
        record["concise description"] = plain(fields.get("concise description", ""))
        record["scalings"] = scalings(fields.get("description", ""))
        record["progression"] = [parse_progression(p[3]) for p in own]

        known = set(NUMBER_FIELDS) | set(FLAG_FIELDS) | {
            "id", "name", "profession", "attribute", "type", "target", "range",
            "description", "concise description", "categorize", "image"}
        record["other fields"] = {
            key: plain(value) for key, value in fields.items()
            if key not in known and plain(value)
            and not any(re.fullmatch(re.escape(stem) + r"\d*", key) for stem in LIST_FIELDS)
            and not key.startswith("checks")}
        records.append(record)
    return records


def main() -> None:
    default_root = Path(__file__).resolve().parent.parent / "research" / "wiki-skills"
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--root", type=Path, default=default_root, help="folder holding batch-*.json")
    args = parser.parse_args()

    pages: dict[str, str] = {}
    for path in sorted(args.root.glob("batch-*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        for page in data["query"]["pages"]:
            pages[page["title"]] = page["revisions"][0]["slots"]["main"]["content"]

    fixes: collections.Counter[str] = collections.Counter()
    records = []
    history_pages = 0
    empty_pages = []
    for title in sorted(pages):
        if title.endswith("/Skill history"):
            history_pages += 1
            continue
        found = parse_page(title, pages[title], fixes)
        if not found:
            empty_pages.append(title)
        records.extend(found)

    out_dir = args.root / "parsed"
    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / "skills.json"
    out_path.write_text(json.dumps(records, indent=1, ensure_ascii=True), encoding="ascii")

    with_id = [record for record in records if record["ids"]]
    per_id = collections.Counter(found for record in with_id for found in record["ids"])
    repeated = {key: count for key, count in per_id.items() if count > 1}
    print("pages read:                 %d" % len(pages))
    print("  history pages skipped:    %d" % history_pages)
    print("  pages with no current form: %d %s" % (len(empty_pages), empty_pages[:8]))
    print("skill records written:      %d" % len(records))
    print("  by status:                %s" % dict(collections.Counter(record["status"] for record in records)))
    print("  with a skill id:          %d (%d distinct ids)" % (len(with_id), len(per_id)))
    print("  without a skill id:       %d" % (len(records) - len(with_id)))
    print("  ids on more than one record: %d" % len(repeated))
    print("  with a description:       %d" % sum(1 for record in records if record["description"]))
    print("  with a number table:      %d" % sum(1 for record in records if record["progression"]))
    print("misspelt field names fixed: %s" % dict(fixes))
    print("written: %s" % out_path)


if __name__ == "__main__":
    main()
