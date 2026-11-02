// زبان ققنوس — مجوز ققنوس (LICENSE). ترجمه‌ی پیام‌های کامپایلر به ۳۰ زبان (D-044).
// متن پیام‌ها در کد منبع فارسی می‌ماند و i18n/compiler/fa.txt دقیقاً همان قالب‌هاست. هنگام چاپ، پیام با قالب‌های
// فارسی تطبیق داده و با قالب همان کلید در زبان انتخاب‌شده دوباره ساخته می‌شود؛ آرگومان‌ها هم بازگشتی ترجمه می‌شوند.
// کاتالوگ‌ها با include_str! درون فایل اجرایی جاسازی می‌شوند (هیچ فایل جانبی لازم نیست).

use std::cell::RefCell;
use std::collections::HashMap;

macro_rules! catalogs {
    ($($code:literal),*) => {
        pub const CATALOGS: &[(&str, &str)] = &[
            $( ($code, include_str!(concat!("../i18n/compiler/", $code, ".txt"))) ),*
        ];
    };
}

catalogs!(
    "en", "fa", "ar", "zh-CN", "zh-TW", "ja", "ko", "hi", "es", "fr", "de", "ru", "pt", "it", "tr", "ur", "id", "vi", "th",
    "pl", "uk", "nl", "sv", "el", "he", "cs", "ro", "hu", "az", "sw"
);

struct Tpl {
    id: String,
    /// تکه‌های ثابت میان جای‌نگهدارها (تعداد = آرگومان‌ها + ۱)
    pieces: Vec<String>,
    /// شماره‌ی جای‌نگهدار به ترتیب ظاهر شدن در متن فارسی
    order: Vec<usize>,
}

struct State {
    lang: String,
    fa: Vec<Tpl>,
    target: HashMap<String, String>,
    en: HashMap<String, String>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string())))
        .collect()
}

/// «متن {1} متن {2}» -> تکه‌ها و شماره‌ها
fn split(t: &str) -> (Vec<String>, Vec<usize>) {
    let chars: Vec<char> = t.chars().collect();
    let mut pieces = vec![String::new()];
    let mut order = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j < chars.len() && chars[j] == '}' {
                let n: String = chars[i + 1..j].iter().collect();
                order.push(n.parse().unwrap_or(0));
                pieces.push(String::new());
                i = j + 1;
                continue;
            }
        }
        pieces.last_mut().unwrap().push(chars[i]);
        i += 1;
    }
    (pieces, order)
}

fn catalog(code: &str) -> Option<&'static str> {
    CATALOGS.iter().find(|(c, _)| c.eq_ignore_ascii_case(code)).map(|(_, t)| *t)
}

pub fn codes() -> Vec<&'static str> {
    CATALOGS.iter().map(|(c, _)| *c).collect()
}

/// زبان پیام‌ها را تنظیم می‌کند؛ کد ناشناخته نادرست برمی‌گرداند و زبان را عوض نمی‌کند.
pub fn set_lang(code: &str) -> bool {
    let Some(text) = catalog(code) else { return false };
    let canonical = CATALOGS.iter().find(|(c, _)| c.eq_ignore_ascii_case(code)).unwrap().0;
    let fa = parse(catalog("fa").unwrap_or(""))
        .into_iter()
        .map(|(id, t)| {
            let (pieces, order) = split(&t);
            Tpl { id, pieces, order }
        })
        .collect();
    let target = parse(text).into_iter().collect();
    let en = parse(catalog("en").unwrap_or("")).into_iter().collect();
    STATE.with(|s| *s.borrow_mut() = Some(State { lang: canonical.to_string(), fa, target, en }));
    true
}


/// تطبیق پیام با یک قالب: آرگومان‌ها به ترتیب ظاهر شدن
fn matches(pieces: &[String], msg: &str) -> Option<Vec<String>> {
    if pieces.len() == 1 {
        return if msg == pieces[0] { Some(Vec::new()) } else { None };
    }
    let first = &pieces[0];
    let last = &pieces[pieces.len() - 1];
    if msg.len() < first.len() + last.len() || !msg.starts_with(first.as_str()) || !msg.ends_with(last.as_str()) {
        return None;
    }
    let mut rest = &msg[first.len()..msg.len() - last.len()];
    let mut args = Vec::new();
    for p in &pieces[1..pieces.len() - 1] {
        let at = rest.find(p.as_str())?;
        args.push(rest[..at].to_string());
        rest = &rest[at + p.len()..];
    }
    args.push(rest.to_string());
    Some(args)
}

fn translate(st: &State, msg: &str, depth: u32) -> String {
    if depth > 6 {
        return msg.to_string();
    }
    // بهترین قالب: بیشترین متن ثابت
    let mut best: Option<(&Tpl, Vec<String>, usize)> = None;
    for t in &st.fa {
        if let Some(args) = matches(&t.pieces, msg) {
            let score: usize = t.pieces.iter().map(|p| p.len()).sum();
            if best.as_ref().map(|b| score > b.2).unwrap_or(true) {
                best = Some((t, args, score));
            }
        }
    }
    let Some((t, args, _)) = best else { return msg.to_string() };
    let tpl = st.target.get(&t.id).or_else(|| st.en.get(&t.id)).cloned().unwrap_or_else(|| msg.to_string());
    let mut out = tpl;
    for (pos, n) in t.order.iter().enumerate() {
        let a = translate(st, &args[pos], depth + 1);
        out = out.replace(&format!("{{{}}}", n), &a);
    }
    out
}

/// ترجمه‌ی یک پیام (فارسیِ کد منبع) به زبان انتخاب‌شده
pub fn tr(msg: &str) -> String {
    STATE.with(|s| match s.borrow().as_ref() {
        Some(st) if st.lang != "fa" => msg.lines().map(|l| translate(st, l, 0)).collect::<Vec<_>>().join("\n"),
        _ => msg.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_and_reordered() {
        assert!(set_lang("en"));
        assert_eq!(tr("خطا [خط 3]: متغیر «x» تعریف نشده است"), "error [line 3]: Variable «x» is not defined");
        assert_eq!(tr("خطا [خط 1]: انتظار نام تابع بود ولی Int(5) دیده شد"), "error [line 1]: Expected a function name but found Int(5)");
        assert_eq!(tr("پیام ناشناخته"), "پیام ناشناخته");
        assert!(set_lang("fa"));
        assert_eq!(tr("خطا [خط 3]: x"), "خطا [خط 3]: x");
        assert!(!set_lang("xx"));
    }

    #[test]
    fn every_catalog_complete() {
        let keys: Vec<(String, String)> = parse(catalog("fa").unwrap());
        for (code, text) in CATALOGS {
            let m: HashMap<String, String> = parse(text).into_iter().collect();
            for (k, fa) in &keys {
                let v = m.get(k).unwrap_or_else(|| panic!("{}: missing {}", code, k));
                let (_, mut a) = split(fa);
                let (_, mut b) = split(v);
                a.sort();
                b.sort();
                assert_eq!(a, b, "{}: placeholders differ in {}", code, k);
            }
        }
    }
}
