// زبان ققنوس — مجوز ققنوس (LICENSE). بسته‌ی خودبسنده: runtime ققنوس + منبع برنامه در یک فایل اجرایی (D-056).
// وقتی کامپایل بومی کامل یک برنامه هنوز ممکن نیست، `build` این بسته را می‌سازد تا هر برنامه‌ای فایل اجرایی مستقل داشته باشد.
// قالب انتهای فایل: [فایل اجرایی ققنوس][بار][طول بار: u64][«QQBUNDLE»]

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};

const MAGIC: &[u8; 8] = b"QQBUNDLE";

thread_local! {
    /// فایل‌های منبع درون بسته (مسیر -> متن)
    static VFS: RefCell<Option<HashMap<String, String>>> = const { RefCell::new(None) };
    /// هنگام ساخت بسته: هر فایل منبعی که خوانده می‌شود ضبط می‌شود
    static RECORD: RefCell<Option<Vec<(String, String)>>> = const { RefCell::new(None) };
}

/// خواندن فایل منبع (از بسته اگر هست، وگرنه از دیسک)
pub fn read_source(path: &std::path::Path) -> std::io::Result<String> {
    let key = path.to_string_lossy().to_string();
    if let Some(t) = VFS.with(|v| v.borrow().as_ref().and_then(|m| m.get(&key).cloned())) {
        return Ok(t);
    }
    let text = std::fs::read_to_string(path)?;
    RECORD.with(|r| {
        if let Some(list) = r.borrow_mut().as_mut() {
            list.push((key, text.clone()));
        }
    });
    Ok(text)
}

pub fn start_recording(main: &str, text: &str) {
    RECORD.with(|r| *r.borrow_mut() = Some(vec![(main.to_string(), text.to_string())]));
}

pub fn take_recording() -> Vec<(String, String)> {
    RECORD.with(|r| r.borrow_mut().take().unwrap_or_default())
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u64).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

/// بایت‌های خود ققنوس بدون بسته‌ی احتمالی قبلی
fn runtime_bytes() -> Result<Vec<u8>, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut bytes = std::fs::read(&exe).map_err(|e| e.to_string())?;
    if let Some(start) = payload_start(&bytes) {
        bytes.truncate(start);
    }
    Ok(bytes)
}

fn payload_start(bytes: &[u8]) -> Option<usize> {
    let n = bytes.len();
    if n < 16 || &bytes[n - 8..] != MAGIC {
        return None;
    }
    let len = u64::from_le_bytes(bytes[n - 16..n - 8].try_into().ok()?) as usize;
    n.checked_sub(16 + len)
}

/// بسته را می‌سازد و اندازه‌ی آن را برمی‌گرداند
pub fn build(main: &str, files: &[(String, String)]) -> Result<Vec<u8>, String> {
    let mut out = runtime_bytes()?;
    let mut payload = Vec::new();
    put_str(&mut payload, main);
    payload.extend_from_slice(&(files.len() as u64).to_le_bytes());
    for (p, t) in files {
        put_str(&mut payload, p);
        put_str(&mut payload, t);
    }
    out.extend_from_slice(&payload);
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(MAGIC);
    Ok(out)
}

/// اگر این فایل اجرایی بسته است: (مسیر برنامه‌ی اصلی، فایل‌ها) و فعال کردن VFS
pub fn detect() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let mut f = std::fs::File::open(exe).ok()?;
    let size = f.seek(SeekFrom::End(0)).ok()?;
    if size < 16 {
        return None;
    }
    let mut tail = [0u8; 16];
    f.seek(SeekFrom::End(-16)).ok()?;
    f.read_exact(&mut tail).ok()?;
    if &tail[8..] != MAGIC {
        return None;
    }
    let len = u64::from_le_bytes(tail[..8].try_into().ok()?);
    f.seek(SeekFrom::Start(size - 16 - len)).ok()?;
    let mut p = vec![0u8; len as usize];
    f.read_exact(&mut p).ok()?;
    let mut i = 0usize;
    let main = get_str(&p, &mut i)?;
    let count = get_u64(&p, &mut i)?;
    let mut m = HashMap::new();
    for _ in 0..count {
        let path = get_str(&p, &mut i)?;
        let text = get_str(&p, &mut i)?;
        m.insert(path, text);
    }
    VFS.with(|v| *v.borrow_mut() = Some(m));
    Some(main)
}

fn get_u64(p: &[u8], i: &mut usize) -> Option<u64> {
    let v = u64::from_le_bytes(p.get(*i..*i + 8)?.try_into().ok()?);
    *i += 8;
    Some(v)
}

fn get_str(p: &[u8], i: &mut usize) -> Option<String> {
    let n = get_u64(p, i)? as usize;
    let s = String::from_utf8_lossy(p.get(*i..*i + n)?).to_string();
    *i += n;
    Some(s)
}
