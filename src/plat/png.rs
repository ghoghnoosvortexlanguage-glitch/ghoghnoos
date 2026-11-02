// زبان ققنوس — مجوز ققنوس (LICENSE). خواندن و نوشتن PNG فقط با std (RFC 1950/1951، مشخصات PNG).

pub struct Image {
    pub w: usize,
    pub h: usize,
    /// پیکسل‌ها به صورت 0xAARRGGBB
    pub px: Vec<u32>,
}

// ---------- inflate ----------

struct Bits<'a> {
    d: &'a [u8],
    pos: usize,
    bit: u32,
    nbits: u32,
}

impl<'a> Bits<'a> {
    fn need(&mut self, n: u32) -> Result<(), String> {
        while self.nbits < n {
            let b = *self.d.get(self.pos).ok_or("داده‌ی فشرده ناقص است")?;
            self.pos += 1;
            self.bit |= (b as u32) << self.nbits;
            self.nbits += 8;
        }
        Ok(())
    }
    fn get(&mut self, n: u32) -> Result<u32, String> {
        if n == 0 {
            return Ok(0);
        }
        self.need(n)?;
        let v = self.bit & ((1u32 << n) - 1);
        self.bit >>= n;
        self.nbits -= n;
        Ok(v)
    }
    fn align(&mut self) {
        self.bit = 0;
        self.nbits = 0;
    }
}

/// جدول هافمن کانونی: شمارش طول‌ها و نمادهای مرتب
struct Huff {
    count: [u16; 16],
    sym: Vec<u16>,
}

impl Huff {
    fn new(lens: &[u8]) -> Huff {
        let mut count = [0u16; 16];
        for &l in lens {
            count[l as usize] += 1;
        }
        count[0] = 0;
        let mut offs = [0u16; 16];
        for i in 1..16 {
            offs[i] = offs[i - 1] + count[i - 1];
        }
        let mut sym = vec![0u16; lens.len()];
        for (s, &l) in lens.iter().enumerate() {
            if l != 0 {
                sym[offs[l as usize] as usize] = s as u16;
                offs[l as usize] += 1;
            }
        }
        Huff { count, sym }
    }
    fn decode(&self, b: &mut Bits) -> Result<u16, String> {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..16 {
            code |= b.get(1)? as i32;
            let c = self.count[len] as i32;
            if code - c < first {
                return Ok(self.sym[(index + (code - first)) as usize]);
            }
            index += c;
            first += c;
            first <<= 1;
            code <<= 1;
        }
        Err("کد هافمن نامعتبر".into())
    }
}

const LBASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEXT: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DBASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049,
    3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DEXT: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13,
];

pub fn inflate(data: &[u8], out: &mut Vec<u8>) -> Result<(), String> {
    let mut b = Bits { d: data, pos: 0, bit: 0, nbits: 0 };
    loop {
        let last = b.get(1)?;
        let typ = b.get(2)?;
        match typ {
            0 => {
                b.align();
                if b.pos + 4 > data.len() {
                    return Err("بلوک ذخیره‌شده ناقص".into());
                }
                let len = u16::from_le_bytes([data[b.pos], data[b.pos + 1]]) as usize;
                b.pos += 4;
                if b.pos + len > data.len() {
                    return Err("بلوک ذخیره‌شده ناقص".into());
                }
                out.extend_from_slice(&data[b.pos..b.pos + len]);
                b.pos += len;
            }
            1 | 2 => {
                let (lit, dist) = if typ == 1 {
                    let mut l = [0u8; 288];
                    for (i, x) in l.iter_mut().enumerate() {
                        *x = if i < 144 { 8 } else if i < 256 { 9 } else if i < 280 { 7 } else { 8 };
                    }
                    (Huff::new(&l), Huff::new(&[5u8; 30]))
                } else {
                    let hlit = b.get(5)? as usize + 257;
                    let hdist = b.get(5)? as usize + 1;
                    let hclen = b.get(4)? as usize + 4;
                    const ORD: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                    let mut cl = [0u8; 19];
                    for &o in ORD.iter().take(hclen) {
                        cl[o] = b.get(3)? as u8;
                    }
                    let ch = Huff::new(&cl);
                    let mut lens = vec![0u8; hlit + hdist];
                    let mut i = 0;
                    while i < hlit + hdist {
                        let s = ch.decode(&mut b)?;
                        match s {
                            0..=15 => {
                                lens[i] = s as u8;
                                i += 1;
                            }
                            16 => {
                                if i == 0 {
                                    return Err("تکرار بدون طول قبلی".into());
                                }
                                let p = lens[i - 1];
                                for _ in 0..3 + b.get(2)? {
                                    if i < lens.len() {
                                        lens[i] = p;
                                        i += 1;
                                    }
                                }
                            }
                            17 => i += 3 + b.get(3)? as usize,
                            _ => i += 11 + b.get(7)? as usize,
                        }
                    }
                    lens.truncate(hlit + hdist);
                    (Huff::new(&lens[..hlit]), Huff::new(&lens[hlit..]))
                };
                loop {
                    let s = lit.decode(&mut b)? as usize;
                    if s < 256 {
                        out.push(s as u8);
                    } else if s == 256 {
                        break;
                    } else {
                        let s = s - 257;
                        if s >= 29 {
                            return Err("طول نامعتبر".into());
                        }
                        let len = LBASE[s] as usize + b.get(LEXT[s] as u32)? as usize;
                        let ds = dist.decode(&mut b)? as usize;
                        if ds >= 30 {
                            return Err("فاصله نامعتبر".into());
                        }
                        let d = DBASE[ds] as usize + b.get(DEXT[ds] as u32)? as usize;
                        if d > out.len() {
                            return Err("فاصله بیرون از داده".into());
                        }
                        let start = out.len() - d;
                        for k in 0..len {
                            let v = out[start + k];
                            out.push(v);
                        }
                    }
                }
            }
            _ => return Err("نوع بلوک نامعتبر".into()),
        }
        if last == 1 {
            return Ok(());
        }
    }
}

// ---------- PNG ----------

fn be32(d: &[u8], i: usize) -> u32 {
    u32::from_be_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]])
}

pub fn decode(d: &[u8]) -> Result<Image, String> {
    if d.len() < 8 || &d[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("فایل PNG نیست".into());
    }
    let mut i = 8;
    let (mut w, mut h, mut depth, mut ctype, mut interlace) = (0usize, 0usize, 0u8, 0u8, 0u8);
    let mut idat = Vec::new();
    let mut pal: Vec<u32> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    while i + 8 <= d.len() {
        let len = be32(d, i) as usize;
        let typ = &d[i + 4..i + 8];
        let body_start = i + 8;
        if body_start + len > d.len() {
            return Err("قطعه‌ی PNG ناقص".into());
        }
        let body = &d[body_start..body_start + len];
        match typ {
            b"IHDR" => {
                w = be32(body, 0) as usize;
                h = be32(body, 4) as usize;
                depth = body[8];
                ctype = body[9];
                interlace = body[12];
            }
            b"PLTE" => {
                pal = body.chunks(3).map(|c| 0xff00_0000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).collect();
            }
            b"tRNS" => trns = body.to_vec(),
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        i = body_start + len + 4;
    }
    if depth != 8 || interlace != 0 {
        return Err("فقط PNG هشت‌بیتی بدون interlace پشتیبانی می‌شود".into());
    }
    let bpp = match ctype {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => return Err("نوع رنگ PNG ناشناخته".into()),
    };
    if idat.len() < 2 || w == 0 || h == 0 || w > 1 << 14 || h > 1 << 14 {
        return Err("داده‌ی PNG نامعتبر".into());
    }
    let mut raw = Vec::with_capacity((w * bpp + 1) * h);
    inflate(&idat[2..], &mut raw)?;
    let stride = w * bpp;
    if raw.len() < (stride + 1) * h {
        return Err("داده‌ی تصویر کوتاه است".into());
    }
    let mut cur = vec![0u8; stride];
    let mut prev = vec![0u8; stride];
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        let row = &raw[y * (stride + 1)..(y + 1) * (stride + 1)];
        let f = row[0];
        for x in 0..stride {
            let a = if x >= bpp { cur[x - bpp] as i32 } else { 0 };
            let bb = prev[x] as i32;
            let c = if x >= bpp { prev[x - bpp] as i32 } else { 0 };
            let r = row[x + 1] as i32;
            let v = match f {
                0 => r,
                1 => r + a,
                2 => r + bb,
                3 => r + (a + bb) / 2,
                4 => {
                    let p = a + bb - c;
                    let (pa, pb, pc) = ((p - a).abs(), (p - bb).abs(), (p - c).abs());
                    r + if pa <= pb && pa <= pc { a } else if pb <= pc { bb } else { c }
                }
                _ => return Err("فیلتر PNG نامعتبر".into()),
            };
            cur[x] = v as u8;
        }
        for x in 0..w {
            let p = &cur[x * bpp..x * bpp + bpp];
            let c = match ctype {
                0 => 0xff00_0000 | (p[0] as u32) * 0x010101,
                2 => 0xff00_0000 | (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32,
                3 => {
                    let k = p[0] as usize;
                    let base = *pal.get(k).unwrap_or(&0xff00_0000) & 0x00ff_ffff;
                    let a = *trns.get(k).unwrap_or(&255) as u32;
                    a << 24 | base
                }
                4 => (p[1] as u32) << 24 | (p[0] as u32) * 0x010101,
                _ => (p[3] as u32) << 24 | (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32,
            };
            px.push(c);
        }
        std::mem::swap(&mut cur, &mut prev);
    }
    Ok(Image { w, h, px })
}

fn crc_table() -> [u32; 256] {
    let mut t = [0u32; 256];
    for (n, e) in t.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *e = c;
    }
    t
}

fn chunk(out: &mut Vec<u8>, typ: &[u8], body: &[u8], t: &[u32; 256]) {
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(typ);
    out.extend_from_slice(body);
    let mut c = 0xffff_ffffu32;
    for &b in &out[start..] {
        c = t[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    out.extend_from_slice(&(c ^ 0xffff_ffff).to_be_bytes());
}

/// PNG ساده (RGB، بلوک‌های ذخیره‌شده‌ی بدون فشرده‌سازی)
pub fn encode_rgb(w: usize, h: usize, px: &[u32]) -> Vec<u8> {
    encode(w, h, px, false)
}

/// PNG با کانال آلفا (RGBA)
pub fn encode_rgba(w: usize, h: usize, px: &[u32]) -> Vec<u8> {
    encode(w, h, px, true)
}

pub fn crc32(data: &[u8]) -> u32 {
    let t = crc_table();
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c = t[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    c ^ 0xffff_ffff
}

fn encode(w: usize, h: usize, px: &[u32], alpha: bool) -> Vec<u8> {
    let t = crc_table();
    let bpp = if alpha { 4 } else { 3 };
    let mut raw = Vec::with_capacity((w * bpp + 1) * h);
    for y in 0..h {
        raw.push(0);
        for &p in &px[y * w..(y + 1) * w] {
            raw.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
            if alpha {
                raw.push((p >> 24) as u8);
            }
        }
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (k, bl) in blocks.iter().enumerate() {
        z.push(if k + 1 == blocks.len() { 1 } else { 0 });
        let l = bl.len() as u16;
        z.extend_from_slice(&l.to_le_bytes());
        z.extend_from_slice(&(!l).to_le_bytes());
        z.extend_from_slice(bl);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&(b << 16 | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ih = Vec::new();
    ih.extend_from_slice(&(w as u32).to_be_bytes());
    ih.extend_from_slice(&(h as u32).to_be_bytes());
    ih.extend_from_slice(&[8, if alpha { 6 } else { 2 }, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ih, &t);
    chunk(&mut out, b"IDAT", &z, &t);
    chunk(&mut out, b"IEND", &[], &t);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let px: Vec<u32> = (0..70 * 40).map(|i| 0xff00_0000 | (i as u32 * 2654435761) & 0xffffff).collect();
        let enc = encode_rgb(70, 40, &px);
        let img = decode(&enc).unwrap();
        assert_eq!((img.w, img.h), (70, 40));
        assert_eq!(img.px, px);
    }
}
