// زبان ققنوس — مجوز ققنوس (LICENSE). کلاینت پروتکل X11 مستقیم روی سوکت یونیکس، فقط با std.

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub struct X11 {
    s: UnixStream,
    inbuf: Vec<u8>,
    events: VecDeque<[u8; 32]>,
    id_base: u32,
    id_mask: u32,
    next_id: u32,
    pub root: u32,
    pub depth: u8,
    max_req: usize,
    pub win: u32,
    gc: u32,
    min_kc: u8,
    kpk: usize,
    keymap: Vec<u32>,
    atom_delete: u32,
    atom_protocols: u32,
    pub last_root: (i16, i16),
    pub screen_w: u16,
    pub screen_h: u16,
    clip_text: String,
    clip_owner: bool,
    cursor_font: u32,
    cursors: std::collections::HashMap<u16, u32>,
}

fn pad4(n: usize) -> usize {
    (n + 3) & !3
}

fn read_xauth(display: &str) -> Option<(Vec<u8>, Vec<u8>)> {
    let path = std::env::var("XAUTHORITY")
        .ok()
        .or_else(|| std::env::var("HOME").ok().map(|h| format!("{}/.Xauthority", h)))?;
    let d = std::fs::read(path).ok()?;
    let mut i = 0;
    let mut fallback = None;
    let rd = |i: &mut usize| -> Option<Vec<u8>> {
        if *i + 2 > d.len() {
            return None;
        }
        let n = u16::from_be_bytes([d[*i], d[*i + 1]]) as usize;
        *i += 2;
        if *i + n > d.len() {
            return None;
        }
        let v = d[*i..*i + n].to_vec();
        *i += n;
        Some(v)
    };
    while i + 2 <= d.len() {
        i += 2; // family
        let _addr = rd(&mut i)?;
        let num = rd(&mut i)?;
        let name = rd(&mut i)?;
        let data = rd(&mut i)?;
        if name == b"MIT-MAGIC-COOKIE-1" {
            if num == display.as_bytes() {
                return Some((name, data));
            }
            if fallback.is_none() {
                fallback = Some((name, data));
            }
        }
    }
    fallback
}

impl X11 {
    pub fn connect() -> Result<X11, String> {
        let disp = std::env::var("DISPLAY").map_err(|_| "متغیر DISPLAY تنظیم نشده است".to_string())?;
        let num: String = disp
            .rsplit(':')
            .next()
            .unwrap_or("0")
            .split('.')
            .next()
            .unwrap_or("0")
            .to_string();
        let path = format!("/tmp/.X11-unix/X{}", num);
        let mut s = UnixStream::connect(&path).map_err(|e| format!("اتصال به نمایشگر {} ناموفق: {}", path, e))?;
        let (an, ad) = read_xauth(&num).unwrap_or((Vec::new(), Vec::new()));
        let mut req = vec![b'l', 0, 11, 0, 0, 0];
        req.extend_from_slice(&(an.len() as u16).to_le_bytes());
        req.extend_from_slice(&(ad.len() as u16).to_le_bytes());
        req.extend_from_slice(&[0, 0]);
        req.extend_from_slice(&an);
        req.resize(pad4(req.len()), 0);
        req.extend_from_slice(&ad);
        req.resize(pad4(req.len()), 0);
        s.write_all(&req).map_err(|e| e.to_string())?;
        let mut h = [0u8; 8];
        s.read_exact(&mut h).map_err(|e| e.to_string())?;
        let extra = u16::from_le_bytes([h[6], h[7]]) as usize * 4;
        let mut b = vec![0u8; extra];
        s.read_exact(&mut b).map_err(|e| e.to_string())?;
        if h[0] != 1 {
            let reason = String::from_utf8_lossy(&b[..(h[1] as usize).min(b.len())]).to_string();
            return Err(format!("نمایشگر اتصال را نپذیرفت: {}", reason));
        }
        let u32le = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let u16le = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let id_base = u32le(4);
        let id_mask = u32le(8);
        let vlen = u16le(16) as usize;
        let max_req = u16le(18) as usize * 4;
        let nfmt = b[21] as usize;
        let min_kc = b[26];
        let scr = 32 + pad4(vlen) + nfmt * 8;
        let root = u32le(scr);
        let depth = b[scr + 38];
        let mut x = X11 {
            s,
            inbuf: Vec::new(),
            events: VecDeque::new(),
            id_base,
            id_mask,
            next_id: 1,
            root,
            depth,
            max_req,
            win: 0,
            gc: 0,
            min_kc,
            kpk: 0,
            keymap: Vec::new(),
            atom_delete: 0,
            atom_protocols: 0,
            last_root: (0, 0),
            screen_w: u16le(scr + 20),
            screen_h: u16le(scr + 22),
            clip_text: String::new(),
            clip_owner: false,
            cursor_font: 0,
            cursors: std::collections::HashMap::new(),
        };
        let max_kc = b[27];
        x.load_keymap(min_kc, max_kc)?;
        Ok(x)
    }

    fn new_id(&mut self) -> u32 {
        let id = self.id_base | (self.next_id & self.id_mask);
        self.next_id += 1;
        id
    }

    fn send(&mut self, op: u8, data: u8, body: &[u8]) -> Result<(), String> {
        let total = 4 + pad4(body.len());
        let mut r = Vec::with_capacity(total);
        r.push(op);
        r.push(data);
        r.extend_from_slice(&((total / 4) as u16).to_le_bytes());
        r.extend_from_slice(body);
        r.resize(total, 0);
        self.s.write_all(&r).map_err(|e| format!("ارسال به نمایشگر ناموفق: {}", e))
    }

    /// خواندن یک بسته‌ی کامل (رویداد، پاسخ یا خطا)
    fn read_packet(&mut self, block: bool) -> Result<Option<Vec<u8>>, String> {
        loop {
            if self.inbuf.len() >= 32 {
                let extra = if self.inbuf[0] == 1 {
                    u32::from_le_bytes([self.inbuf[4], self.inbuf[5], self.inbuf[6], self.inbuf[7]]) as usize * 4
                } else {
                    0
                };
                if self.inbuf.len() >= 32 + extra {
                    let p: Vec<u8> = self.inbuf.drain(..32 + extra).collect();
                    return Ok(Some(p));
                }
            }
            let mut tmp = [0u8; 65536];
            self.s.set_read_timeout(if block { None } else { Some(Duration::from_millis(1)) }).ok();
            match self.s.read(&mut tmp) {
                Ok(0) => return Err("اتصال نمایشگر بسته شد".into()),
                Ok(n) => self.inbuf.extend_from_slice(&tmp[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                    if !block {
                        return Ok(None);
                    }
                }
                Err(e) => return Err(e.to_string()),
            }
        }
    }

    fn reply(&mut self) -> Result<Vec<u8>, String> {
        loop {
            let p = self.read_packet(true)?.unwrap();
            match p[0] {
                1 => return Ok(p),
                0 => return Err(format!("خطای X11 کد {}", p[1])),
                _ => {
                    let mut e = [0u8; 32];
                    e.copy_from_slice(&p[..32]);
                    self.events.push_back(e);
                }
            }
        }
    }

    fn load_keymap(&mut self, min: u8, max: u8) -> Result<(), String> {
        self.send(101, 0, &[min, max - min + 1, 0, 0])?;
        let r = self.reply()?;
        self.kpk = r[1] as usize;
        self.keymap = r[32..].chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        Ok(())
    }

    pub fn atom(&mut self, name: &str) -> Result<u32, String> {
        let mut b = Vec::new();
        b.extend_from_slice(&(name.len() as u16).to_le_bytes());
        b.extend_from_slice(&[0, 0]);
        b.extend_from_slice(name.as_bytes());
        self.send(16, 0, &b)?;
        let r = self.reply()?;
        Ok(u32::from_le_bytes([r[8], r[9], r[10], r[11]]))
    }

    pub fn set_prop(&mut self, prop: u32, typ: u32, fmt: u8, data: &[u8]) -> Result<(), String> {
        let unit = (fmt / 8) as usize;
        let mut b = Vec::with_capacity(20 + data.len());
        b.extend_from_slice(&self.win.to_le_bytes());
        b.extend_from_slice(&prop.to_le_bytes());
        b.extend_from_slice(&typ.to_le_bytes());
        b.extend_from_slice(&[fmt, 0, 0, 0]);
        b.extend_from_slice(&((data.len() / unit) as u32).to_le_bytes());
        b.extend_from_slice(data);
        self.send(18, 0, &b)
    }

    pub fn create_window(&mut self, title: &str, w: u16, h: u16, icon: &[u32]) -> Result<(), String> {
        let win = self.new_id();
        self.win = win;
        let mut b = Vec::new();
        b.extend_from_slice(&win.to_le_bytes());
        b.extend_from_slice(&self.root.to_le_bytes());
        // وسط صفحه، مثل پنجره‌ی تازه‌ی VS Code
        let px = (self.screen_w as i32 - w as i32).max(0) / 2;
        let py = (self.screen_h as i32 - h as i32).max(0) / 2;
        b.extend_from_slice(&(px as i16).to_le_bytes());
        b.extend_from_slice(&(py as i16).to_le_bytes());
        b.extend_from_slice(&w.to_le_bytes());
        b.extend_from_slice(&h.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&(0x2u32 | 0x800).to_le_bytes());
        b.extend_from_slice(&0x0a0a14u32.to_le_bytes());
        let mask: u32 = 1 | 2 | 4 | 8 | 0x40 | 0x8000 | 0x20000 | 0x200000;
        b.extend_from_slice(&mask.to_le_bytes());
        let depth = self.depth;
        self.send(1, depth, &b)?;
        let gc = self.new_id();
        self.gc = gc;
        let mut g = Vec::new();
        g.extend_from_slice(&gc.to_le_bytes());
        g.extend_from_slice(&win.to_le_bytes());
        g.extend_from_slice(&0u32.to_le_bytes());
        self.send(55, 0, &g)?;
        let utf8 = self.atom("UTF8_STRING")?;
        let net_name = self.atom("_NET_WM_NAME")?;
        self.set_prop(39, 31, 8, title.as_bytes())?; // WM_NAME, STRING
        self.set_prop(net_name, utf8, 8, title.as_bytes())?;
        self.set_prop(67, 31, 8, b"qoqnoos\0Qoqnoos\0")?; // WM_CLASS
        self.atom_protocols = self.atom("WM_PROTOCOLS")?;
        self.atom_delete = self.atom("WM_DELETE_WINDOW")?;
        let del = self.atom_delete.to_le_bytes();
        let prot = self.atom_protocols;
        self.set_prop(prot, 4, 32, &del)?; // ATOM
        if !icon.is_empty() {
            let a = self.atom("_NET_WM_ICON")?;
            let bytes: Vec<u8> = icon.iter().flat_map(|v| v.to_le_bytes()).collect();
            self.set_prop(a, 6, 32, &bytes)?; // CARDINAL
        }
        // WM_NORMAL_HINTS: مکان کاربر + کمینه‌ی اندازه ۴۰۰×۲۷۰ (همان کمینه‌ی VS Code)
        let mut hints = [0u32; 18];
        hints[0] = 1 | 4 | 16; // USPosition | PPosition | PMinSize
        hints[1] = px as u32;
        hints[2] = py as u32;
        hints[5] = 400;
        hints[6] = 270;
        let hb: Vec<u8> = hints.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.set_prop(40, 41, 32, &hb)?; // WM_NORMAL_HINTS, WM_SIZE_HINTS
        // بدون قاب پنجره‌ی سیستم: نوار عنوان را خود برنامه می‌کشد
        let motif = self.atom("_MOTIF_WM_HINTS")?;
        let hints: Vec<u8> = [2u32, 0, 0, 0, 0].iter().flat_map(|v| v.to_le_bytes()).collect();
        self.set_prop(motif, motif, 32, &hints)?;
        self.send(8, 0, &win.to_le_bytes())?; // MapWindow
        Ok(())
    }

    /// فرستادن پیکسل‌ها (0x00RRGGBB) به پنجره در نوارهای افقی
    pub fn put_image(&mut self, w: usize, h: usize, px: &[u32]) -> Result<(), String> {
        if self.win == 0 || w == 0 || h == 0 {
            return Ok(());
        }
        let rows = ((self.max_req.saturating_sub(64)) / (w * 4)).clamp(1, h);
        let mut y = 0;
        while y < h {
            let n = rows.min(h - y);
            let mut b = Vec::with_capacity(20 + n * w * 4);
            b.extend_from_slice(&self.win.to_le_bytes());
            b.extend_from_slice(&self.gc.to_le_bytes());
            b.extend_from_slice(&(w as u16).to_le_bytes());
            b.extend_from_slice(&(n as u16).to_le_bytes());
            b.extend_from_slice(&0i16.to_le_bytes());
            b.extend_from_slice(&(y as i16).to_le_bytes());
            b.extend_from_slice(&[0, self.depth, 0, 0]);
            for &p in &px[y * w..(y + n) * w] {
                b.extend_from_slice(&(p & 0xffffff).to_le_bytes());
            }
            self.send(72, 2, &b)?;
            y += n;
        }
        self.s.flush().ok();
        Ok(())
    }

    fn client_msg(&mut self, typ: u32, data: [u32; 5]) -> Result<(), String> {
        let mut ev = [0u8; 32];
        ev[0] = 33;
        ev[1] = 32;
        ev[4..8].copy_from_slice(&self.win.to_le_bytes());
        ev[8..12].copy_from_slice(&typ.to_le_bytes());
        for (i, v) in data.iter().enumerate() {
            ev[12 + i * 4..16 + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        let mut b = Vec::new();
        b.extend_from_slice(&self.root.to_le_bytes());
        b.extend_from_slice(&(0x180000u32).to_le_bytes());
        b.extend_from_slice(&ev);
        self.send(25, 0, &b)
    }

    pub fn start_move(&mut self) -> Result<(), String> {
        self.send(27, 0, &0u32.to_le_bytes())?; // UngrabPointer
        let a = self.atom("_NET_WM_MOVERESIZE")?;
        let (x, y) = self.last_root;
        self.client_msg(a, [x as u32, y as u32, 8, 1, 1])
    }

    pub fn minimize(&mut self) -> Result<(), String> {
        let a = self.atom("WM_CHANGE_STATE")?;
        self.client_msg(a, [3, 0, 0, 0, 0])
    }

    pub fn toggle_maximize(&mut self) -> Result<(), String> {
        let st = self.atom("_NET_WM_STATE")?;
        let v = self.atom("_NET_WM_STATE_MAXIMIZED_VERT")?;
        let h = self.atom("_NET_WM_STATE_MAXIMIZED_HORZ")?;
        self.client_msg(st, [2, v, h, 1, 0])
    }

    fn keysym(&self, kc: u8, state: u16) -> u32 {
        if self.kpk == 0 || kc < self.min_kc {
            return 0;
        }
        let base = (kc - self.min_kc) as usize * self.kpk;
        let group = ((state >> 13) & 3) as usize;
        let shift = (state & 1 != 0) ^ (state & 2 != 0);
        let col = group * 2 + if shift { 1 } else { 0 };
        let get = |c: usize| if c < self.kpk { self.keymap.get(base + c).copied().unwrap_or(0) } else { 0 };
        let mut k = get(col);
        if k == 0 && shift {
            k = get(group * 2);
        }
        if k == 0 {
            k = get(if shift { 1 } else { 0 });
        }
        // حروف کوچک لاتین با shift
        if shift && (0x61..=0x7a).contains(&k) && get(col) == 0 {
            k -= 0x20;
        }
        k
    }

    /// رویداد بعدی به صورت متن قراردادی (رجوع به docs/IDE.md)
    pub fn next_event(&mut self, timeout_ms: i64) -> Result<String, String> {
        let deadline = std::time::Instant::now() + Duration::from_millis(timeout_ms.max(0) as u64);
        loop {
            let ev = if let Some(e) = self.events.pop_front() {
                Some(e.to_vec())
            } else {
                self.read_packet(false)?
            };
            let Some(e) = ev else {
                if std::time::Instant::now() >= deadline {
                    return Ok(String::new());
                }
                std::thread::sleep(Duration::from_millis(4));
                continue;
            };
            if let Some(s) = self.translate(&e) {
                return Ok(s);
            }
        }
    }

    fn change_prop_on(&mut self, win: u32, prop: u32, typ: u32, fmt: u8, data: &[u8]) -> Result<(), String> {
        let unit = (fmt / 8) as usize;
        let mut b = Vec::with_capacity(20 + data.len());
        b.extend_from_slice(&win.to_le_bytes());
        b.extend_from_slice(&prop.to_le_bytes());
        b.extend_from_slice(&typ.to_le_bytes());
        b.extend_from_slice(&[fmt, 0, 0, 0]);
        b.extend_from_slice(&((data.len() / unit) as u32).to_le_bytes());
        b.extend_from_slice(data);
        self.send(18, 0, &b)
    }

    /// شکل نشانگر موس از فونت استاندارد cursor
    pub fn set_cursor(&mut self, name: &str) -> Result<(), String> {
        let glyph: u16 = match name {
            "text" => 152,      // xterm
            "ew-resize" => 108, // sb_h_double_arrow
            "ns-resize" => 116, // sb_v_double_arrow
            "pointer" => 60,    // hand2
            _ => 68,            // left_ptr
        };
        if self.cursor_font == 0 {
            let fid = self.new_id();
            let mut b = Vec::new();
            b.extend_from_slice(&fid.to_le_bytes());
            b.extend_from_slice(&6u16.to_le_bytes());
            b.extend_from_slice(&[0, 0]);
            b.extend_from_slice(b"cursor");
            self.send(45, 0, &b)?; // OpenFont
            self.cursor_font = fid;
        }
        let cid = match self.cursors.get(&glyph) {
            Some(c) => *c,
            None => {
                let cid = self.new_id();
                let f = self.cursor_font;
                let mut b = Vec::new();
                b.extend_from_slice(&cid.to_le_bytes());
                b.extend_from_slice(&f.to_le_bytes());
                b.extend_from_slice(&f.to_le_bytes());
                b.extend_from_slice(&glyph.to_le_bytes());
                b.extend_from_slice(&(glyph + 1).to_le_bytes());
                for v in [0u16, 0, 0, 0xffff, 0xffff, 0xffff] {
                    b.extend_from_slice(&v.to_le_bytes());
                }
                self.send(94, 0, &b)?; // CreateGlyphCursor
                self.cursors.insert(glyph, cid);
                cid
            }
        };
        let mut b = Vec::new();
        b.extend_from_slice(&self.win.to_le_bytes());
        b.extend_from_slice(&0x4000u32.to_le_bytes()); // CWCursor
        b.extend_from_slice(&cid.to_le_bytes());
        self.send(2, 0, &b)?; // ChangeWindowAttributes
        self.s.flush().ok();
        Ok(())
    }

    /// متن را صاحب CLIPBOARD می‌کند تا برنامه‌های دیگر بتوانند بچسبانند
    pub fn clipboard_set(&mut self, text: &str) -> Result<(), String> {
        self.clip_text = text.to_string();
        let sel = self.atom("CLIPBOARD")?;
        let mut b = Vec::new();
        b.extend_from_slice(&self.win.to_le_bytes());
        b.extend_from_slice(&sel.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        self.send(22, 0, &b)?; // SetSelectionOwner
        self.clip_owner = true;
        self.s.flush().ok();
        Ok(())
    }

    pub fn clipboard_get(&mut self) -> Result<String, String> {
        if self.clip_owner {
            return Ok(self.clip_text.clone());
        }
        let sel = self.atom("CLIPBOARD")?;
        let utf8 = self.atom("UTF8_STRING")?;
        let prop = self.atom("QQ_SELECTION")?;
        let mut b = Vec::new();
        b.extend_from_slice(&self.win.to_le_bytes());
        b.extend_from_slice(&sel.to_le_bytes());
        b.extend_from_slice(&utf8.to_le_bytes());
        b.extend_from_slice(&prop.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        self.send(24, 0, &b)?; // ConvertSelection
        self.s.flush().ok();
        let deadline = std::time::Instant::now() + Duration::from_millis(800);
        loop {
            if std::time::Instant::now() > deadline {
                return Ok(String::new());
            }
            let Some(p) = self.read_packet(false)? else {
                std::thread::sleep(Duration::from_millis(2));
                continue;
            };
            if p[0] & 0x7f == 31 {
                let got = u32::from_le_bytes([p[20], p[21], p[22], p[23]]);
                if got == 0 {
                    return Ok(String::new());
                }
                break;
            }
            if p[0] == 0 || p[0] == 1 {
                continue;
            }
            let mut e = [0u8; 32];
            e.copy_from_slice(&p[..32]);
            self.events.push_back(e);
        }
        let mut b = Vec::new();
        b.extend_from_slice(&self.win.to_le_bytes());
        b.extend_from_slice(&prop.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&(1u32 << 22).to_le_bytes());
        self.send(20, 1, &b)?; // GetProperty (delete)
        let r = self.reply()?;
        let n = u32::from_le_bytes([r[16], r[17], r[18], r[19]]) as usize * (r[1].max(8) as usize / 8);
        let data = &r[32..(32 + n).min(r.len())];
        Ok(String::from_utf8_lossy(data).to_string())
    }

    fn answer_selection(&mut self, e: &[u8]) -> Result<(), String> {
        let u = |i: usize| u32::from_le_bytes([e[i], e[i + 1], e[i + 2], e[i + 3]]);
        let (time, requestor, selection, target, mut property) = (u(4), u(12), u(16), u(20), u(24));
        if property == 0 {
            property = target;
        }
        let targets = self.atom("TARGETS")?;
        let utf8 = self.atom("UTF8_STRING")?;
        let text_atom = self.atom("TEXT")?;
        if target == targets {
            let list: Vec<u8> = [targets, utf8, 31u32, text_atom].iter().flat_map(|v| v.to_le_bytes()).collect();
            self.change_prop_on(requestor, property, 4, 32, &list)?;
        } else if target == utf8 || target == 31 || target == text_atom {
            let t = self.clip_text.clone();
            self.change_prop_on(requestor, property, if target == 31 { 31 } else { utf8 }, 8, t.as_bytes())?;
        } else {
            property = 0;
        }
        let mut ev = [0u8; 32];
        ev[0] = 31;
        ev[4..8].copy_from_slice(&time.to_le_bytes());
        ev[8..12].copy_from_slice(&requestor.to_le_bytes());
        ev[12..16].copy_from_slice(&selection.to_le_bytes());
        ev[16..20].copy_from_slice(&target.to_le_bytes());
        ev[20..24].copy_from_slice(&property.to_le_bytes());
        let mut b = Vec::new();
        b.extend_from_slice(&requestor.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&ev);
        self.send(25, 0, &b)?; // SendEvent
        self.s.flush().ok();
        Ok(())
    }

    fn translate(&mut self, e: &[u8]) -> Option<String> {
        let i16at = |i: usize| i16::from_le_bytes([e[i], e[i + 1]]);
        let u16at = |i: usize| u16::from_le_bytes([e[i], e[i + 1]]);
        match e[0] & 0x7f {
            2 => {
                let state = u16at(28);
                let ks = self.keysym(e[1], state);
                let ctrl = state & 4 != 0;
                let alt = state & 8 != 0;
                let shift = state & 1 != 0;
                let mut mods = Vec::new();
                if ctrl {
                    mods.push("ctrl");
                }
                if alt {
                    mods.push("alt");
                }
                if shift {
                    mods.push("shift");
                }
                let mods = if mods.is_empty() { "-".to_string() } else { mods.join("+") };
                let named = match ks {
                    0xff08 => Some("BackSpace"),
                    0xff09 | 0xfe20 => Some("Tab"),
                    0xff0d | 0xff8d => Some("Return"),
                    0xff1b => Some("Escape"),
                    0xffff => Some("Delete"),
                    0xff50 => Some("Home"),
                    0xff51 => Some("Left"),
                    0xff52 => Some("Up"),
                    0xff53 => Some("Right"),
                    0xff54 => Some("Down"),
                    0xff55 => Some("PageUp"),
                    0xff56 => Some("PageDown"),
                    0xff57 => Some("End"),
                    0xffbe..=0xffc9 => None,
                    _ => None,
                };
                if let Some(n) = named {
                    return Some(format!("key:{}:{}", n, mods));
                }
                if (0xffbe..=0xffc9).contains(&ks) {
                    return Some(format!("key:F{}:{}", ks - 0xffbe + 1, mods));
                }
                let ch = match ks {
                    0x20..=0x7e | 0xa0..=0xff => char::from_u32(ks),
                    0x5a0..=0x5ff => char::from_u32(0x0600 + ks - 0x5a0),
                    0x0100_0000..=0x0110_ffff => char::from_u32(ks - 0x0100_0000),
                    _ => None,
                }?;
                if ctrl || alt {
                    return Some(format!("key:{}:{}", ch.to_lowercase(), mods));
                }
                Some(format!("char:{}", ch))
            }
            4 | 5 => {
                let (x, y) = (i16at(24), i16at(26));
                self.last_root = (i16at(20), i16at(22));
                let b = e[1];
                if b == 4 || b == 5 {
                    if e[0] & 0x7f == 4 {
                        return Some(format!("wheel:{}:{}:{}", x, y, if b == 4 { -1 } else { 1 }));
                    }
                    return None;
                }
                let kind = if e[0] & 0x7f == 4 { "down" } else { "up" };
                Some(format!("{}:{}:{}:{}", kind, x, y, b))
            }
            6 => Some(format!("move:{}:{}", i16at(24), i16at(26))),
            12 => Some("expose".into()),
            29 => {
                self.clip_owner = false;
                None
            }
            30 => {
                let _ = self.answer_selection(e);
                None
            }
            22 => Some(format!("resize:{}:{}", u16at(20), u16at(22))),
            33 => {
                let d0 = u32::from_le_bytes([e[12], e[13], e[14], e[15]]);
                if d0 == self.atom_delete {
                    Some("close".into())
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}
