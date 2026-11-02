// زبان ققنوس — مجوز ققنوس (LICENSE). خواننده‌ی منحنی‌های CFF (Type 2 charstring) طبق مشخصات Adobe TN5176/TN5177.
// فقط چیزی که برای رسم لازم است: INDEX، DICT، CharStrings، Subrs سراسری و محلی، فونت‌های CID (FDArray/FDSelect).

fn u8_at(d: &[u8], i: usize) -> usize {
    d.get(i).copied().unwrap_or(0) as usize
}
fn u16_at(d: &[u8], i: usize) -> usize {
    u8_at(d, i) << 8 | u8_at(d, i + 1)
}
fn off_at(d: &[u8], i: usize, size: usize) -> usize {
    let mut v = 0;
    for k in 0..size {
        v = v << 8 | u8_at(d, i + k);
    }
    v
}

/// یک INDEX: فهرست بازه‌های [شروع، پایان) و پایان کل
#[derive(Default, Clone)]
struct Index {
    items: Vec<(usize, usize)>,
    end: usize,
}

fn read_index(d: &[u8], at: usize) -> Index {
    let count = u16_at(d, at);
    if count == 0 {
        return Index { items: Vec::new(), end: at + 2 };
    }
    let osz = u8_at(d, at + 2).clamp(1, 4);
    let base = at + 3 + (count + 1) * osz - 1;
    let mut items = Vec::with_capacity(count);
    for i in 0..count {
        let a = off_at(d, at + 3 + i * osz, osz);
        let b = off_at(d, at + 3 + (i + 1) * osz, osz);
        items.push((base + a, base + b));
    }
    let end = base + off_at(d, at + 3 + count * osz, osz);
    Index { items, end }
}

/// خواندن DICT: نگاشت عملگر به عملوندها
fn read_dict(d: &[u8], a: usize, b: usize) -> Vec<(u16, Vec<f64>)> {
    let mut out = Vec::new();
    let mut ops: Vec<f64> = Vec::new();
    let mut i = a;
    while i < b.min(d.len()) {
        let v = d[i];
        match v {
            0..=21 => {
                let op = if v == 12 {
                    i += 1;
                    1200 + u8_at(d, i) as u16
                } else {
                    v as u16
                };
                out.push((op, std::mem::take(&mut ops)));
                i += 1;
            }
            28 => {
                ops.push((u16_at(d, i + 1) as i16) as f64);
                i += 3;
            }
            29 => {
                ops.push((off_at(d, i + 1, 4) as u32 as i32) as f64);
                i += 5;
            }
            30 => {
                // عدد حقیقی؛ فقط رد می‌شود (برای رسم لازم نیست)
                i += 1;
                while i < b {
                    let x = d[i];
                    i += 1;
                    if x & 0x0f == 0x0f || x >> 4 == 0x0f {
                        break;
                    }
                }
                ops.push(0.0);
            }
            32..=246 => {
                ops.push(v as f64 - 139.0);
                i += 1;
            }
            247..=250 => {
                ops.push(((v as f64 - 247.0) * 256.0) + u8_at(d, i + 1) as f64 + 108.0);
                i += 2;
            }
            251..=254 => {
                ops.push(-((v as f64 - 251.0) * 256.0) - u8_at(d, i + 1) as f64 - 108.0);
                i += 2;
            }
            _ => i += 1,
        }
    }
    out
}

fn dict_get(dict: &[(u16, Vec<f64>)], op: u16) -> Option<&Vec<f64>> {
    dict.iter().find(|(o, _)| *o == op).map(|(_, v)| v)
}

pub struct Cff {
    d: Vec<u8>,
    charstrings: Index,
    gsubrs: Index,
    /// Subrs محلی برای هر FD (فونت غیر CID فقط یکی دارد)
    lsubrs: Vec<Index>,
    fdselect: Option<usize>,
}

impl Cff {
    pub fn parse(table: &[u8]) -> Option<Cff> {
        let d = table.to_vec();
        let hdr = u8_at(&d, 2);
        let names = read_index(&d, hdr);
        let tops = read_index(&d, names.end);
        let strings = read_index(&d, tops.end);
        let gsubrs = read_index(&d, strings.end);
        let &(ta, tb) = tops.items.first()?;
        let top = read_dict(&d, ta, tb);
        let cs_off = *dict_get(&top, 17)?.first()? as usize;
        let charstrings = read_index(&d, cs_off);
        let private_subrs = |dict: &[(u16, Vec<f64>)]| -> Index {
            if let Some(p) = dict_get(dict, 18) {
                if p.len() >= 2 {
                    let (size, off) = (p[0] as usize, p[1] as usize);
                    let pd = read_dict(&d, off, off + size);
                    if let Some(s) = dict_get(&pd, 19).and_then(|v| v.first()) {
                        return read_index(&d, off + *s as usize);
                    }
                }
            }
            Index::default()
        };
        let mut lsubrs = Vec::new();
        let mut fdselect = None;
        if let Some(fda) = dict_get(&top, 1236).and_then(|v| v.first()) {
            let fdarray = read_index(&d, *fda as usize);
            for &(a, b) in &fdarray.items {
                let fd = read_dict(&d, a, b);
                lsubrs.push(private_subrs(&fd));
            }
            fdselect = dict_get(&top, 1237).and_then(|v| v.first()).map(|x| *x as usize);
        } else {
            lsubrs.push(private_subrs(&top));
        }
        Some(Cff { d, charstrings, gsubrs, lsubrs, fdselect })
    }

    fn fd_of(&self, g: usize) -> usize {
        let Some(at) = self.fdselect else { return 0 };
        let d = &self.d;
        match u8_at(d, at) {
            0 => u8_at(d, at + 1 + g),
            3 => {
                let n = u16_at(d, at + 1);
                for i in 0..n {
                    let r = at + 3 + i * 3;
                    let first = u16_at(d, r);
                    let next = u16_at(d, r + 3);
                    if g >= first && g < next {
                        return u8_at(d, r + 2);
                    }
                }
                0
            }
            _ => 0,
        }
    }

    /// منحنی‌های گلیف g به صورت چندضلعی (واحد فونت، y رو به بالا)
    pub fn outline(&self, g: u16) -> Vec<Vec<(f32, f32)>> {
        let g = g as usize;
        let Some(&(a, b)) = self.charstrings.items.get(g) else { return Vec::new() };
        let fd = self.fd_of(g).min(self.lsubrs.len().saturating_sub(1));
        let local = self.lsubrs.get(fd).cloned().unwrap_or_default();
        let mut st = State { polys: Vec::new(), cur: Vec::new(), x: 0.0, y: 0.0, stack: Vec::new(), nstems: 0, width_done: false, depth: 0 };
        self.run(a, b, &local, &mut st);
        st.close();
        st.polys
    }

    fn run(&self, a: usize, b: usize, local: &Index, st: &mut State) -> bool {
        st.depth += 1;
        if st.depth > 12 {
            return true;
        }
        let d = &self.d;
        let mut i = a;
        while i < b.min(d.len()) {
            let v = d[i];
            i += 1;
            match v {
                28 => {
                    st.stack.push((u16_at(d, i) as i16) as f32);
                    i += 2;
                }
                32..=246 => st.stack.push(v as f32 - 139.0),
                247..=250 => {
                    st.stack.push((v as f32 - 247.0) * 256.0 + u8_at(d, i) as f32 + 108.0);
                    i += 1;
                }
                251..=254 => {
                    st.stack.push(-(v as f32 - 251.0) * 256.0 - u8_at(d, i) as f32 - 108.0);
                    i += 1;
                }
                255 => {
                    st.stack.push((off_at(d, i, 4) as u32 as i32) as f32 / 65536.0);
                    i += 4;
                }
                1 | 3 | 18 | 23 => {
                    // hstem vstem hstemhm vstemhm
                    st.take_width(st.stack.len() % 2 == 1);
                    st.nstems += st.stack.len() / 2;
                    st.stack.clear();
                }
                19 | 20 => {
                    // hintmask cntrmask (vstem ضمنی)
                    st.take_width(st.stack.len() % 2 == 1);
                    st.nstems += st.stack.len() / 2;
                    st.stack.clear();
                    i += st.nstems.div_ceil(8);
                }
                21 => {
                    st.take_width(st.stack.len() > 2);
                    let n = st.stack.len();
                    let (dx, dy) = (st.arg(n - 2), st.arg(n - 1));
                    st.move_to(dx, dy);
                }
                22 => {
                    st.take_width(st.stack.len() > 1);
                    let dx = st.arg(st.stack.len() - 1);
                    st.move_to(dx, 0.0);
                }
                4 => {
                    st.take_width(st.stack.len() > 1);
                    let dy = st.arg(st.stack.len() - 1);
                    st.move_to(0.0, dy);
                }
                5 => {
                    let s = std::mem::take(&mut st.stack);
                    for c in s.chunks(2) {
                        if c.len() == 2 {
                            st.line(c[0], c[1]);
                        }
                    }
                }
                6 | 7 => {
                    let s = std::mem::take(&mut st.stack);
                    let mut horiz = v == 6;
                    for &x in &s {
                        if horiz {
                            st.line(x, 0.0);
                        } else {
                            st.line(0.0, x);
                        }
                        horiz = !horiz;
                    }
                }
                8 => {
                    let s = std::mem::take(&mut st.stack);
                    for c in s.chunks(6) {
                        if c.len() == 6 {
                            st.curve(c[0], c[1], c[2], c[3], c[4], c[5]);
                        }
                    }
                }
                24 => {
                    // rcurveline
                    let s = std::mem::take(&mut st.stack);
                    let nc = (s.len().saturating_sub(2)) / 6;
                    for k in 0..nc {
                        let c = &s[k * 6..k * 6 + 6];
                        st.curve(c[0], c[1], c[2], c[3], c[4], c[5]);
                    }
                    if s.len() >= 2 {
                        st.line(s[s.len() - 2], s[s.len() - 1]);
                    }
                }
                25 => {
                    // rlinecurve
                    let s = std::mem::take(&mut st.stack);
                    if s.len() >= 6 {
                        let nl = (s.len() - 6) / 2;
                        for k in 0..nl {
                            st.line(s[k * 2], s[k * 2 + 1]);
                        }
                        let c = &s[s.len() - 6..];
                        st.curve(c[0], c[1], c[2], c[3], c[4], c[5]);
                    }
                }
                26 | 27 => {
                    // vvcurveto hhcurveto
                    let mut s = std::mem::take(&mut st.stack);
                    let mut first = 0.0;
                    if s.len() % 4 == 1 {
                        first = s.remove(0);
                    }
                    for (k, c) in s.chunks(4).enumerate() {
                        if c.len() < 4 {
                            break;
                        }
                        let f = if k == 0 { first } else { 0.0 };
                        if v == 26 {
                            st.curve(f, c[0], c[1], c[2], 0.0, c[3]);
                        } else {
                            st.curve(c[0], f, c[1], c[2], c[3], 0.0);
                        }
                    }
                }
                30 | 31 => {
                    // vhcurveto hvcurveto
                    let s = std::mem::take(&mut st.stack);
                    let mut horiz = v == 31;
                    let mut k = 0;
                    while k + 4 <= s.len() {
                        let last = k + 4 == s.len() - 1;
                        let extra = if last { s[k + 4] } else { 0.0 };
                        let c = &s[k..k + 4];
                        if horiz {
                            st.curve(c[0], 0.0, c[1], c[2], extra, c[3]);
                        } else {
                            st.curve(0.0, c[0], c[1], c[2], c[3], extra);
                        }
                        horiz = !horiz;
                        k += if last { 5 } else { 4 };
                    }
                }
                10 | 29 => {
                    let Some(n) = st.stack.pop() else { continue };
                    let subrs = if v == 10 { local } else { &self.gsubrs };
                    let cnt = subrs.items.len();
                    let bias = if cnt < 1240 { 107 } else if cnt < 33900 { 1131 } else { 32768 };
                    let idx = n as i64 + bias;
                    if idx >= 0 && (idx as usize) < cnt {
                        let (sa, sb) = subrs.items[idx as usize];
                        if self.run(sa, sb, local, st) {
                            st.depth -= 1;
                            return true;
                        }
                    }
                }
                11 => {
                    st.depth -= 1;
                    return false;
                }
                14 => {
                    st.depth -= 1;
                    return true;
                }
                12 => {
                    let op = u8_at(d, i);
                    i += 1;
                    let s = std::mem::take(&mut st.stack);
                    match op {
                        35 if s.len() >= 12 => {
                            st.curve(s[0], s[1], s[2], s[3], s[4], s[5]);
                            st.curve(s[6], s[7], s[8], s[9], s[10], s[11]);
                        }
                        34 if s.len() >= 7 => {
                            st.curve(s[0], 0.0, s[1], s[2], s[3], 0.0);
                            st.curve(s[4], 0.0, s[5], -s[2], s[6], 0.0);
                        }
                        36 if s.len() >= 9 => {
                            st.curve(s[0], s[1], s[2], s[3], s[4], 0.0);
                            st.curve(s[5], 0.0, s[6], s[7], s[8], -(s[1] + s[3] + s[7]));
                        }
                        37 if s.len() >= 11 => {
                            let dx = s[0] + s[2] + s[4] + s[6] + s[8];
                            let dy = s[1] + s[3] + s[5] + s[7] + s[9];
                            st.curve(s[0], s[1], s[2], s[3], s[4], s[5]);
                            if dx.abs() > dy.abs() {
                                st.curve(s[6], s[7], s[8], s[9], s[10], -dy);
                            } else {
                                st.curve(s[6], s[7], s[8], s[9], -dx, s[10]);
                            }
                        }
                        _ => {}
                    }
                }
                _ => st.stack.clear(),
            }
        }
        st.depth -= 1;
        false
    }
}

struct State {
    polys: Vec<Vec<(f32, f32)>>,
    cur: Vec<(f32, f32)>,
    x: f32,
    y: f32,
    stack: Vec<f32>,
    nstems: usize,
    width_done: bool,
    depth: u32,
}

impl State {
    fn arg(&self, i: usize) -> f32 {
        self.stack.get(i).copied().unwrap_or(0.0)
    }
    /// اولین عملگر ممکن است عرض گلیف را جلوی پشته داشته باشد
    fn take_width(&mut self, has: bool) {
        if !self.width_done {
            if has && !self.stack.is_empty() {
                self.stack.remove(0);
            }
            self.width_done = true;
        }
    }
    fn close(&mut self) {
        if self.cur.len() > 2 {
            self.polys.push(std::mem::take(&mut self.cur));
        } else {
            self.cur.clear();
        }
    }
    fn move_to(&mut self, dx: f32, dy: f32) {
        self.stack.clear();
        self.close();
        self.x += dx;
        self.y += dy;
        self.cur.push((self.x, self.y));
    }
    fn line(&mut self, dx: f32, dy: f32) {
        if self.cur.is_empty() {
            self.cur.push((self.x, self.y));
        }
        self.x += dx;
        self.y += dy;
        self.cur.push((self.x, self.y));
    }
    #[allow(clippy::too_many_arguments)]
    fn curve(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        if self.cur.is_empty() {
            self.cur.push((self.x, self.y));
        }
        let p0 = (self.x, self.y);
        let p1 = (p0.0 + a, p0.1 + b);
        let p2 = (p1.0 + c, p1.1 + d);
        let p3 = (p2.0 + e, p2.1 + f);
        const N: usize = 8;
        for k in 1..=N {
            let t = k as f32 / N as f32;
            let u = 1.0 - t;
            let x = u * u * u * p0.0 + 3.0 * u * u * t * p1.0 + 3.0 * u * t * t * p2.0 + t * t * t * p3.0;
            let y = u * u * u * p0.1 + 3.0 * u * u * t * p1.1 + 3.0 * u * t * t * p2.1 + t * t * t * p3.1;
            self.cur.push((x, y));
        }
        self.x = p3.0;
        self.y = p3.1;
    }
}
