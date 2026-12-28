//! Turns Markdown into a clean A4 PDF: title, headings, paragraphs, lists, tables, page numbers.
use crate::{widths, R};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str};
use std::io::Write;

const PAGE: (f32, f32) = (595.0, 842.0);
const MARGIN: f32 = 62.0;
const BOTTOM: f32 = 64.0;
const FONTS: [(&str, &[u8]); 4] = [("F0", b"Helvetica"), ("F1", b"Helvetica-Bold"), ("F2", b"Helvetica-Oblique"), ("F3", b"Helvetica-BoldOblique")];

/// The standard PDF fonts use Windows-1252, which covers Western European languages.
fn encode(c: char) -> Option<u8> {
    Some(match c {
        ' '..='~' | '\u{a0}'..='\u{ff}' => c as u32 as u8,
        '€' => 128, '‚' => 130, 'ƒ' => 131, '„' => 132, '…' => 133, '†' => 134, '‡' => 135, 'ˆ' => 136, '‰' => 137, 'Š' => 138, '‹' => 139, 'Œ' => 140, 'Ž' => 142,
        '‘' => 145, '’' => 146, '“' => 147, '”' => 148, '•' => 149, '–' => 150, '—' => 151, '˜' => 152, '™' => 153, 'š' => 154, '›' => 155, 'œ' => 156, 'ž' => 158, 'Ÿ' => 159,
        '\t' | '\u{2009}' | '\u{202f}' => 32,
        '‑' | '−' | '‐' => b'-',
        '→' => b'>',
        '≈' => b'~',
        '✓' | '✔' | '☑' => b'x',
        '●' | '▪' | '◦' => 149,
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
struct Word {
    bytes: Vec<u8>,
    font: usize,
    /// no space before this piece (it continues the previous one)
    glued: bool,
}

fn width(b: &[u8], font: usize, size: f32) -> f32 {
    let t = match font {
        1 => &widths::BOLD,
        2 => &widths::ITALIC,
        3 => &widths::BOLD_ITALIC,
        _ => &widths::REGULAR,
    };
    b.iter().map(|&c| t[(c.max(32) - 32) as usize] as f32).sum::<f32>() * size / 1000.0
}

/// Splits a line into words, following **bold**, *italic* and `code` marks.
fn words(line: &str, base_bold: bool) -> Vec<Word> {
    let line = plain_links(line);
    let (mut bold, mut italic) = (base_bold, false);
    let mut out: Vec<Word> = vec![];
    let mut cur: Vec<u8> = vec![];
    let mut glued = false;
    let ch: Vec<char> = line.chars().collect();
    let mut i = 0;
    let font = |b: bool, i: bool| b as usize + 2 * i as usize;
    while i < ch.len() {
        let c = ch[i];
        let next = ch.get(i + 1).copied().unwrap_or(' ');
        let prev = if i > 0 { ch[i - 1] } else { ' ' };
        let mark = if (c == '*' && next == '*') || (c == '_' && next == '_' && (prev == ' ' || bold)) {
            2
        } else if (c == '*' && ((!italic && !next.is_whitespace()) || (italic && !prev.is_whitespace()))) || c == '`' {
            1
        } else {
            0
        };
        if mark > 0 {
            let closes = |m: &str| ch[i + mark..].iter().collect::<String>().contains(m);
            let valid = c == '`' || if mark == 2 { bold != base_bold || closes("**") || closes("__") } else { italic || closes("*") };
            if valid {
                if !cur.is_empty() {
                    out.push(Word { bytes: std::mem::take(&mut cur), font: font(bold, italic), glued });
                    glued = true;
                }
                if c != '`' {
                    if mark == 2 { bold = !bold } else { italic = !italic }
                }
                i += mark;
                continue;
            }
        }
        if c.is_whitespace() {
            if !cur.is_empty() {
                out.push(Word { bytes: std::mem::take(&mut cur), font: font(bold, italic), glued });
            }
            glued = false;
        } else if let Some(b) = encode(c) {
            cur.push(b);
        }
        i += 1;
    }
    if !cur.is_empty() {
        out.push(Word { bytes: cur, font: font(bold, italic), glued });
    }
    out
}

/// [text](address) becomes "text (address)"; citation numbers like [1] disappear.
fn plain_links(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let Some(j) = tail.find(']') else {
            rest = tail;
            break;
        };
        let inner = &tail[1..j];
        let after = &tail[j + 1..];
        if let Some(k) = after.strip_prefix('(').and_then(|a| a.find(')')) {
            let url = &after[1..k + 1];
            out.push_str(&if url.starts_with("http") && url != inner { format!("{inner} ({url})") } else { inner.to_string() });
            rest = &after[k + 2..];
        } else if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit() || c == ',' || c == ' ') {
            out.truncate(out.trim_end().len());
            rest = after;
        } else {
            out.push_str(&tail[..=j]);
            rest = after;
        }
    }
    out + rest
}

struct Layout {
    pages: Vec<Content>,
    y: f32,
}

impl Layout {
    fn page(&mut self) {
        self.pages.push(Content::new());
        self.y = PAGE.1 - MARGIN;
    }
    fn room(&mut self, h: f32) {
        if self.y - h < BOTTOM {
            self.page();
        }
    }
    fn c(&mut self) -> &mut Content {
        self.pages.last_mut().unwrap()
    }
    fn text(&mut self, x: f32, y: f32, size: f32, grey: f32, line: &[Word]) {
        let c = self.c();
        c.begin_text();
        c.set_fill_gray(grey);
        c.next_line(x, y);
        for (i, w) in line.iter().enumerate() {
            c.set_font(Name(FONTS[w.font].0.as_bytes()), size);
            let mut b = w.bytes.clone();
            if i > 0 && !w.glued {
                b.insert(0, b' ');
            }
            c.show(Str(&b));
        }
        c.end_text();
    }
    /// Writes wrapped lines and moves down. Returns nothing left behind.
    fn paragraph(&mut self, ws: &[Word], x: f32, w: f32, size: f32, lead: f32, grey: f32) {
        for line in wrap(ws, w, size) {
            self.room(lead);
            self.y -= lead;
            let y = self.y;
            self.text(x, y, size, grey, &line);
        }
    }
    fn rule(&mut self, x0: f32, x1: f32, y: f32) {
        let c = self.c();
        c.set_stroke_gray(0.82);
        c.set_line_width(0.7);
        c.move_to(x0, y);
        c.line_to(x1, y);
        c.stroke();
    }
}

fn wrap(ws: &[Word], w: f32, size: f32) -> Vec<Vec<Word>> {
    let mut lines: Vec<Vec<Word>> = vec![];
    let mut cur: Vec<Word> = vec![];
    let mut used = 0.0;
    for x in ws {
        let mut x = x.clone();
        loop {
            let gap = if cur.is_empty() || x.glued { 0.0 } else { width(b" ", x.font, size) };
            let need = width(&x.bytes, x.font, size);
            if used + gap + need <= w {
                used += gap + need;
                cur.push(x);
                break;
            }
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                used = 0.0;
                x.glued = false;
                continue;
            }
            // one word wider than the page: cut it
            let mut n = 1;
            while n < x.bytes.len() && width(&x.bytes[..=n], x.font, size) <= w {
                n += 1;
            }
            if n >= x.bytes.len() {
                cur.push(x);
                break;
            }
            let rest = x.bytes.split_off(n);
            lines.push(vec![x.clone()]);
            x.bytes = rest;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// "1." / "12)" / "-" at the start of a list line: (marker, text, indent)
fn item(l: &str) -> Option<(String, &str, usize)> {
    let t = l.trim_start();
    let indent = l.len() - t.len();
    if let Some(r) = t.strip_prefix("- ").or(t.strip_prefix("* ")).or(t.strip_prefix("+ ")).or(t.strip_prefix("• ")) {
        let (m, r) = match r.trim_start() {
            x if x.starts_with("[ ]") => ("[  ]".to_string(), &x[3..]),
            x if x.starts_with("[x]") || x.starts_with("[X]") => ("[x]".to_string(), &x[3..]),
            x => ("•".to_string(), x),
        };
        return Some((m, r, indent));
    }
    let d = t.chars().take_while(|c| c.is_ascii_digit()).count();
    let r = &t[d..];
    (d > 0 && d < 4 && (r.starts_with(". ") || r.starts_with(") "))).then(|| (format!("{}.", &t[..d]), r[2..].trim_start(), indent))
}

fn cells(l: &str) -> Vec<String> {
    l.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect()
}
fn is_rule(l: &str) -> bool {
    let t = l.trim();
    t.contains('|') && t.contains("--") && t.chars().all(|c| "|-: ".contains(c))
}

/// Share of letters the built-in fonts can't show.
pub fn unsupported(text: &str) -> bool {
    let (mut all, mut bad) = (0, 0);
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        all += 1;
        bad += encode(c).is_none() as usize;
    }
    bad * 20 > all
}

pub fn title(md: &str) -> String {
    let l = md.lines().find(|l| l.trim_start().starts_with('#')).or(md.lines().find(|l| !l.trim().is_empty())).unwrap_or("Document");
    let t: String = l.trim_start_matches(['#', ' ', '*', '-']).replace("**", "").replace(['*', '`'], "").trim().chars().take(70).collect();
    if t.is_empty() { "Document".into() } else { t }
}

/// The standard fonts have no √ or x⁵, so those are written out the way a keyboard would.
fn signs(s: &str) -> String {
    const UP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
    const LOW: &str = "₀₁₂₃₄₅₆₇₈₉";
    let mut o = String::with_capacity(s.len());
    let mut up = false;
    let ch: Vec<char> = s.chars().collect();
    for (i, &c) in ch.iter().enumerate() {
        let raised = "⁰⁴⁵⁶⁷⁸⁹⁻⁺ⁿˣ⁽⁾".contains(c) || "¹²³".contains(c) && (up || ch.get(i + 1).is_some_and(|n| "⁰⁴⁵⁶⁷⁸⁹".contains(*n)));
        if raised {
            if !up {
                o.push('^');
            }
            match c {
                '⁻' => o.push('-'),
                '⁺' => o.push('+'),
                'ⁿ' => o.push('n'),
                'ˣ' => o.push('x'),
                '⁽' => o.push('('),
                '⁾' => o.push(')'),
                c => o.push(char::from_digit(UP.chars().position(|x| x == c).unwrap_or(0) as u32, 10).unwrap()),
            }
            up = true;
            continue;
        }
        up = false;
        if let Some(d) = LOW.chars().position(|x| x == c) {
            o.push(char::from_digit(d as u32, 10).unwrap());
            continue;
        }
        let w = match c {
            '√' => "sqrt ",
            '∛' => "cbrt ",
            'π' => "pi",
            'θ' => "theta",
            'λ' => "lambda",
            'ρ' => "rho",
            'Δ' => "change in ",
            'Ω' => "ohm",
            'ħ' => "h-bar",
            '∫' => "integral of ",
            '∞' => "infinity",
            '≤' => "<=",
            '≥' => ">=",
            '≠' => "is not",
            '→' => "->",
            '⇌' => "<->",
            '′' => "'",
            '⅓' => "1/3",
            'ₙ' => "n",
            'ₓ' => "x",
            c => {
                o.push(c);
                ""
            }
        };
        o += w;
    }
    o
}

/// Pages that are pictures, one to a sheet.
pub fn pictures(pages: &[Vec<u8>]) -> R<Vec<u8>> {
    let bad = |e: &dyn std::fmt::Display| format!("The PDF could not be made ({e}).");
    let mut pdf = Pdf::new();
    let (cat, tree) = (Ref::new(1), Ref::new(2));
    let id = |k: usize, j: i32| Ref::new(3 + 3 * k as i32 + j);
    pdf.catalog(cat).pages(tree);
    pdf.pages(tree).kids((0..pages.len()).map(|k| id(k, 0))).count(pages.len() as i32);
    for (k, p) in pages.iter().enumerate() {
        let mut rd = png::Decoder::new(std::io::Cursor::new(p)).read_info().map_err(|e| bad(&e))?;
        let mut px = vec![0; rd.output_buffer_size()];
        let i = rd.next_frame(&mut px).map_err(|e| bad(&e))?;
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(&px[..i.buffer_size()]).map_err(|e| bad(&e))?;
        let data = z.finish().map_err(|e| bad(&e))?;
        let (w, h) = (PAGE.0, PAGE.0 * i.height as f32 / i.width as f32);
        let mut im = pdf.image_xobject(id(k, 2), &data);
        im.filter(Filter::FlateDecode);
        im.width(i.width as i32).height(i.height as i32).bits_per_component(8);
        im.color_space().device_rgb();
        im.finish();
        let mut c = Content::new();
        c.save_state();
        c.transform([w, 0.0, 0.0, h, 0.0, 0.0]);
        c.x_object(Name(b"P"));
        c.restore_state();
        pdf.stream(id(k, 1), &c.finish());
        let mut pg = pdf.page(id(k, 0));
        pg.media_box(Rect::new(0.0, 0.0, w, h)).parent(tree).contents(id(k, 1));
        pg.resources().x_objects().pair(Name(b"P"), id(k, 2));
    }
    Ok(pdf.finish())
}

/// Returns the file and its number of pages.
pub fn make(md: &str) -> R<(Vec<u8>, usize)> {
    let md = &signs(md);
    if unsupported(md) {
        return Err("Wren can only make PDFs in languages that use Latin letters for now.".into());
    }
    let full = PAGE.0 - 2.0 * MARGIN;
    let mut l = Layout { pages: vec![], y: 0.0 };
    l.page();
    let lines: Vec<&str> = md.lines().collect();
    let mut i = 0;
    let mut first = true;
    let mut code = false;
    while i < lines.len() {
        let raw = lines[i];
        let t = raw.trim();
        i += 1;
        if t.starts_with("```") {
            code = !code;
            l.y -= 5.0;
            continue;
        }
        if code {
            let w: Vec<Word> = vec![Word { bytes: raw.chars().filter_map(encode).collect(), font: 0, glued: false }];
            l.paragraph(&w, MARGIN + 12.0, full - 12.0, 9.5, 13.0, 0.25);
            continue;
        }
        if t.is_empty() {
            continue;
        }
        if t.chars().all(|c| "-*_ ".contains(c)) && t.len() >= 3 {
            l.room(18.0);
            l.y -= 12.0;
            let y = l.y;
            l.rule(MARGIN, PAGE.0 - MARGIN, y);
            l.y -= 4.0;
            continue;
        }
        let level = t.chars().take_while(|&c| c == '#').count();
        if level > 0 && t[level..].starts_with(' ') {
            let (size, before, lead) = if first { (23.0, 0.0, 28.0) } else if level <= 2 { (15.0, 18.0, 19.0) } else { (12.0, 13.0, 16.0) };
            let ws = words(t[level..].trim().trim_end_matches('#'), true);
            l.room(before + lead * 2.0 + 20.0); // keep a heading with what follows
            l.y -= before;
            l.paragraph(&ws, MARGIN, full, size, lead, 0.08);
            l.y -= if first { 8.0 } else { 2.0 };
            first = false;
            continue;
        }
        first = false;
        if t.contains('|') && lines.get(i).is_some_and(|n| is_rule(n)) {
            let mut rows = vec![cells(t)];
            i += 1;
            while i < lines.len() && lines[i].contains('|') {
                rows.push(cells(lines[i]));
                i += 1;
            }
            let n = rows[0].len().max(1);
            let cw = full / n as f32;
            l.y -= 6.0;
            for (k, r) in rows.iter().enumerate() {
                let cols: Vec<Vec<Vec<Word>>> = (0..n).map(|c| wrap(&words(r.get(c).map(String::as_str).unwrap_or(""), k == 0), cw - 10.0, 10.0)).collect();
                let h = cols.iter().map(Vec::len).max().unwrap_or(1).max(1) as f32 * 13.0 + 8.0;
                l.room(h);
                let top = l.y;
                for (c, col) in cols.iter().enumerate() {
                    for (j, line) in col.iter().enumerate() {
                        l.text(MARGIN + c as f32 * cw, top - 13.0 * (j as f32 + 1.0), 10.0, 0.12, line);
                    }
                }
                l.y = top - h;
                l.rule(MARGIN, PAGE.0 - MARGIN, top - h);
            }
            l.y -= 8.0;
            continue;
        }
        if let Some((mark, body, indent)) = item(raw) {
            // following indented lines belong to the same item
            let mut body = body.to_string();
            while i < lines.len() && lines[i].starts_with("  ") && item(lines[i]).is_none() && !lines[i].trim().is_empty() {
                body = format!("{body} {}", lines[i].trim());
                i += 1;
            }
            let x = MARGIN + 6.0 + (indent as f32 / 2.0).min(4.0) * 9.0;
            l.room(20.0);
            l.y -= 3.0;
            let m = words(&mark, false);
            let hang = width(&m[0].bytes, 0, 11.0).max(10.0) + 6.0;
            let y = l.y - 15.5;
            l.text(x, y, 11.0, 0.3, &m);
            l.paragraph(&words(&body, false), x + hang, PAGE.0 - MARGIN - x - hang, 11.0, 15.5, 0.12);
            continue;
        }
        let quote = t.starts_with('>');
        let mut para = t.trim_start_matches(['>', ' ']).to_string();
        // lines without a blank between them are one paragraph
        while i < lines.len() {
            let n = lines[i].trim();
            if n.is_empty() || n.starts_with(['#', '>', '|']) || n.starts_with("```") || item(lines[i]).is_some() {
                break;
            }
            para = format!("{para} {n}");
            i += 1;
        }
        l.y -= 7.0;
        let x = if quote { 16.0 } else { 0.0 };
        l.paragraph(&words(&para, false), MARGIN + x, full - x, 11.0, 15.5, if quote { 0.4 } else { 0.12 });
    }

    // assemble
    let n = l.pages.len();
    if n > 1 {
        for k in 0..n {
            let w = vec![Word { bytes: format!("{} / {n}", k + 1).into_bytes(), font: 0, glued: false }];
            let x = PAGE.0 / 2.0 - width(&w[0].bytes, 0, 9.0) / 2.0;
            let c = &mut l.pages[k];
            c.begin_text();
            c.set_fill_gray(0.5);
            c.set_font(Name(b"F0"), 9.0);
            c.next_line(x, 34.0);
            c.show(Str(&w[0].bytes));
            c.end_text();
        }
    }
    let mut pdf = Pdf::new();
    let (cat, tree, info) = (Ref::new(1), Ref::new(2), Ref::new(3));
    let font = |k: usize| Ref::new(4 + k as i32);
    let page = |k: usize| Ref::new(10 + 2 * k as i32);
    let body = |k: usize| Ref::new(11 + 2 * k as i32);
    pdf.catalog(cat).pages(tree);
    pdf.pages(tree).kids((0..n).map(page)).count(n as i32);
    let name: Vec<u8> = title(md).chars().filter_map(encode).filter(|b| b.is_ascii()).collect();
    pdf.document_info(info).title(pdf_writer::TextStr(std::str::from_utf8(&name).unwrap_or("Document"))).producer(pdf_writer::TextStr("Wren"));
    for (k, f) in FONTS.iter().enumerate() {
        pdf.type1_font(font(k)).base_font(Name(f.1)).encoding_predefined(Name(b"WinAnsiEncoding"));
    }
    for (k, c) in l.pages.into_iter().enumerate() {
        let mut p = pdf.page(page(k));
        p.media_box(Rect::new(0.0, 0.0, PAGE.0, PAGE.1)).parent(tree).contents(body(k));
        let mut r = p.resources();
        let mut fs = r.fonts();
        for (j, f) in FONTS.iter().enumerate() {
            fs.pair(Name(f.0.as_bytes()), font(j));
        }
        drop(fs);
        drop(r);
        drop(p);
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(&c.finish()).map_err(|e| e.to_string())?;
        let data = z.finish().map_err(|e| e.to_string())?;
        pdf.stream(body(k), &data).filter(Filter::FlateDecode);
    }
    Ok((pdf.finish(), n))
}

/// Text taken out of a PDF is broken where the page was; join it back into paragraphs.
pub fn reflow(text: &str) -> String {
    let lens: Vec<usize> = text.lines().map(|l| l.trim().chars().count()).filter(|&n| n > 0).collect();
    let longest = lens.iter().copied().max().unwrap_or(0);
    let mut out = String::new();
    let mut prev: Option<&str> = None;
    for l in text.lines().map(str::trim) {
        if l.is_empty() {
            prev = None;
            continue;
        }
        let join = prev.is_some_and(|p| {
            p.chars().count() * 10 > longest * 7 && longest > 40 && !p.ends_with(['.', '!', '?', ':', ';']) && item(l).is_none()
                || p.chars().count() * 10 > longest * 8 && longest > 40 && l.starts_with(char::is_lowercase)
        });
        if join {
            if out.ends_with('-') && l.starts_with(char::is_lowercase) {
                out.pop();
            } else {
                out.push(' ');
            }
        } else if !out.is_empty() {
            out.push_str(if prev.is_some() && item(l).is_some() { "\n" } else { "\n\n" });
        }
        out.push_str(l);
        prev = Some(l);
    }
    // list items stay together
    let mut done = String::new();
    let mut last_item = false;
    for p in out.split("\n\n") {
        let now = item(p).is_some();
        if !done.is_empty() {
            done.push_str(if now && last_item { "\n" } else { "\n\n" });
        }
        done.push_str(p);
        last_item = now;
    }
    done
}

/// A PDF's text has no marks for headings. Short lines without a full stop almost always are.
pub fn guess_headings(text: &str) -> String {
    if text.lines().any(|l| l.starts_with("# ") || l.starts_with("## ")) {
        return text.into();
    }
    let ps: Vec<&str> = text.split("\n\n").collect();
    let head = |p: &str, max: usize| {
        let n = p.chars().count();
        (3..=max).contains(&n) && !p.contains('\n') && !p.ends_with(['.', ',', ';', '!', '?', ':']) && item(p).is_none() && p.chars().next().is_some_and(|c| c.is_uppercase()) && p.chars().any(char::is_alphabetic)
    };
    let mut out: Vec<String> = vec![];
    for (i, p) in ps.iter().enumerate() {
        // a heading needs something under it
        let body = ps.get(i + 1).is_some_and(|n| !head(n, 60));
        out.push(if i == 0 && head(p, 90) && ps.len() > 1 { format!("# {p}") } else if i > 0 && head(p, 60) && body { format!("## {p}") } else { p.to_string() });
    }
    out.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "# Trip to Lisbon\n\nA short plan for **three days**, with *time* to rest. Costs about €300 – not bad.\n\n## Packing\n\n- Shoes\n- A light jacket\n  - a scarf too\n1. Book tickets\n2. Check in [2]\n\n| Day | Plan |\n|---|---|\n| 1 | Alfama walk |\n| 2 | Belém tower and pastries |\n\n> Remember sunscreen.\n";

    #[test]
    fn makes_a_pdf_that_reads_back() {
        let (b, pages) = make(DOC).unwrap();
        assert!(b.starts_with(b"%PDF") && pages == 1);
        let t = pdf_extract::extract_text_from_mem(&b).unwrap();
        for want in ["Trip to Lisbon", "three days", "Packing", "Shoes", "1.", "Alfama walk", "Belém", "sunscreen", "€300"] {
            assert!(t.contains(want), "{want} missing from {t}");
        }
        assert!(!t.contains("**") && !t.contains("[2]") && !t.contains('#') && !t.contains("|"));
    }

    #[test]
    fn long_documents_flow_over_pages() {
        let md = format!("# Long\n\n{}", "This sentence is repeated to fill the page with words. ".repeat(20) + "\n\n").repeat(14);
        let (b, pages) = make(&md).unwrap();
        assert!(pages >= 3, "{pages}");
        let t = pdf_extract::extract_text_from_mem(&b).unwrap();
        assert_eq!(t.matches("repeated").count(), 280);
        // odd input must not panic or hang
        for s in ["", "#", "**", "| a |\n|---|", "- ", "```\ncode", &"x".repeat(900), "*a **b* c**", "[", "[x](", "1.", "🎉🎉"] {
            make(s).unwrap();
        }
    }

    #[test]
    fn says_so_when_letters_are_not_supported() {
        assert!(make("# پاکستان\n\nاسلام آباد دارالحکومت ہے").is_err());
        assert!(make("Café Zürich – naïve résumé 🎉").is_ok());
    }

    #[test]
    fn a_document_survives_the_round_trip() {
        let md = "# Healthy breakfasts\n\nEat well even when time is short.\n\n## Quick ideas\n\n- Oatmeal with nuts\n- Yogurt with berries\n\n## Drinks\n\nWater is best.";
        let (b, _) = make(md).unwrap();
        let back = guess_headings(&crate::files::to_text("a.pdf", &b).unwrap());
        assert_eq!(back.replace('•', "-"), md);
    }

    #[test]
    fn joins_lines_broken_by_the_page() {
        let t = "The tenant shall pay the rent on the first day of every\nmonth without being asked to do so by the land-\nlord.\nClause 2\nThe deposit is 900 euros.";
        assert_eq!(reflow(t), "The tenant shall pay the rent on the first day of every month without being asked to do so by the landlord.\n\nClause 2\n\nThe deposit is 900 euros.");
    }
}
