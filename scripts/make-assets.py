#!/usr/bin/env python3
"""Rebuilds the small data files inside core/assets. Only needed when you change fonts or icons.

  pip install fonttools svgelements
  scripts/make-assets.py icons <folder of the @tabler/icons npm package>
  scripts/make-assets.py fonts <Caveat[wght].ttf> <DejaVuSans.ttf>
  scripts/make-assets.py pocket <library.db with Simple English Wikipedia imported>
"""
import gzip, json, re, struct, sys, zlib
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "core" / "assets"


def icons(src):
    """Line drawings as pen strokes: points on a 0..240 grid, so the board can draw them stroke by stroke."""
    from svgelements import Path as P, Circle, Rect, Line, Ellipse, Polyline
    info = json.load(open(f"{src}/icons.json"))
    nodes = json.load(open(f"{src}/tabler-nodes-outline.json"))
    skip = {"Brand", "Design", "Text", "Letters", "Numbers", "Development", "Database", "Version control", "Extensions", "Logic", "Laundry", "Arrows"}
    keep = {"arrow-right", "atom", "atom-2", "math-function", "binary-tree", "wave-sine", "cube", "triangle", "circle", "square", "arrow-down", "arrow-up", "eraser", "ruler", "ruler-2", "scale", "brush", "palette", "pencil", "bulb", "bolt", "droplet", "box", "crown", "magnet", "candle", "bug", "wheel", "grid-dots", "hammer", "droplet-off", "bomb", "shovel", "link", "writing", "writing-sign", "map-pin", "bulb-off", "code", "packages", "package", "home-heart", "angle", "circle-x", "stack", "bacteria", "math", "clock", "phone", "key", "star", "bell"}
    bad = re.compile(r"-(off|plus|minus|x|share|code|cog|dollar|down|up|pause|pin|question|search|star|cancel|check|exclamation|bolt|heart|filled|left|right|half|edit|import|export|up-down|spark|2-off|bitcoin|dots|stats|forward|play|network)$")
    # nothing that doesn't belong in an app for children
    adult = re.compile(r"^(gender-|cannabis|creative-commons|http-|signal-\\d|glass-(champagne|cocktail|gin)|xxx|explicit|smoking$|spade|clubs$|roulette|poker|grave|pig-money-)".replace("\\\\", "\\"))
    rows = []
    for name, v in info.items():
        if adult.match(name):
            continue
        if name not in nodes or (name not in keep and (v.get("category") in skip or bad.search(name))):
            continue
        strokes = []
        for tag, a in nodes[name]:
            g = lambda k, d=0: float(a.get(k, d))
            shape = {
                "path": lambda: P(a["d"]),
                "circle": lambda: P(Circle(g("cx"), g("cy"), g("r"))),
                "ellipse": lambda: P(Ellipse(g("cx"), g("cy"), g("rx"), g("ry"))),
                "rect": lambda: P(Rect(g("x"), g("y"), g("width"), g("height"), g("rx"), g("ry") or g("rx"))),
                "line": lambda: P(Line((g("x1"), g("y1")), (g("x2"), g("y2")))),
                "polyline": lambda: P(Polyline(a["points"])),
            }[tag]()
            for sub in shape.as_subpaths():
                pts = []
                for seg in sub:
                    k = type(seg).__name__
                    if k == "Move":
                        pts.append(seg.end)
                        continue
                    if seg.end is None:
                        continue
                    n = 1 if k in ("Line", "Close") else max(2, min(16, int(seg.length(error=1e-2) / 1.1) + 1))
                    pts += [seg.point(i / n) for i in range(1, n + 1)]
                q = []
                for p in pts:
                    c = (max(0, min(250, round(p.x * 10))), max(0, min(250, round(p.y * 10))))
                    if not q or q[-1] != c:
                        q.append(c)
                if len(q) == 1:
                    q.append((min(250, q[0][0] + 1), q[0][1]))
                if q:
                    strokes.append(q[:255])
        tags = [t for t in v.get("tags", []) if isinstance(t, str) and re.fullmatch(r"[a-z][a-z \-]{2,18}", t)][:12]
        rows.append((name, tags, strokes))
    b = bytearray(struct.pack("<H", len(rows)))
    for name, tags, strokes in rows:
        t = (name + "|" + ",".join(tags)).encode()
        b += struct.pack("<H", len(t)) + t + bytes([len(strokes)])
        for s in strokes:
            b += bytes([len(s)]) + bytes(x for p in s for x in p)
    z = zlib.compress(bytes(b), 9)
    (OUT / "icons.bin").write_bytes(z)
    print(len(rows), "icons", len(b), "->", len(z), "bytes")


def fonts(hand, maths):
    from fontTools.ttLib import TTFont
    from fontTools.varLib.instancer import instantiateVariableFont
    from fontTools.subset import Subsetter, Options
    latin = list(range(0x20, 0x17F)) + list(map(ord, "–—‘’“”…•·°²³¹⁴⁵⁶⁷⁸⁹⁰₀₁₂₃₄₅₆₇₈₉½⅓¼¾×÷−≠≈≤≥±€£₹μ✓"))
    greek = list(range(0x391, 0x3CA)) + list(map(ord, "√∛ⁿ₊₋⁺⁻∫∑∞→←↔⇌∂∴∵∈∉∪∩⊂⊥∠✓✗ₙₓ′″ⁱ∆∇≡∝∥ˣ⁽⁾ʸ·•₍₎¹²³⁴⁵⁶⁷⁸⁹⁰₀₁₂₃₄₅₆₇₈₉≤≥≠≈±×÷−½⅓¼¾⅔⅕⅛ᵃᵇᵐᵗ"))
    for path, chars, name, wght in ((hand, latin, "hand.ttf", 650), (maths, greek, "symbols.ttf", None)):
        f = TTFont(path)
        if wght:
            f = instantiateVariableFont(f, {"wght": wght})
        o = Options()
        o.hinting = False
        o.layout_features = []
        o.name_IDs = [0, 1, 2, 13, 14]
        s = Subsetter(o)
        s.populate(unicodes=chars)
        s.subset(f)
        f.save(OUT / name)
        print(name, (OUT / name).stat().st_size, "bytes")


def pocket(db):
    """The most-mentioned articles, introductions only: a small encyclopedia that ships inside the app."""
    import sqlite3
    from collections import Counter
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    arts = {}
    for t, b in c.execute("select title, body from articles where doc=0"):
        b = zlib.decompress(b, -15).decode("utf8", "replace")
        if t not in arts or len(b) > len(arts[t]):
            arts[t] = b
    names = {}
    for t in arts:
        names.setdefault(t.lower(), t)
    seen = Counter()
    word = re.compile(r"[a-z0-9'\-]+")
    for t, b in arts.items():
        w = word.findall(b[:3000].lower())
        here = set()
        for n in (1, 2, 3):
            for i in range(len(w) - n + 1):
                g = " ".join(w[i : i + n])
                if g in names:
                    here.add(names[g])
        here.discard(t)
        seen.update(here)
    skip = re.compile(r"^(List of|\d|January|February|March \d|April|May \d|June|July|August|September|October|November|December|Category|.*\((album|song|film|movie|band|TV series|video game|singer|footballer|actor|disambiguation|EP|magazine|wrestler)\)|.*(football club|F\.C\.|discography|season|election))", re.I)
    dull = re.compile(r"\b(is|was) an? [^.]{0,60}\b(footballer|football player|singer|actor|actress|wrestler|rapper|municipality|commune|village|town in|district|album|song|movie|television|band|baseball|basketball player|hockey|racing|county|city in|civil parish|given name|surname|name for|may refer|can mean|could mean)\b", re.I)
    school = re.compile(r"\b(energy|cell|atom|planet|plant|animal|blood|body|bone|chemical|acid|force|motion|light|electric|magnet|number|shape|equation|angle|mathemat|geometry|physics|chemistry|biology|science|ocean|climate|weather|volcano|earth|war|empire|revolution|ancient|country|continent|capital|government|language|grammar|music|computer|machine|disease|organ|protein|DNA|species|history|scientist|inventor)\w*", re.I)
    rank = []
    for t, n in seen.items():
        b = arts[t]
        if skip.match(t) or dull.search(b[:220]) or len(b) < 220 or len(t) > 45 or "may refer to" in b[:120] or "can mean" in b[:120]:
            continue
        rank.append((n * (1 + 0.7 * min(6, len(school.findall(b[:900])))), t))
    rank.sort(reverse=True)
    out, total, n = [], 0, 0
    for _, t in rank:
        b = re.sub(r"\s+", " ", re.split(r" ?== ?(?:References|Related pages|Other websites|Notes|Sources|Further reading)", arts[t])[0]).strip()
        room = 1700 if n < 1500 else 1000 if n < 5000 else 650
        if len(b) > room:
            cut = b[:room]
            b = cut[: max(cut.rfind(". ") + 1, room // 2)]
        out.append(f"{t}\n{b}\n\n")
        total += len(b)
        n += 1
        if total > 7_600_000:
            break
    data = "".join(out).encode()
    z = gzip.compress(data, 9, mtime=0)
    (OUT / "pocket.txt.gz").write_bytes(z)
    print(n, "articles", len(data), "->", len(z), "bytes")
    print([t for _, t in rank[:40]], [t for _, t in rank[n - 30 : n]])


if __name__ == "__main__":
    {"icons": icons, "fonts": fonts, "pocket": pocket}[sys.argv[1]](*sys.argv[2:])
