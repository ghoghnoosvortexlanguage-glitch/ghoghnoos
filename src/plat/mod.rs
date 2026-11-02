// زبان ققنوس — مجوز ققنوس (LICENSE). لایه‌ی پلتفرم (qq.ui اولیه): بوم نرم‌افزاری، پنجره، تصویر و متن.
// این اولیه‌ها در بذر Rust هستند تا مفسر سریع بماند؛ بعد از خودمیزبانی به خود ققنوس منتقل می‌شوند (D-036).

pub mod cff;
pub mod font;
pub mod png;
pub mod text;
pub mod x11;

use std::cell::RefCell;
use std::collections::HashMap;

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
    clip: (i32, i32, i32, i32),
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        Canvas { w, h, px: vec![0xff0a0a14; w * h], clip: (0, 0, w as i32, h as i32) }
    }
    pub fn resize(&mut self, w: usize, h: usize) {
        if w == self.w && h == self.h {
            return;
        }
        self.w = w;
        self.h = h;
        self.px = vec![0xff0a0a14; w * h];
        self.clip = (0, 0, w as i32, h as i32);
    }
    pub fn set_clip(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w as i32);
        let y1 = (y + h).min(self.h as i32);
        self.clip = (x0, y0, x1.max(x0), y1.max(y0));
    }
    pub fn unclip(&mut self) {
        self.clip = (0, 0, self.w as i32, self.h as i32);
    }

    /// ترکیب رنگ c (0xAARRGGBB) با پوشش cov (۰ تا ۲۵۵)
    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: u32, cov: u32) {
        let (x0, y0, x1, y1) = self.clip;
        if x < x0 || y < y0 || x >= x1 || y >= y1 {
            return;
        }
        let a = ((c >> 24) * cov + 127) / 255;
        if a == 0 {
            return;
        }
        let i = y as usize * self.w + x as usize;
        if a >= 255 {
            self.px[i] = c | 0xff00_0000;
            return;
        }
        let d = self.px[i];
        let da = d >> 24;
        if da == 255 {
            let mix = |s: u32, d: u32| (s * a + d * (255 - a) + 127) / 255;
            let r = mix((c >> 16) & 255, (d >> 16) & 255);
            let g = mix((c >> 8) & 255, (d >> 8) & 255);
            let b = mix(c & 255, d & 255);
            self.px[i] = 0xff00_0000 | r << 16 | g << 8 | b;
            return;
        }
        // مقصد شفاف (بوم آیکون): ترکیب «روی» با آلفای خروجی
        let oa = a + da * (255 - a) / 255;
        if oa == 0 {
            return;
        }
        let mix = |s: u32, d: u32| (s * a + d * da * (255 - a) / 255) / oa;
        let r = mix((c >> 16) & 255, (d >> 16) & 255);
        let g = mix((c >> 8) & 255, (d >> 8) & 255);
        let b = mix(c & 255, d & 255);
        self.px[i] = oa << 24 | r << 16 | g << 8 | b;
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (cx0, cy0, cx1, cy1) = self.clip;
        let x0 = x.max(cx0);
        let y0 = y.max(cy0);
        let x1 = (x + w).min(cx1);
        let y1 = (y + h).min(cy1);
        for yy in y0..y1 {
            for xx in x0..x1 {
                self.blend(xx, yy, c, 255);
            }
        }
    }

    /// فاصله‌ی علامت‌دار از مستطیل گرد (برای لبه‌ی نرم)
    fn rr_dist(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
        let cx = x + w / 2.0;
        let cy = y + h / 2.0;
        let qx = (px - cx).abs() - (w / 2.0 - r);
        let qy = (py - cy).abs() - (h / 2.0 - r);
        let ox = qx.max(0.0);
        let oy = qy.max(0.0);
        (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
    }

    pub fn fill_rrect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        let r = r.min(w / 2).min(h / 2).max(0) as f32;
        let (fx, fy, fw, fh) = (x as f32, y as f32, w as f32, h as f32);
        for yy in y..y + h {
            for xx in x..x + w {
                let d = Self::rr_dist(xx as f32 + 0.5, yy as f32 + 0.5, fx, fy, fw, fh, r);
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(xx, yy, c, (cov * 255.0) as u32);
                }
            }
        }
    }

    pub fn stroke_rrect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, t: i32, c: u32) {
        let r = r.min(w / 2).min(h / 2).max(0) as f32;
        let t = t.max(1) as f32;
        let (fx, fy, fw, fh) = (x as f32, y as f32, w as f32, h as f32);
        for yy in y..y + h {
            for xx in x..x + w {
                let d = Self::rr_dist(xx as f32 + 0.5, yy as f32 + 0.5, fx, fy, fw, fh, r);
                // درون نوار به ضخامت t از لبه
                let cov = ((0.5 - d).clamp(0.0, 1.0)) * ((d + t + 0.5).clamp(0.0, 1.0));
                if cov > 0.0 {
                    self.blend(xx, yy, c, (cov * 255.0) as u32);
                }
            }
        }
    }

    /// درخشش نرم بیرون یک مستطیل گرد (سایه یا نور نئونی)
    pub fn glow(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, spread: i32, c: u32) {
        let r = r.min(w / 2).min(h / 2).max(0) as f32;
        let s = spread.max(1) as f32;
        let (fx, fy, fw, fh) = (x as f32, y as f32, w as f32, h as f32);
        for yy in y - spread..y + h + spread {
            for xx in x - spread..x + w + spread {
                let d = Self::rr_dist(xx as f32 + 0.5, yy as f32 + 0.5, fx, fy, fw, fh, r);
                if d <= 0.0 || d >= s {
                    continue;
                }
                let k = 1.0 - d / s;
                self.blend(xx, yy, c, (k * k * 255.0) as u32);
            }
        }
    }

    pub fn gradient(&mut self, x: i32, y: i32, w: i32, h: i32, c1: u32, c2: u32, vertical: bool) {
        let lerp = |a: u32, b: u32, t: f32, sh: u32| {
            let a = ((a >> sh) & 255) as f32;
            let b = ((b >> sh) & 255) as f32;
            ((a + (b - a) * t) as u32) << sh
        };
        let n = if vertical { h } else { w }.max(1);
        for k in 0..n {
            let t = k as f32 / (n - 1).max(1) as f32;
            let c = lerp(c1, c2, t, 24) | lerp(c1, c2, t, 16) | lerp(c1, c2, t, 8) | lerp(c1, c2, t, 0);
            if vertical {
                self.fill_rect(x, y + k, w, 1, c);
            } else {
                self.fill_rect(x + k, y, 1, h, c);
            }
        }
    }

    pub fn fill_poly(&mut self, polys: &[Vec<(f32, f32)>], c: u32) {
        let bm = font::raster_polys(polys);
        for yy in 0..bm.h {
            for xx in 0..bm.w {
                let a = bm.a[yy * bm.w + xx] as u32;
                if a > 0 {
                    self.blend(bm.left + xx as i32, bm.top + yy as i32, c, a);
                }
            }
        }
    }

    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        let rf = r as f32;
        for yy in cy - r - 1..=cy + r + 1 {
            for xx in cx - r - 1..=cx + r + 1 {
                let dx = xx as f32 + 0.5 - cx as f32;
                let dy = yy as f32 + 0.5 - cy as f32;
                let d = (dx * dx + dy * dy).sqrt() - rf;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(xx, yy, c, (cov * 255.0) as u32);
                }
            }
        }
    }

    pub fn line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, t: i32, c: u32) {
        let (ax, ay, bx, by) = (x1 as f32, y1 as f32, x2 as f32, y2 as f32);
        let ht = t.max(1) as f32 / 2.0;
        let (minx, maxx) = (x1.min(x2) - t - 1, x1.max(x2) + t + 1);
        let (miny, maxy) = (y1.min(y2) - t - 1, y1.max(y2) + t + 1);
        let (dx, dy) = (bx - ax, by - ay);
        let l2 = (dx * dx + dy * dy).max(1e-6);
        for yy in miny..=maxy {
            for xx in minx..=maxx {
                let px = xx as f32 + 0.5;
                let py = yy as f32 + 0.5;
                let k = (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0);
                let qx = ax + dx * k - px;
                let qy = ay + dy * k - py;
                let d = (qx * qx + qy * qy).sqrt() - ht;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(xx, yy, c, (cov * 255.0) as u32);
                }
            }
        }
    }

    /// رسم تصویر با مقیاس (نمونه‌برداری میانگین جعبه‌ای برای کوچک‌کردن)
    pub fn image(&mut self, img: &png::Image, x: i32, y: i32, w: i32, h: i32, alpha: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let sx = img.w as f32 / w as f32;
        let sy = img.h as f32 / h as f32;
        for yy in 0..h {
            let ty = y + yy;
            if ty < self.clip.1 || ty >= self.clip.3 {
                continue;
            }
            let y0 = (yy as f32 * sy) as usize;
            let y1 = (((yy + 1) as f32 * sy) as usize).max(y0 + 1).min(img.h);
            for xx in 0..w {
                let tx = x + xx;
                if tx < self.clip.0 || tx >= self.clip.2 {
                    continue;
                }
                let x0 = (xx as f32 * sx) as usize;
                let x1 = (((xx + 1) as f32 * sx) as usize).max(x0 + 1).min(img.w);
                let (mut a, mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32, 0u32);
                let step = ((x1 - x0) * (y1 - y0) / 16).max(1);
                let mut k = 0;
                for py in y0..y1 {
                    for px in x0..x1 {
                        k += 1;
                        if k % step != 0 {
                            continue;
                        }
                        let p = img.px[py * img.w + px];
                        let pa = p >> 24;
                        a += pa;
                        r += ((p >> 16) & 255) * pa;
                        g += ((p >> 8) & 255) * pa;
                        b += (p & 255) * pa;
                        n += 1;
                    }
                }
                if n == 0 || a == 0 {
                    continue;
                }
                let c = (a / n) << 24 | (r / a) << 16 | (g / a) << 8 | (b / a);
                self.blend(tx, ty, c, alpha);
            }
        }
    }
}

/// کوچک کردن تصویر به اندازه‌ی ثابت با میانگین جعبه‌ای پیش‌ضرب‌شده (برای آیکون پنجره)
pub fn scale_image(img: &png::Image, w: usize, h: usize) -> Vec<u32> {
    let mut out = vec![0u32; w * h];
    for ty in 0..h {
        let y0 = ty * img.h / h;
        let y1 = ((ty + 1) * img.h / h).max(y0 + 1).min(img.h);
        for tx in 0..w {
            let x0 = tx * img.w / w;
            let x1 = ((tx + 1) * img.w / w).max(x0 + 1).min(img.w);
            let (mut a, mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for py in y0..y1 {
                for px in x0..x1 {
                    let p = img.px[py * img.w + px] as u64;
                    let pa = p >> 24;
                    a += pa;
                    r += ((p >> 16) & 255) * pa;
                    g += ((p >> 8) & 255) * pa;
                    b += (p & 255) * pa;
                    n += 1;
                }
            }
            if a == 0 {
                continue;
            }
            out[ty * w + tx] = ((a / n) << 24 | (r / a) << 16 | (g / a) << 8 | (b / a)) as u32;
        }
    }
    out
}

// ---------- وضعیت سراسری لایه‌ی پلتفرم ----------

pub struct Plat {
    pub canvas: Canvas,
    pub x: Option<x11::X11>,
    pub images: Vec<png::Image>,
    pub fonts: Vec<font::Font>,
    /// فهرست فونت‌ها برای هر سبک: ۰ معمولی، ۱ ضخیم، ۲ هم‌عرض
    pub styles: Vec<Vec<usize>>,
    glyph_cache: HashMap<(usize, u16, u32), font::Bitmap>,
    layers: HashMap<usize, (usize, usize, Vec<u32>)>,
    pub scripted: Option<std::collections::VecDeque<String>>,
}

thread_local! {
    pub static PLAT: RefCell<Option<Plat>> = const { RefCell::new(None) };
}

const FONT_DIRS: [&str; 4] = ["/usr/share/fonts/truetype", "/usr/share/fonts/TTF", "/usr/share/fonts", "/usr/local/share/fonts"];

fn find_font(names: &[&str]) -> Option<String> {
    let mut dirs: Vec<String> = Vec::new();
    if let Ok(d) = std::env::var("QQ_FONT_DIR") {
        dirs.push(d);
    }
    dirs.extend(FONT_DIRS.iter().map(|s| s.to_string()));
    for name in names {
        for d in &dirs {
            if let Some(p) = search(std::path::Path::new(d), name, 0) {
                return Some(p);
            }
        }
    }
    None
}

fn search(dir: &std::path::Path, name: &str, depth: u32) -> Option<String> {
    if depth > 3 {
        return None;
    }
    let rd = std::fs::read_dir(dir).ok()?;
    let mut subs = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            subs.push(p);
        } else if p.file_name().map(|f| f == name).unwrap_or(false) {
            return Some(p.to_string_lossy().to_string());
        }
    }
    subs.into_iter().find_map(|s| search(&s, name, depth + 1))
}

impl Plat {
    pub fn new(w: usize, h: usize) -> Plat {
        let mut p = Plat {
            canvas: Canvas::new(w, h),
            x: None,
            images: Vec::new(),
            fonts: Vec::new(),
            styles: vec![Vec::new(), Vec::new(), Vec::new()],
            glyph_cache: HashMap::new(),
            layers: HashMap::new(),
            scripted: None,
        };
        let mut load = |names: &[&str]| -> Option<usize> {
            let path = find_font(names)?;
            let f = font::Font::load(&path).ok()?;
            p.fonts.push(f);
            Some(p.fonts.len() - 1)
        };
        let fa = load(&["Vazirmatn-Regular.ttf", "NotoSansArabic-Regular.ttf", "NotoNaskhArabic-Regular.ttf"]);
        let fa_b = load(&["Vazirmatn-Bold.ttf", "NotoSansArabic-Bold.ttf", "NotoNaskhArabic-Bold.ttf"]);
        let la = load(&["DejaVuSans.ttf", "NotoSans-Regular.ttf", "LiberationSans-Regular.ttf"]);
        let la_b = load(&["DejaVuSans-Bold.ttf", "NotoSans-Bold.ttf", "LiberationSans-Bold.ttf"]);
        let mono = load(&["DejaVuSansMono.ttf", "NotoSansMono-Regular.ttf", "LiberationMono-Regular.ttf"]);
        // خط‌های دیگر برای ۳۰ زبان رابط: عبری، هندی، تایلندی، چینی/ژاپنی/کره‌ای
        let he = load(&["NotoSansHebrew-Regular.ttf"]);
        let hi = load(&["NotoSansDevanagari-Regular.ttf"]);
        let hi_b = load(&["NotoSansDevanagari-Bold.ttf"]);
        let th = load(&["NotoSansThai-Regular.ttf"]);
        let th_b = load(&["NotoSansThai-Bold.ttf"]);
        let cjk = load(&["DroidSansFallbackFull.ttf", "DroidSansFallback.ttf"]);
        // کره‌ای (هانگول) فقط در NotoSansCJK است (CFF درون TTC)
        let cjk2 = load(&["NotoSansCJK-Regular.ttc", "NotoSansCJKkr-Regular.otf", "NotoSansKR-Regular.otf"]);
        for i in [fa, fa_b].into_iter().flatten() {
            p.fonts[i].arabic_pref = true;
        }
        let pick = |v: &[Option<usize>]| v.iter().flatten().copied().collect::<Vec<usize>>();
        // لاتین اول برای متن چپ‌به‌راست یکدست، فارسی برای بقیه
        p.styles = vec![
            pick(&[la, fa, he, hi, th, cjk, cjk2]),
            pick(&[la_b, fa_b, la, fa, he, hi_b, th_b, hi, th, cjk, cjk2]),
            pick(&[mono, fa, la, he, hi, th, cjk, cjk2]),
        ];
        p
    }

    fn style_fonts(&self, style: i64) -> Vec<&font::Font> {
        let s = (style.clamp(0, 2)) as usize;
        self.styles[s].iter().map(|&i| &self.fonts[i]).collect()
    }

    fn font_index(&self, style: i64, local: usize) -> usize {
        self.styles[(style.clamp(0, 2)) as usize][local]
    }

    pub fn layout(&self, s: &str, size: i64, style: i64) -> Option<text::Layout> {
        let fs = self.style_fonts(style);
        if fs.is_empty() {
            return None;
        }
        // متن فارسی با فونت فارسی شکل بگیرد: اگر خط راست‌به‌چپ است، فونت فارسی اول
        let chars: Vec<char> = s.chars().collect();
        let mut order: Vec<&font::Font> = fs.clone();
        if text::base_rtl(&chars) || chars.iter().any(|c| ('\u{0600}'..='\u{06FF}').contains(c)) {
            order.sort_by_key(|f| if f.glyph('ب') != 0 { 0 } else { 1 });
            // هم‌عرض: لاتین همچنان از فونت هم‌عرض
            if style == 2 {
                order = fs.clone();
            }
        }
        let mut l = text::layout(&order, s, size as f32);
        // تبدیل اندیس فونت محلی به اندیس سراسری
        for g in &mut l.glyphs {
            let fptr = order[g.font] as *const font::Font;
            let local = fs.iter().position(|f| std::ptr::eq(*f, fptr)).unwrap_or(0);
            g.font = self.font_index(style, local);
        }
        Some(l)
    }

    pub fn ascent(&self, size: i64, style: i64) -> f32 {
        let fs = self.style_fonts(style);
        match fs.first() {
            Some(f) => f.ascent / f.upem * size as f32,
            None => size as f32 * 0.8,
        }
    }

    /// رسم متن؛ y بالای خط است. فقط نویسه‌های منطقی در بازه‌ی [from, to) کشیده می‌شوند.
    pub fn draw_text(&mut self, s: &str, x: i64, y: i64, size: i64, color: u32, style: i64, from: usize, to: usize) -> i64 {
        let Some(l) = self.layout(s, size, style) else { return 0 };
        let base = y as f32 + self.ascent(size, style) + (size as f32 * 0.15);
        for g in &l.glyphs {
            if g.ci < from || g.ci >= to || !g.ink {
                continue;
            }
            let key = (g.font, g.gid, size as u32);
            if !self.glyph_cache.contains_key(&key) {
                let bm = self.fonts[g.font].raster(g.gid, size as f32);
                self.glyph_cache.insert(key, bm);
            }
            let bm = &self.glyph_cache[&key];
            let ox = (x as f32 + g.x).round() as i32 + bm.left;
            let oy = base.round() as i32 + bm.top;
            let (w, h) = (bm.w, bm.h);
            for yy in 0..h {
                for xx in 0..w {
                    let a = bm.a[yy * w + xx] as u32;
                    if a > 0 {
                        self.canvas.blend(ox + xx as i32, oy + yy as i32, color, a);
                    }
                }
            }
        }
        l.width.round() as i64
    }

    pub fn save_layer(&mut self, id: usize) {
        self.layers.insert(id, (self.canvas.w, self.canvas.h, self.canvas.px.clone()));
    }

    /// بازیابی لایه؛ اگر اندازه‌ی بوم عوض شده باشد نادرست برمی‌گرداند
    pub fn restore_layer(&mut self, id: usize) -> bool {
        match self.layers.get(&id) {
            Some((w, h, px)) if *w == self.canvas.w && *h == self.canvas.h => {
                self.canvas.px.copy_from_slice(px);
                true
            }
            _ => false,
        }
    }

    pub fn present(&mut self) -> Result<(), String> {
        if let Some(x) = self.x.as_mut() {
            x.put_image(self.canvas.w, self.canvas.h, &self.canvas.px)?;
        }
        Ok(())
    }
}

pub fn with<R>(f: impl FnOnce(&mut Plat) -> R) -> Result<R, String> {
    PLAT.with(|p| {
        let mut b = p.borrow_mut();
        match b.as_mut() {
            Some(pl) => Ok(f(pl)),
            None => Err("هنوز پنجره یا بومی باز نشده است (اول win_open یا canvas_open)".to_string()),
        }
    })
}

pub fn open(title: &str, w: i64, h: i64, window: bool, icon_path: Option<&str>) -> Result<bool, String> {
    let (w, h) = (w.clamp(16, 8192) as usize, h.clamp(16, 8192) as usize);
    let mut p = Plat::new(w, h);
    if let Ok(ev) = std::env::var("QQ_EVENTS") {
        p.scripted = Some(ev.split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect());
    }
    let mut ok = true;
    if window && p.scripted.is_none() {
        match x11::X11::connect() {
            Ok(mut x) => {
                let mut icon = Vec::new();
                if let Some(ip) = icon_path {
                    if let Ok(d) = std::fs::read(ip) {
                        if let Ok(img) = png::decode(&d) {
                            for s in [128usize, 64, 32] {
                                // نسبت ابعاد حفظ می‌شود؛ مربع با حاشیه‌ی شفاف
                                let hh = (s * img.h / img.w).max(1);
                                let small = scale_image(&img, s, hh);
                                let mut sq = vec![0u32; s * s];
                                let off = (s - hh) / 2;
                                for yy in 0..hh {
                                    sq[(yy + off) * s..(yy + off + 1) * s].copy_from_slice(&small[yy * s..(yy + 1) * s]);
                                }
                                icon.push(s as u32);
                                icon.push(s as u32);
                                icon.extend_from_slice(&sq);
                            }
                        }
                    }
                }
                x.create_window(title, w as u16, h as u16, &icon)?;
                p.x = Some(x);
            }
            Err(e) => {
                eprintln!("{}", crate::i18n::tr(&format!("هشدار: پنجره باز نشد ({}); بوم بدون پنجره ادامه می‌دهد", crate::i18n::tr(&e))));
                ok = false;
            }
        }
    }
    PLAT.with(|c| *c.borrow_mut() = Some(p));
    Ok(ok)
}

pub fn next_event(timeout: i64) -> Result<String, String> {
    PLAT.with(|c| {
        let mut b = c.borrow_mut();
        let Some(p) = b.as_mut() else { return Err("پنجره باز نیست".to_string()) };
        if let Some(q) = p.scripted.as_mut() {
            return Ok(q.pop_front().unwrap_or_else(|| "close".to_string()));
        }
        let Some(x) = p.x.as_mut() else { return Ok("close".to_string()) };
        let e = x.next_event(timeout)?;
        if let Some(rest) = e.strip_prefix("resize:") {
            let mut it = rest.split(':');
            let w: usize = it.next().and_then(|v| v.parse().ok()).unwrap_or(p.canvas.w);
            let h: usize = it.next().and_then(|v| v.parse().ok()).unwrap_or(p.canvas.h);
            if w == p.canvas.w && h == p.canvas.h {
                return Ok("expose".to_string());
            }
            p.canvas.resize(w, h);
        }
        Ok(e)
    })
}
