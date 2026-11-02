use crate::asm::*;
use crate::ast::BinOp as B;
use crate::ast::*;
use crate::elf::{BASE, HEADERS};
use std::collections::HashMap;

pub const UNSUP: &str = "پشتیبانی‌نشده";

fn unsup<T>(what: &str) -> Result<T, String> {
    Err(format!(
        "{}: {} هنوز در backend بومی پشتیبانی نمی‌شود (با دستور run اجرا کنید)",
        UNSUP, what
    ))
}

fn internal<T>(what: &str) -> Result<T, String> {
    Err(format!("خطای داخلی کدساز: {}", what))
}

#[derive(Clone)]
struct FnInfo {
    label: usize,
    params: Vec<Type>,
    ret: Type,
}

struct Gen {
    a: Asm,
    data: Vec<u8>,
    strs: HashMap<String, usize>,
    funcs: HashMap<String, FnInfo>,
    scopes: Vec<HashMap<String, (i32, Type)>>,
    nslots: i32,
    loops: Vec<(usize, usize)>, // (continue, break)
    epilogue: usize,
    l_print_int: usize,
    l_print_str: usize,
    l_print_bool: usize,
    l_newline: usize,
    l_space: usize,
    l_ovf: usize,
    l_div0: usize,
    l_fail: usize,
    l_str_concat: usize,
    l_str_eq: usize,
    l_int_to_str: usize,
    l_bool_str: usize,
    l_oom: usize,
}

fn cc_for(op: BinOp) -> u8 {
    match op {
        B::Eq => SETE,
        B::Ne => SETNE,
        B::Lt => SETL,
        B::Le => SETLE,
        B::Gt => SETG,
        _ => SETGE,
    }
}

fn check_type_supported(t: &Type) -> Result<(), String> {
    if *t == Type::Float {
        return unsup("نوع Float");
    }
    if !t.is_primitive() {
        return unsup("struct، enum، match، فهرست و Map (فعلاً فقط در مفسر)");
    }
    Ok(())
}

pub fn generate(p: &Program) -> Result<(Vec<u8>, Vec<u8>), String> {
    if !p.globals.is_empty() {
        return unsup("متغیر سراسری (فعلاً فقط در مفسر)");
    }
    if !p.structs.is_empty() || !p.enums.is_empty() {
        return unsup("struct، enum، match، فهرست و Map (فعلاً فقط در مفسر)");
    }
    let mut a = Asm::new();
    let l_print_int = a.new_label();
    let l_print_str = a.new_label();
    let l_print_bool = a.new_label();
    let l_newline = a.new_label();
    let l_space = a.new_label();
    let l_ovf = a.new_label();
    let l_div0 = a.new_label();
    let l_fail = a.new_label();
    let l_str_concat = a.new_label();
    let l_str_eq = a.new_label();
    let l_int_to_str = a.new_label();
    let l_bool_str = a.new_label();
    let l_oom = a.new_label();
    let mut g = Gen {
        a,
        data: Vec::new(),
        strs: HashMap::new(),
        funcs: HashMap::new(),
        scopes: vec![HashMap::new()],
        nslots: 0,
        loops: Vec::new(),
        epilogue: 0,
        l_print_int,
        l_print_str,
        l_print_bool,
        l_newline,
        l_space,
        l_ovf,
        l_div0,
        l_fail,
        l_str_concat,
        l_str_eq,
        l_int_to_str,
        l_bool_str,
        l_oom,
    };

    for f in &p.funcs {
        for q in &f.params {
            check_type_supported(&q.ty)?;
        }
        check_type_supported(&f.ret)?;
        let l = g.a.new_label();
        g.funcs.insert(
            f.name.clone(),
            FnInfo {
                label: l,
                params: f.params.iter().map(|q| q.ty.clone()).collect(),
                ret: f.ret.clone(),
            },
        );
    }

    // برنامه‌ی اصلی (نقطه‌ی شروع فایل)
    g.gen_heap_init();
    g.a.mov_rbp_rsp();
    let pos = g.a.sub_rsp_imm32(0);
    g.gen_stmts(&p.main)?;
    g.a.patch_u32(pos, (g.nslots * 8) as u32);
    g.a.raw(&[0x31, 0xFF]); // xor edi, edi
    g.a.raw(&[0xB8, 0x3C, 0, 0, 0]); // mov eax, 60
    g.a.syscall(); // exit(0)

    for f in &p.funcs {
        g.gen_func(f)?;
    }
    g.gen_runtime();
    g.gen_str_runtime();
    g.finish()
}

impl Gen {
    fn finish(mut self) -> Result<(Vec<u8>, Vec<u8>), String> {
        self.a.finish()?;
        let code_len = self.a.code.len();
        let fixups = self.a.data_fixups.clone();
        for (pos, off) in fixups {
            let addr = BASE + HEADERS as u64 + code_len as u64 + off as u64;
            self.a.code[pos..pos + 8].copy_from_slice(&addr.to_le_bytes());
        }
        Ok((self.a.code, self.data))
    }

    /// رشته در بخش داده: [طول بایت: 8][طول نویسه: 8][بایت‌ها]
    fn intern(&mut self, s: &str) -> usize {
        if let Some(&off) = self.strs.get(s) {
            return off;
        }
        let off = self.data.len();
        self.data.extend_from_slice(&(s.len() as u64).to_le_bytes());
        self.data
            .extend_from_slice(&(s.chars().count() as u64).to_le_bytes());
        self.data.extend_from_slice(s.as_bytes());
        self.strs.insert(s.to_string(), off);
        off
    }

    fn alloc_slot(&mut self) -> i32 {
        self.nslots += 1;
        -8 * self.nslots
    }

    fn lookup(&self, name: &str) -> Option<(i32, Type)> {
        self.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    fn gen_func(&mut self, f: &Func) -> Result<(), String> {
        let label = self.funcs[&f.name].label;
        self.a.bind(label);
        self.a.push_rbp();
        self.a.mov_rbp_rsp();
        let pos = self.a.sub_rsp_imm32(0);
        let n = f.params.len();
        let mut m = HashMap::new();
        for (i, q) in f.params.iter().enumerate() {
            m.insert(q.name.clone(), (16 + 8 * ((n - 1 - i) as i32), q.ty.clone()));
        }
        self.scopes = vec![m];
        self.nslots = 0;
        self.loops.clear();
        self.epilogue = self.a.new_label();
        self.gen_stmts(&f.body)?;
        let ep = self.epilogue;
        self.a.bind(ep);
        self.a.mov_rsp_rbp();
        self.a.pop_rbp();
        self.a.ret();
        self.a.patch_u32(pos, (self.nslots * 8) as u32);
        Ok(())
    }

    fn gen_stmts(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        for s in stmts {
            self.gen_stmt(s)?;
        }
        Ok(())
    }

    fn gen_block(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        self.scopes.push(HashMap::new());
        let r = self.gen_stmts(stmts);
        self.scopes.pop();
        r
    }

    fn gen_stmt(&mut self, s: &Stmt) -> Result<(), String> {
        match s {
            Stmt::AssignPath { .. } | Stmt::ForEach { .. } | Stmt::Match { .. } => unsup("struct، enum، match، فهرست و Map (فعلاً فقط در مفسر)"),
            Stmt::Let { name, value, .. } => {
                let t = self.gen_expr(value)?;
                let off = self.alloc_slot();
                self.a.store_rbp_rax(off);
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(name.clone(), (off, t));
                Ok(())
            }
            Stmt::Assign { name, value, .. } => {
                self.gen_expr(value)?;
                match self.lookup(name) {
                    Some((off, _)) => {
                        self.a.store_rbp_rax(off);
                        Ok(())
                    }
                    None => internal("متغیر پیدا نشد"),
                }
            }
            Stmt::Expr(e, _) => {
                self.gen_expr(e)?;
                Ok(())
            }
            Stmt::If { branches, else_body, .. } => {
                let end = self.a.new_label();
                for (c, b) in branches {
                    self.gen_expr(c)?;
                    self.a.test_rax_rax();
                    let next = self.a.new_label();
                    self.a.jcc(JE, next);
                    self.gen_block(b)?;
                    self.a.jmp(end);
                    self.a.bind(next);
                }
                if let Some(b) = else_body {
                    self.gen_block(b)?;
                }
                self.a.bind(end);
                Ok(())
            }
            Stmt::While { cond, body, .. } => {
                let top = self.a.new_label();
                let end = self.a.new_label();
                self.a.bind(top);
                self.gen_expr(cond)?;
                self.a.test_rax_rax();
                self.a.jcc(JE, end);
                self.loops.push((top, end));
                let r = self.gen_block(body);
                self.loops.pop();
                r?;
                self.a.jmp(top);
                self.a.bind(end);
                Ok(())
            }
            Stmt::For { var, start, end, body, .. } => {
                self.gen_expr(start)?;
                let var_off = self.alloc_slot();
                self.a.store_rbp_rax(var_off);
                self.gen_expr(end)?;
                let end_off = self.alloc_slot();
                self.a.store_rbp_rax(end_off);
                let top = self.a.new_label();
                let cont = self.a.new_label();
                let done = self.a.new_label();
                self.a.bind(top);
                self.a.load_rax_rbp(var_off);
                self.a.load_rcx_rbp(end_off);
                self.a.cmp_rax_rcx();
                self.a.jcc(JGE, done);
                let mut m = HashMap::new();
                m.insert(var.clone(), (var_off, Type::Int));
                self.scopes.push(m);
                self.loops.push((cont, done));
                let r = self.gen_block(body);
                self.loops.pop();
                self.scopes.pop();
                r?;
                self.a.bind(cont);
                self.a.load_rax_rbp(var_off);
                self.a.add_rax_1();
                self.a.store_rbp_rax(var_off);
                self.a.jmp(top);
                self.a.bind(done);
                Ok(())
            }
            Stmt::Return(e, _) => {
                if let Some(x) = e {
                    self.gen_expr(x)?;
                }
                let ep = self.epilogue;
                self.a.jmp(ep);
                Ok(())
            }
            Stmt::Break(_) => match self.loops.last() {
                Some(&(_, brk)) => {
                    self.a.jmp(brk);
                    Ok(())
                }
                None => internal("break خارج از حلقه"),
            },
            Stmt::Continue(_) => match self.loops.last() {
                Some(&(cont, _)) => {
                    self.a.jmp(cont);
                    Ok(())
                }
                None => internal("continue خارج از حلقه"),
            },
        }
    }

    fn gen_divrem(&mut self, is_rem: bool) {
        let l_div0 = self.l_div0;
        let l_ovf = self.l_ovf;
        self.a.test_rcx_rcx();
        self.a.jcc(JE, l_div0);
        let neg1 = self.a.new_label();
        let done = self.a.new_label();
        self.a.cmp_rcx_m1();
        self.a.jcc(JE, neg1);
        self.a.cqo();
        self.a.idiv_rcx();
        if is_rem {
            self.a.mov_rax_rdx();
        }
        self.a.jmp(done);
        self.a.bind(neg1);
        if is_rem {
            self.a.xor_eax_eax();
        } else {
            self.a.neg_rax();
            self.a.jcc(JO, l_ovf);
        }
        self.a.bind(done);
    }

    fn gen_expr(&mut self, e: &Expr) -> Result<Type, String> {
        match e {
            Expr::Lambda(..) | Expr::Try(..) => unsup("Option، Result، تابع بی‌نام و |> (فعلاً فقط در مفسر)"),
            Expr::CallNamed(..) | Expr::Array(..) | Expr::MapLit(..) | Expr::Index(..) | Expr::Field(..) | Expr::Method(..) => unsup("struct، enum، match، فهرست و Map (فعلاً فقط در مفسر)"),
            Expr::Int(v) => {
                self.a.mov_rax_imm64(*v as u64);
                Ok(Type::Int)
            }
            Expr::Float(_) => unsup("Float"),
            Expr::Bool(b) => {
                self.a.mov_rax_imm64(if *b { 1 } else { 0 });
                Ok(Type::Bool)
            }
            Expr::Str(s) => {
                let off = self.intern(s);
                self.a.mov_rax_data(off);
                Ok(Type::Str)
            }
            Expr::Var(name, _) => match self.lookup(name) {
                Some((off, t)) => {
                    self.a.load_rax_rbp(off);
                    Ok(t)
                }
                // None یا ارجاع به تابع: هنوز بومی نیست
                None => unsup("Option، Result، تابع بی‌نام و |> (فعلاً فقط در مفسر)"),
            },
            Expr::Unary(op, x, _) => {
                let t = self.gen_expr(x)?;
                match (*op, t) {
                    (UnOp::Neg, Type::Int) => {
                        self.a.neg_rax();
                        let l = self.l_ovf;
                        self.a.jcc(JO, l);
                        Ok(Type::Int)
                    }
                    (UnOp::Not, Type::Bool) => {
                        self.a.xor_rax_1();
                        Ok(Type::Bool)
                    }
                    (_, Type::Float) => unsup("Float"),
                    _ => internal("عملگر یکانی"),
                }
            }
            Expr::Binary(op, l, r, _) => {
                if *op == B::And || *op == B::Or {
                    let end = self.a.new_label();
                    self.gen_expr(l)?;
                    self.a.test_rax_rax();
                    if *op == B::And {
                        self.a.jcc(JE, end);
                    } else {
                        self.a.jcc(JNE, end);
                    }
                    self.gen_expr(r)?;
                    self.a.bind(end);
                    return Ok(Type::Bool);
                }
                let t = self.gen_expr(l)?;
                self.a.push_rax();
                self.gen_expr(r)?;
                self.a.mov_rcx_rax();
                self.a.pop_rax();
                let l_ovf = self.l_ovf;
                match t {
                    Type::Param(_) | Type::App(_, _) | Type::Option(_) | Type::Result(_, _) | Type::Func(_, _) => unsup("Option، Result، تابع بی‌نام و |> (فعلاً فقط در مفسر)"),
                    Type::Array(_) | Type::Map(_, _) | Type::Named(_) => unsup("struct، enum، match، فهرست و Map (فعلاً فقط در مفسر)"),
                    Type::Int => match *op {
                        B::Add => {
                            self.a.add_rax_rcx();
                            self.a.jcc(JO, l_ovf);
                            Ok(Type::Int)
                        }
                        B::Sub => {
                            self.a.sub_rax_rcx();
                            self.a.jcc(JO, l_ovf);
                            Ok(Type::Int)
                        }
                        B::Mul => {
                            self.a.imul_rax_rcx();
                            self.a.jcc(JO, l_ovf);
                            Ok(Type::Int)
                        }
                        B::Div => {
                            self.gen_divrem(false);
                            Ok(Type::Int)
                        }
                        B::Rem => {
                            self.gen_divrem(true);
                            Ok(Type::Int)
                        }
                        B::Eq | B::Ne | B::Lt | B::Le | B::Gt | B::Ge => {
                            self.a.cmp_rax_rcx();
                            self.a.setcc(cc_for(*op));
                            Ok(Type::Bool)
                        }
                        _ => internal("عملگر دودویی Int"),
                    },
                    Type::Bool => match *op {
                        B::Eq | B::Ne => {
                            self.a.cmp_rax_rcx();
                            self.a.setcc(cc_for(*op));
                            Ok(Type::Bool)
                        }
                        _ => internal("عملگر دودویی Bool"),
                    },
                    Type::Str => match *op {
                        B::Add => {
                            let lc = self.l_str_concat;
                            self.a.call(lc);
                            Ok(Type::Str)
                        }
                        B::Eq | B::Ne => {
                            let le = self.l_str_eq;
                            self.a.call(le);
                            if *op == B::Ne {
                                self.a.xor_rax_1();
                            }
                            Ok(Type::Bool)
                        }
                        _ => unsup("مقایسه‌ی ترتیبی رشته‌ها"),
                    },
                    Type::Float => unsup("Float"),
                    Type::Unit => internal("عملگر روی Unit"),
                }
            }
            Expr::Call(name, args, _) => match name.as_str() {
                "print" => {
                    for (i, a) in args.iter().enumerate() {
                        if i > 0 {
                            let l = self.l_space;
                            self.a.call(l);
                        }
                        let t = self.gen_expr(a)?;
                        let target = match t {
                            Type::Int => self.l_print_int,
                            Type::Bool => self.l_print_bool,
                            Type::Str => self.l_print_str,
                            _ => return unsup("چاپ این نوع"),
                        };
                        self.a.call(target);
                    }
                    let l = self.l_newline;
                    self.a.call(l);
                    Ok(Type::Unit)
                }
                "len" => {
                    let t = self.gen_expr(&args[0])?;
                    if t != Type::Str {
                        return internal("len روی غیر Str");
                    }
                    self.a.load_rax_rax_8();
                    Ok(Type::Int)
                }
                "str" => {
                    let t = self.gen_expr(&args[0])?;
                    match t {
                        Type::Str => Ok(Type::Str),
                        Type::Int => {
                            let li = self.l_int_to_str;
                            self.a.call(li);
                            Ok(Type::Str)
                        }
                        Type::Bool => {
                            let lb = self.l_bool_str;
                            self.a.call(lb);
                            Ok(Type::Str)
                        }
                        _ => unsup("str() روی این نوع"),
                    }
                }
                "int" => {
                    let t = self.gen_expr(&args[0])?;
                    match t {
                        Type::Int | Type::Bool => Ok(Type::Int),
                        _ => unsup("int() روی Float و Str"),
                    }
                }
                "float" => unsup("تابع float"),
                _ if crate::builtins::find(name).is_some() => {
                    unsup(&format!("تابع داخلی «{}» (فعلاً فقط در مفسر)", name))
                }
                _ => {
                    let info = match self.funcs.get(name) {
                        Some(i) => i.clone(),
                        // Some/Ok/Err، متغیر تابعی و مانند این‌ها هنوز بومی نیستند
                        None => return unsup("Option، Result، تابع بی‌نام و |> (فعلاً فقط در مفسر)"),
                    };
                    for a in args {
                        self.gen_expr(a)?;
                        self.a.push_rax();
                    }
                    self.a.call(info.label);
                    if !info.params.is_empty() {
                        self.a.add_rsp_imm32(8 * info.params.len() as u32);
                    }
                    Ok(info.ret)
                }
            },
        }
    }

    /// توابع زمان اجرا، نوشته‌شده مستقیم با کد ماشین
    fn gen_heap_init(&mut self) {
        // mmap(0, 64MB, READ|WRITE, PRIVATE|ANONYMOUS, -1, 0)
        self.a.raw(&[0x31, 0xFF]); // xor edi, edi
        self.a.raw(&[0xBE, 0x00, 0x00, 0x00, 0x04]); // mov esi, 0x04000000
        self.a.raw(&[0xBA, 3, 0, 0, 0]); // mov edx, 3
        self.a.raw(&[0x41, 0xBA, 0x22, 0, 0, 0]); // mov r10d, 0x22
        self.a.raw(&[0x49, 0xC7, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]); // mov r8, -1
        self.a.raw(&[0x45, 0x31, 0xC9]); // xor r9d, r9d
        self.a.raw(&[0xB8, 9, 0, 0, 0]); // mov eax, 9
        self.a.syscall();
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        let l_oom = self.l_oom;
        self.a.jcc(JS, l_oom);
        self.a.raw(&[0x49, 0x89, 0xC7]); // mov r15, rax  (اشاره‌گر heap)
        self.a.raw(&[0x49, 0x89, 0xC6]); // mov r14, rax
        self.a.raw(&[0x49, 0x81, 0xC6, 0x00, 0x00, 0x00, 0x04]); // add r14, 64MB (انتهای heap)
    }

    fn gen_str_runtime(&mut self) {
        let lf = self.l_fail;
        let msg_oom = self.intern(&format!("{}\n", crate::i18n::tr("خطای زمان اجرا: حافظه‌ی heap تمام شد")));
        let l_oom = self.l_oom;
        self.a.bind(l_oom);
        self.a.mov_rax_data(msg_oom);
        self.a.jmp(lf);

        // str_concat: rax = A، rcx = B  ->  rax = رکورد جدید
        let l = self.l_str_concat;
        self.a.bind(l);
        self.a.raw(&[0x48, 0x89, 0xC6]); // mov rsi, rax
        self.a.raw(&[0x48, 0x89, 0xCF]); // mov rdi, rcx
        self.a.raw(&[0x48, 0x8B, 0x16]); // mov rdx, [rsi]
        self.a.raw(&[0x4C, 0x8B, 0x07]); // mov r8, [rdi]
        self.a.raw(&[0x49, 0x89, 0xD1]); // mov r9, rdx
        self.a.raw(&[0x4D, 0x01, 0xC1]); // add r9, r8
        self.a.raw(&[0x4D, 0x8D, 0x51, 0x17]); // lea r10, [r9+23]
        self.a.raw(&[0x49, 0x83, 0xE2, 0xF8]); // and r10, -8
        self.a.raw(&[0x4C, 0x89, 0xF8]); // mov rax, r15
        self.a.raw(&[0x4C, 0x01, 0xD0]); // add rax, r10
        self.a.raw(&[0x4C, 0x39, 0xF0]); // cmp rax, r14
        self.a.jcc(JA, l_oom);
        self.a.raw(&[0x4D, 0x89, 0xFB]); // mov r11, r15
        self.a.raw(&[0x49, 0x89, 0xC7]); // mov r15, rax
        self.a.raw(&[0x4D, 0x89, 0x0B]); // mov [r11], r9
        self.a.raw(&[0x48, 0x8B, 0x46, 0x08]); // mov rax, [rsi+8]
        self.a.raw(&[0x48, 0x03, 0x47, 0x08]); // add rax, [rdi+8]
        self.a.raw(&[0x49, 0x89, 0x43, 0x08]); // mov [r11+8], rax
        self.a.raw(&[0x49, 0x89, 0xFA]); // mov r10, rdi
        self.a.raw(&[0x49, 0x8D, 0x7B, 0x10]); // lea rdi, [r11+16]
        self.a.raw(&[0x48, 0x83, 0xC6, 0x10]); // add rsi, 16
        self.a.raw(&[0x48, 0x89, 0xD1]); // mov rcx, rdx
        self.a.raw(&[0xF3, 0xA4]); // rep movsb
        self.a.raw(&[0x49, 0x8D, 0x72, 0x10]); // lea rsi, [r10+16]
        self.a.raw(&[0x4C, 0x89, 0xC1]); // mov rcx, r8
        self.a.raw(&[0xF3, 0xA4]); // rep movsb
        self.a.raw(&[0x4C, 0x89, 0xD8]); // mov rax, r11
        self.a.ret();

        // str_eq: rax = A، rcx = B  ->  rax = 0 یا 1
        let l = self.l_str_eq;
        self.a.bind(l);
        let l_neq = self.a.new_label();
        self.a.raw(&[0x48, 0x8B, 0x10]); // mov rdx, [rax]
        self.a.raw(&[0x48, 0x3B, 0x11]); // cmp rdx, [rcx]
        self.a.jcc(JNE, l_neq);
        self.a.raw(&[0x48, 0x8D, 0x70, 0x10]); // lea rsi, [rax+16]
        self.a.raw(&[0x48, 0x8D, 0x79, 0x10]); // lea rdi, [rcx+16]
        self.a.raw(&[0x48, 0x89, 0xD1]); // mov rcx, rdx
        self.a.raw(&[0x31, 0xC0]); // xor eax, eax  (ZF=1 برای حالت طول صفر)
        self.a.raw(&[0xF3, 0xA6]); // repe cmpsb
        self.a.raw(&[0x0F, 0x94, 0xC0]); // sete al
        self.a.ret();
        self.a.bind(l_neq);
        self.a.raw(&[0x31, 0xC0]); // xor eax, eax
        self.a.ret();

        // bool_str: rax = 0/1  ->  رکورد "true" یا "false"
        let off_true = self.intern("true");
        let off_false = self.intern("false");
        let l = self.l_bool_str;
        self.a.bind(l);
        let l_t = self.a.new_label();
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        self.a.jcc(JNE, l_t);
        self.a.mov_rax_data(off_false);
        self.a.ret();
        self.a.bind(l_t);
        self.a.mov_rax_data(off_true);
        self.a.ret();

        // int_to_str: rax = عدد  ->  رکورد رشته (۴۸ بایت ثابت)
        let l = self.l_int_to_str;
        self.a.bind(l);
        let l_pos = self.a.new_label();
        let l_loop = self.a.new_label();
        let l_nosign = self.a.new_label();
        self.a.raw(&[0x45, 0x31, 0xC9]); // xor r9d, r9d
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        self.a.jcc(JNS, l_pos);
        self.a.raw(&[0x48, 0xF7, 0xD8]); // neg rax
        self.a.raw(&[0x41, 0xB9, 1, 0, 0, 0]); // mov r9d, 1
        self.a.bind(l_pos);
        self.a.raw(&[0x48, 0x83, 0xEC, 0x20]); // sub rsp, 32
        self.a.raw(&[0x4C, 0x8D, 0x44, 0x24, 0x20]); // lea r8, [rsp+32]
        self.a.raw(&[0x41, 0xBA, 10, 0, 0, 0]); // mov r10d, 10
        self.a.bind(l_loop);
        self.a.raw(&[0x31, 0xD2]); // xor edx, edx
        self.a.raw(&[0x49, 0xF7, 0xF2]); // div r10
        self.a.raw(&[0x80, 0xC2, 0x30]); // add dl, '0'
        self.a.raw(&[0x49, 0xFF, 0xC8]); // dec r8
        self.a.raw(&[0x41, 0x88, 0x10]); // mov [r8], dl
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        self.a.jcc(JNE, l_loop);
        self.a.raw(&[0x4D, 0x85, 0xC9]); // test r9, r9
        self.a.jcc(JE, l_nosign);
        self.a.raw(&[0x49, 0xFF, 0xC8]); // dec r8
        self.a.raw(&[0x41, 0xC6, 0x00, 0x2D]); // mov byte [r8], '-'
        self.a.bind(l_nosign);
        self.a.raw(&[0x48, 0x8D, 0x54, 0x24, 0x20]); // lea rdx, [rsp+32]
        self.a.raw(&[0x4C, 0x29, 0xC2]); // sub rdx, r8   (طول)
        self.a.raw(&[0x4C, 0x89, 0xF8]); // mov rax, r15
        self.a.raw(&[0x48, 0x83, 0xC0, 0x30]); // add rax, 48
        self.a.raw(&[0x4C, 0x39, 0xF0]); // cmp rax, r14
        self.a.jcc(JA, l_oom);
        self.a.raw(&[0x4D, 0x89, 0xFB]); // mov r11, r15
        self.a.raw(&[0x49, 0x89, 0xC7]); // mov r15, rax
        self.a.raw(&[0x49, 0x89, 0x13]); // mov [r11], rdx
        self.a.raw(&[0x49, 0x89, 0x53, 0x08]); // mov [r11+8], rdx
        self.a.raw(&[0x49, 0x8D, 0x7B, 0x10]); // lea rdi, [r11+16]
        self.a.raw(&[0x4C, 0x89, 0xC6]); // mov rsi, r8
        self.a.raw(&[0x48, 0x89, 0xD1]); // mov rcx, rdx
        self.a.raw(&[0xF3, 0xA4]); // rep movsb
        self.a.raw(&[0x48, 0x83, 0xC4, 0x20]); // add rsp, 32
        self.a.raw(&[0x4C, 0x89, 0xD8]); // mov rax, r11
        self.a.ret();
    }

    fn gen_runtime(&mut self) {
        // print_str: rax = اشاره‌گر به رکورد رشته
        let l = self.l_print_str;
        self.a.bind(l);
        self.a.raw(&[0x48, 0x8B, 0x10]); // mov rdx, [rax]
        self.a.raw(&[0x48, 0x8D, 0x70, 0x10]); // lea rsi, [rax+16]
        self.a.raw(&[0xB8, 1, 0, 0, 0]); // mov eax, 1
        self.a.raw(&[0xBF, 1, 0, 0, 0]); // mov edi, 1
        self.a.syscall();
        self.a.ret();

        // print_bool: rax = 0 یا 1
        let off_true = self.intern("true");
        let off_false = self.intern("false");
        let l = self.l_print_bool;
        self.a.bind(l);
        let l_true = self.a.new_label();
        self.a.test_rax_rax();
        self.a.jcc(JNE, l_true);
        self.a.mov_rax_data(off_false);
        let ps = self.l_print_str;
        self.a.jmp(ps);
        self.a.bind(l_true);
        self.a.mov_rax_data(off_true);
        self.a.jmp(ps);

        // print_int: rax = مقدار علامت‌دار
        let l = self.l_print_int;
        self.a.bind(l);
        let l_pos = self.a.new_label();
        let l_loop = self.a.new_label();
        let l_nosign = self.a.new_label();
        self.a.raw(&[0x45, 0x31, 0xC9]); // xor r9d, r9d
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        self.a.jcc(JNS, l_pos);
        self.a.raw(&[0x48, 0xF7, 0xD8]); // neg rax
        self.a.raw(&[0x41, 0xB9, 1, 0, 0, 0]); // mov r9d, 1
        self.a.bind(l_pos);
        self.a.raw(&[0x48, 0x83, 0xEC, 0x20]); // sub rsp, 32
        self.a.raw(&[0x4C, 0x8D, 0x44, 0x24, 0x20]); // lea r8, [rsp+32]
        self.a.raw(&[0x41, 0xBA, 10, 0, 0, 0]); // mov r10d, 10
        self.a.bind(l_loop);
        self.a.raw(&[0x31, 0xD2]); // xor edx, edx
        self.a.raw(&[0x49, 0xF7, 0xF2]); // div r10
        self.a.raw(&[0x80, 0xC2, 0x30]); // add dl, '0'
        self.a.raw(&[0x49, 0xFF, 0xC8]); // dec r8
        self.a.raw(&[0x41, 0x88, 0x10]); // mov [r8], dl
        self.a.raw(&[0x48, 0x85, 0xC0]); // test rax, rax
        self.a.jcc(JNE, l_loop);
        self.a.raw(&[0x4D, 0x85, 0xC9]); // test r9, r9
        self.a.jcc(JE, l_nosign);
        self.a.raw(&[0x49, 0xFF, 0xC8]); // dec r8
        self.a.raw(&[0x41, 0xC6, 0x00, 0x2D]); // mov byte [r8], '-'
        self.a.bind(l_nosign);
        self.a.raw(&[0x4C, 0x89, 0xC6]); // mov rsi, r8
        self.a.raw(&[0x48, 0x8D, 0x54, 0x24, 0x20]); // lea rdx, [rsp+32]
        self.a.raw(&[0x4C, 0x29, 0xC2]); // sub rdx, r8
        self.a.raw(&[0xB8, 1, 0, 0, 0]); // mov eax, 1
        self.a.raw(&[0xBF, 1, 0, 0, 0]); // mov edi, 1
        self.a.syscall();
        self.a.raw(&[0x48, 0x83, 0xC4, 0x20]); // add rsp, 32
        self.a.ret();

        // newline
        let l = self.l_newline;
        self.a.bind(l);
        self.a.raw(&[0x6A, 0x0A]); // push 10
        self.a.raw(&[0x48, 0x89, 0xE6]); // mov rsi, rsp
        self.a.raw(&[0xBA, 1, 0, 0, 0]); // mov edx, 1
        self.a.raw(&[0xB8, 1, 0, 0, 0]); // mov eax, 1
        self.a.raw(&[0xBF, 1, 0, 0, 0]); // mov edi, 1
        self.a.syscall();
        self.a.raw(&[0x48, 0x83, 0xC4, 0x08]); // add rsp, 8
        self.a.ret();

        // space
        let l = self.l_space;
        self.a.bind(l);
        self.a.raw(&[0x6A, 0x20]); // push 32
        self.a.raw(&[0x48, 0x89, 0xE6]); // mov rsi, rsp
        self.a.raw(&[0xBA, 1, 0, 0, 0]); // mov edx, 1
        self.a.raw(&[0xB8, 1, 0, 0, 0]); // mov eax, 1
        self.a.raw(&[0xBF, 1, 0, 0, 0]); // mov edi, 1
        self.a.syscall();
        self.a.raw(&[0x48, 0x83, 0xC4, 0x08]); // add rsp, 8
        self.a.ret();

        // خطاها
        let msg_ovf = self.intern(&format!("{}\n", crate::i18n::tr("خطای زمان اجرا: سرریز عدد صحیح")));
        let msg_div0 = self.intern(&format!("{}\n", crate::i18n::tr("خطای زمان اجرا: تقسیم بر صفر")));
        let lf = self.l_fail;

        let l = self.l_ovf;
        self.a.bind(l);
        self.a.mov_rax_data(msg_ovf);
        self.a.jmp(lf);

        let l = self.l_div0;
        self.a.bind(l);
        self.a.mov_rax_data(msg_div0);
        self.a.jmp(lf);

        // fail: rax = رکورد پیام؛ نوشتن در stderr و خروج با کد ۱
        self.a.bind(lf);
        self.a.raw(&[0x48, 0x8B, 0x10]); // mov rdx, [rax]
        self.a.raw(&[0x48, 0x8D, 0x70, 0x10]); // lea rsi, [rax+16]
        self.a.raw(&[0xB8, 1, 0, 0, 0]); // mov eax, 1
        self.a.raw(&[0xBF, 2, 0, 0, 0]); // mov edi, 2
        self.a.syscall();
        self.a.raw(&[0xBF, 1, 0, 0, 0]); // mov edi, 1
        self.a.raw(&[0xB8, 0x3C, 0, 0, 0]); // mov eax, 60
        self.a.syscall();
    }
}
