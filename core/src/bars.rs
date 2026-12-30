//! Finds the bars over repeating decimals in a photo. The photo model reads the digits well but often misses the
//! thin line above them, or puts it over the wrong ones; the line itself is easy to measure.

/// A number with a bar: where it stands, how many digits are under the bar and how many digits it has.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub at: (usize, usize, usize, usize),
    pub under: usize,
    pub digits: usize,
}
type Box4 = (usize, usize, usize, usize);

/// A photo in shades of grey.
pub struct Grey {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}
impl Grey {
    pub fn read(b: &[u8]) -> Option<Grey> {
        let p = crate::pics::Photo { data: b.to_vec().into(), ..Default::default() }.pixels()?;
        let px = p.data().chunks_exact(4).map(|c| ((c[0] as u32 * 299 + c[1] as u32 * 587 + c[2] as u32 * 114) / 1000) as u8).collect();
        Some(Grey { w: p.width() as usize, h: p.height() as usize, px })
    }
    /// The average around every point.
    fn around(&self) -> Vec<f32> {
        let (w, h) = (self.w, self.h);
        let mut s = vec![0u64; (w + 1) * (h + 1)];
        for y in 0..h {
            let mut row = 0u64;
            for x in 0..w {
                row += self.px[y * w + x] as u64;
                s[(y + 1) * (w + 1) + x + 1] = s[y * (w + 1) + x + 1] + row;
            }
        }
        const K: usize = 20;
        let mut o = vec![0.0; w * h];
        for y in 0..h {
            let (a, b) = (y.saturating_sub(K), (y + K + 1).min(h));
            for x in 0..w {
                let (c, d) = (x.saturating_sub(K), (x + K + 1).min(w));
                let t = s[b * (w + 1) + d] + s[a * (w + 1) + c] - s[a * (w + 1) + d] - s[b * (w + 1) + c];
                o[y * w + x] = t as f32 / ((b - a) * (d - c)) as f32;
            }
        }
        o
    }
    /// The page in three strips, cut where there is the least ink.
    pub fn strips(&self) -> Vec<Vec<u8>> {
        let avg = self.around();
        let ink = |y: usize| (0..self.w).filter(|x| (self.px[y * self.w + x] as f32) < avg[y * self.w + x] * 0.8).count();
        let cut = |f: f32| { let m = (self.h as f32 * f) as usize; let r = self.h / 12; (m.saturating_sub(r)..(m + r).min(self.h)).min_by_key(|y| (y.saturating_sub(3)..(y + 4).min(self.h)).map(ink).sum::<usize>()).unwrap_or(m) };
        let (a, b) = (cut(0.34), cut(0.67));
        [(0, a), (a, b), (b, self.h)].iter().filter(|x| x.1 > x.0 + 40).filter_map(|(a, b)| {
            let mut o = vec![];
            let mut e = png::Encoder::new(&mut o, self.w as u32, (b - a) as u32);
            e.set_color(png::ColorType::Grayscale);
            e.write_header().ok()?.write_image_data(&self.px[a * self.w..b * self.w]).ok()?;
            Some(o)
        }).collect()
    }
    /// The words with a bar, cut out and put under each other, as a PNG for the model to read.
    pub fn cut(&self, bars: &[Bar]) -> Option<Vec<u8>> {
        const H: usize = 56;
        let pieces: Vec<(Box4, usize)> = bars.iter().map(|b| {
            let (x, y, a, c) = b.at;
            let q = (x.saturating_sub(5), y.saturating_sub(3), (a + 5).min(self.w), (c + 4).min(self.h));
            (q, (q.2 - q.0) * H / (q.3 - q.1).max(1))
        }).collect();
        let w = pieces.iter().map(|p| p.1).max()?.max(200) + 40;
        let h = pieces.len() * (H + 24) + 24;
        let mut o = vec![255u8; w * h];
        for (i, (q, pw)) in pieces.iter().enumerate() {
            let top = 24 + i * (H + 24);
            for y in 0..H {
                for x in 0..*pw {
                    // between the four nearest points
                    let (fx, fy) = (q.0 as f32 + x as f32 * (q.2 - q.0) as f32 / *pw as f32, q.1 as f32 + y as f32 * (q.3 - q.1) as f32 / H as f32);
                    let (ix, iy) = (fx as usize, fy as usize);
                    let at = |x: usize, y: usize| self.px[y.min(self.h - 1) * self.w + x.min(self.w - 1)] as f32;
                    let (dx, dy) = (fx - ix as f32, fy - iy as f32);
                    let v = (at(ix, iy) * (1.0 - dx) + at(ix + 1, iy) * dx) * (1.0 - dy) + (at(ix, iy + 1) * (1.0 - dx) + at(ix + 1, iy + 1) * dx) * dy;
                    o[(top + y) * w + 20 + x] = v as u8;
                }
            }
        }
        let mut b = vec![];
        let mut e = png::Encoder::new(&mut b, w as u32, h as u32);
        e.set_color(png::ColorType::Grayscale);
        e.write_header().ok()?.write_image_data(&o).ok()?;
        Some(b)
    }
}
/// The boxes round everything that is darker than its surroundings, and which box each point belongs to.
fn blobs(g: &Grey, avg: &[f32], k: f32) -> (Vec<Box4>, Vec<u32>) {
    let (w, h) = (g.w, g.h);
    let dark = |i: usize| (g.px[i] as f32) < avg[i] * k;
    let mut of = vec![0u32; w * h];
    let mut o = vec![];
    let mut todo = vec![];
    for i in 0..w * h {
        if of[i] != 0 || !dark(i) {
            continue;
        }
        let id = o.len() as u32 + 1;
        let mut b = (w, h, 0, 0);
        of[i] = id;
        todo.push(i);
        while let Some(p) = todo.pop() {
            let (x, y) = (p % w, p / w);
            b = (b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1));
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    let q = ny * w + nx;
                    if of[q] == 0 && dark(q) {
                        of[q] = id;
                        todo.push(q);
                    }
                }
            }
        }
        o.push(b);
    }
    (o, of)
}
fn once(g: &Grey, avg: &[f32], k: f32) -> Vec<Bar> {
    let (mut all, of) = blobs(g, avg, k);
    let wide = |q: &Box4| (q.2 - q.0) as f32;
    let tall = |q: &Box4| (q.3 - q.1) as f32;
    let sign = |q: &Box4| (8.0..=60.0).contains(&tall(q)) && (3.0..=60.0).contains(&wide(q));
    // a bar that touches its digit makes one tall blob: cut it off again
    let mut cut = vec![];
    for i in 0..all.len() {
        let q = all[i];
        if !sign(&q) || wide(&q) < 7.0 {
            continue;
        }
        let Some(n) = all.iter().filter(|p| sign(p) && p.2 <= q.0 + 2 && q.0 as f32 - (p.2 as f32) < 0.8 * tall(p) && (p.3 as f32 - q.3 as f32).abs() < 0.2 * tall(p)).map(tall).next() else { continue };
        if tall(&q) < 1.15 * n || tall(&q) > 1.7 * n {
            continue;
        }
        let rows = (q.1..q.3).take_while(|y| (q.0..q.2).filter(|x| of[y * g.w + x] == i as u32 + 1).count() as f32 >= 0.75 * wide(&q)).count();
        if (1..=8).contains(&rows) {
            // the digit below: only as wide as what is left of it
            let below: Vec<usize> = (q.0..q.2).filter(|x| (q.1 + rows + 2..q.3).any(|y| of[y * g.w + x] == i as u32 + 1)).collect();
            if let (Some(a), Some(b)) = (below.first(), below.last()) {
                cut.push((i, (q.0, q.1, q.2, q.1 + rows), (*a, (q.3 as f32 - n) as usize, b + 1, q.3)));
            }
        }
    }
    for (i, bar, digit) in cut {
        all[i] = digit;
        all.push(bar);
    }
    let signs: Vec<Box4> = all.iter().copied().filter(|q| sign(q)).collect();
    let mut o = vec![];
    for q in &all {
        let (w, h) = (wide(q), tall(q));
        if w < 6.0 || w < 2.2 * h || h > 9.0 || w > 140.0 {
            continue;
        }
        // digits right below it, none above
        let under: Vec<Box4> = signs.iter().copied().filter(|p| p.0 as f32 > q.0 as f32 - 0.35 * wide(p) - 2.0 && (p.2 as f32) < q.2 as f32 + 0.35 * wide(p) + 2.0 && { let d = p.1 as f32 - q.3 as f32 + 2.0; (0.0..=0.5 * tall(p) + 2.0).contains(&d) }).collect();
        if under.is_empty() {
            continue;
        }
        let mid = |mut v: Vec<f32>| { v.sort_by(f32::total_cmp); v[v.len() / 2] };
        let h0 = mid(under.iter().map(tall).collect());
        if w > 1.3 * h0 * under.len() as f32 + 4.0 || signs.iter().any(|p| p.0 < q.2 && p.2 > q.0 && p.3 <= q.1 && (q.1 - p.3) as f32 <= 0.6 * h0 && tall(p) > 0.5 * h0) {
            continue;
        }
        let mut y = mid(under.iter().map(|p| p.1 as f32).collect());
        let mut word = under.clone();
        let mut left = under.iter().map(|p| p.0).min().unwrap_or(q.0);
        while let Some(p) = signs.iter().filter(|p| !word.contains(p) && (0.7..1.35).contains(&(tall(p) / h0)) && (p.1 as f32 - y).abs() < 0.45 * h0 && (-2.0..=0.75 * h0).contains(&(left as f32 - p.2 as f32))).max_by_key(|p| p.2) {
            word.push(*p);
            left = p.0;
            y = 0.5 * (y + p.1 as f32);
        }
        if word.len() > under.len() {
            let f = |k: fn(&Box4) -> usize| word.iter().map(k).max().unwrap_or(0);
            o.push(Bar { at: (left, q.1.min(word.iter().map(|p| p.1).min().unwrap_or(q.1)), f(|p| p.2).max(q.2), f(|p| p.3)), under: under.len(), digits: word.len() });
        }
    }
    o
}
/// Every bar in the photo, in the order they are read. Only what is seen at two different strengths counts.
pub fn find(g: &Grey) -> Vec<Bar> {
    let avg = g.around();
    let runs: Vec<Vec<Bar>> = [0.86, 0.82, 0.78].iter().map(|k| once(g, &avg, *k)).collect();
    let same = |a: &Bar, b: &Bar| a.at.2.abs_diff(b.at.2) < 9 && a.at.1.abs_diff(b.at.1) < 9;
    let mut o: Vec<Bar> = vec![];
    for b in runs.iter().flatten() {
        if o.iter().any(|x| same(x, b)) {
            continue;
        }
        let v: Vec<&Bar> = runs.iter().filter_map(|r| r.iter().find(|x| same(x, b))).collect();
        if let Some(x) = v.iter().find(|x| v.iter().filter(|y| y.under == x.under && y.digits == x.digits).count() > 1) {
            o.push((*x).clone());
        }
    }
    let line = o.iter().map(|b| b.at.3 - b.at.1).max().unwrap_or(1).max(1);
    o.sort_by_key(|b| (b.at.3 / line, b.at.0));
    o
}
/// Puts the bars into the text: "3.052" with a bar over two digits becomes 3.0(52). `read` is what the model read
/// on the cut-out numbers, one per line.
pub fn put(text: &str, bars: &[Bar], read: &str) -> String {
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let seen: Vec<String> = read.lines().map(digits).filter(|l| !l.is_empty()).collect();
    // a line that was lost would shift all the others
    if seen.len() != bars.len() {
        return text.into();
    }
    let known: Vec<(String, usize)> = seen.into_iter().zip(bars).filter(|(s, b)| s.len() == b.digits).map(|(s, b)| (s, b.under)).collect();
    let c: Vec<char> = text.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_digit() || i > 0 && (c[i - 1].is_ascii_digit() || c[i - 1] == '.') {
            o.push(c[i]);
            i += 1;
            continue;
        }
        let a = i;
        while i < c.len() && (c[i].is_ascii_digit() || "().".contains(c[i]) && c.get(i + 1).is_some_and(|n| n.is_ascii_digit() || *n == '(' && c[i] == '.') || c[i] == ')' && c[a..i].contains(&'(')) {
            i += 1;
        }
        let w: String = c[a..i].iter().collect();
        let d = digits(&w);
        let k: Vec<usize> = known.iter().filter(|x| x.0 == d).map(|x| x.1).collect();
        match (w.split_once('.'), k.first()) {
            (Some((x, _)), Some(k0)) if k.iter().all(|k| k == k0) && d.len() - digits(x).len() >= *k0 => {
                let f = &d[digits(x).len()..];
                o += &format!("{x}.{}({})", &f[..f.len() - k0], &f[f.len() - k0..]);
            }
            _ => o += &w,
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bars_go_over_the_right_digits() {
        let b = |under, digits| Bar { at: (0, 0, 1, 1), under, digits };
        let t = "(i) 12.6\n(iii) 3.052\n(iv) 1.23(5)\n(v) 0.23, and 2/9 of 5.";
        assert_eq!(put(t, &[b(2, 4), b(2, 4), b(2, 3)], "3.052\n1.235\n0.23"), "(i) 12.6\n(iii) 3.0(52)\n(iv) 1.2(35)\n(v) 0.(23), and 2/9 of 5.");
        assert_eq!(put(t, &[b(2, 4)], "3.052\n1.235"), t, "not one line for each");
    }
}
