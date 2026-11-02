// زبان ققنوس — مجوز ققنوس (LICENSE). چیدمان متن: شکل اتصال حروف فارسی/عربی، دوجهته‌سازی ساده، فونت جایگزین.

use super::font::Font;

#[derive(Clone, Copy, PartialEq)]
enum Join {
    U, // بدون اتصال
    R, // فقط به قبلی وصل می‌شود
    D, // دوطرفه
    C, // اتصال‌دهنده (کشیده)
    T, // شفاف (اعراب)
}

fn joining(c: char) -> Join {
    let u = c as u32;
    match u {
        0x200C => Join::U,
        0x200D | 0x0640 => Join::C,
        0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC | 0x06DF..=0x06E4 | 0x06E7 | 0x06E8
        | 0x06EA..=0x06ED => Join::T,
        0x0622..=0x0625 | 0x0627 | 0x0629 | 0x062F..=0x0632 | 0x0648 | 0x0671..=0x0673 | 0x0675..=0x0677
        | 0x0688..=0x0699 | 0x06C0 | 0x06C3..=0x06CB | 0x06CD | 0x06CF | 0x06D2 | 0x06D3 | 0x06D5 => Join::R,
        0x0620 | 0x0626 | 0x0628 | 0x062A..=0x062E | 0x0633..=0x063F | 0x0641..=0x0647 | 0x0649 | 0x064A
        | 0x066E | 0x066F | 0x0678..=0x0687 | 0x069A..=0x06BF | 0x06C1 | 0x06C2 | 0x06CC | 0x06CE | 0x06D0
        | 0x06D1 | 0x06FA..=0x06FC | 0x06FF => Join::D,
        _ => Join::U,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Dir {
    L,
    R,
    N, // عدد اروپایی/عربی
    W, // خنثی
}

fn dir_of(c: char) -> Dir {
    let u = c as u32;
    if c.is_ascii_digit() || (0x0660..=0x0669).contains(&u) || (0x06F0..=0x06F9).contains(&u) {
        return Dir::N;
    }
    // جداکننده‌ی اعشار و هزارگان عربی/فارسی (٫ ٬) خنثی‌اند تا درون عدد بمانند
    if u == 0x066B || u == 0x066C {
        return Dir::W;
    }
    if (0x0590..=0x08FF).contains(&u) || (0xFB1D..=0xFDFF).contains(&u) || (0xFE70..=0xFEFF).contains(&u) {
        if joining(c) == Join::T {
            return Dir::W;
        }
        return Dir::R;
    }
    if c.is_alphabetic() {
        return Dir::L;
    }
    Dir::W
}

/// جهت پایه‌ی خط: اولین نویسه‌ی قوی
pub fn base_rtl(s: &[char]) -> bool {
    for &c in s {
        match dir_of(c) {
            Dir::R => return true,
            Dir::L => return false,
            _ => {}
        }
    }
    false
}

fn mirror(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        _ => c,
    }
}

/// یک گلیف چیده‌شده
#[derive(Clone)]
pub struct PGlyph {
    pub font: usize,
    pub gid: u16,
    pub x: f32,
    pub adv: f32,
    /// اندیس نویسه‌ی منطقی (اولین نویسه‌ی خوشه)
    pub ci: usize,
    /// تعداد نویسه‌های منطقی این گلیف (برای لیگاتور)
    pub nc: usize,
    pub rtl: bool,
    /// نویسه‌ی قالب‌بندی نامرئی (نیم‌فاصله، ZWJ، نشانه‌های جهت): عرض صفر و رسم نمی‌شود
    pub ink: bool,
}

pub struct Layout {
    pub glyphs: Vec<PGlyph>,
    pub width: f32,
    pub rtl_base: bool,
    pub nchars: usize,
}

/// چیدمان متن: fonts[0] اصلی و بقیه جایگزین
pub fn layout(fonts: &[&Font], s: &str, px: f32) -> Layout {
    let chars: Vec<char> = s.chars().map(|c| if c == '\t' { ' ' } else { c }).collect();
    let n = chars.len();
    let rtl_base = base_rtl(&chars);
    // ۱. شکل اتصال
    let jt: Vec<Join> = chars.iter().map(|&c| joining(c)).collect();
    let mut form = vec![*b"isol"; n];
    for i in 0..n {
        if jt[i] != Join::D && jt[i] != Join::R {
            continue;
        }
        let mut p = i;
        let mut prev_joins = false;
        while p > 0 {
            p -= 1;
            if jt[p] == Join::T {
                continue;
            }
            prev_joins = matches!(jt[p], Join::D | Join::C);
            break;
        }
        let mut q = i + 1;
        let mut next_joins = false;
        while q < n {
            if jt[q] == Join::T {
                q += 1;
                continue;
            }
            next_joins = matches!(jt[q], Join::D | Join::R | Join::C);
            break;
        }
        let next_joins = next_joins && jt[i] == Join::D;
        form[i] = match (prev_joins, next_joins) {
            (true, true) => *b"medi",
            (true, false) => *b"fina",
            (false, true) => *b"init",
            _ => *b"isol",
        };
    }
    // ۲. انتخاب فونت و گلیف (منطقی)
    let mut items: Vec<PGlyph> = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        let c = chars[i];
        let d = dir_of(c);
        let cc = if rtl_base && d != Dir::L && d != Dir::N { mirror(c) } else { c };
        let mut fi = 0;
        let mut gid = 0;
        // حروف فارسی/عربی از فونتی که شکل‌های اتصال دارد؛ بقیه به ترتیب فهرست
        let arabic = matches!(c as u32, 0x0600..=0x06FF | 0xFB50..=0xFEFF | 0x200C | 0x200D);
        if arabic {
            for (k, f) in fonts.iter().enumerate() {
                let g = f.glyph(cc);
                if g != 0 && f.arabic_pref {
                    fi = k;
                    gid = g;
                    break;
                }
            }
        }
        if gid == 0 {
            for (k, f) in fonts.iter().enumerate() {
                let g = f.glyph(cc);
                if g != 0 {
                    fi = k;
                    gid = g;
                    break;
                }
            }
        }
        let f = fonts[fi];
        if let Some(m) = f.forms.get(&form[i]) {
            if let Some(&g2) = m.get(&gid) {
                gid = g2;
            }
        }
        let mut nc = 1;
        // لیگاتور (مثل لا)
        if let Some(cands) = f.ligs.get(&gid) {
            for (comps, res) in cands {
                if comps.is_empty() || i + comps.len() >= n + 1 {
                    continue;
                }
                let mut ok = true;
                for (k, &cg) in comps.iter().enumerate() {
                    let Some(&ch) = chars.get(i + 1 + k) else {
                        ok = false;
                        break;
                    };
                    let mut g = f.glyph(ch);
                    if let Some(m) = f.forms.get(&form[i + 1 + k]) {
                        if let Some(&g2) = m.get(&g) {
                            g = g2;
                        }
                    }
                    if g != cg {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    gid = *res;
                    nc = 1 + comps.len();
                    break;
                }
            }
        }
        let scale = px / f.upem;
        let invisible = matches!(c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x2069 | 0xFEFF);
        let adv = if joining(c) == Join::T || invisible { 0.0 } else { f.advance(gid) * scale };
        items.push(PGlyph { font: fi, gid, x: 0.0, adv, ci: i, nc, rtl: false, ink: !invisible });
        i += nc;
    }
    // ۲ب. واکه‌های پیش‌پایه‌ی هندی/بنگالی/تامیل پیش از خوشه‌ی همخوان دیده می‌شوند
    let is_prebase = |c: char| matches!(c as u32, 0x093F | 0x09BF | 0x09C7 | 0x09C8 | 0x0BC6 | 0x0BC7 | 0x0BC8 | 0x0D46..=0x0D48);
    let is_virama = |c: char| matches!(c as u32, 0x094D | 0x09CD | 0x0BCD | 0x0D4D);
    let mut k = 1;
    while k < items.len() {
        if is_prebase(chars[items[k].ci]) {
            let mut dst = k - 1;
            // عقب‌تر رفتن روی همخوان‌های پیوسته با نشانه‌ی حذف واکه (هلنت)
            while dst >= 2 && is_virama(chars[items[dst - 1].ci + items[dst - 1].nc - 1]) {
                dst -= 2;
            }
            while dst >= 1 && items[dst - 1].nc >= 2 && is_virama(chars[items[dst - 1].ci + items[dst - 1].nc - 1]) {
                dst -= 1;
            }
            let g = items.remove(k);
            items.insert(dst, g);
        }
        k += 1;
    }
    // ۳. سطح‌های دوجهته (ساده‌شده): R=1، L و عدد در خط راست‌به‌چپ=2، در خط چپ‌به‌راست L=0
    let base = if rtl_base { 1u8 } else { 0u8 };
    let mut lv: Vec<Option<u8>> = items
        .iter()
        .map(|g| match dir_of(chars[g.ci]) {
            Dir::R => Some(1),
            Dir::L => Some(if rtl_base { 2 } else { 0 }),
            Dir::N => Some(if rtl_base { 2 } else { 0 }),
            Dir::W => None,
        })
        .collect();
    // عدد بعد از حرف راست‌به‌چپ در خط چپ‌به‌راست
    if !rtl_base {
        let mut last_r = false;
        for (k, g) in items.iter().enumerate() {
            match dir_of(chars[g.ci]) {
                Dir::R => last_r = true,
                Dir::L => last_r = false,
                Dir::N if last_r => lv[k] = Some(2),
                _ => {}
            }
        }
    }
    // خنثی‌ها: اگر دو طرف هم‌جهت باشند همان، وگرنه جهت پایه
    let m = items.len();
    let mut k = 0;
    while k < m {
        if lv[k].is_some() {
            k += 1;
            continue;
        }
        let s0 = k;
        while k < m && lv[k].is_none() {
            k += 1;
        }
        let before = if s0 == 0 { base } else { lv[s0 - 1].unwrap() };
        let after = if k == m { base } else { lv[k].unwrap() };
        let odd = |l: u8| l % 2 == 1;
        let v = if odd(before) == odd(after) { if odd(before) { 1 } else if rtl_base { 2 } else { 0 } } else { base };
        for x in lv.iter_mut().take(k).skip(s0) {
            *x = Some(v);
        }
    }
    // جفت پرانتزها (قاعده‌ی N0 دوجهته): پرانتزی که متن هم‌جهت خط را در بر دارد جهت خط را می‌گیرد؛ اگر فقط جهت مخالف
    // در آن است و پیش از پرانتز هم همان جهت مخالف آمده، جهت مخالف (پس «f(b)» در خط فارسی یکپارچه می‌ماند). عدد اینجا R است.
    let strong_r = |c: char| -> Option<bool> {
        match dir_of(c) {
            Dir::R | Dir::N => Some(true),
            Dir::L => Some(false),
            Dir::W => None,
        }
    };
    let mut stack: Vec<(usize, char)> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for k in 0..m {
        let c = chars[items[k].ci];
        let open = match c {
            ')' => '(',
            ']' => '[',
            '}' => '{',
            '(' | '[' | '{' => {
                stack.push((k, c));
                continue;
            }
            _ => continue,
        };
        if let Some(p) = stack.iter().rposition(|x| x.1 == open) {
            pairs.push((stack[p].0, k));
            stack.truncate(p);
        }
    }
    pairs.sort();
    for (o, c) in pairs {
        let mut has_e = false;
        let mut has_o = false;
        for it in &items[o + 1..c] {
            match strong_r(chars[it.ci]) {
                Some(r) if r == rtl_base => has_e = true,
                Some(_) => has_o = true,
                None => {}
            }
        }
        let r = if has_e {
            rtl_base
        } else if has_o {
            let mut ctx = rtl_base;
            for it in items[..o].iter().rev() {
                if let Some(r) = strong_r(chars[it.ci]) {
                    ctx = r;
                    break;
                }
            }
            ctx
        } else {
            continue;
        };
        let v = if r { 1 } else if rtl_base { 2 } else { 0 };
        lv[o] = Some(v);
        lv[c] = Some(v);
    }
    let levels: Vec<u8> = lv.iter().map(|x| x.unwrap_or(base)).collect();
    for (g, &l) in items.iter_mut().zip(levels.iter()) {
        g.rtl = l % 2 == 1;
    }
    // آینه‌ای شدن به سطح نهایی بستگی دارد (نه فقط جهت خط): پرانتز درون متن چپ‌به‌راست آینه نمی‌شود
    for k in 0..m {
        let c = chars[items[k].ci];
        let mc = mirror(c);
        if mc == c || items[k].nc != 1 {
            continue;
        }
        let applied = rtl_base && dir_of(c) != Dir::L && dir_of(c) != Dir::N;
        let want = levels[k] % 2 == 1;
        if applied == want {
            continue;
        }
        let ch = if want { mc } else { c };
        for (fi, f) in fonts.iter().enumerate() {
            let mut g = f.glyph(ch);
            if g != 0 {
                if let Some(mp) = f.forms.get(&form[items[k].ci]) {
                    if let Some(&g2) = mp.get(&g) {
                        g = g2;
                    }
                }
                items[k].font = fi;
                items[k].gid = g;
                items[k].adv = f.advance(g) * (px / f.upem);
                break;
            }
        }
    }
    // ۴. چینش دوباره: از بالاترین سطح تا ۱ بازه‌ها برعکس می‌شوند
    let mut order: Vec<usize> = (0..m).collect();
    let maxl = levels.iter().copied().max().unwrap_or(0);
    let mut l = maxl;
    while l >= 1 {
        let mut k = 0;
        while k < m {
            if levels[order[k]] >= l {
                let s0 = k;
                while k < m && levels[order[k]] >= l {
                    k += 1;
                }
                order[s0..k].reverse();
            } else {
                k += 1;
            }
        }
        l -= 1;
    }
    let mut x = 0.0;
    let mut glyphs = Vec::with_capacity(m);
    for &oi in &order {
        let mut g = items[oi].clone();
        g.x = x;
        x += g.adv;
        glyphs.push(g);
    }
    // اعراب روی حرف قبلی منطقی قرار می‌گیرند: عرض صفر و جای حرف پایه
    for k in 0..glyphs.len() {
        if glyphs[k].adv == 0.0 && joining(chars[glyphs[k].ci]) == Join::T {
            let base_ci = glyphs[k].ci.saturating_sub(1);
            if let Some(b) = glyphs.iter().find(|g| g.ci == base_ci) {
                glyphs[k].x = b.x + b.adv / 2.0;
            }
        }
    }
    Layout { glyphs, width: x, rtl_base, nchars: n }
}

impl Layout {
    /// x مکان‌نما پیش از نویسه‌ی منطقی idx
    pub fn caret_x(&self, idx: usize) -> f32 {
        if idx >= self.nchars {
            return if self.rtl_base { 0.0 } else { self.width };
        }
        for g in &self.glyphs {
            if idx >= g.ci && idx < g.ci + g.nc {
                let frac = (idx - g.ci) as f32 / g.nc as f32;
                return if g.rtl { g.x + g.adv * (1.0 - frac) } else { g.x + g.adv * frac };
            }
        }
        0.0
    }

    /// نزدیک‌ترین اندیس منطقی به x
    pub fn hit(&self, x: f32) -> usize {
        let mut best = (f32::MAX, self.nchars);
        for i in 0..=self.nchars {
            let d = (self.caret_x(i) - x).abs();
            if d < best.0 {
                best = (d, i);
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rtl_order() {
        // بدون فونت فارسی روی سیستم آزمون رد می‌شود
        let Ok(f) = Font::load("/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf") else { return };
        let l = layout(&[&f], "اب جد", 20.0);
        let order: Vec<usize> = l.glyphs.iter().map(|g| g.ci).collect();
        assert!(l.rtl_base);
        assert_eq!(order, vec![4, 3, 2, 1, 0]);
    }
}
