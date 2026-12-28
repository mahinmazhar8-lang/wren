#!/usr/bin/env python3
"""Rebuilds the small data files inside core/assets. Only needed when you change fonts or icons.

  pip install fonttools svgelements
  scripts/make-assets.py icons <folder of the @tabler/icons npm package>
  scripts/make-assets.py crayons <folder of the @iconify-json/fluent-emoji-flat npm package>
  scripts/make-assets.py notes <patrick-hand .woff2> <kalam 700 .woff2>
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


def crayons(src):
    """Coloured pictures for the handmade notes: filled shapes on a 0..32 grid, stored as numbers from 0 to 65535."""
    from svgelements import SVG, Path as P, Shape, Move, Close, Line as L, CubicBezier as C, QuadraticBezier as Q, Arc, Color
    import io
    full = json.load(open(f"{src}/icons.json"))
    people = "(man|woman)-(?!teacher|scientist|farmer|student|astronaut|cook|health-worker|police-officer|firefighter|judge|running$|walking$|swimming|biking|running-facing-right)"
    # nothing that doesn't belong in an app for children
    skip = re.compile(r"-(light|medium|medium-light|medium-dark|dark)$|^(flag|kiss|couple-with|family|clock-|keycap|japanese-|input-|" + people + r"|middle-finger|cigarette|beer|clinking|cocktail|wine|tumbler|bottle-with|bikini|one-piece|briefs|coffin|funeral|headstone|slot-machine|joker|water-pistol|love-hotel|pregnant|breast|biting-lip|kitchen-knife|dagger|sake|no-one-under|lipstick|mahjong|flower-playing|transgender|womens-room|mens-room|person-in-steamy|person-getting|person-with-b|person-zombie|person-superv|person-vampire|ophiuchus|.*-button$|.*-heart-eyes$)")
    rows = []
    for name, v in full["icons"].items():
        if skip.search(name) or v.get("hidden"):
            continue
        w, h = v.get("width", full.get("width", 32)), v.get("height", full.get("height", 32))
        if any(t in v["body"] for t in ("<filter", "clipPath", "<use", "Gradient")):
            continue
        shapes = []
        svg = SVG.parse(io.StringIO(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{v["body"]}</svg>'), reify=True)
        for e in svg.elements():
            if not isinstance(e, Shape) or e.fill is None or e.fill.value is None:
                continue
            p, out = abs(P(e)), []
            k = lambda q: tuple(max(0, min(65535, round((c + 2) / 36 * 65535))) for c in (q.x * 32 / max(w, h), q.y * 32 / max(w, h)))
            for g in p:
                if isinstance(g, Move): out.append((0, [g.end]))
                elif isinstance(g, Close): out.append((3, []))
                elif isinstance(g, L): out.append((1, [g.end]))
                elif isinstance(g, C): out.append((2, [g.control1, g.control2, g.end]))
                elif isinstance(g, Q): out.append((2, [g.start + (g.control - g.start) * (2 / 3), g.end + (g.control - g.end) * (2 / 3), g.end]))
                elif isinstance(g, Arc): out += [(2, [c.control1, c.control2, c.end]) for c in g.as_cubic_curves()]
            a = e.fill.opacity * float(e.values.get("opacity", 1) or 1)
            shapes.append((e.fill.red, e.fill.green, e.fill.blue, round(a * 255), 1 if e.values.get("fill-rule") == "evenodd" else 0, [(c, [k(q) for q in q_]) for c, q_ in out]))
        if shapes:
            rows.append((name, shapes))
    b = bytearray(struct.pack("<H", len(rows)))
    for name, shapes in rows:
        r = bytearray([len(shapes)])
        for red, green, blue, a, eo, cmds in shapes:
            r += bytes([red, green, blue, a, eo]) + struct.pack("<H", len(cmds)) + bytes(c for c, _ in cmds)
            for _, q in cmds:
                for x, y in q:
                    r += struct.pack("<HH", x, y)
        b += bytes([len(name)]) + name.encode() + struct.pack("<I", len(r)) + r
    z = zlib.compress(bytes(b), 9)
    (OUT / "crayons.bin").write_bytes(z)
    (OUT / "crayons.txt").write_text(" ".join(n for n, _ in rows))
    print(len(rows), "pictures", len(b), "->", len(z), "bytes")


def notes(body, heads):
    """The two pens of the handmade notes (both Open Font License)."""
    from fontTools.ttLib import TTFont
    for src, to in ((body, "note.ttf"), (heads, "head.ttf")):
        f = TTFont(src)
        f.flavor = None
        for t in ("GPOS", "GSUB", "GDEF", "DSIG"):
            if t in f:
                del f[t]
        f.save(OUT / to)
        print(to, (OUT / to).stat().st_size)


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
    {"icons": icons, "crayons": crayons, "notes": notes, "fonts": fonts, "pocket": pocket}[sys.argv[1]](*sys.argv[2:])
