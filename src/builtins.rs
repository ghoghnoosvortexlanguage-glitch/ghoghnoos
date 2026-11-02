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
    pub params: &'static [Type],
    pub ret: Type,
}

macro_rules! sigs {
    ($( $fa:literal $en:literal ( $($p:ident),* ) -> $r:ident ;)*) => {
        pub const SIGS: &[Sig] = &[ $( Sig { fa: $fa, en: $en, params: &[$($p),*], ret: $r } ),* ];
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
    "تکرار" "repeat" (S, I) -> S;
    "حرف_است" "is_letter" (S) -> B;
    "رقم_است" "is_digit" (S) -> B;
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
    "نام_فایل" "base_name" (S) -> S;
    "پوشه_والد" "dir_name" (S) -> S;
    "پیوند_مسیر" "join_path" (S, S) -> S;
    "مسیر_کامل" "abs_path" (S) -> S;
    "کپی_فایل" "copy_file" (S, S) -> B;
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
    "کشیدن_پنجره" "win_drag" () -> U;
    "عرض_صفحه" "screen_w" () -> I;
    "ارتفاع_صفحه" "screen_h" () -> I;
    "نشانگر" "set_cursor" (S) -> U;
    "کلیپ_بگذار" "clipboard_set" (S) -> U;
    "کلیپ_بگیر" "clipboard_get" () -> S;
    "کوچک_کردن_پنجره" "win_minimize" () -> U;
    "بزرگ_کردن_پنجره" "win_maximize" () -> U;
}

pub fn find(name: &str) -> Option<&'static Sig> {
    SIGS.iter().find(|s| s.en == name)
}

thread_local! {
    static DICTS: RefCell<std::collections::HashMap<String, std::collections::BTreeMap<String, String>>> =
        RefCell::new(std::collections::HashMap::new());
    static CLIP: RefCell<String> = const { RefCell::new(String::new()) };
    static LAST_EXIT: RefCell<i64> = const { RefCell::new(0) };
    static ARGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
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
        "line_at" => V::Str(lines(s(0)).get(n(1).max(0) as usize).map(|x| x.to_string()).unwrap_or_default()),
        "line_count" => V::Int(lines(s(0)).len() as i64),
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
        "repeat" => V::Str(s(0).repeat(n(1).clamp(0, 1 << 20) as usize)),
        "is_letter" => V::Bool(s(0).chars().next().map(|c| c.is_alphabetic() || c == '_' || c == '\u{200c}').unwrap_or(false)),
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
            V::Bool(plat::with(|p| std::fs::write(&path, plat::png::encode_rgb(p.canvas.w, p.canvas.h, &p.canvas.px)).is_ok())?)
        }
        "screen_w" | "screen_h" => {
            let w = sig.en == "screen_w";
            V::Int(plat::with(|p| match p.x.as_ref() {
                Some(x) => if w { x.screen_w as i64 } else { x.screen_h as i64 },
                None => if w { 1920 } else { 1080 },
            })?)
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
            return format!("اجرای «{}» ناموفق بود: {}", prog, e);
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
        out.push_str(&format!("\nبرنامه بعد از {} میلی‌ثانیه متوقف شد (مهلت تمام شد)", timeout_ms));
    }
    LAST_EXIT.with(|x| *x.borrow_mut() = code);
    out
}
