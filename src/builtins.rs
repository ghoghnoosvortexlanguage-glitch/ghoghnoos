// زبان ققنوس — مجوز ققنوس (LICENSE). توابع داخلی گسترده: رشته، سیستم، و رابط گرافیکی (qq.ui اولیه).
// نام تابع در کد انگلیسی است (D-037)؛ نام فارسی فقط برای مستندات و پیام‌هاست. فعلاً فقط در مفسر؛ backend بومی خطای «پشتیبانی‌نشده» می‌دهد.

use crate::ast::Type;
use crate::interp::Value;
use crate::plat;
use std::cell::RefCell;

use Type::{Bool as B, Int as I, Str as S, Unit as U};

pub struct Sig {
    pub fa: &'static str,
    pub en: &'static str,
    pub params: Vec<Type>,
    pub ret: Type,
}

/// [Int]: فهرست بایت‌ها (read_bytes/write_bytes)
#[allow(non_snake_case)]
fn L() -> Type {
    Type::Array(Box::new(I))
}

macro_rules! sigs {
    ($( $fa:literal $en:literal ( $($p:ident),* ) -> $r:ident ;)*) => {
        pub static SIGS: std::sync::LazyLock<Vec<Sig>> = std::sync::LazyLock::new(|| {
            vec![ $( Sig { fa: $fa, en: $en, params: vec![$(sig_t!($p)),*], ret: sig_t!($r) } ),* ]
        });
    };
}

macro_rules! sig_t {
    (L) => {
        L()
    };
    ($t:ident) => {
        $t
    };
}

sigs! {
    // رشته
    "زیررشته" "substr" (S, I, I) -> S;
    "یافتن" "find" (S, S, I) -> I;
    "حرف" "char_at" (S, I) -> S;
    "کد_حرف" "char_code" (S) -> I;
    "از_کد" "from_code" (I) -> S;
    "خط" "line_at" (S, I) -> S;
    "تعداد_خط" "line_count" (S) -> I;
    "جایگزین_خط" "set_line" (S, I, S) -> S;
    "درج_خط" "insert_line" (S, I, S) -> S;
    "حذف_خط" "remove_line" (S, I) -> S;
    "بخش" "part" (S, S, I) -> S;
    "تعداد_بخش" "part_count" (S, S) -> I;
    "جایگزین" "replace" (S, S, S) -> S;
    "شروع_با" "starts_with" (S, S) -> B;
    "پایان_با" "ends_with" (S, S) -> B;
    "شامل" "contains" (S, S) -> B;
    "پیرایش" "trim" (S) -> S;
    "حروف_کوچک" "lower" (S) -> S;
    "حروف_بزرگ" "upper" (S) -> S;
    "تکرار" "repeat" (S, I) -> S;
    "حرف_است" "is_letter" (S) -> B;
    "رقم_است" "is_digit" (S) -> B;
    "حرف_یا_عدد_است" "is_alnum" (S) -> B;
    "چاپ_خطا" "print_err" (S) -> U;
    "حد_بازگشت" "set_recursion_limit" (I) -> U;
    "رقم_فارسی" "fa_digits" (S) -> S;
    "کمینه" "min" (I, I) -> I;
    "بیشینه" "max" (I, I) -> I;
    "قدرمطلق" "abs" (I) -> I;
    // سیستم
    "خواندن_فایل" "read_file" (S) -> S;
    "نوشتن_فایل" "write_file" (S, S) -> B;
    "وجود_دارد" "exists" (S) -> B;
    "پوشه_است" "is_dir" (S) -> B;
    "فهرست_پوشه" "list_dir" (S) -> S;
    "ساخت_پوشه" "make_dir" (S) -> B;
    "اجرای_فرمان" "run_cmd" (S, S, I) -> S;
    "کد_خروج" "exit_code" () -> I;
    "مسیر_ققنوس" "self_exe" () -> S;
    "آرگومان" "arg" (I) -> S;
    "تعداد_آرگومان" "arg_count" () -> I;
    "محیط" "env" (S) -> S;
    "زمان_میلی" "time_ms" () -> I;
    "خواب" "sleep_ms" (I) -> U;
    "خروج" "exit" (I) -> U;
    "نام_فایل" "base_name" (S) -> S;
    "پوشه_والد" "dir_name" (S) -> S;
    "پیوند_مسیر" "join_path" (S, S) -> S;
    "مسیر_کامل" "abs_path" (S) -> S;
    "کپی_فایل" "copy_file" (S, S) -> B;
    "خواندن_بایت" "read_bytes" (S) -> L;
    "نوشتن_بایت" "write_bytes" (S, L) -> B;
    "اجرایی_کن" "set_exec" (S) -> B;
    "پوشه_خانه" "home_dir" () -> S;
    // دیکشنری بومی (تا آمدن نوع Map در فاز ۰۳)
    "دیکشنری_بگذار" "dict_set" (S, S, S) -> U;
    "دیکشنری_بگیر" "dict_get" (S, S) -> S;
    "دیکشنری_دارد" "dict_has" (S, S) -> B;
    "دیکشنری_کلیدها" "dict_keys" (S) -> S;
    "دیکشنری_تعداد" "dict_count" (S) -> I;
    "دیکشنری_پاک" "dict_clear" (S) -> U;
    "دیکشنری_بارگذاری" "dict_load" (S, S) -> I;
    "دیکشنری_ذخیره" "dict_save" (S, S) -> B;
    // رابط گرافیکی
    "پنجره_باز" "win_open" (S, I, I, S) -> B;
    "بوم_باز" "canvas_open" (I, I) -> B;
    "عرض_پنجره" "win_w" () -> I;
    "ارتفاع_پنجره" "win_h" () -> I;
    "رویداد" "next_event" (I) -> S;
    "نمایش_بده" "present" () -> U;
    "مستطیل" "fill_rect" (I, I, I, I, I) -> U;
    "مستطیل_گرد" "fill_rrect" (I, I, I, I, I, I) -> U;
    "قاب_گرد" "stroke_rrect" (I, I, I, I, I, I, I) -> U;
    "درخشش" "glow" (I, I, I, I, I, I, I) -> U;
    "گرادیان" "gradient" (I, I, I, I, I, I, B) -> U;
    "دایره" "fill_circle" (I, I, I, I) -> U;
    "پاره_خط" "draw_line" (I, I, I, I, I, I) -> U;
    "مثلث" "fill_triangle" (I, I, I, I, I, I, I) -> U;
    "لایه_ذخیره" "layer_save" (I) -> U;
    "لایه_بازیابی" "layer_restore" (I) -> B;
    "بارگذاری_تصویر" "load_image" (S) -> I;
    "عرض_تصویر" "image_w" (I) -> I;
    "ارتفاع_تصویر" "image_h" (I) -> I;
    "تصویر" "draw_image" (I, I, I, I, I, I) -> U;
    "متن" "draw_text" (S, I, I, I, I, I) -> I;
    "متن_بازه" "draw_text_range" (S, I, I, I, I, I, I, I) -> U;
    "عرض_متن" "text_width" (S, I, I) -> I;
    "مکان_متن" "caret_x" (S, I, I, I) -> I;
    "اندیس_متن" "hit_index" (S, I, I, I) -> I;
    "برش" "clip" (I, I, I, I) -> U;
    "برش_آزاد" "unclip" () -> U;
    "ذخیره_تصویر" "save_png" (S) -> B;
    "پاک_کردن_بوم" "canvas_clear" (I) -> U;
    "فشرده_پوشه" "zip_dir" (S, S) -> B;
    "کشیدن_پنجره" "win_drag" () -> U;
    "عرض_صفحه" "screen_w" () -> I;
    "ارتفاع_صفحه" "screen_h" () -> I;
    "نشانگر" "set_cursor" (S) -> U;
    "کلیپ_بگذار" "clipboard_set" (S) -> U;
    "کلیپ_بگیر" "clipboard_get" () -> S;
    "کوچک_کردن_پنجره" "win_minimize" () -> U;
    "بزرگ_کردن_پنجره" "win_maximize" () -> U;
}

/// مجوز اجرا برای همه‌ی کسانی که اجازه‌ی خواندن دارند (مثل chmod +x)
#[cfg(unix)]
fn set_exec(path: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(path) {
        Ok(m) => {
            let mode = m.permissions().mode();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode | ((mode & 0o444) >> 2))).is_ok()
        }
        Err(_) => false,
    }
}

#[cfg(not(unix))]
fn set_exec(path: &str) -> bool {
    std::path::Path::new(path).exists()
}

pub fn find(name: &str) -> Option<&'static Sig> {
    SIGS.iter().find(|s| s.en == name)
}

thread_local! {
    static DICTS: RefCell<std::collections::HashMap<String, std::collections::BTreeMap<String, String>>> =
        RefCell::new(std::collections::HashMap::new());
    /// کش مرز خط‌های آخرین رشته (line_at/line_count روی فایل بزرگ O(۱) می‌شوند)
    static LINES: RefCell<(String, Vec<(usize, usize)>)> = const { RefCell::new((String::new(), Vec::new())) };
    static CLIP: RefCell<String> = const { RefCell::new(String::new()) };
    static LAST_EXIT: RefCell<i64> = const { RefCell::new(0) };
    static ARGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

thread_local! {
    /// حد عمق فراخوانی تابع‌های کاربر و بستارها (D-059)؛ با set_recursion_limit عوض می‌شود
    pub static RECURSION_LIMIT: std::cell::Cell<usize> = const { std::cell::Cell::new(20_000) };
}

pub fn set_args(a: Vec<String>) {
    ARGS.with(|x| *x.borrow_mut() = a);
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn lines(s: &str) -> Vec<&str> {
    s.split('\n').collect()
}

fn clampi(i: i64, n: usize) -> usize {
    i.clamp(0, n as i64) as usize
}

fn persian_digits_to_ascii(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '۰'..='۹' => char::from_u32(c as u32 - 0x06F0 + 0x30).unwrap(),
            '٠'..='٩' => char::from_u32(c as u32 - 0x0660 + 0x30).unwrap(),
            _ => c,
        })
        .collect()
}

pub fn call(sig: &Sig, v: Vec<Value>) -> Result<Value, String> {
    use Value as V;
    let s = |i: usize| -> &str {
        match &v[i] {
            V::Str(x) => x.as_str(),
            _ => "",
        }
    };
    let n = |i: usize| -> i64 {
        match &v[i] {
            V::Int(x) => *x,
            _ => 0,
        }
    };
    let b = |i: usize| -> bool { matches!(&v[i], V::Bool(true)) };
    let col = |i: usize| -> u32 { n(i) as u32 };
    Ok(match sig.en {
        "substr" => {
            let c = chars(s(0));
            let a = clampi(n(1), c.len());
            let e = clampi(n(1).saturating_add(n(2)), c.len()).max(a);
            V::Str(c[a..e].iter().collect())
        }
        "find" => {
            let c = chars(s(0));
            let nd = chars(s(1));
            let from = clampi(n(2), c.len());
            let mut r = -1;
            if !nd.is_empty() && nd.len() <= c.len() {
                for i in from..=c.len() - nd.len() {
                    if c[i..i + nd.len()] == nd[..] {
                        r = i as i64;
                        break;
                    }
                }
            }
            V::Int(r)
        }
        "char_at" => V::Str(s(0).chars().nth(n(1).max(0) as usize).map(|c| c.to_string()).unwrap_or_default()),
        "char_code" => V::Int(s(0).chars().next().map(|c| c as i64).unwrap_or(-1)),
        "from_code" => V::Str(char::from_u32(n(0).clamp(0, 0x10ffff) as u32).map(|c| c.to_string()).unwrap_or_default()),
        "line_at" | "line_count" => {
            let text = s(0);
            LINES.with(|c| {
                let mut c = c.borrow_mut();
                if c.1.is_empty() || c.0 != text {
                    let mut v = Vec::new();
                    let mut start = 0;
                    for (i, b) in text.bytes().enumerate() {
                        if b == b'\n' {
                            v.push((start, i));
                            start = i + 1;
                        }
                    }
                    v.push((start, text.len()));
                    *c = (text.to_string(), v);
                }
                if sig.en == "line_count" {
                    V::Int(c.1.len() as i64)
                } else {
                    let i = n(1);
                    if i < 0 || i as usize >= c.1.len() {
                        V::Str(String::new())
                    } else {
                        let (a, b) = c.1[i as usize];
                        V::Str(c.0[a..b].to_string())
                    }
                }
            })
        }
        "set_line" | "insert_line" | "remove_line" => {
            let mut ls: Vec<String> = lines(s(0)).iter().map(|x| x.to_string()).collect();
            let i = n(1);
            match sig.en {
                "set_line" => {
                    if i >= 0 && (i as usize) < ls.len() {
                        ls[i as usize] = s(2).to_string();
                    }
                }
                "insert_line" => {
                    let k = clampi(i, ls.len());
                    ls.insert(k, s(2).to_string());
                }
                _ => {
                    if i >= 0 && (i as usize) < ls.len() && ls.len() > 1 {
                        ls.remove(i as usize);
                    }
                }
            }
            V::Str(ls.join("\n"))
        }
        "part" => V::Str(if s(1).is_empty() {
            String::new()
        } else {
            s(0).split(s(1)).nth(n(2).max(0) as usize).unwrap_or("").to_string()
        }),
        "part_count" => V::Int(if s(1).is_empty() || s(0).is_empty() { 0 } else { s(0).split(s(1)).count() as i64 }),
        "replace" => V::Str(if s(1).is_empty() { s(0).to_string() } else { s(0).replace(s(1), s(2)) }),
        "starts_with" => V::Bool(s(0).starts_with(s(1))),
        "ends_with" => V::Bool(s(0).ends_with(s(1))),
        "contains" => V::Bool(s(0).contains(s(1))),
        "trim" => V::Str(s(0).trim().to_string()),
        "lower" => V::Str(s(0).to_lowercase()),
        "upper" => V::Str(s(0).to_uppercase()),
        "repeat" => V::Str(s(0).repeat(n(1).clamp(0, 1 << 20) as usize)),
        "is_letter" => V::Bool(s(0).chars().next().map(|c| c.is_alphabetic() || c == '_' || c == '\u{200c}').unwrap_or(false)),
        "set_recursion_limit" => {
            RECURSION_LIMIT.with(|l| l.set(n(0).clamp(1, 100_000_000) as usize));
            V::Unit
        }
        "print_err" => {
            use std::io::Write;
            let _ = std::io::stdout().flush();
            eprintln!("{}", s(0));
            V::Unit
        }
        "is_alnum" => V::Bool(s(0).chars().next().map(|c| c.is_alphanumeric()).unwrap_or(false)),
        "is_digit" => V::Bool(s(0).chars().next().map(|c| c.is_ascii_digit() || ('۰'..='۹').contains(&c) || ('٠'..='٩').contains(&c)).unwrap_or(false)),
        "fa_digits" => V::Str(
            s(0).chars().map(|c| if c.is_ascii_digit() { char::from_u32(c as u32 - 0x30 + 0x06F0).unwrap() } else { c }).collect(),
        ),
        "min" => V::Int(n(0).min(n(1))),
        "max" => V::Int(n(0).max(n(1))),
        "abs" => V::Int(n(0).checked_abs().unwrap_or(i64::MAX)),
        // ---- سیستم ----
        "read_file" => V::Str(std::fs::read_to_string(s(0)).unwrap_or_default()),
        "write_file" => V::Bool(std::fs::write(s(0), s(1)).is_ok()),
        "exists" => V::Bool(std::path::Path::new(s(0)).exists()),
        "is_dir" => V::Bool(std::path::Path::new(s(0)).is_dir()),
        "list_dir" => {
            let mut items: Vec<(bool, String)> = match std::fs::read_dir(s(0)) {
                Ok(rd) => rd
                    .flatten()
                    .map(|e| (e.path().is_dir(), e.file_name().to_string_lossy().to_string()))
                    .filter(|(_, n)| !n.starts_with('.'))
                    .collect(),
                Err(_) => Vec::new(),
            };
            items.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            V::Str(items.iter().map(|(d, n)| if *d { format!("{}/", n) } else { n.clone() }).collect::<Vec<_>>().join("\n"))
        }
        "make_dir" => V::Bool(std::fs::create_dir_all(s(0)).is_ok()),
        "run_cmd" => V::Str(run_cmd(s(0), s(1), n(2))),
        "exit_code" => V::Int(LAST_EXIT.with(|x| *x.borrow())),
        "self_exe" => V::Str(std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default()),
        "arg" => V::Str(ARGS.with(|a| a.borrow().get(n(0).max(0) as usize).cloned().unwrap_or_default())),
        "arg_count" => V::Int(ARGS.with(|a| a.borrow().len() as i64)),
        "env" => V::Str(std::env::var(s(0)).unwrap_or_default()),
        "time_ms" => V::Int(
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0),
        ),
        "sleep_ms" => {
            std::thread::sleep(std::time::Duration::from_millis(n(0).clamp(0, 60_000) as u64));
            V::Unit
        }
        "exit" => {
            use std::io::Write;
            let _ = std::io::stdout().flush();
            std::process::exit(n(0).clamp(0, 255) as i32)
        }
        "base_name" => V::Str(
            std::path::Path::new(s(0)).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(),
        ),
        "dir_name" => V::Str(
            std::path::Path::new(s(0)).parent().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(),
        ),
        "join_path" => V::Str(std::path::Path::new(s(0)).join(s(1)).to_string_lossy().to_string()),
        "abs_path" => V::Str(
            std::fs::canonicalize(s(0)).map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| s(0).to_string()),
        ),
        "copy_file" => V::Bool(std::fs::copy(s(0), s(1)).is_ok()),
        "read_bytes" => V::Array(std::rc::Rc::new(
            std::fs::read(s(0)).unwrap_or_default().into_iter().map(|x| V::Int(x as i64)).collect(),
        )),
        "write_bytes" => {
            // هر عضو یک بایت است (۸ بیت پایین)
            let bytes: Vec<u8> = match &v[1] {
                V::Array(xs) => xs.iter().map(|x| if let V::Int(i) = x { *i as u8 } else { 0 }).collect(),
                _ => Vec::new(),
            };
            V::Bool(std::fs::write(s(0), bytes).is_ok())
        }
        "set_exec" => V::Bool(set_exec(s(0))),
        "home_dir" => V::Str(std::env::var("HOME").unwrap_or_default()),
        "dict_set" => {
            let (d, k, val) = (s(0).to_string(), s(1).to_string(), s(2).to_string());
            DICTS.with(|m| m.borrow_mut().entry(d).or_default().insert(k, val));
            V::Unit
        }
        "dict_get" => V::Str(DICTS.with(|m| m.borrow().get(s(0)).and_then(|d| d.get(s(1)).cloned()).unwrap_or_default())),
        "dict_has" => V::Bool(DICTS.with(|m| m.borrow().get(s(0)).map(|d| d.contains_key(s(1))).unwrap_or(false))),
        "dict_keys" => V::Str(DICTS.with(|m| {
            m.borrow().get(s(0)).map(|d| d.keys().cloned().collect::<Vec<_>>().join("\n")).unwrap_or_default()
        })),
        "dict_count" => V::Int(DICTS.with(|m| m.borrow().get(s(0)).map(|d| d.len() as i64).unwrap_or(0))),
        "dict_clear" => {
            DICTS.with(|m| m.borrow_mut().remove(s(0)));
            V::Unit
        }
        // قالب فایل: هر خط key=value؛ خط‌های خالی و # نادیده؛ \n درون مقدار یعنی خط جدید
        "dict_load" => {
            let name = s(0).to_string();
            match std::fs::read_to_string(s(1)) {
                Ok(text) => {
                    let mut n = 0;
                    DICTS.with(|m| {
                        let mut mm = m.borrow_mut();
                        let d = mm.entry(name).or_default();
                        for line in text.lines() {
                            let l = line.trim_start_matches('\u{feff}');
                            if l.trim().is_empty() || l.trim_start().starts_with('#') {
                                continue;
                            }
                            if let Some((k, v)) = l.split_once('=') {
                                d.insert(k.trim().to_string(), v.trim().replace("\\n", "\n"));
                                n += 1;
                            }
                        }
                    });
                    V::Int(n)
                }
                Err(_) => V::Int(-1),
            }
        }
        "dict_save" => {
            let text = DICTS.with(|m| {
                m.borrow()
                    .get(s(0))
                    .map(|d| d.iter().map(|(k, v)| format!("{}={}\n", k, v.replace('\n', "\\n"))).collect::<String>())
                    .unwrap_or_default()
            });
            let path = std::path::Path::new(s(1));
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            V::Bool(std::fs::write(path, text).is_ok())
        }
        // ---- رابط گرافیکی ----
        "win_open" => {
            let icon = if s(3).is_empty() { None } else { Some(s(3)) };
            V::Bool(plat::open(s(0), n(1), n(2), true, icon)?)
        }
        "canvas_open" => V::Bool(plat::open("", n(0), n(1), false, None)?),
        "win_w" => V::Int(plat::with(|p| p.canvas.w as i64)?),
        "win_h" => V::Int(plat::with(|p| p.canvas.h as i64)?),
        "next_event" => V::Str(plat::next_event(n(0))?),
        "present" => {
            plat::with(|p| p.present())??;
            V::Unit
        }
        "fill_rect" => {
            plat::with(|p| p.canvas.fill_rect(n(0) as i32, n(1) as i32, n(2) as i32, n(3) as i32, col(4)))?;
            V::Unit
        }
        "fill_rrect" => {
            plat::with(|p| p.canvas.fill_rrect(n(0) as i32, n(1) as i32, n(2) as i32, n(3) as i32, n(4) as i32, col(5)))?;
            V::Unit
        }
        "stroke_rrect" => {
            plat::with(|p| {
                p.canvas.stroke_rrect(n(0) as i32, n(1) as i32, n(2) as i32, n(3) as i32, n(4) as i32, n(5) as i32, col(6))
            })?;
            V::Unit
        }
        "glow" => {
            plat::with(|p| p.canvas.glow(n(0) as i32, n(1) as i32, n(2) as i32, n(3) as i32, n(4) as i32, n(5) as i32, col(6)))?;
            V::Unit
        }
        "gradient" => {
            plat::with(|p| p.canvas.gradient(n(0) as i32, n(1) as i32, n(2) as i32, n(3) as i32, col(4), col(5), b(6)))?;
            V::Unit
        }
        "fill_circle" => {
            plat::with(|p| p.canvas.fill_circle(n(0) as i32, n(1) as i32, n(2) as i32, col(3)))?;
            V::Unit
        }
        "draw_line" => {
            plat::with(|p| p.canvas.line(n(0) as i32, n(1) as i32, n(2) as i32, n(3) as i32, n(4) as i32, col(5)))?;
            V::Unit
        }
        "fill_triangle" => {
            let pts = vec![(n(0) as f32, n(1) as f32), (n(2) as f32, n(3) as f32), (n(4) as f32, n(5) as f32)];
            plat::with(|p| p.canvas.fill_poly(&[pts], col(6)))?;
            V::Unit
        }
        "layer_save" => {
            let id = n(0).clamp(0, 15) as usize;
            plat::with(|p| p.save_layer(id))?;
            V::Unit
        }
        "layer_restore" => {
            let id = n(0).clamp(0, 15) as usize;
            V::Bool(plat::with(|p| p.restore_layer(id))?)
        }
        "load_image" => {
            let path = s(0).to_string();
            let img = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|d| plat::png::decode(&d));
            match img {
                Ok(im) => V::Int(plat::with(|p| {
                    p.images.push(im);
                    p.images.len() as i64 - 1
                })?),
                Err(_) => V::Int(-1),
            }
        }
        "image_w" | "image_h" => {
            let id = n(0);
            let w = sig.en == "image_w";
            V::Int(plat::with(|p| {
                p.images.get(id.max(0) as usize).map(|im| if w { im.w as i64 } else { im.h as i64 }).unwrap_or(0)
            })?)
        }
        "draw_image" => {
            let id = n(0);
            plat::with(|p| {
                if id >= 0 && (id as usize) < p.images.len() {
                    let img = std::mem::replace(&mut p.images[id as usize], plat::png::Image { w: 0, h: 0, px: Vec::new() });
                    p.canvas.image(&img, n(1) as i32, n(2) as i32, n(3) as i32, n(4) as i32, n(5).clamp(0, 255) as u32);
                    p.images[id as usize] = img;
                }
            })?;
            V::Unit
        }
        "draw_text" => V::Int(plat::with(|p| p.draw_text(s(0), n(1), n(2), n(3), col(4), n(5), 0, usize::MAX))?),
        "draw_text_range" => {
            let (a, e) = (n(6).max(0) as usize, n(7).max(0) as usize);
            plat::with(|p| p.draw_text(s(0), n(1), n(2), n(3), col(4), n(5), a, e))?;
            V::Unit
        }
        "text_width" => V::Int(plat::with(|p| p.layout(s(0), n(1), n(2)).map(|l| l.width.round() as i64).unwrap_or(0))?),
        "caret_x" => V::Int(plat::with(|p| {
            p.layout(s(0), n(2), n(3)).map(|l| l.caret_x(n(1).max(0) as usize).round() as i64).unwrap_or(0)
        })?),
        "hit_index" => V::Int(plat::with(|p| p.layout(s(0), n(2), n(3)).map(|l| l.hit(n(1) as f32) as i64).unwrap_or(0))?),
        "clip" => {
            plat::with(|p| p.canvas.set_clip(n(0) as i32, n(1) as i32, n(2) as i32, n(3) as i32))?;
            V::Unit
        }
        "unclip" => {
            plat::with(|p| p.canvas.unclip())?;
            V::Unit
        }
        "save_png" => {
            let path = s(0).to_string();
            // اگر بوم شفافیت دارد PNG با آلفا ذخیره می‌شود
            V::Bool(plat::with(|p| {
                let c = &p.canvas;
                let bytes = if c.px.iter().any(|v| v >> 24 != 255) {
                    plat::png::encode_rgba(c.w, c.h, &c.px)
                } else {
                    plat::png::encode_rgb(c.w, c.h, &c.px)
                };
                std::fs::write(&path, bytes).is_ok()
            })?)
        }
        "screen_w" | "screen_h" => {
            let w = sig.en == "screen_w";
            // قبل از باز شدن پنجره هم کار می‌کند (اتصال کوتاه به نمایشگر)
            let from_win = plat::with(|p| p.x.as_ref().map(|x| (x.screen_w, x.screen_h))).ok().flatten();
            let dims = from_win.or_else(|| plat::x11::X11::connect().ok().map(|x| (x.screen_w, x.screen_h)));
            let (sw, sh) = dims.unwrap_or((1920, 1080));
            V::Int(if w { sw as i64 } else { sh as i64 })
        }
        "set_cursor" => {
            let name = s(0).to_string();
            plat::with(|p| {
                if let Some(x) = p.x.as_mut() {
                    let _ = x.set_cursor(&name);
                }
            })?;
            V::Unit
        }
        "clipboard_set" => {
            let t = s(0).to_string();
            CLIP.with(|c| *c.borrow_mut() = t.clone());
            plat::with(|p| {
                if let Some(x) = p.x.as_mut() {
                    let _ = x.clipboard_set(&t);
                }
            })?;
            V::Unit
        }
        "clipboard_get" => {
            let from_x = plat::with(|p| p.x.as_mut().map(|x| x.clipboard_get().unwrap_or_default()))?;
            V::Str(match from_x {
                Some(t) => t,
                None => CLIP.with(|c| c.borrow().clone()),
            })
        }
        "canvas_clear" => {
            let c = col(0);
            plat::with(|p| p.canvas.px.iter_mut().for_each(|v| *v = c))?;
            V::Unit
        }
        "zip_dir" => V::Bool(zip_dir(s(0), s(1)).is_ok()),
        "win_drag" | "win_minimize" | "win_maximize" => {
            let w = sig.en;
            plat::with(|p| {
                if let Some(x) = p.x.as_mut() {
                    let _ = match w {
                        "win_drag" => x.start_move(),
                        "win_minimize" => x.minimize(),
                        _ => x.toggle_maximize(),
                    };
                }
            })?;
            V::Unit
        }
        _ => return Err(format!("تابع داخلی «{}» پیاده نشده است", sig.fa)),
    })
}

/// اجرای برنامه با مهلت؛ خروجی استاندارد و خطا با هم برمی‌گردند
fn run_cmd(prog: &str, args: &str, timeout_ms: i64) -> String {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let argv: Vec<&str> = args.split('\n').filter(|a| !a.is_empty()).collect();
    let child = Command::new(persian_digits_to_ascii(prog))
        .args(&argv)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            LAST_EXIT.with(|x| *x.borrow_mut() = -1);
            return crate::i18n::tr(&format!("اجرای «{}» ناموفق بود: {}", prog, e));
        }
    };
    let mut out_pipe = child.stdout.take().unwrap();
    let mut err_pipe = child.stderr.take().unwrap();
    let t1 = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = out_pipe.read_to_end(&mut s);
        s
    });
    let t2 = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = err_pipe.read_to_end(&mut s);
        s
    });
    let start = std::time::Instant::now();
    let limit = std::time::Duration::from_millis(timeout_ms.clamp(1, 600_000) as u64);
    let mut timed_out = false;
    let code = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st.code().unwrap_or(-1) as i64,
            Ok(None) => {
                if start.elapsed() > limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break -2;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err(_) => break -1,
        }
    };
    let mut out = String::from_utf8_lossy(&t1.join().unwrap_or_default()).to_string();
    let err = String::from_utf8_lossy(&t2.join().unwrap_or_default()).to_string();
    out.push_str(&err);
    if timed_out {
        out.push('\n');
        out.push_str(&crate::i18n::tr(&format!("برنامه بعد از {} میلی‌ثانیه متوقف شد (مهلت تمام شد)", timeout_ms)));
    }
    LAST_EXIT.with(|x| *x.borrow_mut() = code);
    out
}

/// فایل zip بدون فشرده‌سازی (روش stored) از همه‌ی فایل‌های یک پوشه؛ مسیرها نسبی و با «/»
fn zip_dir(dir: &str, out: &str) -> Result<(), String> {
    fn walk(base: &std::path::Path, d: &std::path::Path, files: &mut Vec<(String, Vec<u8>)>) -> Result<(), String> {
        let mut entries: Vec<_> = std::fs::read_dir(d).map_err(|e| e.to_string())?.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, files)?;
            } else {
                let rel = p.strip_prefix(base).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
                files.push((rel, std::fs::read(&p).map_err(|e| e.to_string())?));
            }
        }
        Ok(())
    }
    let base = std::path::Path::new(dir);
    let mut files = Vec::new();
    walk(base, base, &mut files)?;
    let mut z: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in &files {
        let off = z.len() as u32;
        let crc = plat::png::crc32(data);
        le32(&mut z, 0x0403_4b50);
        le16(&mut z, 20);
        le16(&mut z, 0x0800); // نام‌ها UTF-8
        le16(&mut z, 0);
        le16(&mut z, 0);
        le16(&mut z, 0x21);
        le32(&mut z, crc);
        le32(&mut z, data.len() as u32);
        le32(&mut z, data.len() as u32);
        le16(&mut z, name.len() as u16);
        le16(&mut z, 0);
        z.extend_from_slice(name.as_bytes());
        z.extend_from_slice(data);
        le32(&mut central, 0x0201_4b50);
        le16(&mut central, 20);
        le16(&mut central, 20);
        le16(&mut central, 0x0800);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0x21);
        le32(&mut central, crc);
        le32(&mut central, data.len() as u32);
        le32(&mut central, data.len() as u32);
        le16(&mut central, name.len() as u16);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le32(&mut central, 0);
        le32(&mut central, off);
        central.extend_from_slice(name.as_bytes());
    }
    let cd_off = z.len() as u32;
    z.extend_from_slice(&central);
    le32(&mut z, 0x0605_4b50);
    le16(&mut z, 0);
    le16(&mut z, 0);
    le16(&mut z, files.len() as u16);
    le16(&mut z, files.len() as u16);
    le32(&mut z, central.len() as u32);
    le32(&mut z, cd_off);
    le16(&mut z, 0);
    if let Some(parent) = std::path::Path::new(out).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(out, z).map_err(|e| e.to_string())
}
