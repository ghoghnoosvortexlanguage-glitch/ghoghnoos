mod asm;
mod ast;
mod builtins;
mod check;
mod codegen;
mod elf;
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
    println!("ققنوس (Qoqnoos) {}", VERSION);
    println!();
    println!("استفاده:");
    println!("  qoqnoos run <file.qq>              بررسی نوع و اجرا با مفسر");
    println!("  qoqnoos build <file.qq> [-o out]   ساخت فایل اجرایی بومی (Linux x86-64)");
    println!("  qoqnoos check <file.qq>            فقط بررسی نحو و نوع");
    println!("  qoqnoos tokens <file.qq>           نمایش توکن‌ها");
    println!("  qoqnoos ast <file.qq>              نمایش درخت نحو");
    println!("  qoqnoos builtins                   فهرست توابع داخلی");
    println!("  qoqnoos version                    نمایش نسخه");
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
        eprintln!("خطا: مسیر فایل داده نشده است");
        usage();
        return 2;
    }
    let src = match read(&args[2]) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}", e);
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
                eprintln!("{}", e);
                1
            }
        },
        "ast" => match compile(&src) {
            Ok(p) => {
                println!("{:#?}", p);
                0
            }
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "check" => match compile(&src) {
            Ok(_) => {
                println!("درست است: خطایی پیدا نشد");
                0
            }
            Err(e) => {
                eprintln!("{}", e);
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
                    eprintln!("{}", e);
                    1
                }
            },
            Err(e) => {
                eprintln!("{}", e);
                1
            }
        },
        "build" => {
            let prog = match compile(&src) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{}", e);
                    return 1;
                }
            };
            match codegen::generate(&prog) {
                Ok((code, data)) => {
                    let out = output_path(&args);
                    let bytes = elf::build_elf(&code, &data);
                    match write_exe(&out, &bytes) {
                        Ok(()) => {
                            println!("ساخته شد: {} ({} بایت)", out, bytes.len());
                            0
                        }
                        Err(e) => {
                            eprintln!("{}", e);
                            1
                        }
                    }
                }
                Err(e) => {
                    eprintln!("{}", e);
                    if e.starts_with(codegen::UNSUP) {
                        3
                    } else {
                        1
                    }
                }
            }
        }
        _ => {
            eprintln!("دستور ناشناخته: {}", cmd);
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
