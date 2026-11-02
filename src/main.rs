mod asm;
mod ast;
mod builtins;
mod check;
mod codegen;
mod elf;
mod i18n;
mod interp;
mod lexer;
mod parser;
mod plat;

use std::env;
use std::fs;

const VERSION: &str = "0.3.0 (stage 1.5: native heap and strings)";

fn compile(src: &str) -> Result<ast::Program, String> {
    let toks = lexer::lex(src)?;
    let mut p = parser::Parser::new(toks);
    let prog = p.parse_program()?;
    check::check_program(&prog)?;
    Ok(prog)
}

fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("نمی‌توان فایل «{}» را خواند: {}", path, e))
}

fn usage() {
    let t = i18n::tr;
    println!("Qoqnoos {}", VERSION);
    println!();
    println!("{}", t("استفاده:"));
    let rows = [
        ("qoqnoos run <file.qq>", "بررسی نوع و اجرا با مفسر"),
        ("qoqnoos build <file.qq> [-o out]", "ساخت فایل اجرایی بومی (Linux x86-64)"),
        ("qoqnoos check <file.qq>", "فقط بررسی نحو و نوع"),
        ("qoqnoos tokens <file.qq>", "نمایش توکن‌ها"),
        ("qoqnoos ast <file.qq>", "نمایش درخت نحو"),
        ("qoqnoos builtins", "فهرست توابع داخلی"),
        ("qoqnoos version", "نمایش نسخه"),
    ];
    for (c, d) in rows {
        println!("  {:<34} {}", c, t(d));
    }
    println!();
    println!("{}", t("گزینه‌ها:"));
    println!("  {:<34} {}", "--lang <code>", t("زبان پیام‌ها: یکی از ۳۰ کد زبان (پیش‌فرض: QQ_LANG یا fa)"));
    println!("  {:<34} {}", "--diag=lines", t("خطاها به شکل error:LINE: پیام (برای ابزارها و محیط)"));
    println!("  {}", i18n::codes().join(" "));
}

thread_local! {
    static DIAG_LINES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// چاپ خطا: ترجمه به زبان انتخاب‌شده؛ در حالت --diag=lines به شکل «error:LINE: پیام» برای ابزارها
fn report(e: &str) {
    if DIAG_LINES.with(|d| d.get()) {
        // پیشوندهای پیام‌های فارسی کد منبع، فقط برای تشخیص شماره‌ی خط (نه پیام)
        for (prefix, kind) in [("خطا [خط ", "error"), ("خطای زمان اجرا [خط ", "runtime-error")] { // i18n-ignore
            if let Some(rest) = e.strip_prefix(prefix) {
                if let Some((n, inner)) = rest.split_once("]: ") {
                    eprintln!("{}:{}: {}", kind, n, i18n::tr(inner));
                    return;
                }
            }
        }
        eprintln!("error:0: {}", i18n::tr(e));
    } else {
        eprintln!("{}", i18n::tr(e));
    }
}

/// گزینه‌های سراسری (--lang، --diag=lines) پیش از نام فایل برداشته می‌شوند
fn take_global_flags(args: Vec<String>) -> Result<Vec<String>, String> {
    let lang = std::env::var("QQ_LANG").unwrap_or_default();
    if !lang.is_empty() && !i18n::set_lang(&lang) {
        i18n::set_lang("fa");
    }
    let mut out = Vec::new();
    let mut i = 0;
    let mut positional = 0;
    while i < args.len() {
        let a = &args[i];
        // تا رسیدن به نام فایل (آرگومان سوم) گزینه‌ها پذیرفته می‌شوند؛ بعد از آن به برنامه می‌رسند
        if positional < 3 && a == "--lang" && i + 1 < args.len() {
            let code = args[i + 1].clone();
            if !i18n::set_lang(&code) {
                return Err(format!("زبان «{}» پشتیبانی نمی‌شود؛ زبان‌ها: {}", code, i18n::codes().join(" ")));
            }
            i += 2;
            continue;
        }
        if positional < 3 && a == "--diag=lines" {
            DIAG_LINES.with(|d| d.set(true));
            i += 1;
            continue;
        }
        out.push(a.clone());
        positional += 1;
        i += 1;
    }
    Ok(out)
}

fn output_path(args: &[String]) -> String {
    let mut i = 3;
    while i < args.len() {
        if args[i] == "-o" && i + 1 < args.len() {
            return args[i + 1].clone();
        }
        i += 1;
    }
    let p = std::path::Path::new(&args[2]).with_extension("");
    let s = p.to_string_lossy().to_string();
    if s == args[2] {
        format!("{}.bin", s)
    } else {
        s
    }
}

fn write_exe(path: &str, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("نوشتن «{}» ناموفق بود: {}", path, e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perm = fs::metadata(path)
            .map_err(|e| format!("خواندن مجوزها ناموفق بود: {}", e))?
            .permissions();
        perm.set_mode(0o755);
        fs::set_permissions(path, perm).map_err(|e| format!("تنظیم مجوز اجرا ناموفق بود: {}", e))?;
    }
    Ok(())
}

fn real_main(args: Vec<String>) -> i32 {
    let args = match take_global_flags(args) {
        Ok(a) => a,
        Err(e) => {
            report(&e);
            return 2;
        }
    };
    if args.len() < 2 {
        usage();
        return 0;
    }
    let cmd = args[1].as_str();
    if cmd == "version" || cmd == "--version" {
        println!("qoqnoos {}", VERSION);
        return 0;
    }
    if cmd == "builtins" {
        // فهرست نام توابع داخلی (برای ابزارها، مثل رنگ‌آمیزی اکستنشن VS Code)
        println!("print\nlen\nstr\nint\nfloat");
        for s in builtins::SIGS {
            println!("{}", s.en);
        }
        return 0;
    }
    if cmd == "help" || cmd == "--help" || cmd == "-h" {
        usage();
        return 0;
    }
    if args.len() < 3 {
        report("خطا: مسیر فایل داده نشده است");
        usage();
        return 2;
    }
    let src = match read(&args[2]) {
        Ok(s) => s,
        Err(e) => {
            report(&e);
            return 2;
        }
    };
    match cmd {
        "tokens" => match lexer::lex(&src) {
            Ok(toks) => {
                for t in toks {
                    println!("{:>4}  {:?}", t.line, t.tok);
                }
                0
            }
            Err(e) => {
                report(&e);
                1
            }
        },
        "ast" => match compile(&src) {
            Ok(p) => {
                println!("{:#?}", p);
                0
            }
            Err(e) => {
                report(&e);
                1
            }
        },
        "check" => match compile(&src) {
            Ok(_) => {
                println!("{}", i18n::tr("درست است: خطایی پیدا نشد"));
                0
            }
            Err(e) => {
                report(&e);
                1
            }
        },
        "run" => match compile(&src) {
            Ok(p) => match {
                // آرگومان‌های بعد از نام فایل به برنامه می‌رسند؛ آرگومان ۰ مسیر فایل است
                builtins::set_args(args[2..].to_vec());
                interp::run(&p)
            } {
                Ok(()) => 0,
                Err(e) => {
                    report(&e);
                    1
                }
            },
            Err(e) => {
                report(&e);
                1
            }
        },
        "build" => {
            let prog = match compile(&src) {
                Ok(p) => p,
                Err(e) => {
                    report(&e);
                    return 1;
                }
            };
            match codegen::generate(&prog) {
                Ok((code, data)) => {
                    let out = output_path(&args);
                    let bytes = elf::build_elf(&code, &data);
                    match write_exe(&out, &bytes) {
                        Ok(()) => {
                            println!("{}", i18n::tr(&format!("ساخته شد: {} ({} بایت)", out, bytes.len())));
                            0
                        }
                        Err(e) => {
                            report(&e);
                            1
                        }
                    }
                }
                Err(e) => {
                    report(&e);
                    if e.starts_with(codegen::UNSUP) {
                        3
                    } else {
                        1
                    }
                }
            }
        }
        _ => {
            report(&format!("دستور ناشناخته: {}", cmd));
            usage();
            2
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    // اجرای مفسر روی ریسه‌ای با پشته‌ی بزرگ برای بازگشت عمیق
    let handle = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || real_main(args))
        .expect("ساخت ریسه ناموفق بود");
    let code = handle.join().unwrap_or(101);
    std::process::exit(code);
}
