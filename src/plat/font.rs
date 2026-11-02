// زبان ققنوس — مجوز ققنوس (LICENSE). خواننده‌ی فونت TrueType و راسترایزر، فقط با std.
// جدول‌ها: head، hhea، hmtx، maxp، cmap (قالب ۴ و ۱۲)، loca، glyf (ساده و ترکیبی)، GSUB (جایگزینی تکی و لیگاتور).

use std::collections::HashMap;

pub struct Font {
    d: Vec<u8>,
    tables: HashMap<[u8; 4], (usize, usize)>,
    pub upem: f32,
    pub ascent: f32,
    #[allow(dead_code)]
    pub descent: f32,
    num_hm: usize,
    loca_long: bool,
    cmap_off: usize,
    cmap_fmt: u16,
    /// نگاشت ویژگی GSUB (init/medi/fina/isol) به گلیف جایگزین
    pub forms: HashMap<[u8; 4], HashMap<u16, u16>>,
    /// لیگاتورها: گلیف اول -> فهرست (دنباله، نتیجه)
    pub ligs: HashMap<u16, Vec<(Vec<u16>, u16)>>,
    /// فونت اصلی برای حروف فارسی/عربی (حتی وقتی سبک هم‌عرض است)
    pub arabic_pref: bool,
    cff: Option<super::cff::Cff>,
}

pub struct Bitmap {
    pub w: usize,
    pub h: usize,
    pub left: i32,
    pub top: i32,
    pub a: Vec<u8>,
}

fn u16_at(d: &[u8], i: usize) -> u16 {
    if i + 2 > d.len() {
        return 0;
    }
    u16::from_be_bytes([d[i], d[i + 1]])
}
fn i16_at(d: &[u8], i: usize) -> i16 {
    u16_at(d, i) as i16
}
fn u32_at(d: &[u8], i: usize) -> u32 {
    if i + 4 > d.len() {
        return 0;
    }
    u32::from_be_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]])
}

impl Font {
    pub fn load(path: &str) -> Result<Font, String> {
        let d = std::fs::read(path).map_err(|e| format!("فونت «{}» خوانده نشد: {}", path, e))?;
        Font::parse(d)
    }

    pub fn parse(d: Vec<u8>) -> Result<Font, String> {
        if d.len() < 12 {
            return Err("فایل فونت نامعتبر".into());
        }
        // مجموعه‌ی فونت (TTC): اولین فونت مجموعه
        let base = if &d[0..4] == b"ttcf" { u32_at(&d, 12) as usize } else { 0 };
        let n = u16_at(&d, base + 4) as usize;
        let mut tables = HashMap::new();
        for k in 0..n {
            let r = base + 12 + k * 16;
            let mut tag = [0u8; 4];
            tag.copy_from_slice(&d[r..r + 4]);
            let off = u32_at(&d, r + 8) as usize;
            let len = u32_at(&d, r + 12) as usize;
            if off + len <= d.len() {
                tables.insert(tag, (off, len));
            }
        }
        let need = |t: &[u8; 4]| tables.get(t).copied().ok_or_else(|| format!("جدول {} در فونت نیست", String::from_utf8_lossy(t)));
        let head = need(b"head")?.0;
        let hhea = need(b"hhea")?.0;
        let cff = match tables.get(b"CFF ") {
            Some(&(o, l)) if !tables.contains_key(b"glyf") => super::cff::Cff::parse(&d[o..o + l]),
            _ => {
                need(b"glyf")?;
                need(b"loca")?;
                None
            }
        };
        need(b"hmtx")?;
        let cmap = need(b"cmap")?.0;
        let upem = u16_at(&d, head + 18) as f32;
        let loca_long = i16_at(&d, head + 50) != 0;
        let ascent = i16_at(&d, hhea + 4) as f32;
        let descent = i16_at(&d, hhea + 6) as f32;
        let num_hm = u16_at(&d, hhea + 34) as usize;
        // انتخاب زیرجدول cmap: اول یونیکد کامل (قالب ۱۲)، بعد BMP (قالب ۴)
        let nsub = u16_at(&d, cmap + 2) as usize;
        let mut best = (0usize, 0u16, 0i32);
        for k in 0..nsub {
            let r = cmap + 4 + k * 8;
            let pid = u16_at(&d, r);
            let eid = u16_at(&d, r + 2);
            let off = cmap + u32_at(&d, r + 4) as usize;
            let fmt = u16_at(&d, off);
            let score = match (pid, eid, fmt) {
                (3, 10, 12) | (0, 4, 12) | (0, 6, 12) => 3,
                (3, 1, 4) | (0, 3, 4) => 2,
                (0, _, 4) => 1,
                _ => 0,
            };
            if score > best.2 {
                best = (off, fmt, score);
            }
        }
        if best.2 == 0 {
            return Err("cmap مناسب در فونت نیست".into());
        }
        let mut f = Font {
            d,
            tables,
            upem,
            ascent,
            descent,
            num_hm,
            loca_long,
            cmap_off: best.0,
            cmap_fmt: best.1,
            forms: HashMap::new(),
            ligs: HashMap::new(),
            arabic_pref: false,
            cff,
        };
        f.read_gsub();
        Ok(f)
    }

    pub fn glyph(&self, c: char) -> u16 {
        let c = c as u32;
        let d = &self.d;
        let o = self.cmap_off;
        if self.cmap_fmt == 12 {
            let n = u32_at(d, o + 12) as usize;
            let (mut lo, mut hi) = (0usize, n);
            while lo < hi {
                let m = (lo + hi) / 2;
                let r = o + 16 + m * 12;
                let s = u32_at(d, r);
                let e = u32_at(d, r + 4);
                if c < s {
                    hi = m;
                } else if c > e {
                    lo = m + 1;
                } else {
                    return (u32_at(d, r + 8) + (c - s)) as u16;
                }
            }
            return 0;
        }
        if c > 0xffff {
            return 0;
        }
        let segx2 = u16_at(d, o + 6) as usize;
        let ends = o + 14;
        let starts = ends + segx2 + 2;
        let deltas = starts + segx2;
        let ranges = deltas + segx2;
        for k in 0..segx2 / 2 {
            let end = u16_at(d, ends + k * 2) as u32;
            if c > end {
                continue;
            }
            let start = u16_at(d, starts + k * 2) as u32;
            if c < start {
                return 0;
            }
            let delta = u16_at(d, deltas + k * 2);
            let ro = u16_at(d, ranges + k * 2) as usize;
            if ro == 0 {
                return (c as u16).wrapping_add(delta);
            }
            let gi = ranges + k * 2 + ro + (c - start) as usize * 2;
            let g = u16_at(d, gi);
            return if g == 0 { 0 } else { g.wrapping_add(delta) };
        }
        0
    }

    pub fn advance(&self, g: u16) -> f32 {
        let hm = self.tables[b"hmtx"].0;
        let i = (g as usize).min(self.num_hm.saturating_sub(1));
        u16_at(&self.d, hm + i * 4) as f32
    }

    fn glyf_range(&self, g: u16) -> Option<(usize, usize)> {
        let loca = self.tables[b"loca"].0;
        let glyf = self.tables[b"glyf"].0;
        let g = g as usize;
        let (a, b) = if self.loca_long {
            (u32_at(&self.d, loca + g * 4) as usize, u32_at(&self.d, loca + g * 4 + 4) as usize)
        } else {
            (u16_at(&self.d, loca + g * 2) as usize * 2, u16_at(&self.d, loca + g * 2 + 2) as usize * 2)
        };
        if b <= a {
            None
        } else {
            Some((glyf + a, glyf + b))
        }
    }

    /// خطوط گلیف به صورت چندضلعی‌های بسته (منحنی‌ها تخت می‌شوند)، در واحد فونت
    fn outline(&self, g: u16, depth: u32, out: &mut Vec<Vec<(f32, f32)>>, m: [f32; 6]) {
        if depth > 8 {
            return;
        }
        if let Some(c) = &self.cff {
            for poly in c.outline(g) {
                out.push(poly.iter().map(|&(x, y)| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])).collect());
            }
            return;
        }
        let Some((s, _e)) = self.glyf_range(g) else { return };
        let d = &self.d;
        let nc = i16_at(d, s);
        if nc >= 0 {
            let nc = nc as usize;
            let mut ends = Vec::with_capacity(nc);
            for k in 0..nc {
                ends.push(u16_at(d, s + 10 + k * 2) as usize);
            }
            let npts = ends.last().map(|x| x + 1).unwrap_or(0);
            let ilen = u16_at(d, s + 10 + nc * 2) as usize;
            let mut p = s + 12 + nc * 2 + ilen;
            let mut flags = Vec::with_capacity(npts);
            while flags.len() < npts && p < d.len() {
                let f = d[p];
                p += 1;
                flags.push(f);
                if f & 8 != 0 && p < d.len() {
                    let r = d[p];
                    p += 1;
                    for _ in 0..r {
                        flags.push(f);
                    }
                }
            }
            flags.truncate(npts);
            let mut xs = Vec::with_capacity(npts);
            let mut v = 0i32;
            for &f in &flags {
                if f & 2 != 0 {
                    let dx = d.get(p).copied().unwrap_or(0) as i32;
                    p += 1;
                    v += if f & 16 != 0 { dx } else { -dx };
                } else if f & 16 == 0 {
                    v += i16_at(d, p) as i32;
                    p += 2;
                }
                xs.push(v);
            }
            let mut ys = Vec::with_capacity(npts);
            v = 0;
            for &f in &flags {
                if f & 4 != 0 {
                    let dy = d.get(p).copied().unwrap_or(0) as i32;
                    p += 1;
                    v += if f & 32 != 0 { dy } else { -dy };
                } else if f & 32 == 0 {
                    v += i16_at(d, p) as i32;
                    p += 2;
                }
                ys.push(v);
            }
            if xs.len() < npts || ys.len() < npts || flags.len() < npts {
                return;
            }
            let tf = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
            let mut start = 0;
            for &end in &ends {
                if end < start || end >= npts {
                    break;
                }
                let pts: Vec<(f32, f32, bool)> = (start..=end)
                    .map(|i| (xs[i] as f32, ys[i] as f32, flags[i] & 1 != 0))
                    .collect();
                start = end + 1;
                let n = pts.len();
                if n < 2 {
                    continue;
                }
                // شروع از یک نقطه‌ی روی منحنی
                let first_on = pts.iter().position(|p| p.2);
                let (sx, sy, off0) = match first_on {
                    Some(k) => (pts[k].0, pts[k].1, k),
                    None => ((pts[0].0 + pts[1].0) / 2.0, (pts[0].1 + pts[1].1) / 2.0, 0),
                };
                let mut poly = vec![tf(sx, sy)];
                let mut cx = sx;
                let mut cy = sy;
                let mut ctrl: Option<(f32, f32)> = None;
                for k in 1..=n {
                    let q = pts[(off0 + k) % n];
                    let (qx, qy) = if first_on.is_none() && k == n { (sx, sy) } else { (q.0, q.1) };
                    let on = q.2 || (first_on.is_none() && k == n);
                    if on {
                        match ctrl.take() {
                            None => poly.push(tf(qx, qy)),
                            Some((ax, ay)) => {
                                quad(&mut poly, (cx, cy), (ax, ay), (qx, qy), &tf);
                            }
                        }
                        cx = qx;
                        cy = qy;
                    } else if let Some((ax, ay)) = ctrl {
                        let mx = (ax + qx) / 2.0;
                        let my = (ay + qy) / 2.0;
                        quad(&mut poly, (cx, cy), (ax, ay), (mx, my), &tf);
                        cx = mx;
                        cy = my;
                        ctrl = Some((qx, qy));
                    } else {
                        ctrl = Some((qx, qy));
                    }
                }
                if let Some((ax, ay)) = ctrl {
                    quad(&mut poly, (cx, cy), (ax, ay), (sx, sy), &tf);
                }
                out.push(poly);
            }
        } else {
            // گلیف ترکیبی
            let mut p = s + 10;
            loop {
                let flags = u16_at(d, p);
                let gi = u16_at(d, p + 2);
                p += 4;
                let (dx, dy) = if flags & 1 != 0 {
                    let r = (i16_at(d, p) as f32, i16_at(d, p + 2) as f32);
                    p += 4;
                    r
                } else {
                    let r = (d[p] as i8 as f32, d[p + 1] as i8 as f32);
                    p += 2;
                    r
                };
                let f2 = |i: usize| i16_at(d, i) as f32 / 16384.0;
                let (a, b, c, dd) = if flags & 8 != 0 {
                    let s = f2(p);
                    p += 2;
                    (s, 0.0, 0.0, s)
                } else if flags & 0x40 != 0 {
                    let r = (f2(p), 0.0, 0.0, f2(p + 2));
                    p += 4;
                    r
                } else if flags & 0x80 != 0 {
                    let r = (f2(p), f2(p + 2), f2(p + 4), f2(p + 6));
                    p += 8;
                    r
                } else {
                    (1.0, 0.0, 0.0, 1.0)
                };
                let (dx, dy) = if flags & 2 != 0 { (dx, dy) } else { (0.0, 0.0) };
                // ترکیب ماتریس جزء با ماتریس والد
                let mm = [
                    m[0] * a + m[2] * b,
                    m[1] * a + m[3] * b,
                    m[0] * c + m[2] * dd,
                    m[1] * c + m[3] * dd,
                    m[0] * dx + m[2] * dy + m[4],
                    m[1] * dx + m[3] * dy + m[5],
                ];
                self.outline(gi, depth + 1, out, mm);
                if flags & 0x20 == 0 {
                    break;
                }
            }
        }
    }

    pub fn raster(&self, g: u16, px: f32) -> Bitmap {
        let s = px / self.upem;
        let mut polys = Vec::new();
        // y را برعکس می‌کنیم تا به مختصات صفحه برسیم
        self.outline(g, 0, &mut polys, [s, 0.0, 0.0, -s, 0.0, 0.0]);
        raster_polys(&polys)
    }

    // ---------- GSUB ----------
    fn read_gsub(&mut self) {
        let Some(&(gs, _)) = self.tables.get(b"GSUB") else { return };
        let d = &self.d;
        let feat_list = gs + u16_at(d, gs + 6) as usize;
        let lookup_list = gs + u16_at(d, gs + 8) as usize;
        let nf = u16_at(d, feat_list) as usize;
        let mut want: Vec<([u8; 4], Vec<u16>)> = Vec::new();
        for k in 0..nf {
            let r = feat_list + 2 + k * 6;
            let mut tag = [0u8; 4];
            tag.copy_from_slice(&d[r..r + 4]);
            // عربی/فارسی: init medi fina isol rlig؛ هندی: nukt akhn half pres abvs blws psts haln cjct
            if !matches!(
                &tag,
                b"init" | b"medi" | b"fina" | b"isol" | b"rlig" | b"liga" | b"nukt" | b"akhn" | b"half" | b"pres"
                    | b"abvs" | b"blws" | b"psts" | b"haln" | b"cjct" | b"blwf" | b"pstf"
            ) {
                continue;
            }
            let fo = feat_list + u16_at(d, r + 4) as usize;
            let cnt = u16_at(d, fo + 2) as usize;
            let idx: Vec<u16> = (0..cnt).map(|i| u16_at(d, fo + 4 + i * 2)).collect();
            want.push((tag, idx));
        }
        let mut forms: HashMap<[u8; 4], HashMap<u16, u16>> = HashMap::new();
        let mut ligs: HashMap<u16, Vec<(Vec<u16>, u16)>> = HashMap::new();
        for (tag, idx) in want {
            for li in idx {
                let lo = lookup_list + u16_at(d, lookup_list + 2 + li as usize * 2) as usize;
                let mut ltype = u16_at(d, lo);
                let nsub = u16_at(d, lo + 4) as usize;
                for s in 0..nsub {
                    let mut so = lo + u16_at(d, lo + 6 + s * 2) as usize;
                    if ltype == 7 {
                        ltype = u16_at(d, so + 2);
                        so += u32_at(d, so + 4) as usize;
                    }
                    match ltype {
                        1 => {
                            let fmt = u16_at(d, so);
                            let cov = coverage(d, so + u16_at(d, so + 2) as usize);
                            let map = forms.entry(tag).or_default();
                            for (ci, g) in cov.iter().enumerate() {
                                let r = if fmt == 1 {
                                    g.wrapping_add(u16_at(d, so + 4))
                                } else {
                                    u16_at(d, so + 6 + ci * 2)
                                };
                                map.entry(*g).or_insert(r);
                            }
                        }
                        4 => {
                            let cov = coverage(d, so + u16_at(d, so + 2) as usize);
                            for (ci, g) in cov.iter().enumerate() {
                                let set = so + u16_at(d, so + 6 + ci * 2) as usize;
                                let nl = u16_at(d, set) as usize;
                                for l in 0..nl {
                                    let lg = set + u16_at(d, set + 2 + l * 2) as usize;
                                    let res = u16_at(d, lg);
                                    let cc = u16_at(d, lg + 2) as usize;
                                    let comps: Vec<u16> = (1..cc).map(|i| u16_at(d, lg + 4 + (i - 1) * 2)).collect();
                                    ligs.entry(*g).or_default().push((comps, res));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        self.forms = forms;
        self.ligs = ligs;
    }
}

fn coverage(d: &[u8], o: usize) -> Vec<u16> {
    let fmt = u16_at(d, o);
    let n = u16_at(d, o + 2) as usize;
    let mut v = Vec::new();
    if fmt == 1 {
        for i in 0..n {
            v.push(u16_at(d, o + 4 + i * 2));
        }
    } else if fmt == 2 {
        for i in 0..n {
            let r = o + 4 + i * 6;
            let (s, e) = (u16_at(d, r), u16_at(d, r + 2));
            let mut g = s;
            while g <= e {
                v.push(g);
                if g == u16::MAX {
                    break;
                }
                g += 1;
            }
        }
    }
    v
}

fn quad(poly: &mut Vec<(f32, f32)>, p0: (f32, f32), c: (f32, f32), p1: (f32, f32), tf: &dyn Fn(f32, f32) -> (f32, f32)) {
    const N: usize = 8;
    for i in 1..=N {
        let t = i as f32 / N as f32;
        let u = 1.0 - t;
        let x = u * u * p0.0 + 2.0 * u * t * c.0 + t * t * p1.0;
        let y = u * u * p0.1 + 2.0 * u * t * c.1 + t * t * p1.1;
        poly.push(tf(x, y));
    }
}

/// پرکردن چندضلعی‌ها با قاعده‌ی nonzero و ۵ زیرخط عمودی برای هر پیکسل؛ پوشش افقی دقیق در لبه‌ها
pub fn raster_polys(polys: &[Vec<(f32, f32)>]) -> Bitmap {
    let mut minx = f32::MAX;
    let mut miny = f32::MAX;
    let mut maxx = f32::MIN;
    let mut maxy = f32::MIN;
    for p in polys {
        for &(x, y) in p {
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
    }
    if minx > maxx {
        return Bitmap { w: 0, h: 0, left: 0, top: 0, a: Vec::new() };
    }
    let left = minx.floor() as i32;
    let top = miny.floor() as i32;
    let w = (maxx.ceil() as i32 - left + 1).max(1) as usize;
    let h = (maxy.ceil() as i32 - top + 1).max(1) as usize;
    let mut acc = vec![0f32; w * h];
    const SUB: usize = 5;
    let mut xs: Vec<(f32, i32)> = Vec::new();
    for row in 0..h {
        for sub in 0..SUB {
            let sy = top as f32 + row as f32 + (sub as f32 + 0.5) / SUB as f32;
            xs.clear();
            for p in polys {
                let n = p.len();
                for i in 0..n {
                    let (x0, y0) = p[i];
                    let (x1, y1) = p[(i + 1) % n];
                    if (y0 <= sy && y1 > sy) || (y1 <= sy && y0 > sy) {
                        let t = (sy - y0) / (y1 - y0);
                        xs.push((x0 + t * (x1 - x0) - left as f32, if y1 > y0 { 1 } else { -1 }));
                    }
                }
            }
            xs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            let mut wind = 0;
            let line = &mut acc[row * w..(row + 1) * w];
            for k in 0..xs.len() {
                let prev = wind;
                wind += xs[k].1;
                if prev == 0 && wind != 0 {
                    // شروع بازه
                    let a = xs[k].0;
                    let mut j = k + 1;
                    let mut ww = wind;
                    while j < xs.len() {
                        ww += xs[j].1;
                        if ww == 0 {
                            break;
                        }
                        j += 1;
                    }
                    let b = if j < xs.len() { xs[j].0 } else { w as f32 };
                    span(line, a, b, 1.0 / SUB as f32);
                }
            }
        }
    }
    let a = acc.iter().map(|v| (v.min(1.0) * 255.0 + 0.5) as u8).collect();
    Bitmap { w, h, left, top, a }
}

fn span(line: &mut [f32], a: f32, b: f32, wgt: f32) {
    if b <= a {
        return;
    }
    let w = line.len() as i32;
    let ia = a.floor() as i32;
    let ib = b.floor() as i32;
    if ia == ib {
        if ia >= 0 && ia < w {
            line[ia as usize] += (b - a) * wgt;
        }
        return;
    }
    if ia >= 0 && ia < w {
        line[ia as usize] += (ia as f32 + 1.0 - a) * wgt;
    }
    for x in (ia + 1).max(0)..ib.min(w) {
        line[x as usize] += wgt;
    }
    if ib >= 0 && ib < w {
        line[ib as usize] += (b - ib as f32) * wgt;
    }
}

