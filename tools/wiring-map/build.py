#!/usr/bin/env python3
"""Build docs/design/wiring/ from the Dewey index and the snapshots in data/.

Run from the repository root:  python3 tools/wiring-map/build.py

data/library.json    every Team Library component (name, Dewey code, key, variant codes)
data/frames.json     screen frames in Screens & Workflows, and which components each shows
data/wiring.json     button -> what it opens (the Figma "Wiring" page)
data/mvp-board.json  Dewey codes named on the "Central Pass 1 - MVP" board
data/app-codes.txt   Dewey codes found in app code (tests excluded)
"""

import collections
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATA = ROOT / "tools/wiring-map/data"
OUT = ROOT / "docs/design/wiring"
CODE = re.compile(r"[A-Z]{3}\.[A-Z]{3}\.\d{3}\.\d{3}")
SECTION = 25  # rows per bite-sized section


def load(name):
    return json.loads((DATA / name).read_text())


def esc(text):
    return text.replace("|", "\\|")


def short(text):
    text = re.sub(r"\s+", " ", text.replace("`", "").replace("**", ""))
    text = re.split(r"\s\(📋|\s\(✅|\s\(🧪|\s—\s|;|:\s|\s\(component|\. ", text)[0]
    return text.strip(" -|")[:80]


def read_index():
    """code -> (short name, retired) from docs/taxonomy/dewey.md."""
    names = {}
    for line in (ROOT / "docs/taxonomy/dewey.md").read_text().splitlines():
        line = line.strip()
        m = re.match(r"^- (~~)?`?(" + CODE.pattern + r")(?:\.[A-Z]{3})?`?(?:~~)?\s+(.*)", line)
        if m:
            retired = bool(m.group(1)) or "**retired**" in m.group(3)
            names.setdefault(m.group(2), (short(m.group(3)), retired))
            continue
        if line.startswith("|"):
            cells = [c.strip() for c in line.strip("|").split("|")]
            found = CODE.search(cells[0])
            if found and len(cells) > 1:
                names.setdefault(found.group(), (short(cells[1]), "retired" in line.lower()))
    for code in CODE.findall((ROOT / "docs/taxonomy/dewey.md").read_text()):
        names.setdefault(code, ("", False))
    return names


def registered_elsewhere():
    """Codes listed in another register: types and properties, the catalogue, proposals."""
    found = set()
    for folder in ("docs/types-and-properties", "docs/catalog", "docs/taxonomy"):
        for path in (ROOT / folder).rglob("*"):
            if path.suffix in (".md", ".yaml", ".yml", ".json"):
                found |= set(CODE.findall(path.read_text(errors="ignore")))
    return found


def state(component):
    """live, draft, or old (archived, deprecated, superseded)."""
    name = component["name"].lower()
    if re.search(r"\[archived\]|\[deprecated\]|^\.?old-|^_v0|\(reference\)", name):
        return "old"
    if "draft/" in name:
        return "draft"
    return "live"


def main():
    index = read_index()
    elsewhere = registered_elsewhere()
    library = load("library.json")
    snapshot = load("frames.json")
    frames, use = snapshot["frames"], snapshot["use"]
    wiring = load("wiring.json")
    board = load("mvp-board.json")
    app = set((DATA / "app-codes.txt").read_text().split())

    live_frame = {i for i, f in enumerate(frames)
                  if "[Archived]" not in f["name"] and "page header" not in f["name"]}
    mvp_path = ("Vault Entry", "Home Page", "Object & Block Editor")

    by_code = collections.defaultdict(list)
    for c in library:
        c["state"] = state(c)
        c["frames"] = [i for i in use.get(c["key"], []) if i in live_frame]
        for code in [c["code"], *c["variants"]]:
            if code:
                by_code[code].append(c)

    opens, wired = collections.defaultdict(list), set()
    for row_id, button, target, _status, _check in wiring:
        bc, tc = CODE.search(button.split(" · ")[0]), CODE.search(target.split(" · ")[0])
        if tc:
            wired.add(tc.group())
            opens[tc.group()].append(f"{row_id} from {bc.group() if bc else 'new'}")
        if bc:
            wired.add(bc.group())

    def priority(code):
        parts = by_code.get(code, [])
        on_path = any(frames[i]["page"].endswith(mvp_path) for p in parts for i in p["frames"])
        on_board = code in board
        if code in wired or (on_board and on_path):
            return "P1"
        if on_board or on_path:
            return "P2"
        if any(p["state"] == "live" for p in parts):
            return "P3"
        return "P4"

    def lib_names(code):
        live = [p["name"] for p in by_code.get(code, []) if p["state"] == "live"]
        return ", ".join(dict.fromkeys(live))

    def status(code):
        name, retired = index.get(code, ("", False))
        live = [p for p in by_code.get(code, []) if p["state"] == "live"]
        shown = sorted({i for p in live for i in p["frames"]})
        if retired:
            return "retired"
        if live and not shown and code not in wired:
            return "unattached"
        if live and code not in app:
            return "not built"
        if live:
            return "compare with app"
        if by_code.get(code):
            return "only old or draft parts"
        return "in app, no component" if code in app else "index only"

    def write(path, title, intro, head, rows):
        """One file, cut into sections of SECTION rows."""
        lines = [f"# {title}", "", intro, "", f"{len(rows)} rows. Generated by `tools/wiring-map/build.py`; do not edit.", ""]
        for n in range(0, len(rows), SECTION):
            chunk = rows[n:n + SECTION]
            lines += [f"## Section {n // SECTION + 1} of {(len(rows) - 1) // SECTION + 1}", "",
                      "| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
            lines += ["| " + " | ".join(esc(str(v)) for v in row) + " |" for row in chunk]
            lines.append("")
        (OUT / path).write_text("\n".join(lines).rstrip() + "\n")
        return len(rows)

    OUT.mkdir(parents=True, exist_ok=True)
    counts = {}

    # 1. Duplicates
    shared, twins = [], []
    for code, parts in sorted(by_code.items()):
        live = list({p["key"]: p for p in parts if p["state"] == "live"}.values())
        # one component showing several codes is not a duplicate
        if len(live) > 1 and not code.startswith(("SHL.ENT.010.", "CVS.BLK.110.206")):
            what = "; ".join(f"{p['name']} ({len(p['frames'])} frames, key {p['key'][:8]})" for p in live)
            used = [p for p in live if p["frames"]]
            guess = f"keep {used[0]['name']}, archive the other" if len(used) == 1 and len(live) == 2 else "Powerline to pick"
            if any(code in p["variants"] for p in live) and any(code == p["code"] for p in live):
                guess += " (check: one lists the code on a variant only)"
            shared.append([priority(code), code, index.get(code, ("",))[0], what, guess])
    shared.sort()
    counts["shared"] = write("1-duplicates.md", "Duplicates: one code, several live components",
                             "Pick which one stays; the other is archived (never deleted) or gets its own code.",
                             ["Priority", "Code", "Short name", "Components", "Suggestion"], shared)

    old = [c for c in library if c["state"] == "old" and c["code"]
           and any(p["state"] == "live" for p in by_code.get(c["code"], []))]
    for c in old:
        twins.append([priority(c["code"]), c["code"], c["name"], lib_names(c["code"]), len(c["frames"])])
    twins.sort(key=lambda r: (-r[4], r[0], r[1]))
    counts["old"] = write("2-old-copies.md", "Old copies still in the library",
                          "Each has a live replacement. A frame count above 0 means a screen still shows the old part: swap it.",
                          ["Priority", "Code", "Old component", "Replacement", "Frames still using old"], twins)

    # 2. Low hanging fruit
    fruit = []
    for c in library:
        if c["state"] == "live" and not c["code"] and not c["variants"]:
            fruit.append(["P1" if c["frames"] else "P3", "give it a code", "", c["name"], len(c["frames"])])
    for code in sorted(set(by_code) - set(index) - elsewhere):
        if any(p["state"] == "live" for p in by_code[code]):
            n = len({i for p in by_code[code] for i in p["frames"]})
            fruit.append([priority(code), "add to dewey.md", code, lib_names(code), n])
    for code in sorted(app - set(index) - elsewhere):
        fruit.append([priority(code), "in app code, not in dewey.md", code, lib_names(code), 0])
    fruit.sort(key=lambda r: (r[0], r[1], -r[4], r[2]))
    counts["fruit"] = write("3-quick-fixes.md", "Quick fixes: missing codes and index entries",
                            "Bookkeeping that needs no design or app change.",
                            ["Priority", "Fix", "Code", "Component", "Frames"], fruit)

    # 3. Buckets by priority
    def code_rows(codes):
        rows = []
        for code in codes:
            parts = [p for p in by_code.get(code, []) if p["state"] == "live"]
            shown = sorted({i for p in parts for i in p["frames"]})
            rows.append([code, index.get(code, ("",))[0] or lib_names(code), lib_names(code) or "-",
                         "; ".join(opens.get(code, [])) or "-", len(shown),
                         "yes" if code in app else "no", status(code)])
        return rows

    head = ["Code", "Short name", "Library component", "Opened by (wiring row)", "Frames", "In app", "Status"]
    every = sorted(set(index) | set(by_code) | app)
    for p, title, intro in [
        ("P1", "P1: MVP path", "On the wiring map, or on the MVP board and on a vault entry, Home or editor frame. Do these first."),
        ("P2", "P2: rest of MVP", "On the MVP board, or on a vault entry, Home or editor frame, but not both."),
        ("P3", "P3: designed, after MVP", "Has a live library component."),
        ("P4", "P4: no live component", "In the index or app only. Mostly behaviour codes; review last."),
    ]:
        codes = [c for c in every if priority(c) == p]
        counts[p] = write(f"{p.lower()}.md", title, intro, head, code_rows(codes))

    loose = [c for c in every if status(c) == "unattached" and not c.startswith(("ENG.VLT.", "SHL.ENT.010.", "CVS.BLK.110.206"))]
    counts["loose"] = write("4-unattached.md", "Unattached: a component on no screen, opened by nothing",
                            "Decide per row: wire it, put it on a frame, park it for later, or archive it. Vault types, properties, colour tokens and emoji are left out.",
                            head, sorted(code_rows(loose), key=lambda r: r[0]))

    by_frame = []
    for i, f in enumerate(frames):
        if i not in live_frame:
            continue
        codes = sorted({c["code"] for c in library if i in c["frames"] and c["code"]})
        by_frame.append([f["page"], f["name"], f["id"], ", ".join(codes) or "-"])
    counts["frames"] = write("by-frame.md", "By frame: the codes on each screen",
                             "The view to use when wiring one screen.", ["Page", "Frame", "Node", "Codes"], by_frame)

    readme = f"""# Wiring map

Every Dewey code against the Team Library, the screen frames and the app. Dewey is the master list;
[by-frame](by-frame.md) is the same data per screen. The button-by-button view is the Figma page
[Screens & Workflows > Wiring](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu/?node-id=2900-4) and issue #997.

## Work in this order

| Step | List | Rows |
|---|---|---|
| 1 | [Duplicates](1-duplicates.md) | {counts['shared']} |
| 2 | [Old copies still in the library](2-old-copies.md) | {counts['old']} |
| 3 | [Quick fixes](3-quick-fixes.md) | {counts['fruit']} |
| 4 | [P1: MVP path](p1.md) | {counts['P1']} |
| 5 | [P2: rest of MVP](p2.md) | {counts['P2']} |
| 6 | [Unattached](4-unattached.md) | {counts['loose']} |
| later | [P3](p3.md), [P4](p4.md) | {counts['P3']}, {counts['P4']} |

## Status words

- **compare with app**: designed and the code appears in the app. It may still be the old version.
- **not built**: designed, code not found in the app.
- **unattached**: on no screen frame and not on the wiring page.
- **index only / in app, no component**: no library part.

## Limits

"In app" means the code string appears in app code, not that the screen matches. Frame counts skip archived
frames. Priorities are a first guess from the MVP board and the frames.

## Refresh

`python3 tools/wiring-map/build.py` rebuilds these pages from `tools/wiring-map/data/`. The data there is a
snapshot; re-collect it from Figma, the board and the code when they change.
"""
    (OUT / "README.md").write_text(readme)
    print(counts)


if __name__ == "__main__":
    main()
