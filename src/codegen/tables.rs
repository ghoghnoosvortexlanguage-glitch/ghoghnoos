// زبان ققنوس — مجوز ققنوس (LICENSE). جدول‌های Unicode برای runtime بومی.
// جدول‌ها هنگام ساخت از خود std کامپایلر بذر تولید می‌شوند تا رفتار upper/lower/is_letter/trim و نمایش رشته
// دقیقاً با مفسر یکی باشد؛ فقط جدولی که برنامه واقعاً به کار می‌برد در فایل اجرایی گذاشته می‌شود.

use super::*;

fn ranges(pred: impl Fn(char) -> bool) -> Vec<i64> {
    let mut out = Vec::new();
    let mut start: Option<u32> = None;
    for cp in 0..=0x110000u32 {
        let yes = cp < 0x110000 && char::from_u32(cp).map(&pred).unwrap_or(false);
        match (yes, start) {
            (true, None) => start = Some(cp),
            (false, Some(s)) => {
                out.push(s as i64);
                out.push(cp as i64 - 1);
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// جفت‌های (نویسه، نگاشت فشرده‌ی تا سه نویسه با ۲۱ بیت برای هر کدام)
fn case_pairs(up: bool) -> Vec<i64> {
    let mut out = Vec::new();
    for cp in 0..0x110000u32 {
        let Some(c) = char::from_u32(cp) else { continue };
        let m: Vec<char> = if up { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
        if m.len() == 1 && m[0] == c {
            continue;
        }
        let mut packed = 0i64;
        for (i, x) in m.iter().take(3).enumerate() {
            packed |= (*x as i64) << (21 * i);
        }
        out.push(cp as i64);
        out.push(packed);
    }
    out
}

/// نویسه‌هایی که نمایش رشته در مجموعه‌ها (مثل مفسر) آن‌ها را به‌صورت \u{..} می‌نویسد
fn needs_escape(c: char) -> bool {
    let s = c.to_string();
    let d = format!("{:?}", s);
    d[1..d.len() - 1] != s
}

impl Gen {
    /// (نشانی در بخش داده، تعداد کلمه)
    pub(super) fn table(&mut self, name: &str) -> R<(usize, usize)> {
        if let Some(&t) = self.tables.get(name) {
            return Ok(t);
        }
        let words = match name {
            "alpha" => ranges(|c| c.is_alphabetic()),
            "ws" => ranges(|c| c.is_whitespace()),
            "alnum" => ranges(|c| c.is_alphanumeric()),
            "esc" => ranges(needs_escape),
            "upper" => case_pairs(true),
            "lower" => case_pairs(false),
            _ => return internal("نوع‌های ناسازگار (خطای داخلی)"),
        };
        let off = self.data.len();
        for w in &words {
            self.data.extend_from_slice(&w.to_le_bytes());
        }
        let t = (off, words.len());
        self.tables.insert(name.to_string(), t);
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    /// متن پیام‌های خطای سیستم که کدساز برای __os_errors در فایل اجرایی می‌گذارد؛ کامپایلر خودمیزبان همین فایل را می‌خواند
    #[test]
    fn os_errors_file() {
        let mut t = String::new();
        for n in 0..134 {
            t.push_str(&std::io::Error::from_raw_os_error(n).to_string());
            t.push('\n');
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/selfhost/os_errors.txt");
        if std::env::var("QQ_BLESS").is_ok() {
            std::fs::write(path, &t).unwrap();
        }
        assert_eq!(t, std::fs::read_to_string(path).unwrap());
    }
}
