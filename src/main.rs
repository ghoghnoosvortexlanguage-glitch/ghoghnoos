mod asm;
mod ast;
mod builtins;
mod bundle;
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

/// شماره‌ی خط ماژول‌ها: k * LINE_BASE + خط (k = شماره‌ی فایل؛ ۰ فایل اصلی)
const LINE_BASE: usize = 1_000_000;

thread_local! {
    static FILES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// «[خط 2000012]» -> «[خط geometry.qq:12]» برای خطاهای درون ماژول‌ها
fn fix_lines(e: &str) -> String {
    let marker = "[خط "; // i18n-ignore
    let mut out = String::new();
    let mut rest = e;
    while let Some(at) = rest.find(marker) {
        out.push_str(&rest[..at + marker.len()]);
        rest = &rest[at + marker.len()..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        let n: usize = digits.parse().unwrap_or(0);
        if n >= LINE_BASE {
            let name = FILES.with(|f| f.borrow().get(n / LINE_BASE).cloned().unwrap_or_default());
            out.push_str(&format!("{}:{}", name, n % LINE_BASE));
        } else {
            out.push_str(&digits);
        }
        rest = &rest[digits.len()..];
    }
    out.push_str(rest);
    out
}

fn parse_file(src: &str, index: usize) -> Result<ast::Program, String> {
    let fix = |e: String| -> String {
        if index == 0 {
            return e;
        }
        // خطاهای lexer/parser ماژول: شماره‌ی خط را با نام فایل نشان بده
        let name = FILES.with(|f| f.borrow().get(index).cloned().unwrap_or_default());
        e.replacen("[خط ", &format!("[خط {}:", name), 1) // i18n-ignore
    };
    let mut toks = lexer::lex(src).map_err(fix)?;
    for t in &mut toks {
        t.line += index * LINE_BASE;
    }
    let mut p = parser::Parser::new(toks);
    p.parse_program().map_err(|e| fix_lines(&e))
}

/// برنامه‌ی اصلی و همه‌ی ماژول‌های واردشده (هر فایل فقط یک بار)
fn load_program(src: &str, path: &str) -> Result<ast::Program, String> {
    use std::path::{Path, PathBuf};
    let main_path = Path::new(path);
    FILES.with(|f| *f.borrow_mut() = vec![main_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()]);
    let mut prog = parse_file(src, 0)?;
    let root_dir: PathBuf = main_path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut loaded = vec![fs::canonicalize(main_path).unwrap_or_else(|_| main_path.to_path_buf())];
    let mut queue: Vec<(Vec<String>, usize, PathBuf)> =
        prog.imports.iter().map(|(s, l)| (s.clone(), *l, root_dir.clone())).collect();
    while let Some((segs, line, dir)) = queue.pop() {
        let file = dir.join(format!("{}.qq", segs.join("/")));
        let canon = fs::canonicalize(&file).unwrap_or_else(|_| file.clone());
        if loaded.contains(&canon) {
            continue;
        }
        let name = segs.join(".");
        let text = bundle::read_source(&file).map_err(|_| {
            let msg = format!("ماژول «{}» پیدا نشد (فایل {})", name, file.display());
            fix_lines(&format!("خطا [خط {}]: {}", line, msg))
        })?;
        loaded.push(canon);
        let index = FILES.with(|f| {
            let mut f = f.borrow_mut();
            let rel = file.strip_prefix(&root_dir).unwrap_or(&file).to_string_lossy().to_string();
            f.push(rel);
            f.len() - 1
        });
        let m = parse_file(&text, index)?;
        if let Some(first) = m.main.first() {
            let l = match first {
                ast::Stmt::Let { line, .. } | ast::Stmt::Assign { line, .. } | ast::Stmt::If { line, .. } => *line,
                ast::Stmt::Expr(_, line) => *line,
                _ => index * LINE_BASE,
            };
            let msg = format!("ماژول «{}» فقط می‌تواند تعریف داشته باشد (fn، struct، enum، global، import)", name);
            return Err(fix_lines(&format!("خطا [خط {}]: {}", l, msg)));
        }
        let mdir = file.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        for (s, l) in &m.imports {
            queue.push((s.clone(), *l, mdir.clone()));
        }
        // سراسری‌های ماژول پیش از سراسری‌های واردکننده مقدار می‌گیرند
        let mut globals = m.globals;
        globals.extend(prog.globals);
        prog.globals = globals;
        prog.structs.extend(m.structs);
        prog.enums.extend(m.enums);
        prog.funcs.extend(m.funcs);
    }
    Ok(prog)
}

fn compile(src: &str, path: &str) -> Result<ast::Program, String> {
    let prog = load_program(src, path)?;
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
    let fixed = fix_lines(e);
    let e = fixed.as_str();
    if DIAG_LINES.with(|d| d.get()) {
        // پیشوندهای پیام‌های فارسی کد منبع، فقط برای تشخیص شماره‌ی خط (نه پیام)
        for (prefix, kind) in [("خطا [خط ", "error"), ("خطای زمان اجرا [خط ", "runtime-error")] { // i18n-ignore
            if let Some(rest) = e.strip_prefix(prefix) {
                if let Some((n, inner)) = rest.split_once("]: ") {
                    if n.contains(':') {
                        // خطا در ماژول دیگر: خط ۰ برای ابزار، نام فایل کنار پیام
                        eprintln!("{}:0: {} ({})", kind, i18n::tr(inner), n);
                    } else {
                        eprintln!("{}:{}: {}", kind, n, i18n::tr(inner));
                    }
                    return;
                }
            }
        }
        eprintln!("error:0: {}", i18n::tr(e));
    } else {
        eprintln!("{}", i18n::tr(e));
    }
}

thread_local! {
    /// گزینه‌های build که پیش از نام فایل آمده‌اند
    static BUILD_FLAGS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn build_flag(args: &[String], f: &str) -> bool {
    args.iter().any(|a| a == f) || BUILD_FLAGS.with(|b| b.borrow().iter().any(|a| a == f))
}

/// گزینه‌های سراسری (--lang، --diag=lines، --native-only، --bundle) پیش از نام فایل برداشته می‌شوند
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
        if positional < 3 && (a == "--native-only" || a == "--bundle") {
            BUILD_FLAGS.with(|f| f.borrow_mut().push(a.clone()));
            i += 1;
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

/// اجرای برنامه‌ی درون بسته‌ی خودبسنده
fn run_bundled(main: &str, args: &[String]) -> i32 {
    let lang = std::env::var("QQ_LANG").unwrap_or_default();
    if !lang.is_empty() {
        i18n::set_lang(&lang);
    }
    let src = match bundle::read_source(std::path::Path::new(main)) {
        Ok(s) => s,
        Err(e) => {
            report(&format!("نمی‌توان فایل «{}» را خواند: {}", main, e));
            return 2;
        }
    };
    match compile(&src, main) {
        Ok(p) => {
            let mut a = vec![main.to_string()];
            a.extend(args.iter().skip(1).cloned());
            builtins::set_args(a);
            match interp::run(&p) {
                Ok(()) => 0,
                Err(e) => {
                    report(&e);
                    1
                }
            }
        }
        Err(e) => {
            report(&e);
            1
        }
    }
}

fn real_main(args: Vec<String>) -> i32 {
    if let Some(main) = bundle::detect() {
        return run_bundled(&main, &args);
    }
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
        for s in builtins::SIGS.iter() {
            println!("{}", s.en);
        }
        return 0;
    }
    if cmd == "builtins-sig" {
        // امضای توابع داخلی (برای کامپایلر خودمیزبان و هم‌خوانی جدولش با بذر)
        for s in builtins::SIGS.iter() {
            let ps: Vec<String> = s.params.iter().map(|t| t.name()).collect();
            println!("{} ({}) -> {}", s.en, ps.join(", "), s.ret.name());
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
        // فقط تجزیه (بدون ماژول و بررسی نوع)؛ برای مقایسه با parser خودمیزبان
        "parse" => match lexer::lex(&src).and_then(|t| parser::Parser::new(t).parse_program()) {
            Ok(p) => {
                println!("{:#?}", p);
                0
            }
            Err(e) => {
                report(&e);
                1
            }
        },
        "ast" => match compile(&src, &args[2]) {
            Ok(p) => {
                println!("{:#?}", p);
                0
            }
            Err(e) => {
                report(&e);
                1
            }
        },
        "check" => match compile(&src, &args[2]) {
            Ok(_) => {
                println!("{}", i18n::tr("درست است: خطایی پیدا نشد"));
                0
            }
            Err(e) => {
                report(&e);
                1
            }
        },
        "run" => match compile(&src, &args[2]) {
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
            let native_only = build_flag(&args, "--native-only");
            let force_bundle = build_flag(&args, "--bundle");
            // مسیر کامل برنامه تا بسته از هر پوشه‌ای اجرا شود و arg(0) به منبع اصلی اشاره کند
            let main_abs = fs::canonicalize(&args[2]).map(|p| p.to_string_lossy().to_string()).unwrap_or(args[2].clone());
            bundle::start_recording(&main_abs, &src);
            let prog = match compile(&src, &main_abs) {
                Ok(p) => p,
                Err(e) => {
                    report(&e);
                    return 1;
                }
            };
            let files = bundle::take_recording();
            let native = if force_bundle { Err(format!("{}: --bundle", codegen::UNSUP)) } else { codegen::generate(&prog, &main_abs) };
            if let Err(e) = &native {
                if e.starts_with(codegen::UNSUP) && !native_only {
                    // کامپایل بومی کامل هنوز ممکن نیست: بسته‌ی خودبسنده (runtime ققنوس + برنامه)
                    let out = output_path(&args);
                    return match bundle::build(&main_abs, &files).and_then(|b| write_exe(&out, &b).map(|_| b.len())) {
                        Ok(n) => {
                            println!(
                                "{}",
                                i18n::tr(&format!("ساخته شد: {} ({} بایت، بسته‌ی خودبسنده: runtime ققنوس + برنامه)", out, n))
                            );
                            0
                        }
                        Err(e) => {
                            report(&e);
                            1
                        }
                    };
                }
            }
            match native {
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
